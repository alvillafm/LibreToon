//! Absolute property channels, independent of legacy easing.
use crate::{Editor, Mark, shared::SharedVec};
use eframe::egui::{self, Pos2, Vec2};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Interpolation {
    Hold,
    Linear,
    #[default]
    Smooth,
    Bezier,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Key {
    pub frame: usize,
    pub value: f32,
    pub incoming: f32,
    pub outgoing: f32,
    #[serde(default)]
    pub linked: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Channel {
    pub property: usize,
    pub interpolation: Interpolation,
    pub keys: SharedVec<Key>,
    #[serde(default)]
    pub cycle: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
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
        self.property < 512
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
        let frame = if self.cycle && self.keys.len() > 1 && frame > self.keys.last()?.frame {
            let end = self.keys.last()?.frame;
            first.frame + (frame - first.frame) % (end - first.frame).max(1)
        } else {
            frame
        };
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
    let lookup: std::collections::HashMap<_, _> = layer
        .options
        .property_channels
        .iter()
        .map(|o| (o.track, o))
        .collect();
    if marks.iter().all(|m| !lookup.contains_key(&m.style.track)) {
        return marks;
    }
    for m in &mut marks {
        let Some(object) = lookup.get(&m.style.track).filter(|_| m.style.track != 0) else {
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
            v[3] / if old[3].abs() < 0.001 { 0.001 } else { old[3] },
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
    pub(crate) fn object_has_value_channels(&self, layer: usize, mark: usize) -> bool {
        let track = self.doc.layers[layer].frames[self.frame][mark].style.track;
        track != 0
            && self.doc.layers[layer]
                .options
                .property_channels
                .iter()
                .any(|o| o.track == track && !o.channels.is_empty())
    }
    pub(crate) fn key_object_values(&mut self, layer: usize, mark: usize, edits: &[(usize, f32)]) {
        let track = self.doc.layers[layer].frames[self.frame][mark].style.track;
        if let Some(object) = self.doc.layers[layer]
            .options
            .property_channels
            .iter_mut()
            .find(|o| o.track == track && track != 0)
        {
            for &(property, value) in edits {
                if !object.channels.iter().any(|c| c.property == property) {
                    object.channels.push(Channel {
                        property,
                        ..Default::default()
                    });
                }
                let c = object
                    .channels
                    .iter_mut()
                    .find(|c| c.property == property)
                    .unwrap();
                let key = Key {
                    frame: self.frame,
                    value,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
                };
                match c.keys.binary_search_by_key(&key.frame, |k| k.frame) {
                    Ok(i) => c.keys[i] = key,
                    Err(i) => c.keys.insert(i, key),
                }
            }
        }
    }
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
            self.open_property_curves();
        }
    }
    pub(crate) fn property_channels_window(&mut self, ctx: &egui::Context) {
        let open_id = egui::Id::unique("absolute-curves-open");
        if self.property_curves_requested {
            ctx.data_mut(|d| d.insert_temp(open_id, true));
            self.property_curves_requested = false;
        }
        let mut open = ctx.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        if !open {
            return;
        }
        if self.animation.graph_open {
            ctx.data_mut(|d| d.insert_temp(open_id, false));
            return;
        }
        if self.hub.home {
            return;
        }
        let selection = (self.canvas.selected.len() == 1 && self.canvas.partial.is_empty())
            .then(|| self.canvas.selected[0])
            .filter(|&(l, m)| {
                self.doc.layers.get(l).is_some_and(|layer| {
                    !layer.options.locked
                        && layer.frames.get(self.frame).is_some_and(|f| m < f.len())
                })
            });
        let Some((l, m)) = selection else {
            let mut timing = false;
            egui::Window::new(crate::i18n::tr("Property Curves")).id(egui::Id::unique("absolute-curves-window")).open(&mut open).default_size([640.,460.]).show(ctx,|ui| {
                ui.horizontal(|ui|{timing=ui.selectable_label(false,crate::i18n::tr("Timing")).clicked();let _ = ui.selectable_label(true,crate::i18n::tr("Values"));});
                ui.heading(crate::i18n::tr("Choose an editable object"));
                ui.label(crate::i18n::tr("Select one whole object on an unlocked layer to edit its property values."));
                ui.small(crate::i18n::tr("For bones, pins, cameras, lights or effects, select their tool or layer and open Property Curves again."));
            });
            if timing {
                open = false;
                self.animation.graph_open = true;
                self.animation.graph_values = false;
                self.animation.select_property_target(0);
            }
            ctx.data_mut(|d| d.insert_temp(open_id, open));
            return;
        };
        let mut channel = ctx
            .data(|d| d.get_temp::<usize>(open_id.with("channel")))
            .unwrap_or(0)
            .min(LABELS.len() - 1);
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
        let mut timing = false;
        egui::Window::new(crate::i18n::tr("Property Curves"))
            .id(egui::Id::unique("absolute-curves-window"))
            .open(&mut open)
            .default_size([640., 540.])
            .constrain_to(ctx.content_rect().shrink(8.))
            .max_height((ctx.content_rect().height() - 40.).max(160.))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    timing = ui
                        .selectable_label(false, crate::i18n::tr("Timing"))
                        .clicked();
                    let _ = ui.selectable_label(true, crate::i18n::tr("Values"));
                });
                ui.strong(format!(
                    "{} · {} {}",
                    self.doc.layers[l].name,
                    crate::i18n::tr("Object"),
                    m + 1
                ));
                ui.small(crate::i18n::tr(
                    "Values set actual properties. Timing changes how a tween progresses.",
                ));
                if self.playing {
                    ui.label(crate::i18n::tr("Pause playback to edit keys."));
                }
                egui::ComboBox::from_id_salt("absolute-property")
                    .selected_text(crate::i18n::tr(LABELS[channel]))
                    .show_ui(ui, |ui| {
                        for (i, label) in LABELS.iter().enumerate() {
                            ui.selectable_value(&mut channel, i, crate::i18n::tr(label));
                        }
                    });
                key_current = crate::design::button(
                    ui,
                    crate::design::Icon::KeyAdd,
                    "Key at playhead",
                    "Insert or replace this property's key",
                    false,
                    !self.playing,
                )
                .clicked();
                let Some(c) = object.channels.iter_mut().find(|c| c.property == channel) else {
                    ui.label(crate::i18n::tr(
                        "No keys for this property yet. Use Key at playhead to begin.",
                    ));
                    return;
                };
                ui.push_id((l, track, m), |ui| {
                    ui.add_enabled_ui(!self.playing, |ui| {
                        changed |= crate::channel_editor::show(
                            ui,
                            c,
                            self.frame,
                            crate::channel_editor::unit(LABELS[channel]),
                        );
                    });
                });
            });
        if timing {
            open = false;
            self.animation.graph_open = true;
            self.animation.graph_values = false;
            self.animation.select_property_target(0);
        }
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
                linked: true,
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

pub(crate) fn segment_editor(
    ui: &mut egui::Ui,
    curve: &mut crate::animation::Curve,
    labels: &[String],
    first: &[f32],
    last: &[f32],
    frames: usize,
    phase: f32,
) {
    if labels.is_empty() {
        return;
    }
    use crate::i18n::tr;
    if labels.iter().all(|s| s.is_empty()) {
        ui.label(tr("Select one whole object to edit its absolute values."));
        return;
    }
    ui.small(tr(
        "Values override only enabled properties. Other properties keep their timing.",
    ));
    let id = ui.scope_id().with("absolute-property-index");
    let mut index = ui
        .data(|d| d.get_temp::<usize>(id))
        .unwrap_or(0)
        .min(labels.len() - 1);
    if labels[index].is_empty() {
        index = labels.iter().position(|s| !s.is_empty()).unwrap_or(0);
    }
    egui::ComboBox::from_id_salt("absolute-target-property")
        .selected_text(tr(&labels[index]))
        .show_ui(ui, |ui| {
            for (i, name) in labels.iter().enumerate() {
                if !name.is_empty() {
                    ui.selectable_value(&mut index, i, tr(name));
                }
            }
        });
    ui.data_mut(|d| d.insert_temp(id, index));
    let mut enabled = curve.absolute.iter().any(|c| c.property == index);
    if ui
        .checkbox(&mut enabled, tr("Animate this property with values"))
        .changed()
    {
        if enabled {
            curve.absolute_span = frames.clamp(2, 10000);
            curve.absolute.push(Channel {
                property: index,
                keys: vec![
                    Key {
                        frame: 0,
                        value: first[index],
                        incoming: 0.,
                        outgoing: 0.,
                        linked: true,
                    },
                    Key {
                        frame: curve.absolute_span - 1,
                        value: last[index],
                        incoming: 0.,
                        outgoing: 0.,
                        linked: true,
                    },
                ]
                .into(),
                ..Default::default()
            });
        } else {
            curve.absolute.retain(|c| c.property != index);
        }
    }
    let at = (phase.max(0.) * curve.absolute_span.saturating_sub(1) as f32).round() as usize;
    if let Some(c) = curve.absolute.iter_mut().find(|c| c.property == index) {
        if crate::design::button(
            ui,
            crate::design::Icon::KeyAdd,
            "Key at playhead",
            "Insert a value key at this segment frame",
            false,
            true,
        )
        .clicked()
        {
            let k = Key {
                frame: at.min(9999),
                value: c.sample(at).unwrap_or(first[index]),
                incoming: 0.,
                outgoing: 0.,
                linked: true,
            };
            match c.keys.binary_search_by_key(&k.frame, |k| k.frame) {
                Ok(_) => {}
                Err(i) => c.keys.insert(i, k),
            }
        }
        crate::channel_editor::show(ui, c, at, crate::channel_editor::unit(&labels[index]));
    } else {
        ui.label(tr(
            "Enable the property to create its first two value keys.",
        ));
    }
}

impl Editor {
    pub(crate) fn open_property_curves(&mut self) {
        self.studio.command_search = None;
        self.animation.graph_open = false;
        let special = match self.tool {
            crate::canvas::Tool::Bones => Some(2),
            crate::canvas::Tool::Puppet => Some(5),
            crate::canvas::Tool::Camera => Some(1),
            _ if self.doc.layers[self.layer].options.light.is_some() => Some(3),
            _ if self.adjustment_active() => Some(4),
            _ => None,
        };
        if let Some(target) = special {
            self.animation.graph_open = true;
            self.animation.graph_values = true;
            self.animation.select_property_target(target);
        } else {
            self.property_curves_requested = true;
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
            cycle: false,
            property,
            interpolation: Interpolation::Linear,
            keys: vec![
                Key {
                    frame: 0,
                    value: a,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
                },
                Key {
                    frame: 10,
                    value: b,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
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
                e.enter_storyboard();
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
                e.doc.layers[0].frames[0][0].style.track = 42;
                e.doc.layers[0].options.property_channels = vec![Object {
                    track: 42,
                    channels: vec![Channel {
                        property: 0,
                        interpolation: Interpolation::Bezier,
                        keys: vec![
                            Key {
                                frame: 0,
                                value: 390.,
                                incoming: 0.,
                                outgoing: 25.,
                                linked: true,
                            },
                            Key {
                                frame: 23,
                                value: 700.,
                                incoming: 0.,
                                outgoing: 0.,
                                linked: true,
                            },
                        ]
                        .into(),
                        ..Default::default()
                    }]
                    .into(),
                }]
                .into();
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("absolute-curves-open"), true));
            },
        );
    }
    #[test]
    fn rig_channels_keep_endpoint_values_and_repeat_cycles() {
        let c = Channel {
            property: 0,
            interpolation: Interpolation::Linear,
            cycle: true,
            keys: vec![
                Key {
                    frame: 0,
                    value: 10.,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
                },
                Key {
                    frame: 10,
                    value: 30.,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
                },
            ]
            .into(),
        };
        let curve = crate::animation::Curve {
            absolute: vec![c].into(),
            absolute_span: 11,
            ..Default::default()
        };
        let pin = crate::rig::Pin {
            id: 1,
            name: "Pin".into(),
            rest: [0., 0.],
            keys: vec![
                crate::rig::PinKey {
                    frame: 0,
                    position: [0., 5.],
                    curve: curve.clone(),
                },
                crate::rig::PinKey {
                    frame: 10,
                    position: [0., 15.],
                    curve: Default::default(),
                },
            ]
            .into(),
        };
        assert_eq!(crate::rig::pin_value(&pin, 0).x, 10.);
        assert_eq!(crate::rig::pin_value(&pin, 5).x, 20.);
        assert_eq!(crate::rig::pin_value(&pin, 10).x, 30.);
        assert_eq!(crate::rig::pin_value(&pin, 15).x, 20.);
        assert_eq!(crate::rig::pin_value(&pin, 5).y, 10.);
        let bone = crate::rig::Bone {
            id: 2,
            name: "Bone".into(),
            parent: None,
            start: [0., 0.],
            end: [0., 10.],
            radius: 10.,
            ik: false,
            targets: Default::default(),
            keys: vec![
                crate::rig::BoneKey {
                    curve,
                    ..Default::default()
                },
                crate::rig::BoneKey {
                    frame: 10,
                    ..Default::default()
                },
            ]
            .into(),
        };
        assert_eq!(crate::rig::bone_value(&bone, 5).translation[0], 20.);
        assert_eq!(crate::rig::bone_value(&bone, 10).translation[0], 30.);
        assert_eq!(crate::rig::bone_value(&bone, 15).translation[0], 20.);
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
                    linked: true,
                },
                Key {
                    frame: 10,
                    value: 30.,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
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
