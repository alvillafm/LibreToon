//! Non-destructive vector shape masks share the normal cel/tween editor.
use crate::{
    Editor, Mark,
    canvas::{Tool, View},
    document::Layer,
    features::LayerOptions,
};
use eframe::egui::{self, Color32, Pos2, Rect};
use geo::BooleanOps;

pub(crate) fn eligible(layer: &Layer) -> bool {
    layer.options.mask_id.is_none()
        && !crate::post::is_adjustment(layer)
        && layer.options.light.is_none()
        && !layer.options.light_mask
        && layer.options.mannequin.is_none()
        && !layer.options.animation_track
}

/// Build membership once per evaluation; no geometry or document copies.
/// Group masks follow membership, not layer positions, and include descendants.
pub(crate) fn routing(doc: &crate::Document) -> Vec<Vec<u64>> {
    if !doc
        .layers
        .iter()
        .any(|l| l.options.mask_id.is_some() && l.options.mask_folder.is_some())
    {
        return doc
            .layers
            .iter()
            .map(|l| l.options.masked_by.into_iter().collect())
            .collect();
    }
    let parents: std::collections::HashMap<_, _> = doc
        .extras
        .folders
        .iter()
        .map(|f| (f.id, f.parent))
        .collect();
    let mut groups: std::collections::HashMap<u64, Vec<u64>> = Default::default();
    for layer in &doc.layers {
        if let (Some(id), Some(folder)) = (layer.options.mask_id, layer.options.mask_folder)
            && parents.contains_key(&folder)
        {
            groups.entry(folder).or_default().push(id);
        }
    }
    doc.layers
        .iter()
        .map(|layer| {
            let mut ids: Vec<_> = layer.options.masked_by.into_iter().collect();
            if eligible(layer) {
                let mut folder = layer.options.folder;
                for _ in 0..=32 {
                    let Some(id) = folder else { break };
                    if let Some(masks) = groups.get(&id) {
                        for &mask in masks {
                            if !ids.contains(&mask) {
                                ids.push(mask);
                            }
                        }
                    }
                    folder = parents.get(&id).copied().flatten();
                }
            }
            ids
        })
        .collect()
}

pub(crate) fn clip(mark: &Mark, area: &geo::MultiPolygon<f64>, inverted: bool) -> Vec<Mark> {
    if !inverted {
        return crate::features::clip_to(mark, area);
    }
    let bounds = crate::vector::control_bounds(mark).expand(mark.width.max(1.) + 2.);
    if !bounds.is_finite() {
        return Vec::new();
    }
    let frame = geo::MultiPolygon(vec![
        geo::Rect::new(
            (f64::from(bounds.left()), f64::from(bounds.top())),
            (f64::from(bounds.right()), f64::from(bounds.bottom())),
        )
        .to_polygon(),
    ]);
    crate::features::clip_to(mark, &frame.difference(area))
}

impl Editor {
    pub(crate) fn set_mask_folder(&mut self, source: usize, folder: Option<u64>) {
        let Some(id) = self.doc.layers.get(source).and_then(|l| l.options.mask_id) else {
            return;
        };
        if self.playing
            || self.doc.layers[source].options.locked
            || self.doc.layers[source].options.mask_folder == folder
            || folder.is_some_and(|id| !self.doc.extras.folders.iter().any(|f| f.id == id))
        {
            return;
        }
        self.finish_pending_pen();
        self.finish_raster_stroke();
        let previous = routing(&self.doc);
        if folder.is_none()
            && previous.iter().enumerate().any(|(index, ids)| {
                ids.contains(&id)
                    && self.doc.layers[index]
                        .options
                        .masked_by
                        .is_some_and(|other| other != id)
            })
        {
            return;
        }
        self.checkpoint();
        for (index, layer) in self.doc.layers.iter_mut().enumerate() {
            if layer.options.masked_by == Some(id) {
                layer.options.masked_by = None;
            }
            if folder.is_none()
                && eligible(layer)
                && layer.options.masked_by.is_none()
                && previous[index].contains(&id)
            {
                layer.options.masked_by = Some(id);
            }
        }
        self.doc.layers[source].options.mask_folder = folder;
        self.recover();
    }
    pub(crate) fn set_mask_member(&mut self, source: usize, target: usize, enabled: bool) {
        let Some(id) = self.doc.layers.get(source).and_then(|l| l.options.mask_id) else {
            return;
        };
        let Some(layer) = self.doc.layers.get(target) else {
            return;
        };
        if self.playing
            || self.doc.layers[source].options.locked
            || layer.options.locked
            || self.doc.layers[source].options.mask_folder.is_some()
            || !eligible(layer)
            || layer.options.masked_by.is_some_and(|other| other != id)
            || (layer.options.masked_by == Some(id)) == enabled
        {
            return;
        }
        self.finish_pending_pen();
        self.finish_raster_stroke();
        self.checkpoint();
        self.doc.layers[target].options.masked_by = enabled.then_some(id);
        self.recover();
    }
    pub(crate) fn can_add_shape_mask(&self) -> bool {
        let layer = &self.doc.layers[self.layer];
        !self.playing
            && self.doc.layers.len() < 100
            && !layer.options.locked
            && layer.options.mask_id.is_none()
            && layer.options.masked_by.is_none()
            && !crate::post::is_adjustment(layer)
            && layer.options.light.is_none()
            && !layer.options.light_mask
            && layer.options.mannequin.is_none()
            && !layer.options.animation_track
    }

    pub(crate) fn add_shape_mask(&mut self, ellipse: bool) {
        if !self.can_add_shape_mask() {
            return;
        }
        self.finish_raster_stroke();
        self.finish_pending_pen();
        let target = self.layer;
        let layer = &self.doc.layers[target];
        let count = layer.frames.len();
        let mut bounds = crate::animation::marks(layer, self.frame)
            .iter()
            .fold(Rect::NOTHING, |r, m| {
                r.union(crate::vector::control_bounds(m))
            });
        if !bounds.is_finite() || bounds.width() < 1. || bounds.height() < 1. {
            bounds = Rect::from_min_max(
                Pos2::ZERO,
                Pos2::new(self.doc.width as f32, self.doc.height as f32),
            );
        }
        bounds = bounds.expand(2.);
        let style = Mark {
            fill: Some([255; 4]),
            stroke: false,
            closed: true,
            ..Default::default()
        };
        let mark = if ellipse {
            crate::editing::shape(Tool::Ellipse, bounds.min, bounds.max, 4, false, 0.5, &style)
        } else {
            crate::rectangle::create(bounds.min, bounds.max, [0.; 4], &style)
        };
        let id = crate::features::id();
        let mut keys = vec![false; count];
        keys[0] = true;
        let folder = layer.options.folder;
        let depth = layer.options.depth.clone();
        let name = format!("{} · {}", crate::i18n::tr("Shape mask"), layer.name);
        self.checkpoint();
        self.doc.layers[target].options.masked_by = Some(id);
        let slot = target + 1;
        for track in &mut self.doc.extras.media.tracks {
            if track.slot >= slot {
                track.slot += 1;
            }
        }
        for folder in &mut self.doc.extras.folders {
            if let Some(position) = &mut folder.timeline_slot
                && *position >= slot
            {
                *position += 1;
            }
        }
        let cel: crate::shared::SharedVec<_> = vec![mark].into();
        self.doc.layers.insert(
            slot,
            Layer {
                name,
                visible: true,
                frames: vec![cel; count].into(),
                options: LayerOptions {
                    mask_id: Some(id),
                    depth,
                    folder,
                    keys: keys.into(),
                    ..Default::default()
                },
            },
        );
        self.layer = slot;
        self.feature.frame_selection = None;
        self.feature.frame_drag = None;
        self.canvas.selected = vec![(slot, 0)];
        self.activate_tool(Tool::Transform);
        self.recover();
    }

    pub(crate) fn shape_mask_properties(&mut self, ui: &mut egui::Ui) {
        let routes = routing(&self.doc);
        let Some(id) = self.doc.layers[self.layer]
            .options
            .mask_id
            .or(self.doc.layers[self.layer].options.masked_by)
            .or_else(|| routes[self.layer].first().copied())
        else {
            return;
        };
        let Some(source) = self
            .doc
            .layers
            .iter()
            .position(|l| l.options.mask_id == Some(id))
        else {
            return;
        };
        crate::design::category(ui, "Shape mask");
        let target = routes.iter().position(|ids| ids.contains(&id));
        let mut disabled = self.doc.layers[source].options.mask_disabled;
        let mut inverted = self.doc.layers[source].options.mask_inverted;
        let locked = self.doc.layers[source].options.locked || self.playing;
        let mut enabled = !disabled;
        let mut changed = false;
        ui.add_enabled_ui(!locked, |ui| {
            changed |= ui
                .checkbox(&mut enabled, crate::i18n::tr("Enable mask"))
                .changed();
            ui.horizontal_wrapped(|ui| {
                changed |= ui
                    .selectable_value(&mut inverted, false, crate::i18n::tr("Reveal inside"))
                    .changed();
                changed |= ui
                    .selectable_value(&mut inverted, true, crate::i18n::tr("Hide inside"))
                    .changed();
            });
        });
        disabled = !enabled;
        if changed {
            self.checkpoint();
            self.doc.layers[source].options.mask_disabled = disabled;
            self.doc.layers[source].options.mask_inverted = inverted;
            self.recover();
        }
        let current_folder = self.doc.layers[source].options.mask_folder;
        let custom_available = !routes.iter().enumerate().any(|(index, ids)| {
            ids.contains(&id)
                && self.doc.layers[index]
                    .options
                    .masked_by
                    .is_some_and(|other| other != id)
        });
        let mut folder = current_folder;
        ui.add_enabled_ui(!locked, |ui| {
            egui::ComboBox::from_id_salt("mask-target-scope")
                .selected_text(
                    folder
                        .and_then(|id| self.doc.extras.folders.iter().find(|f| f.id == id))
                        .map_or_else(
                            || {
                                crate::i18n::tr(if folder.is_some() {
                                    "Missing group"
                                } else {
                                    "Chosen layers"
                                })
                                .to_owned()
                            },
                            |f| format!("{} · {}", crate::i18n::tr("Group"), f.name),
                        ),
                )
                .show_ui(ui, |ui| {
                    ui.add_enabled_ui(custom_available, |ui| {
                        ui.selectable_value(&mut folder, None, crate::i18n::tr("Chosen layers"))
                            .on_disabled_hover_text(crate::i18n::tr("Keep group scope when combining with layers that have their own mask."));
                    });
                    for group in &self.doc.extras.folders {
                        ui.selectable_value(
                            &mut folder,
                            Some(group.id),
                            format!("{} · {}", crate::i18n::tr("Group"), group.name),
                        );
                    }
                });
        });
        if folder != current_folder {
            self.set_mask_folder(source, folder);
        }
        if folder.is_some() {
            ui.small(crate::i18n::tr(
                "Includes subgroups and newly added layers. Other masks remain active.",
            ));
        } else {
            let mut change = None;
            egui::ScrollArea::vertical()
                .id_salt("mask-target-layers")
                .max_height(150.)
                .show(ui, |ui| {
                    for (index, layer) in self
                        .doc
                        .layers
                        .iter()
                        .enumerate()
                        .rev()
                        .filter(|(_, l)| eligible(l))
                    {
                        let mut member = layer.options.masked_by == Some(id);
                        let available = !locked
                            && !layer.options.locked
                            && !layer.options.masked_by.is_some_and(|other| other != id);
                        let response = ui
                            .add_enabled(available, egui::Checkbox::new(&mut member, &layer.name));
                        if response.changed() {
                            change = Some((index, member));
                        }
                        if !available && layer.options.masked_by.is_some_and(|other| other != id) {
                            response.on_hover_text(crate::i18n::tr(
                                "This layer already uses another mask.",
                            ));
                        }
                    }
                });
            if let Some((index, member)) = change {
                self.set_mask_member(source, index, member);
            }
        }
        let count = routing(&self.doc)
            .iter()
            .filter(|ids| ids.contains(&id))
            .count();
        ui.small(format!("{}: {}", crate::i18n::tr("Affected layers"), count));
        let editing = source == self.layer;
        if let Some(target) = target.filter(|_| count == 1) {
            ui.label(format!(
                "{} · {}",
                crate::i18n::tr("Artwork"),
                self.doc.layers[target].name
            ));
        }
        ui.small(format!(
            "{} · {}",
            crate::i18n::tr("Mask source"),
            self.doc.layers[source].name
        ));
        if !editing {
            if crate::design::button(ui, crate::design::Icon::Mask, "Edit mask", "", false, true)
                .clicked()
            {
                self.layer = source;
                self.canvas.clear_selection();
                self.activate_tool(Tool::Select);
            }
        } else {
            if let Some(target) = target
                && crate::design::button(
                    ui,
                    crate::design::Icon::Layers,
                    "Back to artwork",
                    "",
                    false,
                    true,
                )
                .clicked()
            {
                self.layer = target;
                self.canvas.clear_selection();
                self.activate_tool(Tool::Select);
            }
            ui.add_enabled_ui(!locked, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (tool, icon, label) in [
                        (Tool::Node, crate::design::Icon::Node, "Edit mask nodes"),
                        (
                            Tool::Rectangle,
                            crate::design::Icon::Rectangle,
                            "Add rectangle",
                        ),
                        (Tool::Ellipse, crate::design::Icon::Ellipse, "Add ellipse"),
                        (Tool::Pen, crate::design::Icon::Pen, "Add path"),
                    ] {
                        if crate::design::button(ui, icon, label, "", self.tool == tool, true)
                            .clicked()
                        {
                            self.layer = source;
                            self.fill_enabled = true;
                            self.stroke_enabled = false;
                            if self.fill_color.a() == 0 {
                                self.fill_color = Color32::WHITE;
                            }
                            self.canvas.selected = (0..self.doc.layers[source].frames[self.frame]
                                .len())
                                .map(|m| (source, m))
                                .collect();
                            self.activate_tool(tool);
                        }
                    }
                });
            });
            if crate::design::button(
                ui,
                crate::design::Icon::Pen,
                "Replace mask drawing",
                "Replace the current mask drawing with a new path",
                false,
                !locked,
            )
            .clicked()
            {
                self.checkpoint();
                self.doc.layers[source].frames[self.frame] = Default::default();
                self.fill_enabled = true;
                self.stroke_enabled = false;
                self.fill_color = Color32::WHITE;
                self.activate_tool(Tool::Pen);
                self.recover();
            }
            ui.small(crate::i18n::tr(
                "Animate the mask with keyframes and shape tweens on its timeline row.",
            ));
        }
        if crate::design::button(
            ui,
            crate::design::Icon::Trash,
            "Remove mask",
            "Keep the original artwork",
            false,
            !locked,
        )
        .clicked()
        {
            self.timeline_layer_action(source, 1);
            if let Some(target) = target {
                self.layer = target - usize::from(source < target);
            }
        }
    }

    pub(crate) fn shape_mask_overlay(&self, painter: &egui::Painter, view: View) {
        let layer = &self.doc.layers[self.layer];
        if self.playing || layer.options.mask_id.is_none() {
            return;
        }
        let color = Color32::from_rgb(42, 202, 168);
        for mark in crate::animation::marks(layer, self.frame).iter() {
            let points = crate::vector::flatten(mark, 0.25 / view.scale.max(0.01));
            painter.add(egui::Shape::Path(egui::epaint::PathShape {
                points: points.into_iter().map(|p| view.screen(p)).collect(),
                closed: mark.closed || mark.rectangle,
                fill: Color32::TRANSPARENT,
                stroke: egui::Stroke::new(1.5, color).into(),
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removing_last_orphan_mask_restores_an_editable_blank_layer() {
        let mut e = editor();
        e.add_shape_mask(false);
        e.doc.layers = vec![e.doc.layers[1].clone()].into();
        e.layer = 0;
        e.timeline_layer_action(0, 1);
        assert_eq!(e.doc.layers.len(), 1);
        assert!(e.doc.layers[0].options.mask_id.is_none());
        assert!(e.doc.layers[0].options.mask_folder.is_none());
        assert!(e.doc.layers[0].frames.iter().all(|cel| cel.is_empty()));
        e.history(false);
        assert!(e.doc.layers[0].options.mask_id.is_some());
    }
    fn folder(id: u64, parent: Option<u64>) -> crate::features::Folder {
        crate::features::Folder {
            id,
            parent,
            name: format!("Group {id}"),
            collapsed: false,
            timeline_slot: None,
            transform: Default::default(),
            range: None,
            source_shift: 0,
        }
    }
    fn layer_visible(doc: &crate::Document, layer: usize, frame: usize, p: [f32; 2]) -> bool {
        crate::features::resolve_export(doc, frame, false)
            .iter()
            .any(|(l, _, m)| *l == layer && crate::vector::contains_fill(m, Pos2::new(p[0], p[1])))
    }
    fn multiple() -> Editor {
        let mut e = editor();
        e.add_shape_mask(false);
        let mut second = e.doc.layers[0].clone();
        second.name = "Second artwork".into();
        second.options.masked_by = None;
        e.doc.layers.push(second);
        let cel: crate::shared::SharedVec<_> = vec![rect([10., 10.], [110., 210.])].into();
        e.doc.layers[1].frames = vec![cel; 24].into();
        e
    }
    #[test]
    fn shared_mask_membership_is_independent_of_order_and_undoable() {
        let mut e = multiple();
        let geometry = e.doc.layers[2].frames[0].identity();
        assert!(layer_visible(&e.doc, 2, 0, [180., 50.]));
        e.set_mask_member(1, 2, true);
        for layer in [0, 2] {
            assert!(layer_visible(&e.doc, layer, 0, [50., 50.]));
            assert!(!layer_visible(&e.doc, layer, 0, [180., 50.]));
        }
        assert_eq!(e.doc.layers[2].frames[0].identity(), geometry);
        e.history(false);
        assert!(e.doc.layers[2].options.masked_by.is_none());
        e.history(true);
        e.doc.layers.swap(1, 2);
        assert!(!layer_visible(&e.doc, 1, 0, [180., 50.]));
        e.timeline_layer_action(2, 1);
        assert!(e.doc.layers.iter().all(|l| l.options.masked_by.is_none()));
        assert!(layer_visible(&e.doc, 1, 0, [180., 50.]));
    }
    #[test]
    fn group_masks_follow_descendants_new_layers_and_native_roundtrip() {
        let mut e = multiple();
        e.doc.extras.folders = vec![folder(500, None), folder(501, Some(500))].into();
        e.doc.layers[0].options.folder = Some(500);
        e.doc.layers[2].options.folder = Some(501);
        e.set_mask_folder(1, Some(500));
        let saved = serde_json::to_vec(&e.doc).unwrap();
        let mut doc: crate::Document = serde_json::from_slice(&saved).unwrap();
        assert!(doc.validate().is_ok());
        let mut later = doc.layers[2].clone();
        later.name = "Later".into();
        doc.layers.push(later);
        let mut outsider = doc.layers[2].clone();
        outsider.options.folder = None;
        doc.layers.push(outsider);
        for layer in [0, 2, 3] {
            assert!(!layer_visible(&doc, layer, 0, [180., 50.]));
        }
        assert!(layer_visible(&doc, 4, 0, [180., 50.]));
        doc.layers[2].options.folder = None;
        assert!(layer_visible(&doc, 2, 0, [180., 50.]));
        doc.layers[3].options.locked = true;
        assert!(!layer_visible(&doc, 3, 0, [180., 50.]));
        doc.layers[1].options.mask_disabled = true;
        assert!(layer_visible(&doc, 3, 0, [180., 50.]));
        e.history(false);
        assert!(e.doc.layers[1].options.mask_folder.is_none());
    }
    #[test]
    fn nested_group_masks_compose_with_inversion_and_source_keys() {
        let mut e = multiple();
        e.doc.extras.folders = vec![folder(500, None), folder(501, Some(500))].into();
        e.doc.layers[0].options.folder = Some(500);
        e.doc.layers[2].options.folder = Some(501);
        e.set_mask_folder(1, Some(500));
        let mut inner = e.doc.layers[1].clone();
        inner.options.mask_id = Some(crate::features::id());
        inner.options.mask_folder = Some(501);
        inner.options.mask_inverted = true;
        inner.frames = vec![vec![rect([10., 10.], [110., 110.])].into(); 24].into();
        e.doc.layers.push(inner);
        assert!(layer_visible(&e.doc, 0, 0, [50., 50.]));
        assert!(!layer_visible(&e.doc, 2, 0, [50., 50.]));
        assert!(layer_visible(&e.doc, 2, 0, [50., 150.]));
        assert!(!layer_visible(&e.doc, 2, 0, [180., 150.]));
        e.doc.layers[1].frames[1] = vec![rect([110., 10.], [210., 210.])].into();
        e.doc.layers[1].options.keys[1] = true;
        assert!(layer_visible(&e.doc, 2, 1, [180., 150.]));
        assert!(!layer_visible(&e.doc, 2, 1, [50., 150.]));
        e.doc.layers[2].options.masked_by = e.doc.layers[3].options.mask_id;
        e.set_mask_folder(1, None);
        assert_eq!(e.doc.layers[1].options.mask_folder, Some(500));
    }
    #[test]
    fn group_to_explicit_members_preserves_appearance_and_rejects_locked_edits() {
        let mut e = multiple();
        e.doc.extras.folders = vec![folder(500, None)].into();
        e.doc.layers[0].options.folder = Some(500);
        e.doc.layers[2].options.folder = Some(500);
        e.set_mask_folder(1, Some(500));
        e.set_mask_folder(1, None);
        assert!(e.doc.layers[1].options.mask_folder.is_none());
        assert!(!layer_visible(&e.doc, 2, 0, [180., 50.]));
        e.doc.layers[2].options.locked = true;
        e.set_mask_member(1, 2, false);
        assert!(e.doc.layers[2].options.masked_by.is_some());
        e.doc.layers[2].options.locked = false;
        e.set_mask_member(1, 2, false);
        assert!(layer_visible(&e.doc, 2, 0, [180., 50.]));
    }
    #[test]
    fn transformed_group_mask_preserves_texture_basis_and_baked_export() {
        let mut e = multiple();
        e.doc.extras.folders = vec![folder(500, None)].into();
        for layer in &mut e.doc.layers {
            layer.options.folder = Some(500);
        }
        e.set_mask_folder(1, Some(500));
        e.doc.extras.folders[0].transform.position = [100., 30.];
        let image = &mut e.doc.layers[2].frames[0][0];
        image.style.raster_tile = true;
        image.style.media_image = Some(900);
        let resolved = crate::features::resolve_export(&e.doc, 0, false);
        let images: Vec<_> = resolved.iter().filter(|(l, _, _)| *l == 2).collect();
        assert!(!images.is_empty());
        assert!(
            images.iter().all(
                |(_, _, m)| m.style.media_image == Some(900) && m.style.texture_basis.is_some()
            )
        );
        assert!(layer_visible(&e.doc, 0, 0, [150., 80.]));
        assert!(!layer_visible(&e.doc, 0, 0, [280., 80.]));
        let baked = crate::features::baked_mode(&e.doc, false);
        assert!(visible(&baked, 0, Pos2::new(150., 80.)));
        assert!(!visible(&baked, 0, Pos2::new(280., 80.)));
    }
    #[test]
    #[ignore = "captures actual multi-layer and group mask UI"]
    fn multi_mask_visual_qa() {
        let out = std::path::Path::new("docs/GROUP_MASKS_2026-12-16/evidence");
        std::fs::create_dir_all(out).unwrap();
        let mut e = multiple();
        e.set_mask_member(1, 2, true);
        crate::manual_visuals::screenshot_setup(
            e.doc.clone(),
            0,
            Tool::Transform,
            false,
            &out.join("chosen-layers.png"),
            |_, editor| {
                editor.layer = 1;
                editor.canvas.selected = vec![(1, 0)];
            },
        );
        e.doc.extras.folders = vec![folder(500, None), folder(501, Some(500))].into();
        e.doc.layers[0].options.folder = Some(500);
        e.doc.layers[2].options.folder = Some(501);
        e.set_mask_folder(1, Some(500));
        crate::manual_visuals::screenshot_setup(
            e.doc.clone(),
            0,
            Tool::Transform,
            false,
            &out.join("group-mask.png"),
            |_, editor| {
                editor.layer = 1;
                editor.canvas.selected = vec![(1, 0)];
            },
        );
    }
    pub(super) fn rect(a: [f32; 2], b: [f32; 2]) -> Mark {
        Mark {
            points: vec![a, b].into(),
            rectangle: true,
            closed: true,
            stroke: false,
            fill: Some([255, 0, 0, 255]),
            ..Default::default()
        }
    }
    pub(super) fn visible(doc: &crate::Document, frame: usize, p: Pos2) -> bool {
        crate::features::resolve_export(doc, frame, false)
            .iter()
            .any(|(_, _, m)| crate::vector::contains_fill(m, p))
    }
    pub(super) fn editor() -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::Document::default();
        e.recovery = std::env::temp_dir().join(format!(
            "shape-mask-{}-{}.json",
            std::process::id(),
            crate::features::id()
        ));
        let cel: crate::shared::SharedVec<_> = vec![rect([10., 10.], [210., 210.])].into();
        e.doc.layers[0].frames = vec![cel; 24].into();
        e.frame = 0;
        e.layer = 0;
        e
    }
    #[test]
    fn masks_reveal_hide_disable_and_preserve_source_with_one_undo() {
        let mut e = editor();
        let original = e.doc.layers[0].frames[0].clone();
        e.add_shape_mask(false);
        assert_eq!(e.doc.layers.len(), 2);
        assert_eq!(e.layer, 1);
        let cel: crate::shared::SharedVec<_> = vec![rect([10., 10.], [110., 210.])].into();
        e.doc.layers[1].frames = vec![cel; 24].into();
        assert!(visible(&e.doc, 0, Pos2::new(50., 50.)));
        assert!(!visible(&e.doc, 0, Pos2::new(150., 50.)));
        e.doc.layers[1].options.mask_inverted = true;
        assert!(!visible(&e.doc, 0, Pos2::new(50., 50.)));
        assert!(visible(&e.doc, 0, Pos2::new(150., 50.)));
        e.doc.layers[1].options.mask_disabled = true;
        assert!(visible(&e.doc, 0, Pos2::new(50., 50.)));
        assert!(visible(&e.doc, 0, Pos2::new(150., 50.)));
        assert_eq!(e.doc.layers[0].frames[0].identity(), original.identity());
        e.history(false);
        assert_eq!(e.doc.layers.len(), 1);
        assert!(e.doc.layers[0].options.masked_by.is_none());
        e.history(true);
        assert_eq!(e.doc.layers.len(), 2);
        e.timeline_layer_action(1, 1);
        assert!(e.doc.layers[0].options.masked_by.is_none());
    }
    #[test]
    fn mask_keys_move_independently_and_native_metadata_roundtrips() {
        let mut e = editor();
        e.add_shape_mask(true);
        e.doc.layers[1].frames[0] = vec![rect([10., 10.], [100., 210.])].into();
        e.doc.layers[1].frames[1] = vec![rect([120., 10.], [210., 210.])].into();
        e.doc.layers[1].options.keys[1] = true;
        let saved = serde_json::to_vec(&e.doc).unwrap();
        let restored: crate::Document = serde_json::from_slice(&saved).unwrap();
        assert!(restored.validate().is_ok());
        assert!(visible(&restored, 0, Pos2::new(50., 50.)));
        assert!(!visible(&restored, 1, Pos2::new(50., 50.)));
        assert!(visible(&restored, 1, Pos2::new(150., 50.)));
        assert!(!visible(&restored, 0, Pos2::new(150., 50.)));
    }
    #[test]
    fn inverted_mask_clips_textures_without_destroying_their_basis() {
        let mut image = rect([10., 10.], [110., 110.]);
        image.style.raster_tile = true;
        image.style.media_image = Some(99);
        let area = crate::features::ink(&[rect([10., 10.], [60., 110.])]);
        let parts = clip(&image, &area, true);
        assert!(!parts.is_empty());
        assert!(
            parts
                .iter()
                .all(|m| m.style.media_image == Some(99) && m.style.texture_basis.is_some())
        );
        assert!(
            !parts
                .iter()
                .any(|m| crate::vector::contains_fill(m, Pos2::new(30., 50.)))
        );
        assert!(
            parts
                .iter()
                .any(|m| crate::vector::contains_fill(m, Pos2::new(90., 50.)))
        );
    }
}

#[cfg(test)]
#[test]
fn shape_mask_interpolates_and_does_not_modify_target_geometry() {
    let mut e = tests::editor();
    e.add_shape_mask(false);
    e.doc.layers[1].frames[0] = vec![tests::rect([10., 10.], [80., 210.])].into();
    e.doc.layers[1].frames[10] = vec![tests::rect([140., 10.], [210., 210.])].into();
    e.doc.layers[1].options.keys[10] = true;
    e.doc.layers[1].options.tweens = vec![crate::animation::Tween {
        start: 0,
        end: 10,
        curve: Default::default(),
        shape: true,
    }]
    .into();
    assert!(tests::visible(&e.doc, 5, Pos2::new(110., 100.)));
    assert!(!tests::visible(&e.doc, 5, Pos2::new(20., 100.)));
    assert!(!tests::visible(&e.doc, 5, Pos2::new(200., 100.)));
}

#[cfg(test)]
#[test]
#[ignore = "headless shape mask UI visual QA"]
fn shape_mask_visual_qa() {
    let mut e = tests::editor();
    e.add_shape_mask(true);
    crate::manual_visuals::screenshot_setup(
        e.doc.clone(),
        0,
        Tool::Transform,
        false,
        std::path::Path::new("target/qa/shape-mask.png"),
        |_, editor| {
            editor.layer = 1;
            editor.canvas.selected = vec![(1, 0)];
        },
    );
}
