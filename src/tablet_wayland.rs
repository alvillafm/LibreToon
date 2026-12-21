//! Native tablet-v2 on the window's borrowed libwayland connection.
//! Inspired by PhotoCraft #21410; this implementation is specific to LibreToon.
use crate::tablet_wayland_events::{Action, ActionQueue, Tool};
use eframe::egui;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread,
};
use wayland_backend::client::Backend;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum,
    protocol::{wl_registry, wl_seat, wl_surface},
};
use wayland_protocols::wp::{
    cursor_shape::v1::client::{wp_cursor_shape_device_v1, wp_cursor_shape_manager_v1},
    tablet::zv2::client::{
        zwp_tablet_manager_v2, zwp_tablet_pad_v2, zwp_tablet_seat_v2, zwp_tablet_tool_v2,
        zwp_tablet_v2,
    },
};

#[derive(Default)]
struct Shared {
    actions: Mutex<ActionQueue>,
    stop: AtomicBool,
    cursor: AtomicU32,
    has_cursor: AtomicBool,
}
pub(crate) struct Tablet {
    shared: Arc<Shared>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Tablet {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Option<Self> {
        let RawDisplayHandle::Wayland(display) = cc.display_handle().ok()?.as_raw() else {
            return None;
        };
        let RawWindowHandle::Wayland(window) = cc.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: eframe owns both pointers. This object is stopped/joined in
        // App::on_exit (and Drop) before eframe destroys its root window/display.
        // Guest mode never disconnects the borrowed display. No foreign proxy is
        // assigned a dispatcher or destroyed; only our own protocol objects are.
        let backend = unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) };
        let surface_id = unsafe {
            wayland_backend::client::ObjectId::from_ptr(
                wl_surface::WlSurface::interface(),
                window.surface.as_ptr().cast(),
            )
        }
        .ok()?
        .protocol_id();
        let connection = Connection::from_backend(backend);
        let mut queue = connection.new_event_queue::<State>();
        let handle = queue.handle();
        let registry = connection.display().get_registry(&handle, ());
        let shared = Arc::new(Shared::default());
        let worker_shared = shared.clone();
        let ctx = cc.egui_ctx.clone();
        let worker = thread::Builder::new().name("wayland-tablet".into()).spawn(move || {
            let mut state = State { surface_id, shared: worker_shared.clone(), ctx, manager: None, cursor_manager: None, seats: HashMap::new(), tools: HashMap::new(), tablets: HashMap::new() };
            while !worker_shared.stop.load(Ordering::Acquire) {
                if queue.dispatch_pending(&mut state).is_err() { break; }
                state.update_cursors();
                if let Err(error) = connection.flush()
                    && !matches!(error, wayland_client::backend::WaylandError::Io(ref e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted)) { break; }
                if let Some(guard) = connection.prepare_read() {
                    let mut fds = [rustix::event::PollFd::new(&connection, rustix::event::PollFlags::IN)];
                    let timeout = rustix::event::Timespec { tv_sec: 0, tv_nsec: 20_000_000 };
                    match rustix::event::poll(&mut fds, Some(&timeout)) {
                        Ok(0) => drop(guard),
                        Ok(_) => { if let Err(error) = guard.read()
                            && !matches!(error, wayland_client::backend::WaylandError::Io(ref e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted)) { break; } },
                        Err(rustix::io::Errno::INTR) => drop(guard),
                        Err(_) => break,
                    }
                }
            }
            state.emit([Action::Leave]);
            state.cleanup();
            let _ = connection.backend().destroy_object(&registry.id());
            let _ = connection.flush();
        }).ok()?;
        Some(Self {
            shared,
            worker: Some(worker),
        })
    }
    pub fn drain(&self, ctx: &egui::Context) -> Vec<Action> {
        let cursor = ctx.output(|o| o.cursor_icon);
        let shape = match cursor {
            egui::CursorIcon::None => 0,
            egui::CursorIcon::Default => 1,
            egui::CursorIcon::ContextMenu => 2,
            egui::CursorIcon::Help => 3,
            egui::CursorIcon::Progress => 5,
            egui::CursorIcon::Wait => 6,
            egui::CursorIcon::Cell => 7,
            egui::CursorIcon::Crosshair => 8,
            egui::CursorIcon::Text => 9,
            egui::CursorIcon::VerticalText => 10,
            egui::CursorIcon::Alias => 11,
            egui::CursorIcon::Copy => 12,
            egui::CursorIcon::Move => 13,
            egui::CursorIcon::NoDrop => 14,
            egui::CursorIcon::NotAllowed => 15,
            egui::CursorIcon::PointingHand => 4,
            egui::CursorIcon::Grab => 16,
            egui::CursorIcon::Grabbing => 17,
            egui::CursorIcon::ResizeEast => 18,
            egui::CursorIcon::ResizeNorth => 19,
            egui::CursorIcon::ResizeNorthEast => 20,
            egui::CursorIcon::ResizeNorthWest => 21,
            egui::CursorIcon::ResizeSouth => 22,
            egui::CursorIcon::ResizeSouthEast => 23,
            egui::CursorIcon::ResizeSouthWest => 24,
            egui::CursorIcon::ResizeWest => 25,
            egui::CursorIcon::ResizeHorizontal => 26,
            egui::CursorIcon::ResizeVertical => 27,
            egui::CursorIcon::ResizeNeSw => 28,
            egui::CursorIcon::ResizeNwSe => 29,
            egui::CursorIcon::ResizeColumn => 30,
            egui::CursorIcon::ResizeRow => 31,
            egui::CursorIcon::AllScroll => 32,
            egui::CursorIcon::ZoomIn => 33,
            egui::CursorIcon::ZoomOut => 34,
        };
        self.shared.cursor.store(shape, Ordering::Relaxed);
        self.shared
            .actions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain()
    }
    pub fn has_cursor(&self) -> bool {
        self.shared.has_cursor.load(Ordering::Relaxed)
    }
}
impl Drop for Tablet {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
struct Seat {
    proxy: wl_seat::WlSeat,
    tablet: Option<zwp_tablet_seat_v2::ZwpTabletSeatV2>,
}
struct NativeTool {
    proxy: zwp_tablet_tool_v2::ZwpTabletToolV2,
    model: Tool,
    cursor: Option<wp_cursor_shape_device_v1::WpCursorShapeDeviceV1>,
    serial: Option<u32>,
    last_shape: u32,
}
struct State {
    surface_id: u32,
    shared: Arc<Shared>,
    ctx: egui::Context,
    manager: Option<zwp_tablet_manager_v2::ZwpTabletManagerV2>,
    cursor_manager: Option<wp_cursor_shape_manager_v1::WpCursorShapeManagerV1>,
    seats: HashMap<u32, Seat>,
    tools: HashMap<u32, NativeTool>,
    tablets: HashMap<u32, zwp_tablet_v2::ZwpTabletV2>,
}
impl State {
    fn emit(&self, actions: impl IntoIterator<Item = Action>) {
        let mut queue = self
            .shared
            .actions
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if queue.extend(actions) {
            self.ctx.request_repaint();
        }
    }
    fn bind_tablets(&mut self, qh: &QueueHandle<Self>) {
        if let Some(manager) = &self.manager {
            for seat in self.seats.values_mut() {
                if seat.tablet.is_none() {
                    seat.tablet = Some(manager.get_tablet_seat(&seat.proxy, qh, ()));
                }
            }
        }
    }
    fn update_cursors(&mut self) {
        let shape = self.shared.cursor.load(Ordering::Relaxed);
        for tool in self.tools.values_mut() {
            if let Some(serial) = tool.serial
                && tool.last_shape != shape
            {
                if shape == 0 {
                    tool.proxy.set_cursor(serial, None, 0, 0);
                } else if let Some(cursor) = &tool.cursor
                    && let Ok(shape) = wp_cursor_shape_device_v1::Shape::try_from(shape)
                {
                    cursor.set_shape(serial, shape);
                }
                tool.last_shape = shape;
            }
        }
    }
    fn cleanup(&mut self) {
        for (_, tool) in self.tools.drain() {
            if let Some(cursor) = tool.cursor {
                cursor.destroy();
            }
            tool.proxy.destroy();
        }
        for (_, tablet) in self.tablets.drain() {
            tablet.destroy();
        }
        for (_, seat) in self.seats.drain() {
            if let Some(tablet) = seat.tablet {
                tablet.destroy();
            }
            if seat.proxy.version() >= 5 {
                seat.proxy.release();
            }
        }
        if let Some(manager) = self.cursor_manager.take() {
            manager.destroy();
        }
        if let Some(manager) = self.manager.take() {
            manager.destroy();
        }
    }
}
impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } => match interface.as_str() {
                "zwp_tablet_manager_v2" if state.manager.is_none() => {
                    state.manager = Some(registry.bind(name, version.min(1), qh, ()));
                    state.bind_tablets(qh);
                }
                "wp_cursor_shape_manager_v1" if state.cursor_manager.is_none() => {
                    state.shared.has_cursor.store(true, Ordering::Relaxed);
                    state.cursor_manager = Some(registry.bind(name, version.min(1), qh, ()));
                    for tool in state.tools.values_mut() {
                        tool.cursor =
                            Some(state.cursor_manager.as_ref().unwrap().get_tablet_tool_v2(
                                &tool.proxy,
                                qh,
                                (),
                            ));
                        tool.last_shape = u32::MAX;
                    }
                }
                "wl_seat" if state.seats.len() < 16 => {
                    state.seats.insert(
                        name,
                        Seat {
                            proxy: registry.bind(name, version.min(5), qh, ()),
                            tablet: None,
                        },
                    );
                    state.bind_tablets(qh);
                }
                _ => {}
            },
            wl_registry::Event::GlobalRemove { name } => {
                if let Some(seat) = state.seats.remove(&name) {
                    if let Some(tablet) = seat.tablet {
                        tablet.destroy();
                    }
                    if seat.proxy.version() >= 5 {
                        seat.proxy.release();
                    }
                    state.emit([Action::Leave]);
                }
            }
            _ => {}
        }
    }
}
impl Dispatch<zwp_tablet_seat_v2::ZwpTabletSeatV2, ()> for State {
    fn event(
        state: &mut Self,
        _: &zwp_tablet_seat_v2::ZwpTabletSeatV2,
        event: zwp_tablet_seat_v2::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            zwp_tablet_seat_v2::Event::ToolAdded { id } => {
                if state.tools.len() >= 32 {
                    id.destroy();
                    return;
                }
                let cursor = state
                    .cursor_manager
                    .as_ref()
                    .map(|m| m.get_tablet_tool_v2(&id, qh, ()));
                state.tools.insert(
                    id.id().protocol_id(),
                    NativeTool {
                        proxy: id,
                        model: Tool::default(),
                        cursor,
                        serial: None,
                        last_shape: u32::MAX,
                    },
                );
            }
            zwp_tablet_seat_v2::Event::TabletAdded { id } => {
                if state.tablets.len() < 32 {
                    state.tablets.insert(id.id().protocol_id(), id);
                } else {
                    id.destroy();
                }
            }
            zwp_tablet_seat_v2::Event::PadAdded { id } => id.destroy(),
            _ => {}
        }
    }
    wayland_client::event_created_child!(State, zwp_tablet_seat_v2::ZwpTabletSeatV2, [
        0 => (zwp_tablet_v2::ZwpTabletV2, ()),
        1 => (zwp_tablet_tool_v2::ZwpTabletToolV2, ()),
        2 => (zwp_tablet_pad_v2::ZwpTabletPadV2, ())
    ]);
}
impl Dispatch<zwp_tablet_tool_v2::ZwpTabletToolV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &zwp_tablet_tool_v2::ZwpTabletToolV2,
        event: zwp_tablet_tool_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let id = proxy.id().protocol_id();
        let Some(tool) = state.tools.get_mut(&id) else {
            return;
        };
        let mut actions = Vec::new();
        match event {
            zwp_tablet_tool_v2::Event::Type { tool_type } => {
                tool.model.eraser = tool_type == WEnum::Value(zwp_tablet_tool_v2::Type::Eraser)
            }
            zwp_tablet_tool_v2::Event::Capability { capability } => {
                if capability == WEnum::Value(zwp_tablet_tool_v2::Capability::Pressure) {
                    tool.model.has_pressure = true;
                }
            }
            zwp_tablet_tool_v2::Event::ProximityIn {
                serial, surface, ..
            } => {
                actions.push(Action::Leave);
                let ours = surface.id().protocol_id() == state.surface_id;
                tool.model.enter(ours);
                tool.serial = ours.then_some(serial);
                tool.last_shape = u32::MAX;
                if ours && tool.cursor.is_none() {
                    tool.proxy.set_cursor(serial, None, 0, 0);
                }
            }
            zwp_tablet_tool_v2::Event::ProximityOut => {
                tool.model.leave();
                tool.serial = None;
            }
            zwp_tablet_tool_v2::Event::Motion { x, y } => tool.model.motion(x, y),
            zwp_tablet_tool_v2::Event::Pressure { pressure } => tool.model.pressure(pressure),
            zwp_tablet_tool_v2::Event::Down { .. } => tool.model.button(0, true),
            zwp_tablet_tool_v2::Event::Up => tool.model.button(0, false),
            zwp_tablet_tool_v2::Event::Button {
                button,
                state: pressed,
                ..
            } => {
                let index = match button {
                    0x14b => Some(1),
                    0x14c => Some(2),
                    _ => None,
                };
                if let (Some(index), WEnum::Value(pressed)) = (index, pressed) {
                    tool.model
                        .button(index, pressed == zwp_tablet_tool_v2::ButtonState::Pressed);
                }
            }
            zwp_tablet_tool_v2::Event::Frame { .. } => actions = tool.model.frame(),
            zwp_tablet_tool_v2::Event::Removed => {
                tool.model.leave();
                actions = tool.model.frame();
                if let Some(cursor) = tool.cursor.take() {
                    cursor.destroy();
                }
                tool.proxy.destroy();
                state.tools.remove(&id);
            }
            _ => {}
        }
        state.emit(actions);
    }
}
wayland_client::delegate_noop!(State: ignore wl_seat::WlSeat);
wayland_client::delegate_noop!(State: ignore zwp_tablet_manager_v2::ZwpTabletManagerV2);
impl Dispatch<zwp_tablet_v2::ZwpTabletV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &zwp_tablet_v2::ZwpTabletV2,
        event: zwp_tablet_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(event, zwp_tablet_v2::Event::Removed) {
            if let Some(tablet) = state.tablets.remove(&proxy.id().protocol_id()) {
                tablet.destroy();
            }
            state.emit([Action::Leave]);
        }
    }
}
wayland_client::delegate_noop!(State: ignore zwp_tablet_pad_v2::ZwpTabletPadV2);
wayland_client::delegate_noop!(State: ignore wp_cursor_shape_manager_v1::WpCursorShapeManagerV1);
wayland_client::delegate_noop!(State: ignore wp_cursor_shape_device_v1::WpCursorShapeDeviceV1);
