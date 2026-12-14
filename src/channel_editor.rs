//! Shared value graph: focused keyboard editing, bounded navigation and atomic key operations.
use crate::i18n::tr;
use crate::property_channels::{Channel, Interpolation, Key};
use eframe::egui::{self, Pos2, Rect, Vec2};
#[derive(Clone, Copy, Debug)]
struct View {
    first: f32,
    span: f32,
    low: f32,
    range: f32,
}
impl View {
    fn fit(keys: &[Key]) -> Self {
        let first = keys.iter().map(|k| k.frame).min().unwrap_or(0) as f32;
        let end = keys.iter().map(|k| k.frame).max().unwrap_or(24) as f32;
        let lo = keys.iter().map(|k| k.value).fold(f32::INFINITY, f32::min);
        let hi = keys
            .iter()
            .map(|k| k.value)
            .fold(f32::NEG_INFINITY, f32::max);
        let lo = if lo.is_finite() { lo } else { 0. };
        let hi = if hi.is_finite() { hi } else { 1. };
        let range = (hi - lo).max(1.);
        let span = (end - first + 2.).clamp(4., 10000.);
        let range = (range * 1.4).min(19_999_998.);
        Self {
            first: (first - 1.).clamp(0., 10000. - span),
            span,
            low: (lo - range / 7.).clamp(-9_999_999., 9_999_999. - range),
            range,
        }
    }
    fn zoom(&mut self, time: f32, value: f32, anchor: [f32; 2]) {
        let span = (self.span * time).clamp(1., 10000.);
        self.first =
            (self.first + (self.span - span) * anchor[0]).clamp(0., (10000. - span).max(0.));
        self.span = span;
        let range = (self.range * value).clamp(0.0001, 19_999_998.);
        self.low =
            (self.low + (self.range - range) * anchor[1]).clamp(-9_999_999., 9_999_999. - range);
        self.range = range;
    }
    fn point(self, rect: Rect, frame: f32, value: f32) -> Pos2 {
        Pos2::new(
            rect.left() + (frame - self.first) / self.span * rect.width(),
            rect.bottom() - (value - self.low) / self.range * rect.height(),
        )
    }
    fn value(self, rect: Rect, point: Pos2) -> [f32; 2] {
        [
            self.first + (point.x - rect.left()) / rect.width() * self.span,
            self.low + (rect.bottom() - point.y) / rect.height() * self.range,
        ]
    }
}
#[derive(Clone)]
struct Drag {
    keys: Vec<Key>,
    selected: Vec<usize>,
    tangent: Option<(usize, bool)>,
    view: View,
    pan: bool,
    marquee: bool,
}
fn valid_keys(keys: &[Key]) -> bool {
    keys.len() <= 10000
        && keys.windows(2).all(|p| p[0].frame < p[1].frame)
        && keys.iter().all(|k| {
            k.frame < 10000
                && [k.value, k.incoming, k.outgoing]
                    .iter()
                    .all(|v| v.is_finite() && v.abs() < 1e7)
        })
}
fn paste_keys(
    keys: &[Key],
    copied: &[Key],
    at: usize,
    replace: bool,
) -> Result<Vec<Key>, &'static str> {
    let Some(first) = copied.iter().map(|k| k.frame).min() else {
        return Err("Select keys to copy first.");
    };
    let mut next = keys.to_vec();
    for key in copied {
        let mut key = key.clone();
        key.frame = at
            .checked_add(key.frame - first)
            .filter(|f| *f < 10000)
            .ok_or("Keys must stay between frames 1 and 10000.")?;
        match next.binary_search_by_key(&key.frame, |k| k.frame) {
            Ok(i) if replace => next[i] = key,
            Ok(_) => {
                return Err(
                    "A key already exists there. Enable Replace existing keys to paste over it.",
                );
            }
            Err(i) => next.insert(i, key),
        }
    }
    valid_keys(&next)
        .then_some(next)
        .ok_or("Key values are outside the supported range.")
}
fn moved_keys(
    keys: &[Key],
    selected: &[usize],
    df: f32,
    dv: f32,
) -> Result<Vec<Key>, &'static str> {
    let mut next = keys.to_vec();
    for &i in selected {
        let key = next.get_mut(i).ok_or("Select keys first.")?;
        let frame = (key.frame as f32 + df).round();
        if !(0. ..=9999.).contains(&frame) {
            return Err("Keys must stay between frames 1 and 10000.");
        }
        key.frame = frame as usize;
        key.value += dv;
    }
    next.sort_by_key(|k| k.frame);
    valid_keys(&next)
        .then_some(next)
        .ok_or("Keys cannot share a frame or exceed the supported value range.")
}
fn handle_time(keys: &[Key], i: usize, incoming: bool) -> f32 {
    let span = if incoming {
        i.checked_sub(1)
            .map_or(3, |p| keys[i].frame - keys[p].frame)
    } else {
        keys.get(i + 1).map_or(3, |k| k.frame - keys[i].frame)
    };
    (span.max(1) as f32 / 3.) * if incoming { -1. } else { 1. }
}
pub(crate) fn unit(label: &str) -> &'static str {
    if label.contains('%') {
        "%"
    } else if label.contains('°') || label == "Rotation" {
        "°"
    } else if label.starts_with("Position ") || label == "Radius" {
        "px"
    } else if ["Scale", "Stretch", "Zoom"].contains(&label) {
        "×"
    } else {
        ""
    }
}
pub(crate) fn show(ui: &mut egui::Ui, c: &mut Channel, playhead: usize, unit: &str) -> bool {
    use crate::design::{Icon, button};
    let id = ui.scope_id().with(("value-graph", c.property));
    let mut selected = ui
        .data(|d| d.get_temp::<Vec<usize>>(id.with("selected")))
        .unwrap_or_default();
    selected.retain(|i| *i < c.keys.len());
    let mut message = ui
        .data(|d| d.get_temp::<String>(id.with("message")))
        .unwrap_or_default();
    let mut view = ui
        .data(|d| d.get_temp::<View>(id.with("view")))
        .unwrap_or_else(|| View::fit(&c.keys));
    let mut replace = ui
        .data(|d| d.get_temp::<bool>(id.with("replace")))
        .unwrap_or(false);
    let mut marquee_area = None;
    let mut changed = false;
    let mut fit = false;
    let mut fit_selected = false;
    let mut copy = false;
    let mut paste = false;
    let mut delete = false;
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [
            (Interpolation::Hold, "Hold"),
            (Interpolation::Linear, "Linear"),
            (Interpolation::Smooth, "Smooth"),
            (Interpolation::Bezier, "Bezier"),
        ] {
            changed |= ui
                .selectable_value(&mut c.interpolation, mode, tr(label))
                .changed();
        }
        changed |= ui.checkbox(&mut c.cycle, tr("Cycle")).changed();
    });
    ui.horizontal_wrapped(|ui| {
        fit = button(ui, Icon::Fit, "Fit all", "Fit all keys", false, true).clicked();
        fit_selected = button(
            ui,
            Icon::Select,
            "Fit selection",
            "Fit selected keys",
            false,
            !selected.is_empty(),
        )
        .clicked();
        if button(ui, Icon::Zoom, "+", "Zoom in", false, true).clicked() {
            view.zoom(0.8, 0.8, [0.5, 0.5]);
        }
        if button(ui, Icon::Zoom, "−", "Zoom out", false, true).clicked() {
            view.zoom(1.25, 1.25, [0.5, 0.5]);
        }
        copy = button(ui, Icon::Copy, "", "Copy keys", false, !selected.is_empty()).clicked();
        let has_clip = ui
            .data(|d| d.get_temp::<Vec<Key>>(egui::Id::unique("channel-key-clipboard")))
            .is_some_and(|k| !k.is_empty());
        paste = button(ui, Icon::Paste, "", "Paste at playhead", false, has_clip).clicked();
        delete = button(
            ui,
            Icon::Trash,
            "",
            "Delete selected keys",
            false,
            !selected.is_empty(),
        )
        .clicked();
    });
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut replace, tr("Replace existing keys"));
        let mut scale = ui
            .data(|d| d.get_temp::<f32>(id.with("time-scale")))
            .unwrap_or(100.);
        ui.label(tr("Time %"));
        ui.add(
            egui::DragValue::new(&mut scale)
                .range(1. ..=10000.)
                .speed(1.),
        );
        ui.data_mut(|d| d.insert_temp(id.with("time-scale"), scale));
        if ui
            .add_enabled(
                selected.len() > 1,
                egui::Button::new(tr("Scale selected time")),
            )
            .clicked()
        {
            if let Some(keys) = scale_time(&c.keys, &selected, scale / 100.) {
                c.keys = keys.into();
                changed = true;
                message.clear();
            } else {
                message =
                    tr("Retiming rejected: keys would collide or leave the supported frame range.")
                        .into();
            }
        }
        if let Some(&i) = selected.first() {
            changed |= ui
                .checkbox(&mut c.keys[i].linked, tr("Link tangents"))
                .changed();
        }
    });
    if fit {
        view = View::fit(&c.keys);
    }
    if fit_selected {
        let keys = selected
            .iter()
            .filter_map(|i| c.keys.get(*i))
            .cloned()
            .collect::<Vec<_>>();
        view = View::fit(&keys);
    }
    let (outer, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().max(120.), 220.),
        egui::Sense::click_and_drag(),
    );
    let plot = Rect::from_min_max(
        outer.min + Vec2::new(58., 12.),
        outer.max - Vec2::new(12., 28.),
    );
    #[cfg(test)]
    ui.data_mut(|d| {
        d.insert_temp(egui::Id::unique("test-value-graph"), plot);
        d.insert_temp(egui::Id::unique("test-value-graph-id"), response.id);
    });
    let stored = ui.data(|d| d.get_temp::<Drag>(id.with("drag")));
    let pan = ui.input(|i| i.modifiers.alt);
    if response.clicked() || response.drag_started() {
        response.request_focus();
    }
    if response.clicked_elsewhere() && response.has_focus() {
        response.surrender_focus();
    }
    if response.hovered() && !response.dragged() {
        let scroll = ui.input(|i| i.smooth_scroll_delta);
        let wheel_zoom = ui.input(|i| i.zoom_delta());
        if scroll != Vec2::ZERO || wheel_zoom != 1. {
            if let Some(p) = response.hover_pos() {
                let a = [
                    ((p.x - plot.left()) / plot.width()).clamp(0., 1.),
                    ((plot.bottom() - p.y) / plot.height()).clamp(0., 1.),
                ];
                let f = if wheel_zoom != 1. {
                    1. / wheel_zoom
                } else {
                    (-scroll.y * 0.01).exp().clamp(0.2, 5.)
                };
                let shift = ui.input(|i| i.modifiers.shift);
                let ctrl = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
                view.zoom(if ctrl { 1. } else { f }, if shift { 1. } else { f }, a);
                if scroll.x != 0. {
                    view.first = (view.first - scroll.x / plot.width() * view.span)
                        .clamp(0., (10000. - view.span).max(0.));
                }
            }
            ui.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
        }
    }
    if response.has_focus() {
        let command = egui::Modifiers::COMMAND;
        copy |= ui.input_mut(|i| i.consume_key(command, egui::Key::C));
        paste |= ui.input_mut(|i| i.consume_key(command, egui::Key::V));
        delete |= ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
        });
        if ui.input_mut(|i| i.consume_key(command, egui::Key::A)) {
            selected = (0..c.keys.len()).collect();
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            selected.clear();
            response.surrender_focus();
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F)) {
            view = View::fit(&c.keys);
        }
    }
    if copy {
        let keys = selected
            .iter()
            .filter_map(|i| c.keys.get(*i))
            .cloned()
            .collect::<Vec<_>>();
        if !keys.is_empty() {
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("channel-key-clipboard"), keys));
            message = tr("Keys copied.").into();
        }
    }
    if paste
        && let Some(keys) =
            ui.data(|d| d.get_temp::<Vec<Key>>(egui::Id::unique("channel-key-clipboard")))
    {
        match paste_keys(&c.keys, &keys, playhead, replace) {
            Ok(next) => {
                c.keys = next.into();
                selected.clear();
                changed = true;
                message = tr("Keys pasted at the playhead.").into();
            }
            Err(error) => message = tr(error).into(),
        }
    }
    if delete && !selected.is_empty() {
        let selected_set = selected
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>();
        let keep = c
            .keys
            .iter()
            .enumerate()
            .filter(|(i, _)| !selected_set.contains(i))
            .map(|(_, k)| k.clone())
            .collect::<Vec<_>>();
        c.keys = keep.into();
        selected.clear();
        changed = true;
        message = tr("Selected keys deleted.").into();
    }
    if (response.clicked() || response.drag_started())
        && let Some(p) = ui
            .input(|i| i.pointer.press_origin())
            .or_else(|| response.interact_pointer_pos())
    {
        let tangent = if c.interpolation == Interpolation::Bezier {
            selected
                .iter()
                .flat_map(|i| [(*i, true), (*i, false)])
                .find(|(i, side)| {
                    let k = &c.keys[*i];
                    let dt = handle_time(&c.keys, *i, *side);
                    view.point(
                        plot,
                        k.frame as f32 + dt,
                        k.value + dt * if *side { k.incoming } else { k.outgoing },
                    )
                    .distance(p)
                        < 9.
                })
        } else {
            None
        };
        let hit = c
            .keys
            .iter()
            .enumerate()
            .filter(|(_, k)| view.point(plot, k.frame as f32, k.value).distance(p) < 10.)
            .min_by(|(_, a), (_, b)| {
                view.point(plot, a.frame as f32, a.value)
                    .distance_sq(p)
                    .total_cmp(&view.point(plot, b.frame as f32, b.value).distance_sq(p))
            })
            .map(|(i, _)| i);
        if tangent.is_none() && !pan {
            if let Some(i) = hit {
                if ui.input(|i| i.modifiers.shift) {
                    if selected.contains(&i) {
                        selected.retain(|j| *j != i);
                    } else {
                        selected.push(i);
                    }
                } else if !selected.contains(&i) {
                    selected = vec![i];
                }
            } else if response.clicked() && !ui.input(|i| i.modifiers.shift) {
                selected.clear();
            }
        }
        if response.drag_started() {
            ui.data_mut(|d| {
                d.insert_temp(
                    id.with("drag"),
                    Drag {
                        keys: c.keys.to_vec(),
                        selected: selected.clone(),
                        tangent,
                        view,
                        pan: pan && tangent.is_none(),
                        marquee: !pan && tangent.is_none() && hit.is_none(),
                    },
                )
            });
        }
    }
    if response.dragged()
        && let Some(drag) = stored
    {
        let delta = response.drag_delta();
        let df = delta.x / plot.width() * drag.view.span;
        let dv = -delta.y / plot.height() * drag.view.range;
        if drag.pan {
            view = drag.view;
            view.first = (view.first - df).clamp(0., (10000. - view.span).max(0.));
            view.low = (view.low - dv).clamp(-9_999_999., 9_999_999. - view.range);
        } else if drag.marquee {
            if let (Some(a), Some(b)) = (
                ui.input(|i| i.pointer.press_origin()),
                response.interact_pointer_pos(),
            ) {
                let area = Rect::from_two_pos(a, b);
                selected = c
                    .keys
                    .iter()
                    .enumerate()
                    .filter(|(_, k)| area.contains(view.point(plot, k.frame as f32, k.value)))
                    .map(|(i, _)| i)
                    .collect();
                if ui.input(|i| i.modifiers.shift) {
                    for i in &drag.selected {
                        if !selected.contains(i) {
                            selected.push(*i);
                        }
                    }
                }
                marquee_area = Some(area);
            }
        } else if let Some((i, incoming)) = drag.tangent {
            let dt = handle_time(&drag.keys, i, incoming);
            let slope = if incoming {
                drag.keys[i].incoming
            } else {
                drag.keys[i].outgoing
            };
            let slope = (dt * slope + dv) / ((dt + df) * dt.signum()).max(0.001) / dt.signum();
            if slope.is_finite() && slope.abs() < 1e7 {
                if ui.input(|i| i.modifiers.alt) {
                    c.keys[i].linked = false;
                }
                if incoming {
                    c.keys[i].incoming = slope;
                } else {
                    c.keys[i].outgoing = slope;
                }
                if c.keys[i].linked {
                    c.keys[i].incoming = slope;
                    c.keys[i].outgoing = slope;
                }
                changed = true;
            } else {
                message = tr("Key values are outside the supported range.").into();
            }
        } else if !drag.selected.is_empty() {
            match moved_keys(&drag.keys, &drag.selected, df, dv) {
                Ok(next) => {
                    let frames = drag
                        .selected
                        .iter()
                        .map(|i| (drag.keys[*i].frame as f32 + df).round() as usize)
                        .collect::<std::collections::HashSet<_>>();
                    selected = next
                        .iter()
                        .enumerate()
                        .filter(|(_, k)| frames.contains(&k.frame))
                        .map(|(i, _)| i)
                        .collect();
                    c.keys = next.into();
                    changed = true;
                    message.clear();
                }
                Err(error) => message = tr(error).into(),
            }
        }
    }
    if response.drag_stopped() {
        ui.data_mut(|d| d.remove::<Drag>(id.with("drag")));
    }
    let painter = ui.painter().with_clip_rect(outer);
    painter.rect_filled(outer, 4., ui.visuals().extreme_bg_color);
    if response.has_focus() {
        painter.rect_stroke(
            outer,
            4.,
            egui::Stroke::new(1., crate::themes::accent()),
            egui::StrokeKind::Inside,
        );
    }
    for n in 0..=4 {
        let t = n as f32 / 4.;
        let y = plot.bottom() - plot.height() * t;
        painter.hline(
            plot.x_range(),
            y,
            egui::Stroke::new(0.5, crate::themes::line()),
        );
        painter.text(
            Pos2::new(plot.left() - 5., y),
            egui::Align2::RIGHT_CENTER,
            format!("{:.1}", view.low + view.range * t),
            egui::FontId::proportional(10.),
            crate::themes::palette().text,
        );
    }
    let step = ((view.span / (plot.width() / 65.).max(1.)).ceil() as usize).max(1);
    let first = (view.first.ceil() as usize).div_ceil(step) * step;
    for f in (first..=(view.first + view.span).min(9999.) as usize).step_by(step) {
        let x = view.point(plot, f as f32, view.low).x;
        painter.vline(
            x,
            plot.y_range(),
            egui::Stroke::new(0.5, crate::themes::line()),
        );
        painter.text(
            Pos2::new(x, plot.bottom() + 6.),
            egui::Align2::CENTER_TOP,
            format!("{}", f + 1),
            egui::FontId::proportional(10.),
            crate::themes::palette().text,
        );
    }
    painter.text(
        outer.left_top() + Vec2::new(5., 2.),
        egui::Align2::LEFT_TOP,
        if unit.is_empty() { tr("Value") } else { unit },
        egui::FontId::proportional(10.),
        crate::themes::palette().text,
    );
    let pen = ui.painter().with_clip_rect(plot);
    let line = (0..=400)
        .map(|i| {
            let f = (view.first + view.span * i as f32 / 400.).clamp(0., 9999.);
            let a = f.floor() as usize;
            let v = c.sample(a).unwrap_or(0.);
            let b = c.sample((a + 1).min(9999)).unwrap_or(v);
            view.point(plot, f, v + (b - v) * f.fract())
        })
        .collect();
    pen.add(egui::Shape::line(
        line,
        egui::Stroke::new(1.7, crate::themes::accent()),
    ));
    pen.vline(
        view.point(plot, playhead as f32, view.low).x,
        plot.y_range(),
        egui::Stroke::new(1., crate::themes::palette().text),
    );
    if let Some(area) = marquee_area {
        pen.rect_stroke(
            area,
            0.,
            egui::Stroke::new(1., crate::themes::accent()),
            egui::StrokeKind::Inside,
        );
    }
    let selected_set = selected
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    for (i, key) in c.keys.iter().enumerate() {
        let p = view.point(plot, key.frame as f32, key.value);
        if !plot.expand(8.).contains(p) {
            continue;
        }
        pen.circle_filled(
            p,
            if selected_set.contains(&i) { 5. } else { 3.5 },
            crate::themes::accent(),
        );
        if c.interpolation == Interpolation::Bezier && selected_set.contains(&i) {
            for incoming in [true, false] {
                let dt = handle_time(&c.keys, i, incoming);
                let h = view.point(
                    plot,
                    key.frame as f32 + dt,
                    key.value + dt * if incoming { key.incoming } else { key.outgoing },
                );
                pen.line_segment([p, h], egui::Stroke::new(1., crate::themes::palette().text));
                pen.circle_filled(h, 4., crate::themes::accent());
            }
        }
    }
    if let Some(p) = response.hover_pos().filter(|p| plot.contains(*p)) {
        let [frame, value] = view.value(plot, p);
        ui.small(format!(
            "{} {:.1} · {:.2} {}",
            tr("Frame"),
            frame + 1.,
            value,
            unit
        ));
    }
    if c.keys.is_empty() {
        ui.label(tr("No keys. Add a key at the playhead."));
    }
    if !message.is_empty() {
        ui.label(&message);
    }
    ui.small(tr("Drag empty space to select keys. Alt-drag to pan.")).on_hover_text(tr("Click graph to focus · Shift-click: select · Wheel: zoom · Shift-wheel: time · Ctrl-wheel: values · Alt-drag empty space: pan · F: fit · Delete: remove keys"));
    let mut remove = None;
    egui::CollapsingHeader::new(tr("Key details")).show(ui, |ui| {
        egui::ScrollArea::vertical().max_height(130.).show_rows(
            ui,
            24.,
            c.keys.len(),
            |ui, rows| {
                for i in rows {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    selected.contains(&i),
                                    format!("{} {}", tr("Frame"), c.keys[i].frame + 1),
                                )
                                .clicked()
                            {
                                selected = vec![i];
                            }
                            changed |= ui
                                .add(
                                    egui::DragValue::new(&mut c.keys[i].value)
                                        .range(-9_999_999. ..=9_999_999.)
                                        .speed(0.2)
                                        .suffix(unit),
                                )
                                .changed();
                            if c.interpolation == Interpolation::Bezier {
                                ui.label(tr("In / Out"));
                                changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut c.keys[i].incoming)
                                            .range(-9_999_999. ..=9_999_999.)
                                            .speed(0.01),
                                    )
                                    .changed();
                                changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut c.keys[i].outgoing)
                                            .range(-9_999_999. ..=9_999_999.)
                                            .speed(0.01),
                                    )
                                    .changed();
                            }
                            if button(ui, Icon::Trash, "", "Delete key", false, true).clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }
            },
        );
    });
    if let Some(i) = remove {
        c.keys.remove(i);
        selected.clear();
        changed = true;
    }
    ui.data_mut(|d| {
        d.insert_temp(id.with("selected"), selected);
        d.insert_temp(id.with("view"), view);
        d.insert_temp(id.with("message"), message);
        d.insert_temp(id.with("replace"), replace);
        #[cfg(test)]
        d.insert_temp(egui::Id::unique("test-value-graph-view"), view);
    });
    changed
}

// Scale around the first selected key; reject collisions instead of silently deleting keys.
fn scale_time(keys: &[Key], selected: &[usize], factor: f32) -> Option<Vec<Key>> {
    if !factor.is_finite() || factor <= 0. {
        return None;
    }
    let pivot = selected
        .iter()
        .filter_map(|i| keys.get(*i))
        .map(|k| k.frame)
        .min()?;
    let mut next = keys.to_vec();
    for &i in selected {
        let k = next.get_mut(i)?;
        let frame = pivot as f32 + (k.frame - pivot) as f32 * factor;
        if frame >= 10000. {
            return None;
        }
        k.frame = frame.round() as usize;
        k.incoming /= factor;
        k.outgoing /= factor;
    }
    valid_keys(&next).then_some(next)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn keys() -> Vec<Key> {
        [0, 10, 20]
            .into_iter()
            .map(|frame| Key {
                frame,
                value: frame as f32,
                incoming: 1.,
                outgoing: 2.,
                linked: false,
            })
            .collect()
    }
    #[test]
    fn paste_is_atomic_and_replacement_is_explicit() {
        let original = keys();
        assert!(paste_keys(&original, &original[..2], 10, false).is_err());
        assert_eq!(original[1].value, 10.);
        let replaced = paste_keys(&original, &original[..2], 10, true).unwrap();
        assert_eq!(replaced.len(), 3);
        assert_eq!(replaced[1].value, 0.);
        assert_eq!(replaced[2].outgoing, 2.);
        assert!(!replaced[2].linked);
        assert!(paste_keys(&original, &original[..2], 9995, false).is_err());
        assert!(paste_keys(&original, &[], 0, false).is_err());
    }
    #[test]
    fn moving_keys_rejects_collisions_and_preserves_crossings() {
        let original = keys();
        assert!(moved_keys(&original, &[0], 10., 0.).is_err());
        assert!(moved_keys(&original, &[0], -1., 0.).is_err());
        assert!(moved_keys(&original, &[0], 1., f32::NAN).is_err());
        let moved = moved_keys(&original, &[0], 15., 3.).unwrap();
        assert_eq!(
            moved.iter().map(|k| k.frame).collect::<Vec<_>>(),
            vec![10, 15, 20]
        );
        assert_eq!(moved[1].value, 3.);
        assert_eq!(moved[1].outgoing, 2.);
        assert_eq!(original[0].frame, 0);
    }
    #[test]
    fn navigation_preserves_cursor_anchor_and_handles_extreme_values() {
        let mut view = View::fit(&keys());
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(500., 200.));
        let pointer = Pos2::new(250., 100.);
        let before = view.value(rect, pointer);
        view.zoom(0.5, 0.5, [0.5, 0.5]);
        let after = view.value(rect, pointer);
        assert!((before[0] - after[0]).abs() < 0.001);
        assert!((before[1] - after[1]).abs() < 0.001);
        let p = view.point(rect, after[0], after[1]);
        assert!(p.distance(pointer) < 0.001);
        let mut extreme = keys();
        extreme[0].value = -9_999_999.;
        extreme[2].value = 9_999_999.;
        let mut view = View::fit(&extreme);
        view.zoom(100000., 100000., [1., 1.]);
        assert!(view.low.is_finite() && view.range.is_finite());
    }
    #[test]
    fn keyboard_edits_only_when_graph_has_focus() {
        let ctx = egui::Context::default();
        let mut channel = Channel {
            keys: keys().into(),
            ..Default::default()
        };
        let run = |events: Vec<egui::Event>, channel: &mut Channel| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 700.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    show(ui, channel, 30, "px");
                },
            );
            out.textures_delta.clear();
        };
        run(vec![], &mut channel);
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        run(
            vec![key(egui::Key::Delete, egui::Modifiers::NONE)],
            &mut channel,
        );
        assert_eq!(channel.keys.len(), 3);
        let graph = ctx
            .data(|d| d.get_temp::<egui::Id>(egui::Id::unique("test-value-graph-id")))
            .unwrap();
        ctx.memory_mut(|m| m.request_focus(graph));
        run(
            vec![key(egui::Key::A, egui::Modifiers::COMMAND)],
            &mut channel,
        );
        run(
            vec![key(egui::Key::C, egui::Modifiers::COMMAND)],
            &mut channel,
        );
        run(
            vec![key(egui::Key::Delete, egui::Modifiers::NONE)],
            &mut channel,
        );
        assert!(channel.keys.is_empty());
        run(
            vec![key(egui::Key::V, egui::Modifiers::COMMAND)],
            &mut channel,
        );
        assert_eq!(
            channel.keys.iter().map(|k| k.frame).collect::<Vec<_>>(),
            vec![30, 40, 50]
        );
    }
    #[test]
    fn ctrl_wheel_zooms_values_without_retiming_or_changing_keys() {
        let ctx = egui::Context::default();
        let mut channel = Channel {
            keys: keys().into(),
            ..Default::default()
        };
        let before = channel.clone();
        let run = |channel: &mut Channel, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 700.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    show(ui, channel, 10, "px");
                },
            );
            out.textures_delta.clear();
        };
        run(&mut channel, vec![]);
        run(&mut channel, vec![]);
        let plot = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::unique("test-value-graph")))
            .unwrap();
        let first = ctx
            .data(|d| d.get_temp::<View>(egui::Id::unique("test-value-graph-view")))
            .unwrap();
        run(
            &mut channel,
            vec![
                egui::Event::ModifiersChanged(egui::Modifiers::CTRL),
                egui::Event::PointerMoved(plot.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    source: egui::MouseWheelSource::Unknown,
                    phase: egui::TouchPhase::Move,
                    delta: Vec2::new(0., 40.),
                    modifiers: egui::Modifiers::CTRL,
                },
            ],
        );
        let after = ctx
            .data(|d| d.get_temp::<View>(egui::Id::unique("test-value-graph-view")))
            .unwrap();
        assert_eq!(first.span, after.span);
        assert!(after.range < first.range);
        assert!(channel == before);
    }
    #[test]
    fn retiming_preserves_tangents_and_rejects_collisions() {
        let keys: Vec<_> = [0, 10, 20]
            .into_iter()
            .map(|frame| Key {
                frame,
                value: frame as f32,
                incoming: 1.,
                outgoing: 1.,
                linked: true,
            })
            .collect();
        let scaled = scale_time(&keys, &[0, 1, 2], 2.).unwrap();
        assert_eq!(scaled[2].frame, 40);
        assert_eq!(scaled[1].outgoing, 0.5);
        assert!(scale_time(&keys, &[0, 1], 2.).is_none());
        assert!(scale_time(&keys, &[0, 1], 0.01).is_none());
    }
}
