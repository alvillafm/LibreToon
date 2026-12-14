//! One gesture reference for the viewport and Preferences. No document traversal.
use crate::{Editor, canvas::Tool, i18n::tr};
use eframe::egui::{self, Color32, FontId, Rect, Vec2};

type Hint = (&'static str, &'static str);
const STORYBOARD_HINTS: &[Hint] = &[
    ("Tools → Storyboard", "Open the sketch editor"),
    ("Click panel preview", "Select a sketch panel"),
    (
        "Drag panel body",
        "Reorder or move a panel to another scene",
    ),
    ("Drag scene heading", "Reorder scenes and their panels"),
    (
        "Drag panel edges / Frames",
        "Trim the panel and ripple the following panels",
    ),
    ("Clone icon", "Duplicate a panel independently"),
    (
        "Panel notes",
        "Edit full notes without changing panel duration",
    ),
    ("Ctrl + wheel", "Zoom timeline around the cursor"),
    ("Audio menu", "Import sound or add an audio track"),
    (
        "Track speaker / lock",
        "Mute playback and export / protect clip editing",
    ),
    (
        "Record / Stop recording",
        "Capture a voice-over take from the playhead",
    ),
    (
        "Shift + wheel / scrollbar",
        "Navigate the shared panel and audio timeline",
    ),
    (
        "Drag sound clip / edges",
        "Move / trim clips on animatic audio tracks",
    ),
    (
        "Return to animation",
        "Restore animation without sketch artwork",
    ),
];
const CURVE_HINTS: &[Hint] = &[
    ("{cmd} + A / C / V", "Select all / copy / paste graph keys"),
    ("Delete / Backspace", "Delete selected graph keys"),
    ("F", "Fit graph keys"),
    ("Escape", "Clear graph selection or release focus"),
    (
        "Wheel / Shift+wheel / Ctrl+wheel",
        "Zoom both axes / time / values",
    ),
    ("Alt + drag empty graph", "Pan graph"),
    ("Shift + click key", "Select multiple property keys"),
    ("Drag keys", "Move selected property keys"),
    ("Bezier: drag white handle", "Adjust tangent slope"),
    ("Alt + drag handle", "Break tangent linkage"),
    ("Copy keys / Paste at playhead", "Reuse key animation"),
    ("Cycle", "Repeat this property's keys"),
];

pub(crate) fn gestures(tool: Tool) -> &'static [Hint] {
    match tool {
        Tool::Select => &[
            ("Click / drag", "Select or move artwork"),
            ("Shift + click", "Add or remove from selection"),
            ("Shift + drag", "Move along one axis"),
            ("Alt + drag object", "Duplicate and move"),
            ("Double-click a stroke", "Select connected strokes"),
            ("Double-click a symbol", "Edit symbol"),
            ("{cmd} + drag", "Start an area selection inside artwork"),
            (
                "Arrows / Shift + arrows",
                "Move selection by 1 / 10 document pixels",
            ),
        ],
        Tool::Object => &[
            ("Click / drag", "Select an object or local group"),
            ("Properties", "Group artwork or adjust its appearance"),
            (
                "Arrows / Shift + arrows",
                "Move selection by 1 / 10 document pixels",
            ),
            ("Shift + click", "Add or remove from selection"),
            ("Shift + drag", "Move along one axis"),
            ("Alt + drag object", "Duplicate and move"),
            ("Double-click a stroke", "Select connected strokes"),
            ("Double-click a symbol", "Edit symbol"),
        ],
        Tool::Transform => &[
            ("Drag object / handles", "Move / resize selection"),
            (
                "Arrows / Shift + arrows",
                "Move selection by 1 / 10 document pixels",
            ),
            ("Alt + drag object", "Duplicate and move"),
            ("Shift + drag object", "Move along one axis"),
            ("Shift + drag corner", "Keep proportions"),
            ("Shift + drag rotation handle", "Snap rotation to 15°"),
            ("Alt + drag handle", "Ignore snapping"),
            ("Drag pivot", "Move transformation origin"),
        ],
        Tool::Pen => &[
            ("Click / drag", "Create a corner / curve"),
            ("Shift + drag", "Snap new tangent to 45°"),
            ("Alt + click an anchor", "Convert anchor to a corner"),
            ("Alt + drag", "Edit one handle independently"),
            ("Alt + drag an anchor", "Create smooth tangents"),
            ("Click first anchor", "Close path"),
            ("Enter / double-click", "Finish path"),
            ("Esc", "Cancel path or current drag"),
            ("Delete / Backspace", "Delete selected anchors"),
        ],
        Tool::Node => &[
            ("Drag anchor / handle", "Edit curve"),
            ("Shift + click / drag box", "Select multiple anchors"),
            ("{cmd} + A", "Select all anchors on selected paths"),
            ("Alt + click an anchor", "Convert anchor to a corner"),
            ("Alt + drag", "Edit one handle independently"),
            ("Alt + drag an anchor", "Create smooth tangents"),
            (
                "Double-click a segment",
                "Insert anchor without changing the curve",
            ),
            ("Delete / Backspace", "Delete selected anchors"),
            ("Esc", "Cancel the current drag"),
        ],
        Tool::Brush | Tool::VectorBrush | Tool::Airbrush | Tool::SketchBrush => &[
            ("Drag", "Draw a stroke"),
            ("Properties", "Set width, smoothing and brush options"),
        ],
        Tool::FillBrush => &[("Drag", "Paint inside existing fills")],
        Tool::ShadeBrush | Tool::LightBrush => &[("Drag", "Shade or brighten existing fills")],
        Tool::Eraser => &[
            ("Drag", "Erase artwork"),
            ("Properties", "Choose eraser mode and size"),
        ],
        Tool::Bucket => &[
            ("Click", "Fill enclosed region"),
            ("Shift + click", "Recalculate an existing fill"),
            (
                "Properties",
                "Set gaps, linked fill and additional keyframes",
            ),
        ],
        Tool::Trim => &[
            ("Click", "Trim stroke segment"),
            ("Alt + click", "Remove fill region"),
        ],
        Tool::Width => &[
            ("Drag stroke / width handle", "Change local stroke width"),
            ("Esc", "Cancel the current drag"),
        ],
        Tool::Rectangle | Tool::Ellipse | Tool::Polygon | Tool::Line => &[
            ("Drag", "Draw shape"),
            ("Shift + drag", "Constrain proportions or angle"),
            ("Alt + drag", "Draw from center"),
            ("Shift + Alt + drag", "Draw proportionally from center"),
            ("{cmd} + drag", "Ignore snapping"),
            ("Properties", "Edit shape parameters"),
        ],
        Tool::Lasso => &[
            ("Drag", "Select an area"),
            ("Shift + drag", "Add to selection"),
        ],
        Tool::PolygonSelect => &[
            ("Click", "Add selection vertex"),
            ("Shift + click", "Add to selection"),
            ("Enter / double-click", "Finish polygon selection"),
            ("Esc", "Cancel polygon selection"),
        ],
        Tool::Wand => &[
            ("Click", "Select connected region"),
            ("Shift + click", "Add to selection"),
        ],
        Tool::Eyedropper => &[
            ("Click", "Sample color or style"),
            ("Properties", "Choose color or style sampling"),
        ],
        Tool::Text => &[
            ("Click / drag", "Create or edit text / text box"),
            ("Properties", "Set font and text formatting"),
        ],
        Tool::Pan => &[("Drag", "Pan canvas")],
        Tool::Zoom => &[
            ("Click", "Zoom at pointer"),
            ("Alt + click", "Reverse zoom direction"),
        ],
        Tool::RotateView => &[
            ("Drag", "Rotate canvas view"),
            ("Shift + drag", "Snap rotation to 15°"),
        ],
        Tool::Ruler => &[
            ("Drag from a ruler", "Create guide"),
            ("Drag guide", "Move guide"),
            ("Drag guide outside viewport", "Remove guide"),
        ],
        Tool::Symmetry => &[
            ("Properties", "Enable horizontal or vertical symmetry"),
            ("Brush / shape tools", "Draw with the enabled symmetry axes"),
        ],
        Tool::Mirror => &[(
            "Properties",
            "Flip selected artwork horizontally or vertically",
        )],
        Tool::Perspective => &[
            ("Drag vanishing point", "Move perspective point"),
            ("Drag horizon", "Move horizon and vanishing points"),
        ],
        Tool::Camera => &[
            ("Drag", "Edit selected camera using its active mode"),
            ("Properties", "Choose camera and move, rotate or zoom mode"),
        ],
        Tool::Bones => &[
            ("Drag bone", "Rotate bone or move IK target"),
            ("Shift + drag", "Move bone anchor"),
            ("Alt + drag", "Scale bone"),
            ("{cmd} + drag", "Stretch or squash bone"),
            ("{cmd} + Shift + drag", "Move bone pose"),
            ("Esc", "Cancel rig gesture"),
        ],
        Tool::Puppet => &[
            ("Click artwork", "Add puppet pin"),
            ("Drag pin", "Deform artwork"),
            ("Shift + drag", "Move pin anchor"),
            ("Esc", "Cancel rig gesture"),
        ],
        Tool::Mannequin => &[
            ("Right drag", "Orbit mannequin"),
            ("Drag joint / gizmo", "Pose mannequin"),
            ("Shift + drag gizmo", "Adjust rotation precisely"),
            ("{cmd} + drag gizmo", "Snap rotation to 15°"),
            ("Esc", "Cancel gizmo rotation"),
        ],
    }
}

pub(crate) const FIXED: &[(&str, &[Hint])] = &[
    (
        "Timeline selection",
        &[
            ("Shift + click frame", "Select a frame range"),
            ("Shift + click layer", "Select a layer range"),
            ("{cmd} + click layer", "Toggle layer selection"),
            (
                "Alt + drag control key",
                "Duplicate Character Rig controller keys",
            ),
        ],
    ),
    (
        "Bone modes and light masks",
        &[
            ("Create mode: drag", "Create bone"),
            ("Create mode: drag from tip", "Create child bone"),
            ("Weight mode: drag", "Paint bone weights"),
            ("Weight mode: {cmd} + drag", "Remove bone weights"),
            ("Weight mode: Shift + drag", "Smooth bone weights"),
            ("Light mask: drag", "Paint light mask"),
            ("Light mask: {cmd} + drag", "Remove from light mask"),
        ],
    ),
    (
        "Document and editing",
        &[
            (
                "Arrows / Shift + arrows",
                "Move selection by 1 / 10 document pixels",
            ),
            ("{cmd} + K", "Find a command…"),
            ("{cmd} + C / X / V", "Copy / Cut / Paste"),
            ("{cmd} + A", "Select all artwork or anchors (active tool)"),
            ("{cmd} + D", "Duplicate selection"),
            ("Delete", "Delete selection"),
            ("F8", "Convert selection to symbol"),
            ("X", "Swap fill and stroke colors"),
            ("D", "Reset fill and stroke colors"),
            ("Shift + W", "Width tool (when W is its default shortcut)"),
        ],
    ),
    (
        "Canvas and playback",
        &[
            ("Space + drag / middle drag", "Pan canvas"),
            ("Mouse wheel (Auto / Zoom mode)", "Zoom at pointer"),
            ("Scroll (Pan mode)", "Pan canvas"),
            ("Two-finger scroll", "Pan canvas"),
            ("Pinch / Ctrl + scroll", "Zoom at pointer"),
            ("Space (tap)", "Play / Pause"),
            (", / .", "Previous / next frame"),
            ("Esc", "Cancel current operation"),
        ],
    ),
    (
        "Exposure sheet (focused table)",
        &[
            ("Arrow keys", "Navigate layers and frames"),
            ("Insert", "Insert keyframe"),
            ("Shift + Insert", "Insert blank keyframe"),
            ("Delete", "Delete keyframe"),
        ],
    ),
    (
        "Other focused controls",
        &[
            ("Left / Right", "Adjust focused Character Rig slider"),
            ("Delete", "Delete selected animation clip or curve point"),
            ("Enter / Esc", "Confirm / cancel text field or dialog"),
        ],
    ),
];

pub(crate) fn matches_filter(text: &str, filter: &str) -> bool {
    let normalize = |value: &str| {
        value
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase()
    };
    normalize(text).contains(&normalize(filter))
}

pub(crate) fn key_label(key: &str) -> String {
    tr(key).replace(
        "{cmd}",
        if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        },
    )
}

fn helper_contrast(
    view: crate::canvas::View,
    stage_size: Vec2,
    screen: egui::Pos2,
) -> (Color32, Color32) {
    let over_stage = Rect::from_min_size(egui::Pos2::ZERO, stage_size).contains(view.world(screen));
    if over_stage {
        (Color32::from_gray(55), Color32::from_white_alpha(190))
    } else {
        (Color32::from_gray(205), Color32::from_black_alpha(210))
    }
}

impl Editor {
    fn helper_gestures(&self) -> &'static [Hint] {
        match self.tool {
            Tool::Bones if self.rigging.paint => &[
                ("Drag", "Paint bone weights"),
                ("{cmd} + drag", "Remove bone weights"),
                ("Shift + drag", "Smooth bone weights"),
            ],
            Tool::Bones if self.rigging.create => &[
                ("Drag", "Create bone"),
                ("Drag from bone tip", "Create child bone"),
                ("Esc", "Cancel rig gesture"),
            ],
            Tool::Bones if self.rigging.reanchor => &[
                ("Drag bone", "Move bone anchor"),
                ("Esc", "Cancel rig gesture"),
            ],
            Tool::Puppet if self.rigging.reanchor => &[
                ("Drag pin", "Move pin anchor"),
                ("Esc", "Cancel rig gesture"),
            ],
            Tool::Trim if self.vector_trim.remove_fill => &[("Click", "Remove fill region")],
            Tool::Brush if self.doc.layers[self.layer].options.light_mask => &[
                ("Drag", "Paint light mask"),
                ("{cmd} + drag", "Remove from light mask"),
            ],
            _ => gestures(self.tool),
        }
    }

    // Paint-only overlay: never allocates space or a response over the drawing area.
    pub(crate) fn command_helper_ui(&self, ui: &egui::Ui, area: Rect, view: crate::canvas::View) {
        if !self.studio.command_helper || area.width() < 32. || area.height() < 32. {
            return;
        }
        let p = ui.painter().with_clip_rect(area);
        let font = FontId::proportional(10.);
        let width = (area.width() - 20.).clamp(1., 300.);
        let shortcut = crate::studio::TOOLS
            .iter()
            .position(|t| *t == self.tool)
            .and_then(|i| self.studio.prefs.bindings.get(i))
            .map(crate::studio::Binding::label)
            .unwrap_or_default();
        let mut lines = vec![format!("{}  {}", self.tool.name(), shortcut)];
        if self.storyboard_active() {
            lines.push("Storyboard · sketches stay separate from animation".into());
            lines.push(
                tr("Click panel · select | Drag body · reorder | Drag edges · ripple trim").into(),
            );
            lines.push(tr("Ctrl+wheel · zoom timeline | Panel notes · full editor | Audio · import / add track").into());
        }

        let actions: &[crate::shortcuts::Action] = match self.tool {
            Tool::Node => &[
                crate::shortcuts::Action::NodeConnect,
                crate::shortcuts::Action::NodeOpen,
                crate::shortcuts::Action::SimplifyPath,
            ],
            Tool::Select | Tool::Object | Tool::Transform => &[
                crate::shortcuts::Action::GroupSelection,
                crate::shortcuts::Action::UngroupSelection,
            ],
            _ => &[],
        };
        for action in actions {
            let key = self.action_hint(*action);
            if key != "—" && self.action_unavailable(*action).is_none() {
                lines.push(format!("{} · {}", key, tr(action.name())));
            }
        }
        lines.extend(
            self.helper_gestures()
                .iter()
                .filter(|(key, _)| !matches!(*key, "Properties" | "Brush / shape tools"))
                .map(|(key, action)| format!("{} · {}", key_label(key), tr(action))),
        );
        lines.push(format!(
            "{} · {}",
            key_label("Space + drag / middle drag"),
            tr("Pan canvas")
        ));
        let mut galleys = Vec::new();
        let mut height = 0.;
        let max_height = (area.height() - 20.).clamp(1., 190.);
        for line in lines {
            let galley = p.layout(line, font.clone(), Color32::WHITE, width);
            let h = galley.size().y.max(12.);
            if height + h > max_height - 12. {
                galleys.push(p.layout("…".into(), font.clone(), Color32::WHITE, width));
                height += 12.;
                break;
            }
            height += h;
            galleys.push(galley);
        }
        let mut y = area.bottom() - 10. - height;
        let mut shapes = Vec::new();
        for galley in galleys {
            let at = egui::pos2(area.right() - 10. - galley.size().x, y);
            y += galley.size().y.max(12.);
            shapes.push(egui::epaint::ClippedShape::new(
                area,
                egui::epaint::TextShape::new(at, galley, Color32::WHITE),
            ));
        }
        // Only tessellate the handful of helper glyphs. Color individual vertices so
        // a line crossing the stage edge changes contrast there, not at its center.
        // No framebuffer readback or scene rendering is needed.
        for primitive in ui.ctx().tessellate(shapes, ui.ctx().pixels_per_point()) {
            let egui::epaint::Primitive::Mesh(mut mesh) = primitive.primitive else {
                continue;
            };
            let mut halo = mesh.clone();
            for (vertex, edge) in mesh.vertices.iter_mut().zip(&mut halo.vertices) {
                let (ink, outline) = helper_contrast(
                    view,
                    Vec2::new(self.doc.width as f32, self.doc.height as f32),
                    vertex.pos,
                );
                let alpha = f32::from(vertex.color.a()) / 255.;
                vertex.color = ink.gamma_multiply(alpha);
                edge.color = outline.gamma_multiply(alpha);
            }
            let p = p.with_clip_rect(primitive.clip_rect);
            for offset in [
                egui::vec2(-0.5, 0.),
                egui::vec2(0.5, 0.),
                egui::vec2(0., -0.5),
                egui::vec2(0., 0.5),
            ] {
                let mut edge = halo.clone();
                for vertex in &mut edge.vertices {
                    vertex.pos += offset;
                }
                p.add(egui::Shape::mesh(edge));
            }
            p.add(egui::Shape::mesh(mesh));
        }
    }

    pub(crate) fn fixed_shortcuts_ui(&self, ui: &mut egui::Ui, filter: &str) {
        ui.separator();
        ui.strong(tr("Context commands (fixed gestures)"));
        ui.small(tr("These commands depend on the active tool or focused control. Tool and action bindings above can be reassigned."));
        if let Some(alias) = crate::shortcuts::redo_alias(&self.studio.prefs)
            && matches_filter(
                &format!("{} {}", alias.label(), tr("Redo alternative")),
                filter,
            )
        {
            ui.label(format!("{} · {}", alias.label(), tr("Redo alternative")));
        }
        for (heading, hints) in FIXED
            .iter()
            .copied()
            .chain([
                ("Storyboard", STORYBOARD_HINTS),
                ("Property Curves", CURVE_HINTS),
            ])
            .chain(
                crate::studio::TOOLS
                    .iter()
                    .map(|t| (t.name(), gestures(*t))),
            )
        {
            let matching: Vec<_> = hints
                .iter()
                .filter(|(key, action)| {
                    matches_filter(
                        &format!("{} {} {}", tr(heading), key_label(key), tr(action)),
                        filter,
                    )
                })
                .collect();
            if matching.is_empty() {
                continue;
            }
            egui::CollapsingHeader::new(tr(heading))
                .id_salt(("gesture-reference", heading))
                .open(if filter.is_empty() { None } else { Some(true) })
                .show(ui, |ui| {
                    for (key, action) in matching {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(key_label(key)).monospace());
                            ui.label(tr(action));
                        });
                    }
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_search_ignores_spacing_and_case() {
        assert!(matches_filter("Ctrl + D · Duplicate selection", "ctrl+d"));
        assert!(matches_filter("Select a frame range", "FRAME RANGE"));
        assert!(!matches_filter("Ctrl + D", "Alt+D"));
    }
    #[test]
    fn every_tool_has_a_gesture_reference() {
        for tool in crate::studio::TOOLS {
            assert!(!gestures(*tool).is_empty(), "{}", tool.name());
        }
        assert!(
            FIXED
                .iter()
                .any(|(_, rows)| rows.iter().any(|(key, _)| *key == "{cmd} + D"))
        );
    }
    #[test]
    fn contrast_follows_stage_when_panning_zooming_and_rotating() {
        let size = Vec2::new(960., 540.);
        for angle in [0., 0.8, 2.] {
            let view = crate::canvas::View {
                center: egui::pos2(650., 300.),
                scale: 1.7,
                angle,
                stage_center: egui::pos2(480., 270.),
            };
            let (dark, light) = helper_contrast(view, size, view.screen(egui::pos2(400., 200.)));
            assert!(dark.r() < light.r());
            let (light, dark) = helper_contrast(view, size, view.screen(egui::pos2(-50., -60.)));
            assert!(light.r() > dark.r());
        }
    }
    #[test]
    fn helper_tracks_modes_without_mutating_artwork() {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx);
        let mut e = Editor::new(&cc);
        e.tool = Tool::Bones;
        e.rigging.create = true;
        assert_eq!(e.helper_gestures()[0].1, "Create bone");
        e.rigging.paint = true;
        assert_eq!(e.helper_gestures()[0].1, "Paint bone weights");
        e.rigging.paint = false;
        e.rigging.create = false;
        e.rigging.reanchor = true;
        assert_eq!(e.helper_gestures()[0].1, "Move bone anchor");
        e.tool = Tool::Trim;
        e.vector_trim.remove_fill = true;
        assert_eq!(e.helper_gestures()[0].1, "Remove fill region");
    }
    #[test]
    fn toggling_overlay_preserves_viewport_layout_and_stage_transform() {
        let ctx = egui::Context::default();
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = crate::Document::default();
        e.tool = Tool::Brush;
        for (zoom, pan, angle) in [(1., Vec2::ZERO, 0.), (3., Vec2::new(70., -40.), 0.6)] {
            e.canvas.zoom = zoom;
            e.canvas.pan = pan;
            e.canvas.angle = angle;
            let mut reference = None;
            for enabled in [false, true, false] {
                e.studio.command_helper = enabled;
                let mut rect = Rect::NOTHING;
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(1000., 700.),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        e.canvas_ui(ui);
                        rect = ui.min_rect();
                    },
                );
                let stage = out
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Path(path)
                            if path.fill == Color32::WHITE && path.points.len() == 4 =>
                        {
                            Some(path.points.clone())
                        }
                        _ => None,
                    })
                    .expect("white stage polygon");
                if let Some((old_rect, old_stage)) = &reference {
                    assert_eq!(&rect, old_rect);
                    assert_eq!(&stage, old_stage);
                } else {
                    reference = Some((rect, stage));
                }
                out.textures_delta.clear();
                assert_eq!(e.canvas.zoom, zoom);
                assert_eq!(e.canvas.pan, pan);
                assert_eq!(e.canvas.angle, angle);
            }
        }
        assert!(e.undo.is_empty());
    }
    #[test]
    fn overlay_does_not_intercept_canvas_strokes() {
        let ctx = egui::Context::default();
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = crate::Document::default();
        e.tool = Tool::Brush;
        e.studio.command_helper = true;
        let point = egui::pos2(900., 670.);
        for (down, at) in [
            (None, point),
            (Some(true), point),
            (None, point - Vec2::new(60., 0.)),
            (Some(false), point - Vec2::new(60., 0.)),
        ] {
            let mut events = vec![egui::Event::PointerMoved(at)];
            if let Some(pressed) = down {
                events.push(egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1000., 700.),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    e.canvas_ui(ui);
                },
            );
            out.textures_delta.clear();
        }
        assert!(!e.doc.layers[0].frames[0].is_empty());
        assert!(e.draft.is_none());
        assert_eq!(e.undo.len(), 1);
    }
    #[test]
    #[ignore = "headless command helper visual QA"]
    fn command_helper_visual_qa() {
        crate::manual_visuals::screenshot_setup(
            crate::Document::default(),
            0,
            Tool::Pen,
            false,
            std::path::Path::new("target/qa/command-helper.png"),
            |_, e| {
                e.studio.command_helper = true;
            },
        );
        crate::manual_visuals::screenshot_setup(
            crate::Document::default(),
            0,
            Tool::Pen,
            false,
            std::path::Path::new("target/qa/command-helper-on-white.png"),
            |_, e| {
                e.studio.command_helper = true;
                e.canvas.zoom = 3.;
            },
        );
    }
}
