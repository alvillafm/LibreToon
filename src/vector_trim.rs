//! Click-to-trim at vector crossings. Curves and width profiles stay editable.
use crate::{
    Editor, Mark,
    canvas::{Tool, View},
    features::id,
    shared::SharedVec,
};
use eframe::egui::{self, Pos2, Rect};
use geo::{Area, BooleanOps, Buffer, Contains};
struct FillRegion {
    layer: usize,
    area: geo::MultiPolygon<f64>,
    preview: Vec<Mark>,
}
struct Parts {
    layer: usize,
    index: usize,
    original: Mark,
    pieces: Vec<Mark>,
}
#[derive(Default)]
pub struct State {
    pub(crate) remove_fill: bool,
    fill_hovered: bool,
    fill: Option<FillRegion>,
    key: Option<(
        [usize; 8],
        SharedVec<crate::document::Layer>,
        SharedVec<crate::features::Folder>,
        SharedVec<crate::features::Symbol>,
        crate::rig::Rig,
        SharedVec<crate::features::Camera>,
    )>,
    parts: Option<Parts>,
    hover: Option<usize>,
}
impl State {
    pub fn clear(&mut self) {
        let mode = self.remove_fill;
        *self = Self::default();
        self.remove_fill = mode;
    }
}
fn vector_path(mark: &Mark) -> bool {
    !mark.style.guide
        && !mark.style.raster_tile
        && mark.style.instance.is_none()
        && mark.style.media_image.is_none()
        && mark.style.text.is_none()
        && (mark.stroke || mark.fill.is_some())
}
fn fillable(mark: &Mark) -> bool {
    vector_path(mark) && mark.fill.is_some()
}
fn distance(mark: &Mark, p: Pos2) -> f32 {
    crate::vector::flatten(mark, 0.15)
        .windows(2)
        .map(|w| {
            let ab = w[1] - w[0];
            let t = ((p - w[0]).dot(ab) / ab.length_sq().max(1e-12)).clamp(0., 1.);
            p.distance(w[0] + ab * t)
        })
        .min_by(f32::total_cmp)
        .unwrap_or(f32::INFINITY)
}
fn key(e: &Editor) -> [usize; 8] {
    [
        e.doc.layers.identity(),
        e.doc.extras.folders.identity(),
        e.doc.extras.symbols.identity(),
        e.doc.extras.rig.bones.identity(),
        e.doc.extras.rig.bindings.identity(),
        e.doc.extras.cameras.identity(),
        e.frame,
        usize::from(crate::depth::active(e)),
    ]
}
impl Editor {
    pub(crate) fn vector_trim_properties(&mut self, ui: &mut egui::Ui) {
        use crate::i18n::tr;
        crate::design::category(ui, "Trim mode");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.vector_trim.remove_fill,
                false,
                tr("Trim stroke segments"),
            );
            ui.selectable_value(
                &mut self.vector_trim.remove_fill,
                true,
                tr("Remove fill region"),
            );
        });
        let fill = self.vector_trim.remove_fill || ui.input(|i| i.modifiers.alt);
        ui.strong(tr(if fill {
            "Current action: remove fill region"
        } else {
            "Current action: trim stroke segment"
        }));
        if fill {
            ui.small(format!(
                "{} · {}",
                tr("Active layer only"),
                self.doc.layers[self.layer].name
            ));
            ui.small(tr(
                "Click a closed region to remove its fill. Original outlines are preserved.",
            ));
        } else {
            ui.small(tr("Targets visible unlocked layers. Click the red segment to remove it; fills are preserved."));
        }
        ui.small(tr(
            "Alt temporarily switches to fill removal. Red previews the part that will be removed.",
        ));
        ui.collapsing(tr("Which selection or cut tool?"),|ui|{
            ui.label(tr("Selection: drag any area, then Delete to remove only selected fragments. Object Selection keeps whole shapes and local groups together."));
            ui.label(tr("Vector Trim uses existing intersections or closed regions. It does not merge shapes or replace free-area selection."));
        });
    }
    fn trim_fill_candidate(&mut self, pointer: Pos2, base: View) {
        self.vector_trim.fill_hovered = false;
        self.vector_trim.hover = None;
        let k = key(self);
        if self
            .vector_trim
            .key
            .as_ref()
            .is_none_or(|(old, ..)| *old != k)
        {
            self.vector_trim.clear();
            self.vector_trim.key = Some((
                k,
                self.doc.layers.clone(),
                self.doc.extras.folders.clone(),
                self.doc.extras.symbols.clone(),
                self.doc.extras.rig.clone(),
                self.doc.extras.cameras.clone(),
            ));
        }
        let layer = self.layer;
        let data = &self.doc.layers[layer];
        if !data.visible
            || data.options.locked
            || data.options.animation_track
            || !crate::folder_groups::layer_active(&self.doc, data, self.frame)
        {
            return;
        }
        let p = self.camera_depth_view(base, layer).world(pointer);
        if let Some(region) = &self.vector_trim.fill
            && region.layer == layer
            && region
                .area
                .contains(&geo::Point::new(f64::from(p.x), f64::from(p.y)))
        {
            self.vector_trim.fill_hovered = true;
            return;
        }
        self.vector_trim.fill = None;
        let marks = crate::animation::marks(data, self.frame);
        if !marks
            .iter()
            .any(|m| fillable(m) && crate::vector::contains_fill(m, p))
        {
            return;
        }
        let sources: Vec<_> = marks
            .iter()
            .filter(|m| vector_path(m))
            .map(|m| {
                let mut boundary = m.clone();
                boundary.stroke = true;
                boundary.fill = None;
                boundary.closed |= m.fill.is_some();
                boundary.width = 0.02;
                boundary.width_profile = Default::default();
                boundary.bucket = false;
                boundary.style.start_cap = Default::default();
                boundary.style.end_cap = Default::default();
                boundary.style.gradient = None;
                boundary.style.stroke_gradient = None;
                boundary
            })
            .collect();
        let Ok(preview) =
            crate::bucket::fill(&sources, p, crate::bucket::Gap::None, [255, 70, 80, 95])
        else {
            return;
        };
        let polygons: Vec<_> = preview.iter().map(crate::vector::polygon).collect();
        // Cover the tiny temporary boundary ink, so a fill-only cutter leaves
        // no residual hairline. Original visible outlines are never changed.
        let area = geo::algorithm::bool_ops::unary_union(&polygons).buffer(0.02);
        if area.0.is_empty() {
            return;
        }
        self.vector_trim.fill = Some(FillRegion {
            layer,
            area,
            preview,
        });
        self.vector_trim.fill_hovered = true;
    }
    fn commit_fill_trim(&mut self) -> bool {
        if !self.vector_trim.fill_hovered {
            return false;
        }
        let Some(region) = self.vector_trim.fill.take() else {
            return false;
        };
        if self.doc.layers[region.layer].options.locked {
            return false;
        }
        let marks = crate::animation::marks(&self.doc.layers[region.layer], self.frame);
        let mut changes = Vec::new();
        for (index, original) in marks.iter().enumerate().filter(|(_, m)| fillable(m)) {
            let poly = geo::MultiPolygon(vec![crate::vector::polygon(original)]);
            let rest = poly.difference(&region.area);
            if poly.unsigned_area() - rest.unsigned_area() <= 1e-6 {
                continue;
            }
            let mut style = original.style.clone();
            style.fill_boundary = None;
            style.boundary_id = None;
            style.linked_outline_fill = false;
            style.rounded_rectangle = None;
            style.oval = None;
            style.primitive = false;
            style.palette_stroke = None;
            style.stroke_gradient = None;
            let mut replacements = crate::features::styled(rest, original.fill.unwrap(), &style);
            for fill in &mut replacements {
                fill.style.track = id();
            }
            if original.stroke {
                let mut stroke = original.clone();
                stroke.fill = None;
                stroke.style.gradient = None;
                stroke.style.palette_fill = None;
                stroke.style.linked_outline_fill = false;
                replacements.push(stroke);
            }
            changes.push((index, replacements));
        }
        if changes.is_empty() {
            return false;
        }
        self.finish_pending_pen();
        self.checkpoint();
        let ids: Vec<_> = changes
            .iter()
            .map(|(index, _)| (region.layer, *index))
            .collect();
        self.materialize_motion(&ids);
        let frame = &mut self.doc.layers[region.layer].frames[self.frame];
        for (index, replacements) in changes.into_iter().rev() {
            frame.splice(index..=index, replacements);
        }
        self.vector_trim.clear();
        self.recover();
        true
    }
    fn trim_candidate(&mut self, pointer: Pos2, base: View) {
        self.vector_trim.hover = None;
        let k = key(self);
        if self
            .vector_trim
            .key
            .as_ref()
            .is_none_or(|(old, ..)| *old != k)
        {
            self.vector_trim.parts = None;
            self.vector_trim.fill = None;
            self.vector_trim.key = Some((
                k,
                self.doc.layers.clone(),
                self.doc.extras.folders.clone(),
                self.doc.extras.symbols.clone(),
                self.doc.extras.rig.clone(),
                self.doc.extras.cameras.clone(),
            ));
        }
        let found = self
            .doc
            .layers
            .iter()
            .enumerate()
            .rev()
            .filter(|(index, l)| {
                (l.options.mask_id.is_none() || *index == self.layer)
                    && l.visible
                    && !l.options.locked
                    && !l.options.animation_track
                    && crate::folder_groups::layer_active(&self.doc, l, self.frame)
            })
            .find_map(|(layer, data)| {
                let view = self.camera_depth_view(base, layer);
                let p = view.world(pointer);
                crate::animation::marks(data, self.frame)
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, m)| {
                        m.stroke
                            && m.style.instance.is_none()
                            && m.style.text.is_none()
                            && !m.style.guide
                            && crate::canvas::stroke_hit(m, p, 5. / view.scale.abs().max(0.001))
                    })
                    .map(|(index, m)| (layer, index, m.clone(), p))
            });
        let Some((layer, index, original, p)) = found else {
            return;
        };
        if self
            .vector_trim
            .parts
            .as_ref()
            .is_none_or(|c| c.layer != layer || c.index != index)
        {
            let others: Vec<_> = crate::features::resolve(&self.doc, self.frame, false)
                .into_iter()
                .filter(|(l, m, mark)| {
                    (*l != layer || *m != index) && mark.stroke && !mark.style.guide
                })
                .map(|(l, _, mark)| self.depth_mark(&mark, l, layer))
                .collect();
            let pieces = crate::editing::crossing_parts(&original, &others);
            self.vector_trim.parts = Some(Parts {
                layer,
                index,
                original,
                pieces,
            });
        }
        if let Some(parts) = &self.vector_trim.parts {
            self.vector_trim.hover = parts
                .pieces
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| distance(a, p).total_cmp(&distance(b, p)))
                .map(|(i, _)| i);
        }
    }
    fn commit_trim(&mut self) -> bool {
        let Some(chosen) = self.vector_trim.hover else {
            return false;
        };
        let Some(parts) = self.vector_trim.parts.take() else {
            return false;
        };
        if parts.layer >= self.doc.layers.len() || self.doc.layers[parts.layer].options.locked {
            return false;
        }
        self.finish_pending_pen();
        self.checkpoint();
        self.materialize_motion(&[(parts.layer, parts.index)]);
        let mut replacements = vec![];
        if parts.original.fill.is_some() {
            let mut fill = parts.original.clone();
            fill.stroke = false;
            fill.style.track = id();
            replacements.push(fill);
        }
        for (index, mut piece) in parts.pieces.into_iter().enumerate() {
            if index != chosen {
                piece.fill = None;
                piece.style.track = id();
                replacements.push(piece);
            }
        }
        let frame = &mut self.doc.layers[parts.layer].frames[self.frame];
        if parts.index >= frame.len() {
            return false;
        }
        frame.splice(parts.index..=parts.index, replacements);
        self.layer = parts.layer;
        self.vector_trim.clear();
        self.recover();
        true
    }
    pub(crate) fn vector_trim_input(&mut self, ui: &egui::Ui, area: Rect, base: View) -> bool {
        self.vector_trim.fill_hovered = false;
        if self.tool != Tool::Trim
            || self.playing
            || self.drawing.pen.eraser()
            || ui.input(|i| i.key_down(egui::Key::Space) || i.pointer.middle_down())
        {
            self.vector_trim.hover = None;
            return false;
        }
        if self.folder_groups.dialog.is_some()
            || self.document_settings.is_some()
            || self.view_options.draft.is_some()
        {
            return false;
        }
        let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) else {
            return false;
        };
        if !area.contains(pointer) || !ui.rect_contains_pointer(area) {
            self.vector_trim.hover = None;
            return false;
        }
        let fill_mode = self.vector_trim.remove_fill || ui.input(|i| i.modifiers.alt);
        self.vector_trim.fill_hovered = false;
        if fill_mode {
            self.trim_fill_candidate(pointer, base);
        } else {
            self.trim_candidate(pointer, base);
        }
        ui.ctx().set_cursor_icon(
            if if fill_mode {
                self.vector_trim.fill_hovered
            } else {
                self.vector_trim.hover.is_some()
            } {
                egui::CursorIcon::Crosshair
            } else {
                egui::CursorIcon::Default
            },
        );
        if ui.input(|i| i.pointer.primary_pressed()) {
            if fill_mode {
                self.commit_fill_trim();
            } else {
                self.commit_trim();
            }
        }
        true
    }
    pub(crate) fn paint_vector_trim(&self, painter: &egui::Painter, base: View) {
        if self.tool != Tool::Trim {
            return;
        }
        if self.vector_trim.fill_hovered {
            if let Some(region) = &self.vector_trim.fill {
                let view = self.camera_depth_view(base, region.layer);
                for mark in &region.preview {
                    crate::canvas::paint_mark(painter, mark, view, false, false, None);
                }
            }
            return;
        }
        if let Some((parts, index)) = self.vector_trim.parts.as_ref().zip(self.vector_trim.hover) {
            if let Some(piece) = parts.pieces.get(index) {
                let view = self.camera_depth_view(base, parts.layer);
                let mut preview = piece.clone();
                preview.color = [255, 85, 90, 255];
                preview.fill = None;
                preview.style.gradient = None;
                preview.style.stroke_gradient = None;
                preview.width += 2. / view.scale.abs().max(0.001);
                crate::canvas::paint_mark(painter, &preview, view, false, false, None);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::fresh_document();
        e.recovery = std::env::temp_dir().join(format!(
            "trim-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        let line = |a, b| Mark {
            points: vec![a, b].into(),
            width: 3.,
            ..Default::default()
        };
        e.doc.layers[0].frames[0] = vec![
            line([0., 50.], [100., 50.]),
            line([30., 0.], [30., 100.]),
            line([70., 0.], [70., 100.]),
        ]
        .into();
        e.tool = Tool::Trim;
        e
    }
    #[test]
    fn trimming_one_crossing_segment_keeps_the_other_lines_and_undo() {
        let mut e = fixture();
        let before = e.doc.clone();
        let base = View {
            center: Pos2::ZERO,
            stage_center: Pos2::ZERO,
            scale: 1.,
            angle: 0.,
        };
        e.trim_candidate(egui::pos2(50., 50.), base);
        assert_eq!(e.vector_trim.parts.as_ref().unwrap().pieces.len(), 3);
        assert!(e.commit_trim());
        let frame = &e.doc.layers[0].frames[0];
        assert_eq!(frame.len(), 4);
        assert!(
            !frame
                .iter()
                .any(|m| crate::canvas::stroke_hit(m, egui::pos2(50., 50.), 0.))
        );
        assert!(
            frame
                .iter()
                .any(|m| crate::canvas::stroke_hit(m, egui::pos2(10., 50.), 0.))
        );
        assert!(e.doc.validate().is_ok());
        e.history(false);
        assert_eq!(
            serde_json::to_vec(&e.doc).unwrap(),
            serde_json::to_vec(&before).unwrap()
        );
    }
    #[test]
    fn filled_shape_retains_fill_when_only_its_stroke_is_trimmed() {
        let mut e = fixture();
        e.doc.layers[0].frames[0][0].fill = Some([10, 20, 30, 255]);
        let base = View {
            center: Pos2::ZERO,
            stage_center: Pos2::ZERO,
            scale: 1.,
            angle: 0.,
        };
        e.trim_candidate(egui::pos2(50., 50.), base);
        e.commit_trim();
        assert!(
            e.doc.layers[0].frames[0]
                .iter()
                .any(|m| !m.stroke && m.fill == Some([10, 20, 30, 255]))
        );
    }
    #[test]
    fn curved_trim_retains_bezier_handles_and_variable_width() {
        let mut e = fixture();
        let curve = crate::vector::Cubic([
            egui::pos2(0., 50.),
            egui::pos2(25., 10.),
            egui::pos2(75., 90.),
            egui::pos2(100., 50.),
        ]);
        let style = Mark {
            width: 4.,
            width_profile: crate::width::Preset::Tapered.stops(),
            ..Default::default()
        };
        e.doc.layers[0].frames[0][0] = crate::vector::from_cubics(&[curve], &style);
        let base = View {
            center: Pos2::ZERO,
            stage_center: Pos2::ZERO,
            scale: 1.,
            angle: 0.,
        };
        e.trim_candidate(curve.at(0.5), base);
        assert_eq!(e.vector_trim.parts.as_ref().unwrap().pieces.len(), 3);
        assert!(e.commit_trim());
        let frame = &e.doc.layers[0].frames[0];
        assert_eq!(frame.len(), 4);
        for m in &frame[..2] {
            assert!(!m.nodes.is_empty());
            assert!(!m.width_profile.is_empty());
            let c = crate::vector::cubics(m)[0];
            assert!(
                (c.0[1].y - c.0[0].y).abs() > 0.1,
                "curved handles must survive"
            );
        }
    }
    #[test]
    fn locked_target_cannot_be_trimmed() {
        let mut e = fixture();
        e.doc.layers[0].options.locked = true;
        let base = View {
            center: Pos2::ZERO,
            stage_center: Pos2::ZERO,
            scale: 1.,
            angle: 0.,
        };
        e.trim_candidate(egui::pos2(50., 50.), base);
        assert!(e.vector_trim.hover.is_none());
        assert!(!e.commit_trim());
        assert_eq!(e.doc.layers[0].frames[0].len(), 3);
    }
}

#[cfg(test)]
mod fill_tests {
    use super::*;
    fn rect(a: [f32; 2], b: [f32; 2]) -> Mark {
        Mark {
            points: vec![a, b].into(),
            rectangle: true,
            closed: true,
            fill: Some([160, 70, 190, 255]),
            width: 3.,
            ..Default::default()
        }
    }
    fn fixture() -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::Document::default();
        e.layer = 0;
        e.frame = 0;
        e.tool = Tool::Trim;
        e.recovery = std::env::temp_dir().join(format!("trim-fill-{}.json", id()));
        e.doc.layers[0].frames[0] = vec![
            rect([10., 10.], [210., 210.]),
            rect([60., 60.], [160., 160.]),
        ]
        .into();
        e
    }
    fn view() -> View {
        View {
            center: Pos2::ZERO,
            stage_center: Pos2::ZERO,
            scale: 1.,
            angle: 0.,
        }
    }
    fn filled(e: &Editor, p: Pos2) -> bool {
        e.doc.layers[0].frames[0]
            .iter()
            .any(|m| crate::vector::contains_fill(m, p))
    }
    #[test]
    fn alt_pointer_click_uses_fill_mode_without_enabling_the_checkbox() {
        let mut e = fixture();
        let ctx = egui::Context::default();
        let area = Rect::from_min_max(Pos2::ZERO, Pos2::new(1000., 700.));
        let input = |events| egui::RawInput {
            screen_rect: Some(area),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input(vec![]), |ui| {
            e.vector_trim_input(ui, area, view());
        });
        output.textures_delta.clear();
        let events = vec![
            egui::Event::ModifiersChanged(egui::Modifiers::ALT),
            egui::Event::PointerMoved(Pos2::new(100., 100.)),
            egui::Event::PointerButton {
                pos: Pos2::new(100., 100.),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::ALT,
            },
        ];
        let mut output = ctx.run_ui(input(events), |ui| {
            e.vector_trim_input(ui, area, view());
        });
        output.textures_delta.clear();
        assert!(!e.vector_trim.remove_fill);
        assert!(!filled(&e, Pos2::new(100., 100.)));
        assert_eq!(e.undo.len(), 1);
    }
    #[test]
    #[ignore = "headless fill-region trim visual QA"]
    fn fill_trim_visual_qa() {
        let mut e = fixture();
        let style = rect([0., 0.], [10., 10.]);
        e.doc.layers[0].frames[0] = vec![
            crate::rectangle::create(
                Pos2::new(230., 140.),
                Pos2::new(650., 450.),
                [60.; 4],
                &style,
            ),
            crate::rectangle::create(
                Pos2::new(330., 230.),
                Pos2::new(550., 360.),
                [40.; 4],
                &style,
            ),
        ]
        .into();
        e.trim_fill_candidate(Pos2::new(440., 290.), view());
        assert!(e.commit_fill_trim());
        crate::manual_visuals::screenshot_setup(
            e.doc.clone(),
            0,
            Tool::Trim,
            false,
            std::path::Path::new("target/qa/fill-region-trim.png"),
            |_, _| {},
        );
    }
    #[test]
    fn removes_nested_fill_from_all_overlapping_shapes_but_keeps_both_outlines() {
        let mut e = fixture();
        let before = e.doc.clone();
        e.trim_fill_candidate(Pos2::new(100., 100.), view());
        assert!(e.vector_trim.fill_hovered);
        assert!(e.commit_fill_trim());
        assert!(!filled(&e, Pos2::new(100., 100.)));
        assert!(filled(&e, Pos2::new(30., 30.)));
        let lines: Vec<_> = e.doc.layers[0].frames[0]
            .iter()
            .filter(|m| m.stroke)
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].points, before.layers[0].frames[0][0].points);
        assert_eq!(lines[1].points, before.layers[0].frames[0][1].points);
        assert!(e.doc.validate().is_ok());
        assert_eq!(e.undo.len(), 1);
        e.history(false);
        assert_eq!(
            serde_json::to_vec(&e.doc).unwrap(),
            serde_json::to_vec(&before).unwrap()
        );
        e.history(true);
        assert!(!filled(&e, Pos2::new(100., 100.)));
    }
    #[test]
    fn removes_fill_only_cutters_without_hairlines_and_ignores_other_layers() {
        let mut e = fixture();
        e.doc.layers[0].frames[0][1].stroke = false;
        let mut other = e.doc.layers[0].clone();
        other.frames[0] = vec![rect([0., 0.], [250., 250.])].into();
        e.doc.layers.push(other);
        let unchanged = e.doc.layers[1].frames[0].identity();
        e.trim_fill_candidate(Pos2::new(100., 100.), view());
        assert!(e.commit_fill_trim());
        assert!(!filled(&e, Pos2::new(60.001, 100.)));
        assert_eq!(e.doc.layers[1].frames[0].identity(), unchanged);
        assert_eq!(
            e.doc.layers[0].frames[0]
                .iter()
                .filter(|m| m.stroke)
                .count(),
            1
        );
    }
    #[test]
    fn closed_face_hover_is_reused_and_locked_or_exterior_regions_do_nothing() {
        let mut e = fixture();
        e.trim_fill_candidate(Pos2::new(100., 100.), view());
        let identity = e.vector_trim.fill.as_ref().unwrap().preview[0]
            .points
            .identity();
        e.trim_fill_candidate(Pos2::new(120., 100.), view());
        assert_eq!(
            identity,
            e.vector_trim.fill.as_ref().unwrap().preview[0]
                .points
                .identity()
        );
        e.vector_trim.clear();
        e.trim_fill_candidate(Pos2::new(500., 500.), view());
        assert!(!e.commit_fill_trim());
        assert!(e.undo.is_empty());
        e.doc.layers[0].options.locked = true;
        e.trim_fill_candidate(Pos2::new(100., 100.), view());
        assert!(!e.commit_fill_trim());
        assert!(e.undo.is_empty());
    }
}
