//! Object alignment uses evaluated artwork and the active layer's coordinate plane.
use crate::{Editor, Mark, canvas::Tool};
use eframe::egui::{self, Pos2, Rect, Vec2};
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Selection,
    Stage,
    Last,
}
type Item = (usize, usize, Mark, Rect);
fn items(e: &Editor) -> Vec<Item> {
    let mut evaluated = std::collections::BTreeMap::new();
    e.canvas
        .selected
        .iter()
        .filter_map(|&(l, m)| {
            let layer = e.doc.layers.get(l)?;
            if layer.options.locked || !layer.visible {
                return None;
            }
            let marks = evaluated
                .entry(l)
                .or_insert_with(|| crate::animation::marks(layer, e.frame));
            let mark = marks.get(m)?.clone();
            let points = mark
                .style
                .instance
                .as_ref()
                .and_then(|instance| {
                    let b = e.animation_instance_bounds(&mark)?;
                    Some(
                        [
                            b.left_top(),
                            b.right_top(),
                            b.right_bottom(),
                            b.left_bottom(),
                        ]
                        .map(|p| crate::rig::point(instance.matrix, p))
                        .to_vec(),
                    )
                })
                .unwrap_or_else(|| crate::canvas::vertices(&mark));
            let bounds = points
                .into_iter()
                .map(|p| e.depth_point(p, l, e.layer))
                .fold(Rect::NOTHING, |r, p| r.union(Rect::from_min_max(p, p)));
            bounds.is_finite().then_some((l, m, mark, bounds))
        })
        .collect()
}
fn anchor(r: Rect, action: u8) -> f32 {
    match action {
        0 => r.left(),
        1 => r.center().x,
        2 => r.right(),
        3 => r.top(),
        4 => r.center().y,
        _ => r.bottom(),
    }
}
impl Editor {
    pub(crate) fn align_objects(&mut self, action: u8, target: Target) -> bool {
        if self.playing || !self.canvas.partial.is_empty() || action > 7 {
            return false;
        }
        let objects = items(self);
        if objects.is_empty()
            || (target != Target::Stage && objects.len() < 2)
            || (action >= 6 && objects.len() < 3)
        {
            return false;
        }
        let reference = match target {
            Target::Stage => Rect::from_min_max(
                Pos2::ZERO,
                Pos2::new(self.doc.width as f32, self.doc.height as f32),
            ),
            Target::Last => objects.last().unwrap().3,
            Target::Selection => objects
                .iter()
                .fold(Rect::NOTHING, |r, item| r.union(item.3)),
        };
        let mut offsets = vec![Vec2::ZERO; objects.len()];
        if action < 6 {
            let axis = usize::from(action >= 3);
            for (i, (_, _, _, bounds)) in objects.iter().enumerate() {
                if target == Target::Last && i == objects.len() - 1 {
                    continue;
                }
                offsets[i][axis] = anchor(reference, action) - anchor(*bounds, action);
            }
        } else {
            let axis = usize::from(action == 7);
            let mut order: Vec<_> = (0..objects.len()).collect();
            order.sort_by(|&a, &b| {
                objects[a].3.center()[axis].total_cmp(&objects[b].3.center()[axis])
            });
            let first = objects[order[0]].3.center()[axis];
            let last = objects[*order.last().unwrap()].3.center()[axis];
            for (rank, &i) in order.iter().enumerate() {
                offsets[i][axis] = first
                    + (last - first) * rank as f32 / (objects.len() - 1) as f32
                    - objects[i].3.center()[axis];
            }
        }
        let changes: Vec<_> = objects
            .into_iter()
            .zip(offsets)
            .filter_map(|((l, m, mark, _), delta)| {
                if delta.length_sq() < 1e-10 {
                    return None;
                }
                let projected = self.depth_mark(&mark, l, self.layer);
                let moved = crate::vector::transform(&projected, |p| p + delta);
                Some((l, m, self.depth_mark(&moved, self.layer, l)))
            })
            .collect();
        if changes.is_empty() {
            return false;
        }
        let selected = self.canvas.selected.clone();
        self.checkpoint();
        self.materialize_motion(&selected);
        for (l, m, mark) in changes {
            self.doc.layers[l].frames[self.frame][m] = mark;
        }
        self.canvas.selected = selected;
        self.canvas.pivot = None;
        self.canvas.set_node_ids(Vec::new());
        self.recover();
        true
    }
    pub(crate) fn object_align_ui(&mut self, ui: &mut egui::Ui) {
        if self.playing
            || self.canvas.selected.is_empty()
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
        crate::design::category(ui, "Align");
        if !self.canvas.partial.is_empty() {
            ui.small(crate::i18n::tr("Select whole objects to align them."));
            return;
        }
        let id = ui.scope_id().with("object-align-target");
        let mut target = ui
            .data(|d| d.get_temp::<Target>(id))
            .unwrap_or(Target::Selection);
        ui.horizontal(|ui| {
            ui.label(crate::i18n::tr("Align to"));
            egui::ComboBox::from_id_salt("alignment-reference")
                .selected_text(crate::i18n::tr(match target {
                    Target::Selection => "Selection",
                    Target::Stage => "Stage",
                    Target::Last => "Last selected object",
                }))
                .show_ui(ui, |ui| {
                    for (value, label) in [
                        (Target::Selection, "Selection"),
                        (Target::Stage, "Stage"),
                        (Target::Last, "Last selected object"),
                    ] {
                        ui.selectable_value(&mut target, value, crate::i18n::tr(label));
                    }
                });
        });
        ui.data_mut(|d| d.insert_temp(id, target));
        let count = items(self).len();
        ui.horizontal_wrapped(|ui| {
            for (action, label) in [
                "Align left",
                "Align horizontal centers",
                "Align right",
                "Align top",
                "Align vertical centers",
                "Align bottom",
                "Distribute horizontal centers",
                "Distribute vertical centers",
            ]
            .into_iter()
            .enumerate()
            {
                if action == 6 {
                    ui.separator();
                }
                let enabled = if action >= 6 {
                    count >= 3
                } else {
                    count >= 2 || target == Target::Stage && count == 1
                };
                if crate::design::button(
                    ui,
                    crate::design::Icon::Align(action as u8),
                    "",
                    label,
                    false,
                    enabled,
                )
                .clicked()
                {
                    self.align_objects(action as u8, target);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mark(a: [f32; 2], b: [f32; 2]) -> Mark {
        Mark {
            points: vec![a, b].into(),
            rectangle: true,
            closed: true,
            fill: Some([200, 90, 100, 255]),
            ..Default::default()
        }
    }
    fn editor() -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::Document::default();
        e.layer = 0;
        e.frame = 0;
        e.recovery =
            std::env::temp_dir().join(format!("object-align-{}.json", crate::features::id()));
        e.doc.layers[0].frames[0] = vec![
            mark([20., 30.], [70., 60.]),
            mark([100., 80.], [180., 140.]),
        ]
        .into();
        e.canvas.selected = vec![(0, 0), (0, 1)];
        e
    }
    #[test]
    fn aligns_left_and_top_preserving_geometry_size_and_undo() {
        let mut e = editor();
        let old = e.doc.layers[0].frames[0].clone();
        assert!(e.align_objects(0, Target::Selection));
        assert!(e.align_objects(3, Target::Selection));
        let objects = items(&e);
        assert_eq!(objects[0].3.min, objects[1].3.min);
        assert_eq!(objects[1].3.size(), Vec2::new(80., 60.));
        assert_eq!(e.doc.layers[0].frames[0][1].fill, old[1].fill);
        assert_eq!(e.undo.len(), 2);
        e.history(false);
        e.history(false);
        assert_eq!(e.doc.layers[0].frames[0][1].points, old[1].points);
    }
    #[test]
    fn stage_and_last_selected_references_are_explicit_and_locked_objects_stay_put() {
        let mut e = editor();
        let key = e.doc.layers[0].frames[0][1].points.clone();
        e.align_objects(0, Target::Last);
        assert_eq!(e.doc.layers[0].frames[0][1].points, key);
        assert_eq!(items(&e)[0].3.left(), 100.);
        e.canvas.selected = vec![(0, 0)];
        assert!(e.align_objects(0, Target::Stage));
        assert_eq!(items(&e)[0].3.left(), 0.);
        e.doc.layers[0].options.locked = true;
        assert!(!e.align_objects(3, Target::Stage));
    }
    #[test]
    fn distributes_centers_without_changing_endpoint_objects() {
        let mut e = editor();
        e.doc.layers[0].frames[0] = vec![
            mark([10., 0.], [20., 20.]),
            mark([30., 0.], [40., 20.]),
            mark([120., 0.], [130., 20.]),
        ]
        .into();
        e.canvas.selected = vec![(0, 0), (0, 1), (0, 2)];
        assert!(e.align_objects(6, Target::Selection));
        let objects = items(&e);
        assert_eq!(objects[0].3.center().x, 15.);
        assert_eq!(objects[1].3.center().x, 70.);
        assert_eq!(objects[2].3.center().x, 125.);
    }
    #[test]
    #[ignore = "headless object alignment UI visual QA"]
    fn alignment_visual_qa() {
        let e = editor();
        crate::manual_visuals::screenshot_setup(
            e.doc.clone(),
            0,
            Tool::Select,
            false,
            std::path::Path::new("target/qa/object-align.png"),
            |_, editor| {
                editor.canvas.selected = vec![(0, 0), (0, 1)];
            },
        );
    }
}
