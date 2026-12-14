//! Local object editing: no library assets and no destructive color changes.
use crate::{Editor, Mark, canvas::Tool};
use eframe::egui::{self, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum DrawingMode {
    #[default]
    Object,
    Merge,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Transform {
    pub size: [f32; 2],
    pub frame: [[f32; 2]; 3],
}
impl Transform {
    pub fn from_mark(mark: &Mark) -> Self {
        let b = crate::vector::control_bounds(mark);
        let size = b.size().max(Vec2::splat(0.001));
        Self {
            size: [size.x, size.y],
            frame: [
                crate::vector::xy(b.min),
                crate::vector::xy(b.min + Vec2::X * size.x),
                crate::vector::xy(b.min + Vec2::Y * size.y),
            ],
        }
    }
    pub fn components(&self) -> (f32, f32, f32) {
        let x = crate::vector::pos(self.frame[1]) - crate::vector::pos(self.frame[0]);
        let y = crate::vector::pos(self.frame[2]) - crate::vector::pos(self.frame[0]);
        let sx = x.length().max(0.00001);
        (
            sx / self.size[0],
            (x.x * y.y - x.y * y.x) / sx / self.size[1],
            x.angle().to_degrees(),
        )
    }
    pub fn valid(&self) -> bool {
        self.size.iter().all(|v| v.is_finite() && *v > 0.)
            && self
                .frame
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() < 1e9)
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Appearance {
    pub opacity: f32,
    pub brightness: f32,
    pub tint: [u8; 3],
    pub amount: f32,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            opacity: 1.,
            brightness: 0.,
            tint: [89, 72, 220],
            amount: 0.,
        }
    }
}
impl Appearance {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(&self) -> bool {
        (0. ..=1.).contains(&self.opacity)
            && (-1. ..=1.).contains(&self.brightness)
            && (0. ..=1.).contains(&self.amount)
    }
    pub fn mix(self, b: Self, t: f32) -> Self {
        let f = |a: f32, b: f32| a * (1. - t) + b * t;
        Self {
            opacity: f(self.opacity, b.opacity),
            brightness: f(self.brightness, b.brightness),
            amount: f(self.amount, b.amount),
            tint: std::array::from_fn(|i| f(self.tint[i] as f32, b.tint[i] as f32).round() as u8),
        }
    }
    pub fn apply(self, mark: &mut Mark) {
        if self.is_default() {
            return;
        }
        let multiplier = (1. - self.amount) * (1. - self.brightness.abs());
        let offset = self.brightness.max(0.) * 255.;
        let mut c = [
            multiplier,
            multiplier,
            multiplier,
            self.opacity,
            0.,
            0.,
            0.,
            0.,
        ];
        for i in 0..3 {
            c[i + 4] = self.tint[i] as f32 * self.amount * (1. - self.brightness.abs()) + offset;
        }
        crate::features::apply_color(mark, c);
    }
}

impl Editor {
    pub(crate) fn visible_view_angle(&self) -> f32 {
        self.camera_view(crate::canvas::View {
            center: egui::Pos2::ZERO,
            stage_center: egui::Pos2::ZERO,
            scale: 1.,
            angle: self.canvas.angle,
        })
        .angle
    }
    pub(crate) fn set_drawing_mode(&mut self, mode: DrawingMode) {
        if self.studio.prefs.drawing_mode != mode {
            self.studio.prefs.drawing_mode = mode;
            if let Err(error) = self.studio.save() {
                self.status = error;
            }
        }
    }
    pub(crate) fn drawing_mode_badge(&mut self, ui: &mut egui::Ui) {
        if self.doc.layers[self.layer].options.raster {
            return;
        }
        let object = self.studio.prefs.drawing_mode == DrawingMode::Object;
        let label = if object { "Object" } else { "Merge" };
        let tip = format!(
            "{} · {}",
            crate::i18n::tr(label),
            crate::i18n::tr("Drawing mode · affects new artwork only")
        );
        let compact = ui.available_width() < 260.;
        let response = crate::design::button(
            ui,
            if object {
                crate::design::Icon::Object
            } else {
                crate::design::Icon::FillBrush
            },
            if compact { "" } else { label },
            &tip,
            true,
            true,
        );
        egui::Popup::menu(&response).show(|ui| {
            ui.small(crate::i18n::tr("Drawing mode · affects new artwork only"));
            for (mode,label,tip) in [(DrawingMode::Object,"Object","Keep shapes separate. Overlapping does not cut other objects."),(DrawingMode::Merge,"Merge","Destructive drawing: new fills cut existing merge artwork. Object drawings are protected.")] {
                if ui.selectable_label(self.studio.prefs.drawing_mode==mode,crate::i18n::tr(label)).on_hover_text(crate::i18n::tr(tip)).clicked() { self.set_drawing_mode(mode);ui.close(); }
            }
        });
    }
    pub(crate) fn drawing_mode_ui(&mut self, ui: &mut egui::Ui) {
        if !matches!(
            self.tool,
            Tool::Rectangle
                | Tool::Ellipse
                | Tool::Polygon
                | Tool::Line
                | Tool::Pen
                | Tool::Brush
                | Tool::VectorBrush
                | Tool::FillBrush
        ) || self.doc.layers[self.layer].options.raster
        {
            return;
        }
        crate::design::category(ui, "Drawing mode");
        ui.horizontal(|ui| {
            for (mode, icon, label, tip) in [(DrawingMode::Object, crate::design::Icon::Object, "Object", "Keep shapes separate. Overlapping does not cut other objects."), (DrawingMode::Merge, crate::design::Icon::FillBrush, "Merge", "Destructive drawing: new fills cut existing merge artwork. Object drawings are protected.")] {
                if crate::design::button(ui, icon, label, tip, self.studio.prefs.drawing_mode == mode, true).clicked() { self.set_drawing_mode(mode); }
            }
        });
        ui.small(crate::i18n::tr(
            if self.studio.prefs.drawing_mode == DrawingMode::Object {
                "New shapes stay separate. Existing artwork is unchanged."
            } else {
                "New fills cut unprotected artwork. Existing objects stay protected."
            },
        ));
    }
    pub(crate) fn local_group_ui(&mut self, ui: &mut egui::Ui) {
        if self.playing
            || self.animation.frame_workflow.tracing()
            || self.rigging.test_character_pose.is_some()
            || !self.canvas.partial.is_empty()
            || !matches!(self.tool, Tool::Select | Tool::Object | Tool::Transform)
        {
            return;
        }
        let ids = self.canvas.selected.clone();
        let Some(&(layer, _)) = ids.first() else {
            return;
        };
        if ids.iter().any(|&(l, m)| {
            l != layer
                || self.doc.layers[l].options.locked
                || self.doc.layers[l].frames[self.frame].get(m).is_none()
        }) {
            return;
        }
        let grouped = ids.iter().any(|&(l, m)| {
            self.doc.layers[l].frames[self.frame][m]
                .style
                .drawing_group
                .is_some()
        });
        let protected = ids.iter().all(|&(l, m)| {
            self.doc.layers[l].frames[self.frame][m]
                .style
                .object_drawing
        });
        let mut protect = protected;
        if ui
            .checkbox(&mut protect, crate::i18n::tr("Protect from merge drawing"))
            .on_hover_text(crate::i18n::tr(
                "Keep this artwork independent when painting in Merge mode",
            ))
            .changed()
        {
            self.checkpoint();
            self.materialize_motion(&ids);
            for &(l, m) in &ids {
                self.doc.layers[l].frames[self.frame][m]
                    .style
                    .object_drawing = protect;
            }
            self.canvas.selected = ids.clone();
            self.recover();
        }
        let mut action = None;
        ui.horizontal(|ui| {
            if crate::design::button(
                ui,
                crate::design::Icon::FolderPlus,
                "Group",
                &format!(
                    "{} · {}",
                    crate::i18n::tr("Group locally without creating a library symbol"),
                    self.action_tip(crate::shortcuts::Action::GroupSelection)
                ),
                false,
                ids.len() > 1,
            )
            .clicked()
            {
                action = Some(Some(crate::features::id()));
            }
            if crate::design::button(
                ui,
                crate::design::Icon::FolderRemove,
                "Ungroup",
                &format!(
                    "{} · {}",
                    crate::i18n::tr("Keep all artwork and remove its group"),
                    self.action_hint(crate::shortcuts::Action::UngroupSelection)
                ),
                false,
                grouped,
            )
            .clicked()
            {
                action = Some(None);
            }
        });
        if let Some(group) = action {
            self.group_selection(group.is_none());
        }
    }
    pub(crate) fn local_group_available(&self, ungroup: bool) -> bool {
        if self.playing
            || self.animation.frame_workflow.tracing()
            || self.rigging.test_character_pose.is_some()
            || !self.canvas.partial.is_empty()
            || !matches!(self.tool, Tool::Select | Tool::Object | Tool::Transform)
        {
            return false;
        }
        let ids = &self.canvas.selected;
        let Some(&(layer, _)) = ids.first() else {
            return false;
        };
        if ids.iter().any(|&(l, m)| {
            l != layer
                || self
                    .doc
                    .layers
                    .get(l)
                    .is_none_or(|l| l.options.locked || l.frames[self.frame].get(m).is_none())
        }) {
            return false;
        }
        if ungroup {
            ids.iter().any(|&(_, m)| {
                self.doc.layers[layer].frames[self.frame][m]
                    .style
                    .drawing_group
                    .is_some()
            })
        } else {
            ids.len() > 1
        }
    }
    pub(crate) fn group_selection(&mut self, ungroup: bool) {
        if !self.local_group_available(ungroup) {
            return;
        }
        let ids = self.canvas.selected.clone();
        let layer = ids[0].0;
        let groups: std::collections::HashSet<_> = ids
            .iter()
            .filter_map(|&(_, m)| {
                self.doc.layers[layer].frames[self.frame][m]
                    .style
                    .drawing_group
            })
            .collect();
        self.checkpoint();
        self.materialize_motion(&ids);
        if ungroup {
            for mark in &mut self.doc.layers[layer].frames[self.frame] {
                if mark
                    .style
                    .drawing_group
                    .is_some_and(|g| groups.contains(&g))
                {
                    mark.style.drawing_group = None;
                }
            }
        } else {
            let group = Some(crate::features::id());
            for &(l, m) in &ids {
                let style = &mut self.doc.layers[l].frames[self.frame][m].style;
                style.drawing_group = group;
                style.object_drawing = true;
            }
        }
        self.canvas.selected = ids;
        self.recover();
    }
    pub(crate) fn appearance_ui(&mut self, ui: &mut egui::Ui) {
        if self.playing
            || self.animation.frame_workflow.tracing()
            || self.rigging.test_character_pose.is_some()
            || self.canvas.selected.is_empty()
            || !self.canvas.partial.is_empty()
            || !matches!(
                self.tool,
                Tool::Select
                    | Tool::Object
                    | Tool::Transform
                    | Tool::Lasso
                    | Tool::PolygonSelect
                    | Tool::Wand
            )
        {
            return;
        }
        let ids: Vec<_> = self
            .canvas
            .selected
            .iter()
            .copied()
            .filter(|&(l, m)| {
                self.doc.layers.get(l).is_some_and(|layer| {
                    layer.visible
                        && !layer.options.locked
                        && !layer.options.raster
                        && layer.frames.get(self.frame).is_some_and(|f| {
                            f.get(m)
                                .is_some_and(|mark| mark.style.media_image.is_none())
                        })
                })
            })
            .collect();
        let Some(&(l, m)) = ids.first() else {
            return;
        };
        let marks = crate::animation::marks(&self.doc.layers[l], self.frame);
        let mut value = marks[m].style.appearance;
        let original = value;
        crate::design::category(ui, "Appearance");
        let mut changed = [false; 4];
        egui::Grid::new("object-appearance")
            .num_columns(2)
            .show(ui, |ui| {
                for (i, label, field, range) in [
                    (0, "Opacity", &mut value.opacity, 0. ..=1.),
                    (1, "Brightness", &mut value.brightness, -1. ..=1.),
                    (2, "Tint amount", &mut value.amount, 0. ..=1.),
                ] {
                    ui.label(label);
                    changed[i] = ui
                        .add(
                            egui::Slider::new(field, range)
                                .custom_formatter(|n, _| format!("{:.0}%", n * 100.)),
                        )
                        .changed();
                    ui.end_row();
                }
                ui.label("Tint");
                changed[3] = ui.color_edit_button_srgb(&mut value.tint).changed();
                ui.end_row();
            });
        let reset = crate::design::button(
            ui,
            crate::design::Icon::Undo,
            "Reset appearance",
            "Restore original colors and opacity",
            false,
            ids.iter().any(|&(l, m)| {
                !self.doc.layers[l].frames[self.frame][m]
                    .style
                    .appearance
                    .is_default()
            }),
        )
        .clicked();
        if reset {
            value = Appearance::default();
            changed = [true; 4];
        }
        if reset || value != original {
            self.begin_property_edit(("object-appearance", self.frame, &ids));
            if ids.len() == 1 && self.object_has_value_channels(l, m) {
                let fields = [
                    value.opacity * 100.,
                    value.brightness * 100.,
                    value.amount * 100.,
                ];
                let edits: Vec<_> = (0..3)
                    .filter(|i| changed[*i])
                    .map(|i| (i + 5, fields[i]))
                    .collect();
                self.key_object_values(l, m, &edits);
                if changed[3] {
                    self.doc.layers[l].frames[self.frame][m]
                        .style
                        .appearance
                        .tint = value.tint;
                }
                self.recover();
                return;
            }
            self.materialize_motion(&ids);
            self.autokey_motion(&ids);
            for (l, m) in ids {
                let a = &mut self.doc.layers[l].frames[self.frame][m].style.appearance;
                if changed[0] {
                    a.opacity = value.opacity;
                }
                if changed[1] {
                    a.brightness = value.brightness;
                }
                if changed[2] {
                    a.amount = value.amount;
                }
                if changed[3] {
                    a.tint = value.tint;
                }
            }
            self.recover();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Pos2;
    use geo::Area;
    fn rect(x: f32, color: [u8; 4]) -> Mark {
        crate::rectangle::create(
            Pos2::new(x, 0.),
            Pos2::new(x + 100., 100.),
            [0.; 4],
            &Mark {
                fill: Some(color),
                stroke: false,
                ..Default::default()
            },
        )
    }
    fn editor() -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::Document::default();
        e.tool = Tool::Rectangle;
        e.studio.prefs = Default::default();
        e.hub.home = false;
        e
    }
    #[test]
    fn object_drawing_keeps_both_overlapping_shapes_and_survives_native_save() {
        let mut e = editor();
        let a = rect(0., [255, 0, 0, 255]);
        let b = rect(50., [0, 0, 255, 255]);
        e.commit_paint(0, 0, vec![a.clone()]);
        e.commit_paint(0, 0, vec![b]);
        let saved: crate::Document =
            serde_json::from_slice(&serde_json::to_vec(&e.doc).unwrap()).unwrap();
        let marks = &saved.layers[0].frames[0];
        assert_eq!(marks.len(), 2);
        assert!(marks[0].points == a.points && marks.iter().all(|m| m.style.object_drawing));
        assert!(saved.extras.symbols.is_empty());
        crate::features::validate(&saved).unwrap();
    }
    #[test]
    fn merge_mode_unions_matching_fills_but_respects_protected_objects() {
        let mut e = editor();
        e.studio.prefs.drawing_mode = DrawingMode::Merge;
        let a = rect(0., [255, 0, 0, 255]);
        e.commit_paint(0, 0, vec![a.clone()]);
        e.commit_paint(0, 0, vec![rect(50., a.fill.unwrap())]);
        let marks = &e.doc.layers[0].frames[0];
        assert_eq!(marks.len(), 1);
        assert!((crate::vector::polygon(&marks[0]).unsigned_area() - 15000.).abs() < 0.1);
        let mut protected = a;
        protected.style.object_drawing = true;
        e.doc.layers[0].frames[0] = vec![protected.clone()].into();
        e.commit_paint(0, 0, vec![rect(50., [0, 0, 255, 255])]);
        assert!(e.doc.layers[0].frames[0][0] == protected);
    }
    #[test]
    fn merge_different_colors_cuts_only_unprotected_art_and_undo_restores_it() {
        let mut e = editor();
        e.studio.prefs.drawing_mode = DrawingMode::Merge;
        e.commit_paint(0, 0, vec![rect(0., [255, 0, 0, 255])]);
        let original = e.doc.clone();
        e.checkpoint();
        e.commit_paint(0, 0, vec![rect(50., [0, 0, 255, 255])]);
        let area: f64 = e.doc.layers[0].frames[0]
            .iter()
            .map(|m| crate::vector::polygon(m).unsigned_area())
            .sum();
        assert!((area - 15000.).abs() < 0.1);
        assert!(
            e.doc.layers[0].frames[0][0]
                .style
                .rounded_rectangle
                .is_none()
        );
        e.history(false);
        assert_eq!(
            serde_json::to_value(&e.doc).unwrap(),
            serde_json::to_value(&original).unwrap()
        );
    }
    #[test]
    fn protected_and_grouped_objects_do_not_select_touching_neighbors() {
        let mut e = editor();
        let mut a = rect(0., [1, 2, 3, 255]);
        a.style.object_drawing = true;
        let b = rect(50., [4, 5, 6, 255]);
        e.doc.layers[0].frames[0] = vec![a.clone(), b.clone()].into();
        let mut state = crate::canvas::Canvas::default();
        e.select_connected_object(&mut state, (0, 0), false);
        assert_eq!(state.selected, vec![(0, 0)]);
        a.style.drawing_group = Some(42);
        let mut c = rect(300., [7, 8, 9, 255]);
        c.style.drawing_group = Some(42);
        e.doc.layers[0].frames[0] = vec![a, b, c].into();
        e.select_connected_object(&mut state, (0, 0), false);
        assert_eq!(state.selected, vec![(0, 0), (0, 2)]);
        let copies = e.quick_copy_selection(&state.selected, &Default::default());
        let group = copies[0].1.style.drawing_group;
        assert_ne!(group, Some(42));
        assert_eq!(group, copies[1].1.style.drawing_group);
    }
    #[test]
    fn appearance_changes_resolved_colors_and_gradients_without_touching_source() {
        let mut e = editor();
        let mut mark = rect(0., [100, 80, 40, 255]);
        mark.style.gradient = Some(Default::default());
        mark.style.appearance = Appearance {
            opacity: 0.5,
            tint: [240, 20, 60],
            amount: 1.,
            ..Default::default()
        };
        let original = mark.clone();
        e.doc.layers[0].frames[0] = vec![mark].into();
        let resolved = crate::features::resolve_export(&e.doc, 0, false);
        let result = &resolved[0].2;
        assert_eq!(result.fill, Some([240, 20, 60, 128]));
        assert_eq!(
            result.style.gradient.as_ref().unwrap().stops[0].color,
            [240, 20, 60, 128]
        );
        assert!(e.doc.layers[0].frames[0][0] == original);
        assert!(result.style.appearance.is_default());
        let bytes = serde_json::to_vec(&e.doc).unwrap();
        let restored: crate::Document = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            serde_json::to_value(&restored).unwrap(),
            serde_json::to_value(&e.doc).unwrap()
        );
        crate::features::validate(&restored).unwrap();
    }
    #[test]
    fn appearance_interpolates_in_both_tween_types_and_reset_restores_palette_color() {
        let a = rect(0., [30, 60, 90, 255]);
        let mut b = a.clone();
        b.style.appearance.opacity = 0.;
        b.style.appearance.brightness = 1.;
        for mut m in [
            crate::animation::interpolate(&a, &b, 0.5, &Default::default()),
            crate::animation::morph(&a, &b, 0.5),
        ] {
            assert!((m.style.appearance.opacity - 0.5).abs() < 0.001);
            m.style.appearance = Default::default();
            assert_eq!(m.fill, a.fill);
        }
    }
    #[test]
    fn transforms_keep_absolute_scale_after_reselection_serialization_and_repeated_edits() {
        let a = rect(0., [1, 2, 3, 255]);
        let b =
            crate::vector::transform(&a, |p| Pos2::ZERO + (p - Pos2::ZERO) * Vec2::new(0.5, 2.));
        let bytes = serde_json::to_vec(&b).unwrap();
        let b: Mark = serde_json::from_slice(&bytes).unwrap();
        let t = b.style.object_transform.as_ref().unwrap();
        let (x, y, _) = t.components();
        assert!((x - 0.5).abs() < 0.001 && (y - 2.).abs() < 0.001);
        let c = crate::vector::transform(&b, |p| p + Vec2::new(30., 40.));
        let (x, y, _) = c.style.object_transform.as_ref().unwrap().components();
        assert!((x - 0.5).abs() < 0.001 && (y - 2.).abs() < 0.001);
        assert_eq!(
            crate::vector::control_bounds(&c).size(),
            Vec2::new(50., 200.)
        );
    }
    #[test]
    fn invalid_appearance_and_transform_are_rejected() {
        let mut e = editor();
        let mut mark = rect(0., [1, 2, 3, 255]);
        mark.style.appearance.opacity = f32::NAN;
        e.doc.layers[0].frames[0] = vec![mark.clone()].into();
        assert!(crate::features::validate(&e.doc).is_err());
        mark.style.appearance = Default::default();
        let mut t = Transform::from_mark(&mark);
        t.size[0] = 0.;
        mark.style.object_transform = Some(Box::new(t));
        e.doc.layers[0].frames[0] = vec![mark].into();
        assert!(crate::features::validate(&e.doc).is_err());
    }
    #[test]
    #[ignore = "headless object appearance and drawing mode visual QA"]
    fn object_workflow_visual_qa() {
        let mut doc = crate::fresh_document();
        let mut mark = crate::rectangle::create(
            Pos2::new(200., 180.),
            Pos2::new(680., 520.),
            [60., 10., 60., 10.],
            &Mark {
                fill: Some([150, 70, 200, 255]),
                width: 7.,
                ..Default::default()
            },
        );
        mark.style.object_drawing = true;
        mark.style.appearance.amount = 0.25;
        doc.layers[0].frames[0] = vec![mark].into();
        crate::manual_visuals::screenshot_setup(
            doc.clone(),
            0,
            Tool::Object,
            false,
            std::path::Path::new("target/qa/object-appearance.png"),
            |_, e| {
                e.canvas.selected = vec![(0, 0)];
            },
        );
        crate::manual_visuals::screenshot_setup(
            doc,
            0,
            Tool::Rectangle,
            false,
            std::path::Path::new("target/qa/object-drawing-mode.png"),
            |_, _| {},
        );
    }
}
