//! Small document-space adjustments, with one undo entry per held arrow gesture.
use crate::{Editor, canvas::Tool};
use eframe::egui::{self, Key, Vec2};

pub(crate) struct Nudge {
    frame: usize,
    tool: Tool,
    selection: Vec<(usize, usize)>,
}
fn arrow(key: Key) -> Option<Vec2> {
    Some(match key {
        Key::ArrowLeft => Vec2::new(-1., 0.),
        Key::ArrowRight => Vec2::new(1., 0.),
        Key::ArrowUp => Vec2::new(0., -1.),
        Key::ArrowDown => Vec2::new(0., 1.),
        _ => return None,
    })
}
impl Editor {
    pub(crate) fn nudge_selection(&mut self, ctx: &egui::Context) {
        if self.playing
            || self.animation.frame_workflow.tracing()
            || self.rigging.test_character_pose.is_some()
            || self.hub.home
            || self.studio.preferences_open
            || self.document_settings.is_some()
            || self.studio.export.is_some()
            || self.studio.command_search.is_some()
            || self.view_options.draft.is_some()
            || self.folder_groups.dialog.is_some()
            || egui::Popup::is_any_open(ctx)
            || ctx.egui_wants_keyboard_input()
            || ctx.input(|i| i.pointer.any_down())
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
            self.canvas.nudge = None;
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
                        && !layer.options.animation_track
                        && layer.options.mannequin.is_none()
                        && layer
                            .frames
                            .get(self.frame)
                            .is_some_and(|frame| m < frame.len())
                })
            })
            .collect();
        if ids.is_empty() {
            self.canvas.nudge = None;
            return;
        }
        let (delta, released, held, fresh) = ctx.input_mut(|i| {
            let mut delta = Vec2::ZERO;
            let mut released = false;
            let mut fresh = false;
            i.events.retain(|event| {
                if let egui::Event::Key {
                    key,
                    pressed,
                    modifiers,
                    repeat,
                    ..
                } = event
                    && let Some(direction) = arrow(*key)
                {
                    if !pressed {
                        released = true;
                    }
                    if *pressed && !modifiers.command && !modifiers.ctrl && !modifiers.alt {
                        fresh |= !repeat;
                        delta += direction * if modifiers.shift { 10. } else { 1. };
                        return false;
                    }
                }
                true
            });
            let held = [
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
            ]
            .into_iter()
            .any(|key| i.key_down(key));
            (delta, released, held, fresh)
        });
        if released || fresh {
            self.canvas.nudge = None;
        }
        if delta == Vec2::ZERO {
            if !held {
                self.canvas.nudge = None;
            }
            return;
        }
        let delta = crate::canvas::rotate(delta, -self.visible_view_angle());
        let mut state = std::mem::take(&mut self.canvas);
        let continuing = state
            .nudge
            .as_ref()
            .is_some_and(|n| n.frame == self.frame && n.tool == self.tool && n.selection == ids);
        state.selected = ids;
        if !continuing {
            self.checkpoint();
        }
        if state.partial.is_empty() {
            self.materialize_motion(&state.selected);
        } else {
            self.materialize_fragments(&mut state);
        }
        let mut evaluated = std::collections::BTreeMap::new();
        for &(l, m) in &state.selected {
            let marks = evaluated
                .entry(l)
                .or_insert_with(|| crate::animation::marks(&self.doc.layers[l], self.frame));
            let mark = self.depth_mark(&marks[m], l, self.layer);
            let moved = crate::vector::transform(&mark, |p| p + delta);
            self.doc.layers[l].frames[self.frame][m] = self.depth_mark(&moved, self.layer, l);
        }
        state.pivot = state.pivot.map(|p| p + delta);
        state.nudge = held.then(|| Nudge {
            frame: self.frame,
            tool: self.tool,
            selection: state.selected.clone(),
        });
        self.canvas = state;
        self.recover();
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Mark};
    use egui::{Pos2, Rect};
    fn setup(ctx: &egui::Context) -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = Document::default();
        e.hub.home = false;
        e.tool = Tool::Select;
        e.studio.prefs = Default::default();
        e.doc.layers[0].frames[0] = vec![crate::rectangle::create(
            Pos2::new(440., 230.),
            Pos2::new(520., 310.),
            [8.; 4],
            &Mark {
                fill: Some([80, 30, 190, 255]),
                ..Default::default()
            },
        )]
        .into();
        e
    }
    fn key(key: Key, pressed: bool, repeat: bool, shift: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat,
            modifiers: egui::Modifiers {
                shift,
                ..Default::default()
            },
        }
    }
    fn tick(ctx: &egui::Context, e: &mut Editor, events: Vec<egui::Event>) {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
                events,
                ..Default::default()
            },
            |ui| e.canvas_ui(ui),
        );
        out.textures_delta.clear();
    }
    fn center(e: &Editor) -> Pos2 {
        crate::vector::control_bounds(&e.doc.layers[0].frames[0][0]).center()
    }
    #[test]
    fn arrow_movement_follows_the_screen_when_view_is_rotated() {
        for angle in [0., std::f32::consts::FRAC_PI_2, std::f32::consts::PI] {
            let ctx = egui::Context::default();
            let mut e = setup(&ctx);
            e.canvas.angle = angle;
            e.canvas.selected = vec![(0, 0)];
            let before = center(&e);
            tick(&ctx, &mut e, vec![key(Key::ArrowLeft, true, false, false)]);
            let visible = crate::canvas::rotate(center(&e) - before, angle);
            assert!((visible.x + 1.).abs() < 0.001 && visible.y.abs() < 0.001);
        }
    }
    #[test]
    fn arrows_after_canvas_click_use_document_pixels_and_undo_a_held_gesture_once() {
        for zoom in [1., 3.] {
            let ctx = egui::Context::default();
            let mut e = setup(&ctx);
            e.canvas.zoom = zoom;
            let original = e.doc.layers[0].frames[0][0].clone();
            tick(&ctx, &mut e, vec![]);
            let at = Pos2::new(500., 350.);
            for pressed in [true, false] {
                tick(
                    &ctx,
                    &mut e,
                    vec![
                        egui::Event::PointerMoved(at),
                        egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
            assert_eq!(e.canvas.selected, vec![(0, 0)]);
            for repeat in [false, true, true] {
                tick(
                    &ctx,
                    &mut e,
                    vec![key(Key::ArrowRight, true, repeat, false)],
                );
            }
            tick(
                &ctx,
                &mut e,
                vec![key(Key::ArrowRight, false, false, false)],
            );
            assert!(center(&e).distance(Pos2::new(483., 270.)) < 0.001);
            assert_eq!(e.undo.len(), 1);
            tick(&ctx, &mut e, vec![key(Key::ArrowDown, true, false, true)]);
            tick(&ctx, &mut e, vec![key(Key::ArrowDown, false, false, true)]);
            assert!(center(&e).distance(Pos2::new(483., 280.)) < 0.001);
            assert_eq!(e.undo.len(), 2);
            assert!(
                e.doc.layers[0].frames[0][0]
                    .style
                    .rounded_rectangle
                    .is_some()
            );
            e.history(false);
            e.history(false);
            assert!(e.doc.layers[0].frames[0][0] == original);
        }
    }
    #[test]
    fn arrow_keys_in_a_text_field_do_not_move_selected_artwork() {
        let ctx = egui::Context::default();
        let mut e = setup(&ctx);
        e.canvas.selected = vec![(0, 0)];
        let original = e.doc.layers[0].frames[0][0].clone();
        let mut text = "hello".to_owned();
        for events in [vec![], vec![key(Key::ArrowLeft, true, false, false)]] {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.text_edit_singleline(&mut text).request_focus();
                    e.nudge_selection(&ctx);
                },
            );
            out.textures_delta.clear();
        }
        assert!(e.doc.layers[0].frames[0][0] == original);
        assert!(e.undo.is_empty());
    }
    #[test]
    fn a_release_outside_the_canvas_ends_the_old_nudge_undo_group() {
        let ctx = egui::Context::default();
        let mut e = setup(&ctx);
        e.canvas.selected = vec![(0, 0)];
        tick(&ctx, &mut e, vec![key(Key::ArrowRight, true, false, false)]);
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![key(Key::ArrowRight, false, false, false)],
                ..Default::default()
            },
            |_| {},
        );
        out.textures_delta.clear();
        tick(&ctx, &mut e, vec![key(Key::ArrowRight, true, false, false)]);
        assert_eq!(e.undo.len(), 2);
    }
    #[test]
    fn nudging_multiple_selected_shapes_preserves_the_unselected_shape() {
        let ctx = egui::Context::default();
        let mut e = setup(&ctx);
        let a = e.doc.layers[0].frames[0][0].clone();
        let b = crate::vector::transform(&a, |p| p + Vec2::new(120., 0.));
        let c = crate::vector::transform(&a, |p| p + Vec2::new(240., 0.));
        e.doc.layers[0].frames[0] = vec![a, b, c.clone()].into();
        e.canvas.selected = vec![(0, 1), (0, 0)];
        tick(&ctx, &mut e, vec![key(Key::ArrowLeft, true, false, false)]);
        let marks = &e.doc.layers[0].frames[0];
        assert!(
            crate::vector::control_bounds(&marks[0])
                .center()
                .distance(Pos2::new(479., 270.))
                < 0.001
        );
        assert!(
            crate::vector::control_bounds(&marks[1])
                .center()
                .distance(Pos2::new(599., 270.))
                < 0.001
        );
        assert!(marks[2] == c);
        assert_eq!(e.undo.len(), 1);
    }
    #[test]
    fn arrows_in_shift_trace_do_not_modify_the_original_artwork() {
        let ctx = egui::Context::default();
        let mut e = setup(&ctx);
        let original = e.doc.layers[0].frames[0][0].clone();
        e.toggle_shift_trace();
        e.canvas.selected = vec![(0, 0)];
        tick(&ctx, &mut e, vec![key(Key::ArrowRight, true, false, false)]);
        assert!(e.doc.layers[0].frames[0][0] == original);
        assert!(e.undo.is_empty());
    }
}
