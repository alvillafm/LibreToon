//! One graph widget for object, rig, camera, light and effect value channels.
use crate::property_channels::{Channel, Interpolation, Key};
use eframe::egui::{self, Pos2, Vec2};
pub(crate) fn show(ui: &mut egui::Ui, c: &mut Channel, playhead: usize) -> bool {
    let id = ui.scope_id().with(("value-graph", c.property));
    let mut changed = false;
    let mut selected = ui
        .data(|d| d.get_temp::<Vec<usize>>(id.with("selected")))
        .unwrap_or_default();
    selected.retain(|i| *i < c.keys.len());
    ui.horizontal_wrapped(|ui| {
        for (mode, label) in [
            (Interpolation::Hold, "Hold"),
            (Interpolation::Linear, "Linear"),
            (Interpolation::Smooth, "Smooth"),
            (Interpolation::Bezier, "Bezier"),
        ] {
            changed |= ui
                .selectable_value(&mut c.interpolation, mode, crate::i18n::tr(label))
                .changed();
        }
        changed |= ui
            .checkbox(&mut c.cycle, crate::i18n::tr("Cycle"))
            .changed();
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button(crate::i18n::tr("Copy keys")).clicked() {
            let mut keys: Vec<Key> = selected
                .iter()
                .filter_map(|i| c.keys.get(*i))
                .cloned()
                .collect();
            keys.sort_by_key(|k| k.frame);
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("channel-key-clipboard"), keys));
        }
        if ui.button(crate::i18n::tr("Paste at playhead")).clicked()
            && let Some(mut keys) =
                ui.data(|d| d.get_temp::<Vec<Key>>(egui::Id::unique("channel-key-clipboard")))
        {
            let first = keys.iter().map(|k| k.frame).min().unwrap_or(0);
            for k in &mut keys {
                k.frame = playhead + k.frame - first;
            }
            for k in keys.into_iter().filter(|k| k.frame < 10000) {
                match c.keys.binary_search_by_key(&k.frame, |k| k.frame) {
                    Ok(i) => c.keys[i] = k,
                    Err(i) => c.keys.insert(i, k),
                }
            }
            changed = true;
        }
        let mut scale = ui
            .data(|d| d.get_temp::<f32>(id.with("time-scale")))
            .unwrap_or(100.);
        ui.label(crate::i18n::tr("Time %"));
        ui.add(
            egui::DragValue::new(&mut scale)
                .range(1.0..=10000.0)
                .speed(1.),
        );
        ui.data_mut(|d| d.insert_temp(id.with("time-scale"), scale));
        if ui
            .add_enabled(
                selected.len() > 1,
                egui::Button::new(crate::i18n::tr("Scale selected time")),
            )
            .clicked()
            && let Some(keys) = scale_time(&c.keys, &selected, scale / 100.)
        {
            c.keys = keys.into();
            changed = true;
        }
        if let Some(&i) = selected.first() {
            changed |= ui
                .checkbox(&mut c.keys[i].linked, crate::i18n::tr("Link tangents"))
                .changed();
        }
    });
    if c.keys.is_empty() {
        ui.label(crate::i18n::tr("No keys. Add a key at the playhead."));
        return changed;
    }
    let min = c.keys.iter().map(|k| k.value).fold(f32::INFINITY, f32::min);
    let max = c
        .keys
        .iter()
        .map(|k| k.value)
        .fold(f32::NEG_INFINITY, f32::max);
    let span = (max - min).max(1.);
    let last = c.keys.last().unwrap().frame.max(1);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 200.),
        egui::Sense::click_and_drag(),
    );
    let stored = ui.data(|d| {
        d.get_temp::<(Vec<Key>, f32, f32, usize, Option<(usize, bool)>)>(id.with("drag"))
    });
    let (low, range, last) = if response.dragged() {
        stored
            .as_ref()
            .map_or((min - span * 0.2, span * 1.4, last), |(_, lo, r, l, _)| {
                (*lo, *r, *l)
            })
    } else {
        (min - span * 0.2, span * 1.4, last)
    };
    let point = |f: f32, v: f32| {
        Pos2::new(
            rect.left() + 12. + (rect.width() - 24.) * f / last as f32,
            rect.bottom() - 14. - (rect.height() - 28.) * (v - low) / range,
        )
    };
    let handle = |i: usize, incoming: bool| {
        let key = &c.keys[i];
        let dt = if incoming {
            -((if i > 0 {
                key.frame - c.keys[i - 1].frame
            } else {
                last
            }) as f32)
                / 3.
        } else {
            (c.keys.get(i + 1).map_or(last, |k| k.frame - key.frame)) as f32 / 3.
        };
        point(
            key.frame as f32 + dt,
            key.value + dt * if incoming { key.incoming } else { key.outgoing },
        )
    };
    let pen = ui.painter().with_clip_rect(rect);
    pen.rect_filled(rect, 4., ui.visuals().extreme_bg_color);
    for n in 0..=4 {
        let y = rect.top() + 14. + (rect.height() - 28.) * n as f32 / 4.;
        pen.hline(
            rect.x_range(),
            y,
            egui::Stroke::new(0.5, crate::themes::line()),
        );
        pen.text(
            Pos2::new(rect.left() + 4., y),
            egui::Align2::LEFT_TOP,
            format!("{:.1}", low + range * (1. - n as f32 / 4.)),
            egui::FontId::proportional(10.),
            crate::themes::muted(),
        );
    }
    let line: Vec<_> = (0..=400)
        .map(|i| {
            let f = i * last / 400;
            point(f as f32, c.sample(f).unwrap_or(0.))
        })
        .collect();
    pen.add(egui::Shape::line(
        line,
        egui::Stroke::new(1.7, crate::themes::accent()),
    ));
    let x = point(playhead as f32, low).x;
    pen.vline(
        x,
        rect.y_range(),
        egui::Stroke::new(1., egui::Color32::LIGHT_GRAY),
    );
    for (i, key) in c.keys.iter().enumerate() {
        let p = point(key.frame as f32, key.value);
        pen.circle_filled(
            p,
            if selected.contains(&i) { 5. } else { 3.5 },
            crate::themes::accent(),
        );
        if c.interpolation == Interpolation::Bezier && selected.contains(&i) {
            for incoming in [true, false] {
                let h = handle(i, incoming);
                pen.line_segment([p, h], egui::Stroke::new(1., egui::Color32::LIGHT_GRAY));
                pen.circle_filled(h, 4., egui::Color32::WHITE);
            }
        }
    }
    if (response.clicked() || response.drag_started())
        && let Some(p) = ui
            .input(|i| i.pointer.press_origin())
            .or_else(|| response.interact_pointer_pos())
    {
        let hit = c
            .keys
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                point(a.frame as f32, a.value)
                    .distance_sq(p)
                    .total_cmp(&point(b.frame as f32, b.value).distance_sq(p))
            })
            .filter(|(_, k)| point(k.frame as f32, k.value).distance(p) < 12.)
            .map(|(i, _)| i);
        let tangent = if c.interpolation == Interpolation::Bezier {
            selected
                .iter()
                .flat_map(|i| [(*i, true), (*i, false)])
                .find(|(i, side)| handle(*i, *side).distance(p) < 9.)
        } else {
            None
        };
        if let Some(i) = hit {
            if ui.input(|i| i.modifiers.shift) {
                if selected.contains(&i) {
                    selected.retain(|j| *j != i)
                } else {
                    selected.push(i)
                }
            } else if !selected.contains(&i) {
                selected = vec![i];
            }
        }
        if response.drag_started() {
            ui.data_mut(|d| {
                d.insert_temp(
                    id.with("drag"),
                    (c.keys.to_vec(), low, range, last, tangent),
                )
            });
        }
    }
    if response.dragged()
        && let Some((original, _, _, _, tangent)) = stored
    {
        let delta = response.drag_delta();
        let df = delta.x / (rect.width() - 24.) * last as f32;
        let dv = -delta.y / (rect.height() - 28.) * range;
        if let Some((i, incoming)) = tangent {
            let dt = if incoming {
                -((if i > 0 {
                    original[i].frame - original[i - 1].frame
                } else {
                    last
                }) as f32)
                    / 3.
            } else {
                original
                    .get(i + 1)
                    .map_or(last, |k| k.frame - original[i].frame) as f32
                    / 3.
            };
            let original_slope = if incoming {
                original[i].incoming
            } else {
                original[i].outgoing
            };
            let slope =
                (dt * original_slope + dv) / ((dt + df) * dt.signum()).max(0.001) / dt.signum();
            if ui.input(|i| i.modifiers.alt) {
                c.keys[i].linked = false;
            }
            if incoming {
                c.keys[i].incoming = slope
            } else {
                c.keys[i].outgoing = slope
            }
            if c.keys[i].linked {
                c.keys[i].incoming = slope;
                c.keys[i].outgoing = slope;
            }
            changed = true;
        } else {
            let valid = selected
                .iter()
                .all(|i| (0. ..=9999.).contains(&(original[*i].frame as f32 + df).round()));
            let mut next = original;
            for &i in &selected {
                next[i].frame = (next[i].frame as f32 + df).round().max(0.) as usize;
                next[i].value += dv;
            }
            if valid && next.windows(2).all(|p| p[0].frame < p[1].frame) {
                c.keys = next.into();
                changed = true;
            }
        }
    }
    let mut remove = None;
    egui::ScrollArea::vertical()
        .max_height(130.)
        .show_rows(ui, 24., c.keys.len(), |ui, rows| {
            for i in rows {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("Frame {}", c.keys[i].frame + 1));
                        changed |= ui
                            .add(egui::DragValue::new(&mut c.keys[i].value).speed(0.2))
                            .changed();
                        if c.interpolation == Interpolation::Bezier {
                            ui.label("In / Out");
                            changed |= ui
                                .add(egui::DragValue::new(&mut c.keys[i].incoming).speed(0.01))
                                .changed();
                            changed |= ui
                                .add(egui::DragValue::new(&mut c.keys[i].outgoing).speed(0.01))
                                .changed();
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text(crate::i18n::tr("Delete key"))
                            .clicked()
                        {
                            remove = Some(i);
                        }
                    });
                });
            }
        });
    if let Some(i) = remove {
        c.keys.remove(i);
        selected.clear();
        changed = true;
    }
    ui.small("Shift-click: select several keys · Drag: move keys · Bezier: drag white tangent handles · Alt-drag: break tangents");
    ui.data_mut(|d| d.insert_temp(id.with("selected"), selected));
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
    next.windows(2)
        .all(|p| p[0].frame < p[1].frame)
        .then_some(next)
}
#[cfg(test)]
mod tests {
    use super::*;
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
