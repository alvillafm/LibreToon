//! Inspector scope and non-destructive selection previews.
use crate::{
    Editor, Mark,
    canvas::{Canvas, Tool, View},
    i18n::tr,
};
use eframe::egui::{self, Color32};
#[derive(Default, Debug)]
pub(crate) struct Mixed {
    pub fill: bool,
    pub stroke: bool,
    pub width: bool,
}
pub(crate) fn editable_paint(mark: &Mark) -> bool {
    mark.style.instance.is_none() && mark.style.media_image.is_none() && !mark.style.raster_tile
}
pub(crate) fn mixed<'a>(marks: impl IntoIterator<Item = &'a Mark>) -> Mixed {
    let mut first = None;
    let mut result = Mixed::default();
    let mut first_width = None;
    for mark in marks {
        if mark.stroke {
            if let Some(width) = first_width {
                result.width |= width != mark.width.to_bits();
            } else {
                first_width = Some(mark.width.to_bits());
            }
        }
        let value = (mark.fill, (mark.stroke, mark.color), mark.width.to_bits());
        if let Some(old) = first {
            let old: (Option<[u8; 4]>, (bool, [u8; 4]), u32) = old;
            result.fill |= old.0 != value.0;
            result.stroke |= old.1 != value.1;
        } else {
            first = Some(value);
        }
    }
    result
}
pub(crate) fn overlay_geometry(source: &Mark, color: [u8; 4], fill: Option<[u8; 4]>) -> Mark {
    Mark {
        points: source.points.clone(),
        nodes: source.nodes.clone(),
        holes: source.holes.clone(),
        width_profile: source.width_profile.clone(),
        width: source.width,
        rectangle: source.rectangle,
        closed: source.closed,
        stroke: source.stroke,
        bucket: source.bucket,
        color,
        fill,
        style: crate::features::MarkStyle {
            start_cap: source.style.start_cap,
            end_cap: source.style.end_cap,
            ..Default::default()
        },
    }
}
#[derive(Clone)]
struct Preview {
    frame: usize,
    ids: Vec<(usize, usize)>,
    enabled: bool,
    owner: std::path::PathBuf,
}
impl Editor {
    pub(crate) fn creation_style_scope(&self) -> bool {
        matches!(
            self.tool,
            Tool::Brush
                | Tool::VectorBrush
                | Tool::FillBrush
                | Tool::ShadeBrush
                | Tool::LightBrush
                | Tool::Airbrush
                | Tool::SketchBrush
                | Tool::Line
                | Tool::Rectangle
                | Tool::Ellipse
                | Tool::Polygon
        ) || self.tool == Tool::Pen && !self.feature.pen_edit_only
    }
    pub(crate) fn tool_style_ui(
        &mut self,
        ui: &mut egui::Ui,
        draw: fn(&mut Editor, &mut egui::Ui),
    ) {
        let selected = self
            .creation_style_scope()
            .then(|| std::mem::take(&mut self.canvas.selected));
        draw(self, ui);
        if let Some(selected) = selected {
            self.canvas.selected = selected;
        }
    }
    pub(crate) fn selected_paint_color(&self, fill: bool) -> Option<Color32> {
        let mut evaluated = std::collections::BTreeMap::new();
        for &(l, m) in &self.canvas.selected {
            let layer = self.doc.layers.get(l)?;
            let marks = evaluated
                .entry(l)
                .or_insert_with(|| crate::animation::marks(layer, self.frame));
            let Some(mark) = marks.get(m) else {
                continue;
            };
            if !editable_paint(mark) {
                continue;
            }
            let color = if fill {
                mark.fill
            } else {
                mark.stroke.then_some(mark.color)
            };
            if let Some([r, g, b, a]) = color {
                return Some(Color32::from_rgba_unmultiplied(r, g, b, a));
            }
        }
        None
    }
    pub(crate) fn selection_scope_ui(&self, ui: &mut egui::Ui) {
        let fragments = self.canvas.partial.len();
        ui.small(format!(
            "{} · {}",
            tr(if fragments > 0 {
                "Selection contains fragments"
            } else {
                "Whole-object selection"
            }),
            self.canvas.selected.len()
        ));
        ui.small(tr(if fragments > 0 {
            "Delete removes selected fragments; the rest of each path stays."
        } else {
            "Delete removes the selected objects from the current frame."
        }));
        let protected = self
            .canvas
            .selected
            .iter()
            .filter_map(|&(l, m)| self.doc.layers.get(l)?.frames.get(self.frame)?.get(m))
            .filter(|m| m.style.object_drawing || m.style.drawing_group.is_some())
            .count();
        if protected > 0 {
            ui.small(tr(
                "Protected from merge drawing; Delete still removes the selection.",
            ));
        }
        let key = egui::Id::unique("selection-delete-preview");
        let mut enabled = ui.data(|d| d.get_temp::<Preview>(key)).is_some_and(|p| {
            p.owner == self.recovery
                && p.frame == self.frame
                && p.ids == self.canvas.selected
                && p.enabled
        });
        let allowed = !self.playing
            && self.canvas.selected.iter().all(|&(l, _)| {
                self.doc
                    .layers
                    .get(l)
                    .is_some_and(|l| !l.options.locked && !l.options.animation_track)
            });
        let response=ui.add_enabled(allowed,egui::Checkbox::new(&mut enabled,tr("Preview Delete"))).on_hover_text(tr("Red shows the selected geometry before deletion. This preview does not edit the document."));
        #[cfg(test)]
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("test-delete-preview-checkbox"),
                response.rect,
            )
        });
        let _ = response;
        if self.canvas.selected.len() > 64 {
            ui.small(tr("Preview limited to the first 64 selected objects."));
        }
        ui.data_mut(|d| {
            d.insert_temp(
                key,
                Preview {
                    frame: self.frame,
                    ids: self.canvas.selected.clone(),
                    enabled: enabled && allowed,
                    owner: self.recovery.clone(),
                },
            )
        });
    }
    pub(crate) fn paint_selection_removal_preview(
        &self,
        ctx: &egui::Context,
        p: &egui::Painter,
        base: View,
        state: &Canvas,
    ) {
        let Some(preview) =
            ctx.data(|d| d.get_temp::<Preview>(egui::Id::unique("selection-delete-preview")))
        else {
            return;
        };
        if preview.owner != self.recovery
            || !preview.enabled
            || preview.frame != self.frame
            || preview.ids != state.selected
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
        let mut evaluated = std::collections::BTreeMap::new();
        let mut remaining = 20000usize;
        for &(l, m) in state.selected.iter().take(64) {
            let Some(layer) = self
                .doc
                .layers
                .get(l)
                .filter(|l| !l.options.locked && l.visible && !l.options.animation_track)
            else {
                continue;
            };
            let marks = evaluated
                .entry(l)
                .or_insert_with(|| crate::animation::marks(layer, self.frame));
            let Some(mark) = marks.get(m) else {
                continue;
            };
            let view = self.camera_depth_view(base, l);
            let parts = state
                .partial
                .get(&(l, m))
                .map_or(std::slice::from_ref(mark), |(_, inside)| inside.as_slice());
            for source in parts.iter().take(256) {
                if source.style.instance.is_some()
                    || source.style.media_image.is_some()
                    || source.nodes.len() + source.points.len() > remaining
                {
                    let r = crate::vector::control_bounds(source);
                    let corners = [
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                        r.left_top(),
                    ]
                    .map(|v| view.screen(v));
                    p.add(egui::Shape::line(
                        corners.to_vec(),
                        egui::Stroke::new(2., Color32::LIGHT_RED),
                    ));
                    continue;
                }
                remaining = remaining.saturating_sub(source.nodes.len() + source.points.len());
                let ghost = overlay_geometry(
                    source,
                    [255, 75, 90, 230],
                    source.fill.map(|_| [255, 75, 90, 90]),
                );
                crate::canvas::paint_mark(p, &ghost, view, false, false, None);
            }
        }
    }
    pub(crate) fn bucket_scope_ui(&self, ui: &mut egui::Ui) {
        let layer = &self.doc.layers[self.layer];
        let (scope, count) = if self.feature.bucket_range_armed {
            let count = self
                .feature
                .frame_selection
                .filter(|(l, _, _)| *l == self.layer)
                .map_or(0, |(_, a, b)| {
                    (a.min(b)..=a.max(b).min(layer.frames.len() - 1))
                        .filter(|f| layer.key(*f))
                        .count()
                });
            ("Selected keyframes", count)
        } else if self.feature.bucket_next {
            (
                "Current and following keyframes",
                1 + (self.frame + 1..layer.frames.len())
                    .filter(|f| layer.key(*f))
                    .take(self.feature.bucket_next_count)
                    .count(),
            )
        } else {
            ("Current frame", 1)
        };
        ui.strong(format!("{}: {} · {}", tr("Fill scope"), tr(scope), count));
        ui.small(format!(
            "{} · {} {}",
            layer.name,
            tr("Frame"),
            self.frame + 1
        ));
        if layer.options.locked {
            ui.label(tr("Unlock this layer to fill it."));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn editor(ctx: &egui::Context) -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = crate::fresh_document();
        e.studio.prefs.saving.enabled = false;
        e.tool = Tool::Select;
        e.doc.layers[0].frames[0] = vec![crate::rectangle::create(
            egui::Pos2::new(10., 10.),
            egui::Pos2::new(110., 70.),
            [0.; 4],
            &Mark {
                color: [40, 50, 60, 90],
                fill: Some([10, 20, 30, 60]),
                ..Default::default()
            },
        )]
        .into();
        e.canvas.selected = vec![(0, 0)];
        e
    }
    #[test]
    fn selection_sync_keeps_alpha_and_finds_styles_after_unpainted_first_object() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let expected = e.doc.layers[0].frames[0][0].clone();
        e.doc.layers[0].frames[0].insert(
            0,
            Mark {
                stroke: false,
                ..Default::default()
            },
        );
        let before = serde_json::to_vec(&e.doc).unwrap();
        e.canvas.selected = vec![(0, 0), (0, 1)];
        e.sync_selected_style(&[(0, 0), (0, 1)]);
        let c = expected.fill.unwrap();
        assert_eq!(
            e.selected_paint_color(true).unwrap(),
            Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
        );
        let c = expected.color;
        assert_eq!(
            e.selected_paint_color(false).unwrap(),
            Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
        );
        assert_eq!(e.fill_color.a(), 255);
        assert_eq!(e.color.a(), 255);
        assert_eq!(serde_json::to_vec(&e.doc).unwrap(), before);
    }
    #[test]
    fn style_edits_store_straight_rgba_without_darkening_transparent_colors() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.fill_color = Color32::from_rgba_unmultiplied(200, 100, 50, 64);
        e.color = Color32::from_rgba_unmultiplied(150, 210, 90, 128);
        e.change_selected_style(true, true, false, false);
        let mark = &e.doc.layers[0].frames[0][0];
        assert_eq!(mark.fill.unwrap(), e.fill_color.to_srgba_unmultiplied());
        assert!(mark.fill.unwrap()[0] > 190);
        assert_eq!(mark.fill.unwrap()[3], 64);
        assert_eq!(mark.color, e.color.to_srgba_unmultiplied());
        assert_eq!(mark.color[3], 128);
    }
    #[test]
    fn opening_selected_fill_picker_does_not_change_rgba_or_create_undo() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.sync_selected_style(&[(0, 0)]);
        let before = serde_json::to_vec(&e.doc).unwrap();
        let undo = e.undo.len();
        let tick = |e: &mut Editor, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(340., 1100.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| e.properties_ui(ui),
            );
            out.textures_delta.clear();
        };
        tick(&mut e, vec![]);
        tick(&mut e, vec![]);
        let pos = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique("test-selected-fill-picker")))
            .unwrap()
            .center();
        for pressed in [true, false] {
            tick(
                &mut e,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
        assert_eq!(e.undo.len(), undo);
        assert_eq!(e.fill_color.a(), 255);
    }
    #[test]
    fn creation_style_edits_keep_existing_selection_and_artwork_unchanged() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.tool = Tool::Rectangle;
        let before = serde_json::to_vec(&e.doc).unwrap();
        let undo = e.undo.len();
        fn edit(e: &mut Editor, _ui: &mut egui::Ui) {
            assert!(e.canvas.selected.is_empty());
            e.feature.gradient_on = true;
            e.apply_channel_gradient(true, Some(Default::default()));
        }
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| e.tool_style_ui(ui, edit));
        out.textures_delta.clear();
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
        assert_eq!(e.undo.len(), undo);
        assert_eq!(e.canvas.selected, vec![(0, 0)]);
        assert!(e.feature.gradient_on);
    }
    #[test]
    fn showing_brush_inspector_respects_zero_opacity_without_editing_artwork() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.tool = Tool::Brush;
        e.fill_color = Color32::TRANSPARENT;
        let before = serde_json::to_vec(&e.doc).unwrap();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| e.properties_ui(ui));
        out.textures_delta.clear();
        assert_eq!(e.fill_color.a(), 0);
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
    }
    #[test]
    fn selection_styles_skip_media_carriers_and_keep_editable_text_metadata_in_sync() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let mut carrier = e.doc.layers[0].frames[0][0].clone();
        carrier.style.media_image = Some(99);
        let original = carrier.clone();
        let mut text = e.doc.layers[0].frames[0][0].clone();
        text.style.text = Some(Box::new(e.drawing.text.spec.clone()));
        e.doc.layers[0].frames[0] = vec![carrier, text].into();
        e.canvas.selected = vec![(0, 0), (0, 1)];
        e.fill_color = Color32::RED;
        e.color = Color32::BLUE;
        e.width = 12.;
        e.change_selected_style(true, true, true, false);
        assert!(e.doc.layers[0].frames[0][0] == original);
        let text = &e.doc.layers[0].frames[0][1];
        let spec = text.style.text.as_ref().unwrap();
        assert_eq!(spec.color, text.fill.unwrap());
        assert_eq!(spec.outline_color, text.color);
        assert_eq!(spec.outline_width, text.width);
    }
    #[test]
    fn mixed_summary_distinguishes_alpha_and_ignores_unused_stroke_widths() {
        let a = Mark {
            fill: Some([10, 20, 30, 60]),
            width: 4.,
            ..Default::default()
        };
        let mut b = a.clone();
        b.fill = Some([10, 20, 30, 90]);
        b.width = 8.;
        let summary = mixed([a.clone(), b].iter());
        assert!(summary.fill && summary.width);
        let unused = Mark {
            stroke: false,
            width: 300.,
            ..Default::default()
        };
        assert!(!mixed([a, unused].iter()).width);
    }
    #[test]
    fn delete_preview_is_read_only_scoped_and_uses_selected_fragments() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let inside = crate::rectangle::create(
            egui::Pos2::new(10., 10.),
            egui::Pos2::new(35., 70.),
            [0.; 4],
            &Mark {
                fill: Some([10, 20, 30, 60]),
                ..Default::default()
            },
        );
        e.canvas.partial.insert((0, 0), (vec![], vec![inside]));
        let before = serde_json::to_vec(&e.doc).unwrap();
        let undo = e.undo.len();
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("selection-delete-preview"),
                Preview {
                    frame: e.frame,
                    ids: e.canvas.selected.clone(),
                    enabled: true,
                    owner: e.recovery.clone(),
                },
            )
        });
        let render = |e: &Editor| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                e.paint_selection_removal_preview(
                    &ctx,
                    ui.painter(),
                    View {
                        center: egui::Pos2::ZERO,
                        stage_center: egui::Pos2::ZERO,
                        angle: 0.,
                        scale: 1.,
                    },
                    &e.canvas,
                )
            });
            let n = out.shapes.len();
            out.textures_delta.clear();
            n
        };
        let active = render(&e);
        assert!(active > 0);
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
        assert_eq!(e.undo.len(), undo);
        e.frame = 1;
        assert!(render(&e) < active);
        e.frame = 0;
        e.recovery = e.recovery.with_extension("other");
        assert!(render(&e) < active);
    }
}
