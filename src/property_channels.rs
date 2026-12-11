//! Absolute property channels, independent of legacy easing.
use crate::{Editor, Mark, shared::SharedVec};
use eframe::egui::{self, Pos2, Vec2};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Interpolation {
    Hold,
    Linear,
    #[default]
    Smooth,
    Bezier,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Key {
    pub frame: usize,
    pub value: f32,
    pub incoming: f32,
    pub outgoing: f32,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Channel {
    pub property: usize,
    pub interpolation: Interpolation,
    pub keys: SharedVec<Key>,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Object {
    pub track: u64,
    pub channels: SharedVec<Channel>,
}
const LABELS: [&str; 8] = [
    "Position X",
    "Position Y",
    "Rotation",
    "Scale X %",
    "Scale Y %",
    "Opacity %",
    "Brightness %",
    "Tint amount %",
];
impl Channel {
    pub fn valid(&self) -> bool {
        self.property < 8
            && self.keys.len() <= 10000
            && self.keys.iter().all(|k| {
                k.frame < 10000
                    && [k.value, k.incoming, k.outgoing]
                        .iter()
                        .all(|v| v.is_finite() && v.abs() < 1e7)
            })
            && self.keys.windows(2).all(|p| p[0].frame < p[1].frame)
    }
    pub fn sample(&self, frame: usize) -> Option<f32> {
        let first = self.keys.first()?;
        let end = self.keys.partition_point(|k| k.frame <= frame);
        if end == 0 {
            return Some(first.value);
        }
        let a = &self.keys[end - 1];
        let Some(b) = self.keys.get(end) else {
            return Some(a.value);
        };
        let dt = (b.frame - a.frame) as f32;
        let t = (frame - a.frame) as f32 / dt;
        Some(match self.interpolation {
            Interpolation::Hold => a.value,
            Interpolation::Linear => a.value + (b.value - a.value) * t,
            Interpolation::Smooth => a.value + (b.value - a.value) * t * t * (3. - 2. * t),
            Interpolation::Bezier => {
                (2. * t * t * t - 3. * t * t + 1.) * a.value
                    + (t * t * t - 2. * t * t + t) * dt * a.outgoing
                    + (-2. * t * t * t + 3. * t * t) * b.value
                    + (t * t * t - t * t) * dt * b.incoming
            }
        })
    }
}
fn values(m: &Mark) -> [f32; 8] {
    let c = crate::vector::control_bounds(m).center();
    let (x, y, r) = m
        .style
        .object_transform
        .as_ref()
        .map_or((1., 1., 0.), |t| t.components());
    [
        c.x,
        c.y,
        r,
        x * 100.,
        y * 100.,
        m.style.appearance.opacity * 100.,
        m.style.appearance.brightness * 100.,
        m.style.appearance.amount * 100.,
    ]
}
pub(crate) fn evaluate(
    layer: &crate::document::Layer,
    frame: usize,
    mut marks: SharedVec<Mark>,
) -> SharedVec<Mark> {
    if layer.options.property_channels.is_empty() {
        return marks;
    }
    for m in &mut marks {
        let Some(object) = layer
            .options
            .property_channels
            .iter()
            .find(|o| o.track != 0 && o.track == m.style.track)
        else {
            continue;
        };
        let old = values(m);
        let mut v = old;
        for c in &object.channels {
            if c.property < 8
                && let Some(value) = c.sample(frame)
            {
                v[c.property] = value;
            }
        }
        let center = Pos2::new(old[0], old[1]);
        let scale = Vec2::new(
            v[3] / old[3].abs().max(0.001),
            v[4] / if old[4].abs() < 0.001 { 0.001 } else { old[4] },
        );
        let target = Pos2::new(v[0], v[1]);
        if v[..5] != old[..5] {
            *m = crate::vector::transform(m, |p| {
                target + crate::canvas::rotate((p - center) * scale, (v[2] - old[2]).to_radians())
            });
        }
        m.style.appearance.opacity = (v[5] / 100.).clamp(0., 1.);
        m.style.appearance.brightness = (v[6] / 100.).clamp(-1., 1.);
        m.style.appearance.amount = (v[7] / 100.).clamp(0., 1.);
    }
    marks
}
impl Editor {
    pub(crate) fn property_channels_button(&mut self, ui: &mut egui::Ui) {
        if self.canvas.selected.len() != 1 || !self.canvas.partial.is_empty() {
            return;
        }
        if crate::design::button(
            ui,
            crate::design::Icon::Tween,
            "Property curves",
            "Animate exact property values",
            false,
            !self.playing,
        )
        .clicked()
        {
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("absolute-curves-open"), true));
        }
    }
    pub(crate) fn property_channels_window(&mut self, ctx: &egui::Context) {
        let open_id = egui::Id::unique("absolute-curves-open");
        let mut open = ctx.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        if !open {
            return;
        }
        let Some(&(l, m)) = self.canvas.selected.first() else {
            return;
        };
        if self.doc.layers.get(l).is_none_or(|layer| {
            layer.options.locked || layer.frames.get(self.frame).is_none_or(|f| m >= f.len())
        }) {
            return;
        }
        let mut channel = ctx
            .data(|d| d.get_temp::<usize>(open_id.with("channel")))
            .unwrap_or(0);
        let track = self.doc.layers[l].frames[self.frame][m].style.track;
        let object = self.doc.layers[l]
            .options
            .property_channels
            .iter()
            .find(|o| o.track == track && track != 0)
            .cloned()
            .unwrap_or_default();
        let mut object = object;
        let mut changed = false;
        let mut key_current = false;
        egui::Window::new("Property curves")
            .open(&mut open)
            .default_size([560., 420.])
            .show(ctx, |ui| {
                ui.label("Choose a property, then add a key at the playhead. Values are absolute.");
                egui::ComboBox::from_id_salt("absolute-property")
                    .selected_text(LABELS[channel])
                    .show_ui(ui, |ui| {
                        for (i, label) in LABELS.iter().enumerate() {
                            ui.selectable_value(&mut channel, i, *label);
                        }
                    });
                key_current = crate::design::button(
                    ui,
                    crate::design::Icon::KeyAdd,
                    "Key at playhead",
                    "Insert or replace this property's key",
                    false,
                    true,
                )
                .clicked();
                let Some(c) = object.channels.iter_mut().find(|c| c.property == channel) else {
                    ui.label("No keys for this property yet.");
                    return;
                };
                if c.keys.is_empty() {
                    ui.label("No keys for this property yet.");
                    return;
                }
                ui.horizontal(|ui| {
                    for (mode, label) in [
                        (Interpolation::Hold, "Hold"),
                        (Interpolation::Linear, "Linear"),
                        (Interpolation::Smooth, "Smooth"),
                        (Interpolation::Bezier, "Bezier"),
                    ] {
                        changed |= ui
                            .selectable_value(&mut c.interpolation, mode, label)
                            .changed();
                    }
                });
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 150.),
                    egui::Sense::click_and_drag(),
                );
                let min = c.keys.iter().map(|k| k.value).fold(f32::INFINITY, f32::min);
                let max = c
                    .keys
                    .iter()
                    .map(|k| k.value)
                    .fold(f32::NEG_INFINITY, f32::max);
                let range = (max - min).max(1.);
                let last = c.keys.last().map_or(1, |k| k.frame.max(1));
                let point = |f: usize, v: f32| {
                    Pos2::new(
                        rect.left() + rect.width() * f as f32 / last as f32,
                        rect.bottom() - 8. - (rect.height() - 16.) * (v - min) / range,
                    )
                };
                let points: Vec<_> = (0..=last.min(500))
                    .map(|i| {
                        let f = i * last / last.clamp(1, 500);
                        point(f, c.sample(f).unwrap_or(0.))
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(
                    points,
                    egui::Stroke::new(1.5, crate::themes::accent()),
                ));
                for k in &c.keys {
                    ui.painter().circle_filled(
                        point(k.frame, k.value),
                        4.,
                        crate::themes::accent(),
                    );
                }
                if response.drag_started()
                    && let Some(p) = response.interact_pointer_pos()
                {
                    let index = c
                        .keys
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| {
                            point(a.frame, a.value)
                                .distance_sq(p)
                                .total_cmp(&point(b.frame, b.value).distance_sq(p))
                        })
                        .map(|(i, _)| i);
                    ui.data_mut(|d| d.insert_temp(open_id.with("drag"), (index, min, range, last)));
                }
                if response.dragged()
                    && let (Some(p), Some((Some(i), lo, range, last))) = (
                        response.interact_pointer_pos(),
                        ui.data(|d| {
                            d.get_temp::<(Option<usize>, f32, f32, usize)>(open_id.with("drag"))
                        }),
                    )
                {
                    let before = i.checked_sub(1).map_or(0, |j| c.keys[j].frame + 1);
                    let after = c
                        .keys
                        .get(i + 1)
                        .map_or(9999, |k| k.frame.saturating_sub(1));
                    c.keys[i].frame = (((p.x - rect.left()) / rect.width() * last as f32)
                        .round()
                        .max(0.) as usize)
                        .clamp(before, after);
                    c.keys[i].value =
                        lo + (rect.bottom() - 8. - p.y) / (rect.height() - 16.) * range;
                    changed = true;
                }
                let mut remove = None;
                egui::ScrollArea::vertical()
                    .max_height(160.)
                    .show(ui, |ui| {
                        for (i, k) in c.keys.iter_mut().enumerate() {
                            ui.push_id(i, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(format!("Frame {}", k.frame + 1));
                                    changed |= ui
                                        .add(egui::DragValue::new(&mut k.value).speed(0.2))
                                        .changed();
                                    if c.interpolation == Interpolation::Bezier {
                                        ui.label("In / Out");
                                        changed |= ui
                                            .add(egui::DragValue::new(&mut k.incoming).speed(0.01))
                                            .changed();
                                        changed |= ui
                                            .add(egui::DragValue::new(&mut k.outgoing).speed(0.01))
                                            .changed();
                                    }
                                    if crate::design::button(
                                        ui,
                                        crate::design::Icon::Trash,
                                        "",
                                        "Delete key",
                                        false,
                                        true,
                                    )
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
                    changed = true;
                }
            });
        ctx.data_mut(|d| {
            d.insert_temp(open_id, open);
            d.insert_temp(open_id.with("channel"), channel);
        });
        if key_current {
            let pose = crate::animation::marks(&self.doc.layers[l], self.frame);
            let value = values(&pose[m])[channel];
            if !object.channels.iter().any(|c| c.property == channel) {
                object.channels.push(Channel {
                    property: channel,
                    ..Default::default()
                });
            }
            let c = object
                .channels
                .iter_mut()
                .find(|c| c.property == channel)
                .unwrap();
            let key = Key {
                frame: self.frame,
                value,
                incoming: 0.,
                outgoing: 0.,
            };
            match c.keys.binary_search_by_key(&self.frame, |k| k.frame) {
                Ok(i) => c.keys[i] = key,
                Err(i) => c.keys.insert(i, key),
            }
            changed = true;
        }
        if changed && object.channels.iter().all(Channel::valid) {
            self.begin_property_edit(("absolute-channel", l, m, channel));
            if track == 0 {
                let id = crate::features::id();
                let range = self.doc.layers[l].exposure(self.frame);
                let source = self.doc.layers[l].frames[self.frame].identity();
                for f in range {
                    if self.doc.layers[l].frames[f].identity() != source && f != self.frame {
                        continue;
                    }
                    if let Some(mark) = self.doc.layers[l].frames[f].get_mut(m) {
                        mark.style.track = id;
                    }
                }
                object.track = id;
            } else {
                object.track = track;
            }
            let entries = &mut self.doc.layers[l].options.property_channels;
            if let Some(o) = entries.iter_mut().find(|o| o.track == object.track) {
                *o = object;
            } else {
                entries.push(object);
            }
            self.recover();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absolute_position_and_opacity_survive_native_roundtrip_without_baking_source() {
        let mut doc = crate::fresh_document();
        let mut mark = crate::rectangle::create(
            Pos2::new(0., 0.),
            Pos2::new(100., 100.),
            [0.; 4],
            &Mark {
                fill: Some([10, 20, 30, 255]),
                ..Default::default()
            },
        );
        mark.style.track = 42;
        doc.layers[0].frames[0] = vec![mark.clone()].into();
        let make = |property, a, b| Channel {
            property,
            interpolation: Interpolation::Linear,
            keys: vec![
                Key {
                    frame: 0,
                    value: a,
                    incoming: 0.,
                    outgoing: 0.,
                },
                Key {
                    frame: 10,
                    value: b,
                    incoming: 0.,
                    outgoing: 0.,
                },
            ]
            .into(),
        };
        doc.layers[0].options.property_channels = vec![Object {
            track: 42,
            channels: vec![make(0, 50., 250.), make(5, 100., 0.)].into(),
        }]
        .into();
        let restored: crate::Document =
            serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        crate::features::validate(&restored).unwrap();
        let evaluated = evaluate(&restored.layers[0], 5, vec![mark.clone()].into());
        assert!((crate::vector::control_bounds(&evaluated[0]).center().x - 150.).abs() < 0.001);
        assert!((evaluated[0].style.appearance.opacity - 0.5).abs() < 0.001);
        assert!(doc.layers[0].frames[0][0] == mark);
    }
    #[test]
    #[ignore = "headless storyboard and property curves review"]
    fn channels_storyboard_visual_qa() {
        let mut doc = crate::fresh_document();
        doc.layers[0].frames[0] = vec![crate::rectangle::create(
            Pos2::new(180., 180.),
            Pos2::new(600., 450.),
            [40.; 4],
            &Mark {
                fill: Some([90, 70, 210, 255]),
                ..Default::default()
            },
        )]
        .into();
        let scene = crate::animation::scene_from(&doc, 1, "Opening".into());
        doc.extras.scenes = vec![
            scene.clone(),
            crate::animation::Scene {
                id: 2,
                name: "Close up".into(),
                ..scene
            },
        ]
        .into();
        crate::manual_visuals::screenshot_setup(
            doc.clone(),
            0,
            crate::canvas::Tool::Select,
            false,
            std::path::Path::new("target/qa/storyboard.png"),
            |_, e| {
                e.animation.storyboard_open = true;
            },
        );
        crate::manual_visuals::screenshot_setup(
            doc,
            0,
            crate::canvas::Tool::Select,
            false,
            std::path::Path::new("target/qa/property-curves.png"),
            |ctx, e| {
                e.canvas.selected = vec![(0, 0)];
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("absolute-curves-open"), true));
            },
        );
    }
    #[test]
    fn interpolation_and_validation() {
        let mut c = Channel {
            keys: vec![
                Key {
                    frame: 0,
                    value: 10.,
                    incoming: 0.,
                    outgoing: 0.,
                },
                Key {
                    frame: 10,
                    value: 30.,
                    incoming: 0.,
                    outgoing: 0.,
                },
            ]
            .into(),
            ..Default::default()
        };
        assert_eq!(c.sample(5), Some(20.));
        c.interpolation = Interpolation::Hold;
        assert_eq!(c.sample(5), Some(10.));
        c.keys[1].frame = 0;
        assert!(!c.valid());
    }
}
