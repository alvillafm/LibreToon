//! Parametric rectangles keep fill and outline on one editable boundary.
use crate::{
    Editor, Mark,
    document::Node,
    vector::{pos, xy},
};
use eframe::egui::{self, Pos2, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Primitive {
    pub size: [f32; 2],
    pub frame: [[f32; 2]; 3],
    pub radii: [f32; 4], // clockwise: top left, top right, bottom right, bottom left
}
impl Primitive {
    pub(crate) fn valid(&self) -> bool {
        self.size
            .iter()
            .all(|v| v.is_finite() && *v > 0. && *v <= 1e7)
            && self
                .frame
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() <= 1e7)
            && self
                .radii
                .iter()
                .all(|v| v.is_finite() && *v >= 0. && *v <= 1e7)
    }
    fn visual_order(&self, angle: f32) -> [usize; 4] {
        let [w, h] = self.size;
        let points = [
            Pos2::ZERO,
            Pos2::new(w, 0.),
            Pos2::new(w, h),
            Pos2::new(0., h),
        ]
        .map(|p| crate::canvas::rotate(self.map(p).to_vec2(), angle));
        let mut order = [0, 1, 2, 3];
        order.sort_by(|&a, &b| {
            points[a]
                .y
                .total_cmp(&points[b].y)
                .then(points[a].x.total_cmp(&points[b].x))
        });
        order[..2].sort_by(|&a, &b| points[a].x.total_cmp(&points[b].x));
        order[2..].sort_by(|&a, &b| points[b].x.total_cmp(&points[a].x));
        order
    }
    fn map(&self, p: Pos2) -> Pos2 {
        pos(self.frame[0])
            + (pos(self.frame[1]) - pos(self.frame[0])) * (p.x / self.size[0])
            + (pos(self.frame[2]) - pos(self.frame[0])) * (p.y / self.size[1])
    }
    fn render(&self, style: &Mark) -> Mark {
        let [w, h] = self.size;
        let mut radii = self.radii;
        // CSS-style proportional limiting prevents neighboring arcs from overlapping.
        let mut factor = 1.0_f32;
        for (edge, sum) in [
            (w, radii[0] + radii[1]),
            (h, radii[1] + radii[2]),
            (w, radii[2] + radii[3]),
            (h, radii[3] + radii[0]),
        ] {
            if sum > 0. {
                factor = factor.min(edge / sum);
            }
        }
        for r in &mut radii {
            *r *= factor;
        }
        if radii.iter().all(|r| *r == 0.) {
            let mut mark = style.clone();
            mark.nodes = Default::default();
            mark.holes = Default::default();
            mark.closed = true;
            let origin = self.map(Pos2::ZERO);
            let x = self.map(Pos2::new(w, 0.));
            let y = self.map(Pos2::new(0., h));
            let end = self.map(Pos2::new(w, h));
            mark.rectangle = (x.y - origin.y).abs() < 1e-5 && (y.x - origin.x).abs() < 1e-5;
            mark.points = if mark.rectangle {
                vec![xy(origin), xy(end)]
            } else {
                vec![xy(origin), xy(x), xy(end), xy(y)]
            }
            .into();
            mark.style.linked_outline_fill |= mark.stroke && mark.fill.is_some();
            mark.style.primitive = true;
            mark.style.rounded_rectangle = Some(Box::new(self.clone()));
            return mark;
        }
        let mut nodes = Vec::with_capacity(8);
        for ((corner, before, after, outgoing, incoming), radius) in [
            (Pos2::new(0., 0.), Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X),
            (Pos2::new(w, 0.), -Vec2::X, Vec2::Y, Vec2::X, -Vec2::Y),
            (Pos2::new(w, h), -Vec2::Y, -Vec2::X, Vec2::Y, Vec2::X),
            (Pos2::new(0., h), Vec2::X, -Vec2::Y, -Vec2::X, Vec2::Y),
        ]
        .into_iter()
        .zip(radii)
        {
            let before = corner + before * radius;
            let after = corner + after * radius;
            let outgoing = outgoing * (radius * 0.5522848);
            let incoming = incoming * (radius * 0.5522848);
            let mut a = Node::corner(xy(self.map(before)));
            if before.distance(after) < 1e-5 {
                nodes.push(a);
            } else {
                a.out_handle = xy(self.map(before + outgoing));
                let mut b = Node::corner(xy(self.map(after)));
                b.in_handle = xy(self.map(after + incoming));
                nodes.extend([a, b]);
            }
        }
        let mut mark = style.clone();
        mark.points = Default::default();
        mark.nodes = nodes.into();
        mark.holes = Default::default();
        mark.rectangle = false;
        mark.closed = true;
        mark.style.linked_outline_fill |= mark.stroke && mark.fill.is_some();
        mark.style.primitive = true;
        let mut primitive = self.clone();
        primitive.radii = radii;
        mark.style.rounded_rectangle = Some(Box::new(primitive));
        mark
    }
    fn matches(&self, mark: &Mark) -> bool {
        if !self.valid() || !mark.closed && !mark.rectangle || !mark.holes.is_empty() {
            return false;
        }
        let expected = self.render(mark);
        let a = crate::vector::cubics(mark);
        let b = crate::vector::cubics(&expected);
        a.len() == b.len()
            && a.iter()
                .zip(b.iter())
                .all(|(a, b)| a.0.iter().zip(b.0).all(|(a, b)| a.distance(b) < 0.01))
    }
    fn from_mark(mark: &Mark) -> Option<Self> {
        if mark.style.instance.is_some()
            || mark.style.media_image.is_some()
            || mark.style.text.is_some()
        {
            return None;
        }
        if let Some(primitive) = &mark.style.rounded_rectangle {
            return primitive.matches(mark).then(|| primitive.as_ref().clone());
        }
        if mark.rectangle
            && mark.points.len() == 2
            && mark.nodes.is_empty()
            && mark.holes.is_empty()
        {
            let r = egui::Rect::from_two_pos(pos(mark.points[0]), pos(mark.points[1]));
            let result = Self {
                size: [r.width(), r.height()],
                frame: [xy(r.min), xy(r.right_top()), xy(r.left_bottom())],
                radii: [0.; 4],
            };
            return result.valid().then_some(result);
        }
        None
    }
}
pub(crate) fn create(a: Pos2, b: Pos2, radii: [f32; 4], style: &Mark) -> Mark {
    let r = egui::Rect::from_two_pos(a, b);
    let primitive = Primitive {
        size: [r.width().max(1e-5), r.height().max(1e-5)],
        frame: [xy(r.min), xy(r.right_top()), xy(r.left_bottom())],
        radii: radii.map(|v| if v.is_finite() { v.clamp(0., 1e7) } else { 0. }),
    };
    primitive.render(style)
}
#[derive(Default)]
struct Edit {
    changed: bool,
    mask: [bool; 4],
    focus: Option<usize>,
}
#[derive(Clone)]
struct Focus {
    frame: usize,
    ids: Vec<(usize, usize)>,
    corner: usize,
    tick: u64,
}
fn controls(ui: &mut egui::Ui, radii: &mut [f32; 4], linked: &mut bool, max: f32) -> Edit {
    use crate::{
        design::{self, Icon},
        i18n::tr,
    };
    design::category(ui, "Rectangle corners");
    let mut edit = Edit::default();
    let last_id = ui.scope_id().with("last-corner");
    let mut last = ui
        .data(|d| d.get_temp::<usize>(last_id))
        .unwrap_or(0)
        .min(3);
    ui.horizontal(|ui| {
        design::draw(
            ui.painter(),
            egui::Rect::from_min_size(ui.cursor().min, Vec2::splat(18.)),
            Icon::Rectangle,
            crate::themes::accent(),
        );
        ui.add_space(24.);
        if ui
            .checkbox(linked, tr("Link corners"))
            .on_hover_text(tr(
                "Link copies the last edited corner to all four; top left is used initially.",
            ))
            .changed()
            && *linked
        {
            *radii = [radii[last]; 4];
            edit.changed = true;
            edit.mask = [true; 4];
        }
        if design::button(ui, Icon::Undo, "", "Reset corner radii", false, true).clicked() {
            *radii = [0.; 4];
            edit.changed = true;
            edit.mask = [true; 4];
        }
    });
    egui::Grid::new("corner-radii")
        .num_columns(2)
        .spacing([18., 6.])
        .show(ui, |ui| {
            for (cell, index) in [0usize, 1, 3, 2].into_iter().enumerate() {
                ui.push_id(index, |ui| {
                    ui.horizontal(|ui| {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(20.), egui::Sense::hover());
                        design::draw(
                            ui.painter(),
                            rect,
                            Icon::Corner(index as u8),
                            crate::themes::accent(),
                        );
                        response.on_hover_text(tr([
                            "Top left",
                            "Top right",
                            "Bottom right",
                            "Bottom left",
                        ][index]));
                        let response = ui
                            .add_sized(
                                [76., 24.],
                                egui::DragValue::new(&mut radii[index])
                                    .range(0. ..=max)
                                    .speed(0.5)
                                    .suffix(" px"),
                            )
                            .on_hover_text(tr([
                                "Top left",
                                "Top right",
                                "Bottom right",
                                "Bottom left",
                            ][index]));
                        #[cfg(test)]
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::unique("test-corner-field").with(index),
                                response.rect,
                            )
                        });
                        if response.hovered() || response.has_focus() || response.dragged() {
                            edit.focus = Some(index);
                        }
                        if response.changed() {
                            last = index;
                            edit.mask[index] = true;
                            if *linked {
                                *radii = [radii[index]; 4];
                                edit.mask = [true; 4];
                            }
                            edit.changed = true;
                        }
                    })
                });
                if cell % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    ui.data_mut(|d| d.insert_temp(last_id, last));
    ui.small(tr("Radii use document pixels. Oversized neighboring corners are proportionally limited to fit."));
    edit
}
type Selection = Vec<(usize, usize, Primitive, Mark)>;
fn selected_rectangles(editor: &Editor) -> Selection {
    let mut evaluated = std::collections::BTreeMap::new();
    editor
        .canvas
        .selected
        .iter()
        .filter_map(|&(l, m)| {
            let layer = editor.doc.layers.get(l)?;
            if layer.options.locked || !layer.visible {
                return None;
            }
            let source = layer.frames.get(editor.frame)?.get(m)?;
            if !source.rectangle && source.style.rounded_rectangle.is_none() {
                return None;
            }
            let marks = evaluated
                .entry(l)
                .or_insert_with(|| crate::animation::marks(layer, editor.frame));
            let mark = marks.get(m)?.clone();
            Some((l, m, Primitive::from_mark(&mark)?, mark))
        })
        .collect()
}
impl Editor {
    pub(crate) fn rectangle_creation_ui(&mut self, ui: &mut egui::Ui) {
        let mut radii = self
            .drawing
            .corner_radii
            .unwrap_or([self.drawing.radius; 4]);
        let mut linked = self.drawing.corner_radii.is_none();
        controls(ui, &mut radii, &mut linked, 500.);
        self.drawing.radius = radii[0];
        self.drawing.corner_radii = (!linked).then_some(radii);
    }
    pub(crate) fn rectangle_properties_ui(&mut self, ui: &mut egui::Ui) {
        if self.playing || !self.canvas.partial.is_empty() {
            return;
        }
        let updates = selected_rectangles(self);
        let Some((_, _, primitive, _)) = updates.first() else {
            return;
        };
        let order = primitive.visual_order(self.visible_view_angle());
        let mut radii = order.map(|i| primitive.radii[i]);
        let id = ui.scope_id().with((
            "rectangle-corners-linked",
            self.frame,
            &self.canvas.selected,
        ));
        let mut linked = ui
            .data(|data| data.get_temp::<bool>(id))
            .unwrap_or(radii.iter().all(|r| *r == radii[0]));
        let mixed = updates.iter().skip(1).any(|(_, _, p, _)| {
            p.visual_order(self.visible_view_angle())
                .map(|i| p.radii[i])
                != radii
        });
        if mixed {
            ui.small(crate::i18n::tr(
                "Mixed radii: first object shown. Only edited corners change.",
            ));
        }
        let edit = controls(
            ui,
            &mut radii,
            &mut linked,
            primitive.size[0].max(primitive.size[1]).max(500.),
        );
        ui.data_mut(|data| data.insert_temp(id, linked));
        if let Some(corner) = edit.focus {
            let focus = Focus {
                frame: self.frame,
                ids: self.canvas.selected.clone(),
                corner,
                tick: ui.ctx().cumulative_frame_nr(),
            };
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("rectangle-focused-corner"), focus));
        }
        if edit.changed {
            if edit.mask == [true; 4] {
                self.apply_rectangle_radii(radii);
            } else {
                self.apply_rectangle_corner_edit(radii, edit.mask);
            }
        }
    }
    pub(crate) fn apply_rectangle_radii(&mut self, radii: [f32; 4]) -> bool {
        self.apply_rectangle_corner_edit(radii, [true; 4])
    }
    fn apply_rectangle_corner_edit(&mut self, radii: [f32; 4], mask: [bool; 4]) -> bool {
        if self.playing
            || !self.canvas.partial.is_empty()
            || radii
                .iter()
                .any(|r| !r.is_finite() || !(0. ..=1e7).contains(r))
        {
            return false;
        }
        let angle = self.visible_view_angle();
        let updates: Vec<_> = selected_rectangles(self)
            .into_iter()
            .filter_map(|(l, m, mut primitive, mark)| {
                let mut local = primitive.radii;
                for (i, index) in primitive.visual_order(angle).into_iter().enumerate() {
                    if mask[i] {
                        local[index] = radii[i];
                    }
                }
                if primitive.radii == local {
                    return None;
                }
                primitive.radii = local;
                Some((l, m, primitive.render(&mark)))
            })
            .collect();
        let Some((l, m, _)) = updates.first() else {
            return false;
        };
        self.begin_property_edit(("rectangle-corners", *l, *m, self.frame));
        let selected = self.canvas.selected.clone();
        self.materialize_motion(&selected);
        for (l, m, mark) in updates {
            self.doc.layers[l].frames[self.frame][m] = mark;
        }
        self.canvas.selected = selected;
        self.canvas.node_selection = None;
        self.recover();
        true
    }
}

impl Editor {
    pub(crate) fn paint_rectangle_focus(
        &self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        base: crate::canvas::View,
        state: &crate::canvas::Canvas,
    ) {
        let Some(focus) =
            ctx.data(|d| d.get_temp::<Focus>(egui::Id::unique("rectangle-focused-corner")))
        else {
            return;
        };
        if focus.frame != self.frame
            || focus.ids != state.selected
            || ctx.cumulative_frame_nr().saturating_sub(focus.tick) > 1
        {
            return;
        }
        for &(l, m) in state.selected.iter().take(64) {
            let Some(layer) = self
                .doc
                .layers
                .get(l)
                .filter(|l| l.visible && !l.options.locked)
            else {
                continue;
            };
            let marks = crate::animation::marks(layer, self.frame);
            let Some(mark) = marks.get(m) else {
                continue;
            };
            let Some(p) = Primitive::from_mark(mark) else {
                continue;
            };
            let view = self.camera_depth_view(base, l);
            let index = p.visual_order(view.angle)[focus.corner];
            let [w, h] = p.size;
            let corner = p.map(
                [
                    Pos2::ZERO,
                    Pos2::new(w, 0.),
                    Pos2::new(w, h),
                    Pos2::new(0., h),
                ][index],
            );
            let pos = view.screen(corner);
            if painter.clip_rect().expand(15.).contains(pos) {
                painter.circle_filled(pos, 7., crate::themes::palette().panel);
                painter.circle_stroke(pos, 7., egui::Stroke::new(2., crate::themes::accent()));
                painter.text(
                    pos + Vec2::new(11., -11.),
                    egui::Align2::LEFT_BOTTOM,
                    crate::i18n::tr(
                        ["Top left", "Top right", "Bottom right", "Bottom left"][focus.corner],
                    ),
                    egui::FontId::proportional(12.),
                    crate::themes::accent(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shape() -> Mark {
        create(
            Pos2::new(20., 30.),
            Pos2::new(220., 130.),
            [0.; 4],
            &Mark {
                fill: Some([220, 70, 100, 255]),
                width: 24.,
                ..Default::default()
            },
        )
    }
    #[test]
    fn hovering_corner_field_sets_visual_reference_without_editing_geometry() {
        let ctx = egui::Context::default();
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = crate::fresh_document();
        e.studio.prefs.saving.enabled = false;
        e.tool = crate::canvas::Tool::Select;
        e.doc.layers[0].frames[0] = vec![shape()].into();
        e.canvas.selected = vec![(0, 0)];
        let before = serde_json::to_vec(&e.doc).unwrap();
        let tick = |e: &mut Editor, events| {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(320., 500.))),
                    events,
                    ..Default::default()
                },
                |ui| e.rectangle_properties_ui(ui),
            );
            out.textures_delta.clear();
        };
        tick(&mut e, vec![]);
        tick(&mut e, vec![]);
        let pos = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique("test-corner-field").with(0usize)))
            .unwrap()
            .center();
        tick(&mut e, vec![egui::Event::PointerMoved(pos)]);
        let focus = ctx
            .data(|d| d.get_temp::<Focus>(egui::Id::unique("rectangle-focused-corner")))
            .unwrap();
        assert_eq!(focus.corner, 0);
        assert_eq!(focus.ids, vec![(0, 0)]);
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
    }
    #[test]
    fn editing_one_corner_preserves_other_radii_on_each_rectangle_and_undo() {
        let ctx = egui::Context::default();
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx));
        e.doc = crate::fresh_document();
        e.studio.prefs.saving.enabled = false;
        let a = create(
            Pos2::new(10., 10.),
            Pos2::new(210., 110.),
            [1., 2., 3., 4.],
            &Mark {
                fill: Some([10, 20, 30, 70]),
                ..Default::default()
            },
        );
        let b = create(
            Pos2::new(310., 10.),
            Pos2::new(510., 110.),
            [11., 12., 13., 14.],
            &Mark {
                fill: Some([20, 30, 40, 90]),
                ..Default::default()
            },
        );
        e.doc.layers[0].frames[0] = vec![a.clone(), b.clone()].into();
        e.canvas.selected = vec![(0, 0), (0, 1)];
        assert!(e.apply_rectangle_corner_edit([25., 2., 3., 4.], [true, false, false, false]));
        let a2 = &e.doc.layers[0].frames[0][0];
        let b2 = &e.doc.layers[0].frames[0][1];
        assert_eq!(
            a2.style.rounded_rectangle.as_ref().unwrap().radii,
            [25., 2., 3., 4.]
        );
        assert_eq!(
            b2.style.rounded_rectangle.as_ref().unwrap().radii,
            [25., 12., 13., 14.]
        );
        assert_eq!(a2.fill, a.fill);
        assert_eq!(b2.fill, b.fill);
        assert!(a2.style.linked_outline_fill && b2.style.linked_outline_fill);
        assert!(!e.apply_rectangle_corner_edit([25., 0., 0., 0.], [true, false, false, false]));
        e.history(false);
        assert!(e.doc.layers[0].frames[0][0] == a && e.doc.layers[0].frames[0][1] == b);
    }
    #[test]
    fn visual_corners_follow_mirrored_axes_and_creation_drag_direction() {
        for (a, b) in [
            (Pos2::ZERO, Pos2::new(200., 100.)),
            (Pos2::new(200., 100.), Pos2::ZERO),
            (Pos2::new(0., 100.), Pos2::new(200., 0.)),
        ] {
            let mark = create(a, b, [10., 20., 30., 40.], &shape());
            let primitive = mark.style.rounded_rectangle.as_ref().unwrap();
            assert_eq!(primitive.visual_order(0.), [0, 1, 2, 3]);
            let mirror = crate::vector::transform(&mark, |p| Pos2::new(-p.x, p.y));
            assert_eq!(
                mirror
                    .style
                    .rounded_rectangle
                    .as_ref()
                    .unwrap()
                    .visual_order(0.),
                [1, 0, 3, 2]
            );
            let mirror = crate::vector::transform(&mark, |p| Pos2::new(p.x, -p.y));
            assert_eq!(
                mirror
                    .style
                    .rounded_rectangle
                    .as_ref()
                    .unwrap()
                    .visual_order(0.),
                [3, 2, 1, 0]
            );
        }
    }
    #[test]
    fn independent_radii_clamp_without_crossing_and_preserve_style() {
        let m = create(
            Pos2::new(220., 130.),
            Pos2::new(20., 30.),
            [200., 100., 0., 50.],
            &shape(),
        );
        assert_eq!(m.nodes.len(), 7);
        assert_eq!(m.fill, shape().fill);
        assert_eq!(m.width, 24.);
        assert!(m.stroke && m.closed);
        assert!(Primitive::from_mark(&m).is_some());
        for point in crate::vector::flatten(&m, 0.05) {
            assert!(point.x >= 19.99 && point.x <= 220.01 && point.y >= 29.99 && point.y <= 130.01);
        }
        let zero = create(Pos2::ZERO, Pos2::new(100., 60.), [0.; 4], &m);
        assert!(zero.rectangle && zero.nodes.is_empty());
        assert_eq!(crate::vector::cubics(&zero).len(), 4);
    }
    #[test]
    fn primitive_survives_affine_transforms_and_manual_nodes_detach_safely() {
        let m = shape();
        let transformed = crate::vector::transform(&m, |p| {
            Pos2::new(300., 250.)
                + egui::emath::Rot2::from_angle(0.7) * (p.to_vec2() * Vec2::new(1.5, 0.8))
        });
        let mut primitive =
            Primitive::from_mark(&transformed).expect("editable after rotation and scale");
        primitive.radii = [20.; 4];
        let rounded = primitive.render(&transformed);
        assert_eq!(rounded.fill, m.fill);
        assert!(Primitive::from_mark(&rounded).is_some());
        let mut modified = rounded;
        modified.nodes[0].position[0] += 10.;
        assert!(
            Primitive::from_mark(&modified).is_none(),
            "node edits must not be overwritten by stale primitive metadata"
        );
    }
    #[test]
    fn radius_edit_moves_fill_and_stroke_together_roundtrips_and_undoes_once() {
        let ctx = egui::Context::default();
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx));
        e.doc = crate::fresh_document();
        e.recovery =
            std::env::temp_dir().join(format!("rectangle-{}.ltoon", crate::features::id()));
        e.doc.layers[0].frames[0] = vec![shape()].into();
        e.canvas.selected = vec![(0, 0)];
        let before = e.doc.layers[0].frames[0][0].clone();
        let undo = e.undo.len();
        assert!(e.apply_rectangle_radii([10.; 4]));
        assert!(e.apply_rectangle_radii([25.; 4]));
        assert_eq!(e.undo.len(), undo + 1);
        let mark = &e.doc.layers[0].frames[0][0];
        assert_eq!(mark.fill, before.fill);
        assert_eq!(mark.color, before.color);
        assert!(mark.stroke && mark.closed && mark.nodes.len() == 8);
        let data = crate::native_project::encode(&e.doc).unwrap();
        let restored = crate::native_project::decode_if_native(&data)
            .unwrap()
            .unwrap();
        assert_eq!(
            Primitive::from_mark(&restored.layers[0].frames[0][0])
                .unwrap()
                .radii,
            [25.; 4]
        );
        e.property_edit = None;
        e.history(false);
        assert!(e.doc.layers[0].frames[0][0] == before);
    }
    #[test]
    fn old_rectangles_are_editable_but_arbitrary_paths_are_not_inferred() {
        let mark = Mark {
            rectangle: true,
            points: vec![[0., 0.], [100., 60.]].into(),
            fill: Some([0, 0, 0, 255]),
            ..Default::default()
        };
        assert_eq!(Primitive::from_mark(&mark).unwrap().radii, [0.; 4]);
        let mut invalid = shape().style.rounded_rectangle.unwrap();
        invalid.radii[1] = f32::NAN;
        assert!(!invalid.valid());
    }
    #[test]
    #[ignore = "headless rounded rectangle UI visual QA"]
    fn rounded_rectangle_visual_qa() {
        let mut doc = crate::fresh_document();
        doc.layers.truncate(1);
        doc.layers[0].frames[0] = vec![create(
            Pos2::new(200., 200.),
            Pos2::new(650., 480.),
            [70., 20., 90., 0.],
            &shape(),
        )]
        .into();
        crate::manual_visuals::screenshot_setup(
            doc,
            0,
            crate::canvas::Tool::Select,
            false,
            std::path::Path::new("target/qa/rounded-rectangle.png"),
            |_, e| {
                e.canvas.selected = vec![(0, 0)];
            },
        );
    }
}
