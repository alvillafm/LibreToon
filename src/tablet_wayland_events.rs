//! Protocol-independent tablet-v2 state. No document access, bounded per frame.
use eframe::egui::{self, Pos2};
use std::collections::VecDeque;

pub(crate) const MAX_ACTIONS: usize = 2048;
#[derive(Default)]
pub(crate) struct ActionQueue(VecDeque<Action>);
impl ActionQueue {
    pub fn extend(&mut self, actions: impl IntoIterator<Item = Action>) -> bool {
        let mut changed = false;
        for action in actions {
            if self.0.len() >= MAX_ACTIONS {
                self.0.clear();
                // Release already-injected buttons before accepting newer input.
                self.0.push_back(Action::Leave);
            }
            self.0.push_back(action);
            changed = true;
        }
        changed
    }
    pub fn drain(&mut self) -> Vec<Action> {
        self.0.drain(..).collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sample {
    pub pressure: Option<f32>,
    pub eraser: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
    Move(Pos2, Sample),
    Button(Pos2, usize, bool, Sample),
    Leave,
}
#[derive(Default)]
pub(crate) struct Tool {
    pub eraser: bool,
    pub has_pressure: bool,
    inside: bool,
    position: Option<Pos2>,
    pressure: Option<f32>,
    buttons: [bool; 3],
    pending: Vec<(usize, bool)>,
    dirty: bool,
    leaving: bool,
}
impl Tool {
    pub fn enter(&mut self, ours: bool) {
        // A new proximity must never reuse the previous tool's coordinates/force.
        self.inside = ours;
        self.position = None;
        self.pressure = None;
        self.buttons = [false; 3];
        self.pending.clear();
        self.dirty = false;
        self.leaving = !ours;
    }
    pub fn motion(&mut self, x: f64, y: f64) {
        if self.inside && x.is_finite() && y.is_finite() && x.abs() < 1e7 && y.abs() < 1e7 {
            self.position = Some(Pos2::new(x as f32, y as f32));
            self.dirty = true;
        }
    }
    pub fn pressure(&mut self, value: u32) {
        if self.inside && self.has_pressure {
            self.pressure = Some(value.min(65535) as f32 / 65535.);
            self.dirty = true;
        }
    }
    pub fn button(&mut self, index: usize, down: bool) {
        if self.inside && index < 3 {
            if self.pending.len() < 32 {
                self.pending.push((index, down));
            } else {
                self.leaving = true;
            }
        }
    }
    pub fn leave(&mut self) {
        self.leaving = true;
    }
    pub fn frame(&mut self) -> Vec<Action> {
        let mut out = Vec::new();
        let sample = Sample {
            pressure: self.pressure,
            eraser: self.eraser,
        };
        if self.inside
            && let Some(pos) = self.position
        {
            if self.dirty {
                out.push(Action::Move(pos, sample));
            }
            for (index, down) in self.pending.drain(..) {
                if self.buttons[index] != down {
                    self.buttons[index] = down;
                    out.push(Action::Button(pos, index, down, sample));
                }
            }
        } else {
            // In particular, never press at (0,0) before the first motion.
            self.pending.clear();
        }
        self.dirty = false;
        if self.leaving {
            if let Some(pos) = self.position {
                for (i, down) in self.buttons.iter_mut().enumerate() {
                    if std::mem::take(down) {
                        out.push(Action::Button(pos, i, false, sample));
                    }
                }
            }
            out.push(Action::Leave);
            self.inside = false;
            self.position = None;
            self.pressure = None;
            self.pending.clear();
            self.leaving = false;
        }
        out
    }
}

/// egui has one pointer. Track exactly the buttons injected by this backend so
/// disconnect, loss of focus and overflow release them without stealing mouse ups.
#[derive(Default)]
pub(crate) struct Feed {
    pub modifiers: egui::Modifiers,
    buttons: [bool; 3],
    position: Option<Pos2>,
    pub samples: VecDeque<(Pos2, Sample)>,
    pub current: Option<Sample>,
}
impl Feed {
    pub fn inject(&mut self, raw: &mut egui::RawInput, actions: &[Action], zoom: f32) {
        self.samples.clear();
        for event in &raw.events {
            if let egui::Event::ModifiersChanged(modifiers) = event {
                self.modifiers = *modifiers;
            }
        }
        if actions.is_empty()
            && raw.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::PointerMoved(_)
                        | egui::Event::PointerButton { .. }
                        | egui::Event::PointerGone
                )
            })
        {
            let mouse = std::mem::take(&mut raw.events);
            self.cancel(raw);
            raw.events.extend(mouse);
        }
        if !zoom.is_finite() || zoom <= 0. {
            self.cancel(raw);
            return;
        }
        for action in actions {
            if !raw.focused {
                self.cancel(raw);
                break;
            }
            match *action {
                Action::Move(pos, sample) if pos.is_finite() => {
                    let pos = pos / zoom;
                    self.position = Some(pos);
                    self.current = Some(sample);
                    self.samples.push_back((pos, sample));
                    raw.events.push(egui::Event::PointerMoved(pos));
                }
                Action::Button(pos, index, down, sample) if pos.is_finite() && index < 3 => {
                    let pos = pos / zoom;
                    self.position = Some(pos);
                    self.current = Some(sample);
                    self.samples.push_back((pos, sample));
                    if self.buttons[index] != down {
                        self.buttons[index] = down;
                        raw.events.push(egui::Event::PointerButton {
                            pos,
                            button: button(index),
                            pressed: down,
                            modifiers: self.modifiers,
                        });
                    }
                }
                Action::Leave => self.cancel(raw),
                _ => {}
            }
        }
        if !raw.focused {
            self.cancel(raw);
        }
    }
    pub fn cancel(&mut self, raw: &mut egui::RawInput) {
        if let Some(pos) = self.position.take() {
            for (i, down) in self.buttons.iter_mut().enumerate() {
                if std::mem::take(down) {
                    raw.events.push(egui::Event::PointerButton {
                        pos,
                        button: button(i),
                        pressed: false,
                        modifiers: self.modifiers,
                    });
                }
            }
            raw.events.push(egui::Event::PointerGone);
        }
        self.current = None;
    }
    pub fn sample_at(&mut self, pos: Pos2) -> Option<Sample> {
        let index = self
            .samples
            .iter()
            .position(|(at, _)| at.distance_sq(pos) < 0.001)?;
        self.samples.drain(..=index).next_back().map(|(_, s)| s)
    }
    #[cfg(target_os = "linux")]
    pub fn position(&self) -> Option<Pos2> {
        self.position
    }
}
fn button(index: usize) -> egui::PointerButton {
    [
        egui::PointerButton::Primary,
        egui::PointerButton::Secondary,
        egui::PointerButton::Middle,
    ][index]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_cancels_contact_and_queue_remains_bounded() {
        let mut queue = ActionQueue::default();
        let pos = Pos2::new(30., 40.);
        let mut raw = egui::RawInput::default();
        let mut feed = Feed::default();
        feed.inject(
            &mut raw,
            &[Action::Button(pos, 0, true, Sample::default())],
            1.,
        );
        queue.extend(std::iter::repeat_n(
            Action::Move(pos, Sample::default()),
            MAX_ACTIONS + 80,
        ));
        let actions = queue.drain();
        assert!(actions.len() <= MAX_ACTIONS);
        assert_eq!(actions[0], Action::Leave);
        raw.events.clear();
        feed.inject(&mut raw, &actions, 1.);
        assert!(matches!(
            raw.events[0],
            egui::Event::PointerButton { pressed: false, .. }
        ));
        assert!(!feed.buttons[0]);
        assert!(queue.drain().is_empty());
    }
    #[test]
    fn mouse_input_after_pen_hover_keeps_its_click_and_drops_pen_sample() {
        let pos = Pos2::new(25., 35.);
        let mut feed = Feed::default();
        let mut raw = egui::RawInput::default();
        feed.inject(
            &mut raw,
            &[Action::Move(
                pos,
                Sample {
                    pressure: Some(0.9),
                    eraser: true,
                },
            )],
            1.,
        );
        raw.events = vec![egui::Event::PointerButton {
            pos,
            button: button(0),
            pressed: true,
            modifiers: Default::default(),
        }];
        feed.inject(&mut raw, &[], 1.);
        assert!(feed.current.is_none());
        assert!(matches!(
            raw.events.last(),
            Some(egui::Event::PointerButton { pressed: true, .. })
        ));
    }
    #[test]
    fn current_modifiers_and_repeated_positions_keep_sample_order() {
        let pos = Pos2::new(50., 70.);
        let mut feed = Feed::default();
        let mut raw = egui::RawInput::default();
        raw.events
            .push(egui::Event::ModifiersChanged(egui::Modifiers::ALT));
        feed.inject(
            &mut raw,
            &[
                Action::Move(
                    pos,
                    Sample {
                        pressure: Some(0.2),
                        eraser: false,
                    },
                ),
                Action::Button(
                    pos,
                    0,
                    true,
                    Sample {
                        pressure: Some(0.2),
                        eraser: false,
                    },
                ),
                Action::Move(
                    pos,
                    Sample {
                        pressure: Some(0.8),
                        eraser: false,
                    },
                ),
            ],
            1.,
        );
        assert_eq!(feed.sample_at(pos).unwrap().pressure, Some(0.2));
        assert_eq!(feed.sample_at(pos).unwrap().pressure, Some(0.2));
        assert_eq!(feed.sample_at(pos).unwrap().pressure, Some(0.8));
        assert!(
            raw.events.iter().any(
                |e| matches!(e, egui::Event::PointerButton { modifiers, .. } if modifiers.alt)
            )
        );
    }
    #[test]
    fn protocol_samples_drive_actual_brush_width_profile_in_order() {
        let mut tool = Tool {
            has_pressure: true,
            ..Default::default()
        };
        let mut actions = Vec::new();
        tool.enter(true);
        tool.motion(50., 50.);
        tool.pressure(13107);
        tool.button(0, true);
        actions.extend(tool.frame());
        tool.motion(150., 50.);
        tool.pressure(52428);
        actions.extend(tool.frame());
        let mut raw = egui::RawInput::default();
        let mut drawing = crate::drawing::Drawing::default();
        drawing.pen.test_wayland_input(&mut raw, &actions, 1.);
        drawing.pen.select_position(Pos2::new(50., 50.));
        drawing.start(Pos2::ZERO, crate::canvas::Tool::Brush);
        drawing.pen.select_position(Pos2::new(150., 50.));
        drawing.sample(Pos2::new(100., 0.));
        let profile = drawing.profile(&[]);
        assert!((profile.first().unwrap().width - 0.2).abs() < 0.001);
        assert!((profile.last().unwrap().width - 0.8).abs() < 0.001);
    }
    #[test]
    fn native_pointer_events_draw_and_undo_through_canvas() {
        let ctx = egui::Context::default();
        let mut editor = crate::Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        editor.hub.active = None;
        editor.tool = crate::canvas::Tool::VectorBrush;
        editor.drawing.vector_pressure = true;
        editor.smoothing = 0.;
        editor.doc.layers[0].frames[0].clear();
        let frame = |editor: &mut crate::Editor, actions: &[Action]| {
            let mut raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1000., 700.),
                )),
                ..Default::default()
            };
            editor.drawing.pen.test_wayland_input(&mut raw, actions, 1.);
            let mut out = ctx.run_ui(raw, |ui| editor.canvas_ui(ui));
            out.textures_delta.clear();
        };
        frame(&mut editor, &[]);
        let p = Pos2::new(400., 300.);
        let q = Pos2::new(550., 320.);
        let low = Sample {
            pressure: Some(0.2),
            eraser: false,
        };
        let high = Sample {
            pressure: Some(0.8),
            eraser: false,
        };
        frame(
            &mut editor,
            &[
                Action::Move(p, low),
                Action::Button(p, 0, true, low),
                Action::Move(Pos2::new(470., 310.), high),
            ],
        );
        frame(&mut editor, &[Action::Move(q, high)]);
        frame(
            &mut editor,
            &[Action::Button(q, 0, false, high), Action::Leave],
        );
        let marks = &editor.doc.layers[0].frames[0];
        assert!(!marks.is_empty());
        let profile = &marks[0].width_profile;
        assert!(!profile.is_empty());
        assert!(profile.first().unwrap().width < profile.last().unwrap().width);
        editor.history(false);
        assert!(editor.doc.layers[0].frames[0].is_empty());
    }
    #[test]
    fn frame_pairs_motion_pressure_and_buttons_then_releases_on_leave() {
        let mut tool = Tool {
            has_pressure: true,
            eraser: true,
            ..Default::default()
        };
        tool.enter(true);
        tool.motion(120., 60.);
        tool.pressure(16384);
        tool.button(0, true);
        tool.button(1, true);
        tool.button(2, true);
        let mut raw = egui::RawInput::default();
        let mut feed = Feed::default();
        feed.inject(&mut raw, &tool.frame(), 2.);
        assert_eq!(feed.samples[0].0, Pos2::new(60., 30.));
        assert!((feed.samples[0].1.pressure.unwrap() - 0.25).abs() < 0.001);
        assert!(feed.current.unwrap().eraser);
        tool.motion(160., 80.);
        tool.pressure(65535);
        let actions = tool.frame();
        feed.inject(&mut raw, &actions, 2.);
        assert_eq!(
            feed.sample_at(Pos2::new(80., 40.)).unwrap().pressure,
            Some(1.)
        );
        tool.leave();
        feed.inject(&mut raw, &tool.frame(), 2.);
        assert!(feed.current.is_none());
        assert_eq!(
            raw.events
                .iter()
                .filter(|e| matches!(e, egui::Event::PointerButton { pressed: false, .. }))
                .count(),
            3
        );
        assert!(matches!(raw.events.last(), Some(egui::Event::PointerGone)));
    }
    #[test]
    fn foreign_surface_invalid_motion_and_missing_pressure_cannot_fabricate_contact() {
        let mut tool = Tool::default();
        tool.enter(false);
        tool.motion(10., 10.);
        tool.button(0, true);
        assert_eq!(tool.frame(), vec![Action::Leave]);
        tool.enter(true);
        tool.motion(f64::NAN, 4.);
        tool.button(0, true);
        assert!(tool.frame().is_empty());
        tool.motion(30., 40.);
        tool.pressure(65535);
        assert_eq!(
            tool.frame(),
            vec![Action::Move(Pos2::new(30., 40.), Sample::default())]
        );
    }
    #[test]
    fn focus_loss_cancels_once_and_does_not_keep_pressure_for_mouse() {
        let mut feed = Feed::default();
        let mut raw = egui::RawInput::default();
        feed.inject(
            &mut raw,
            &[Action::Button(
                Pos2::ZERO,
                0,
                true,
                Sample {
                    pressure: Some(0.7),
                    eraser: false,
                },
            )],
            1.,
        );
        raw.events.clear();
        raw.focused = false;
        feed.inject(&mut raw, &[], 1.);
        assert_eq!(raw.events.len(), 2);
        assert!(feed.current.is_none());
        raw.events.clear();
        feed.inject(&mut raw, &[], 1.);
        assert!(raw.events.is_empty());
    }
}
