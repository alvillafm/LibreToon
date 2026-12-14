//! Shared UI policies. No project data is copied or changed by layout decisions.
use crate::{
    Editor,
    canvas::Tool,
    i18n::tr,
    shortcuts::Action,
    studio::{Binding, TOOLS},
};
use eframe::egui;

pub(crate) fn sidebar_width(width: f32) -> f32 {
    (width * 0.27).clamp(245., 370.)
}
pub(crate) fn timeline_height(available: f32, storyboard: bool) -> f32 {
    let preferred: f32 = if storyboard { 340. } else { 260. };
    preferred.min((available - 275.).max(150.))
}

impl Editor {
    pub(crate) fn storyboard_export_buttons(&mut self, ui: &mut egui::Ui) {
        use crate::design::{Icon, button};
        let enabled = self.storyboard.recording.is_none() && self.studio.export_job.is_none();
        let count = self
            .doc
            .extras
            .storyboard
            .as_ref()
            .map_or(0, |d| d.panels.len());
        let frames = self.doc.layers[0].frames.len();
        let tracks = crate::media::audible_tracks(&self.doc.extras.media.tracks).count();
        let video_hint = format!(
            "{} · {} fr · {:.2} s · {} FPS · {} {}",
            tr("Export the animatic with audio"),
            frames,
            frames as f32 / self.doc.fps.max(1) as f32,
            self.doc.fps,
            tracks,
            tr("enabled audio tracks")
        );
        let pdf_hint = format!(
            "{} · {} {}",
            tr("Export all panels, durations and notes as a PDF"),
            count,
            tr("panels")
        );

        if button(
            ui,
            Icon::Export,
            "Export Animatic Video",
            &video_hint,
            false,
            enabled,
        )
        .clicked()
        {
            self.open_export(false);
        }
        if button(
            ui,
            Icon::Pdf,
            "Export Storyboard PDF",
            &pdf_hint,
            false,
            enabled,
        )
        .clicked()
        {
            self.export_storyboard_pdf(ui.ctx());
        }
    }
    pub(crate) fn storyboard_audio_buttons(&mut self, ui: &mut egui::Ui) {
        use crate::design::{Icon, button};
        if button(
            ui,
            Icon::Audio,
            "Import audio",
            "Import audio clips at the playhead; uses an empty unlocked track or creates one",
            false,
            self.storyboard.recording.is_none(),
        )
        .clicked()
        {
            self.import_media(ui.ctx());
        }
        if button(
            ui,
            Icon::LayerAdd,
            "Audio track",
            "Add an empty audio track",
            false,
            self.doc.extras.media.tracks.len() < 100 && self.storyboard.recording.is_none(),
        )
        .clicked()
        {
            self.add_storyboard_audio_track();
        }
    }
    pub(crate) fn tool_hint(&self, tool: Tool) -> String {
        let binding = TOOLS
            .iter()
            .position(|t| *t == tool)
            .and_then(|i| self.studio.prefs.bindings.get(i))
            .map(Binding::label)
            .unwrap_or_default();
        if binding.is_empty() {
            tr(tool.name()).into()
        } else {
            format!("{} · {binding}", tr(tool.name()))
        }
    }
    pub(crate) fn shortcut_conflict_name(&self, index: usize, binding: &Binding) -> Option<String> {
        self.studio
            .prefs
            .bindings
            .iter()
            .chain(&self.studio.prefs.actions)
            .enumerate()
            .find(|(i, b)| *i != index && b.same_chord(binding))
            .map(|(i, _)| {
                tr(if i < TOOLS.len() {
                    TOOLS[i].name()
                } else {
                    crate::shortcuts::ACTIONS[i - TOOLS.len()].name()
                })
                .to_owned()
            })
    }
    /// Called only after conflict confirmation, or when there is no conflict.
    pub(crate) fn assign_shortcut(&mut self, index: usize, binding: Binding) {
        for (i, previous) in self
            .studio
            .prefs
            .bindings
            .iter_mut()
            .chain(&mut self.studio.prefs.actions)
            .enumerate()
        {
            if i != index && previous.same_chord(&binding) {
                previous.key.clear();
            }
        }
        if index < TOOLS.len() {
            self.studio.prefs.bindings[index] = binding;
        } else {
            self.studio.prefs.actions[index - TOOLS.len()] = binding;
        }
    }
    pub(crate) fn action_unavailable(&self, action: Action) -> Option<&'static str> {
        if matches!(
            action,
            Action::NewProject | Action::OpenProject | Action::ResetLayout
        ) {
            return None;
        }
        if self.hub.home {
            return Some("Open a project first");
        }
        if action == Action::Undo && !self.can_undo() {
            return Some("Nothing to undo");
        }
        if action == Action::Redo && !self.can_redo() {
            return Some("Nothing to redo");
        }
        if matches!(
            action,
            Action::Front | Action::Forward | Action::Backward | Action::Back | Action::CreateClip
        ) && !self.canvas.selected.iter().any(|&(l, m)| {
            self.doc.layers.get(l).is_some_and(|layer| {
                !layer.options.locked && layer.frames[self.frame].get(m).is_some()
            })
        }) {
            return Some("Select unlocked artwork first");
        }
        if action == Action::CameraKey
            && crate::depth::camera(&self.doc, self.frame).is_none()
            && self.feature.selected_camera.is_none()
        {
            return Some("Add or select a camera first");
        }
        if matches!(
            action,
            Action::KeyAdd
                | Action::BlankKey
                | Action::ExtendExposure
                | Action::ShortenExposure
                | Action::DeleteKey
        ) && !crate::frame_workflow::editable(&self.doc.layers[self.layer])
        {
            return Some("Select an editable drawing layer first");
        }
        if matches!(action, Action::GroupSelection | Action::UngroupSelection)
            && !self.local_group_available(action == Action::UngroupSelection)
        {
            return Some("Select whole unlocked objects on one layer first");
        }
        if matches!(
            action,
            Action::NodeCorner
                | Action::NodeSmooth
                | Action::NodeSymmetric
                | Action::NodeAutomatic
                | Action::NodeConnect
                | Action::NodeMerge
                | Action::NodeOpen
                | Action::NodeStraight
                | Action::NodeCurve
                | Action::SimplifyPath
                | Action::SeparateFillStroke
        ) {
            if self.tool != Tool::Node {
                return Some("Select the Nodes tool first");
            }
            if self.playing
                || self.doc.layers[self.layer].options.locked
                || self.node_preview_active()
            {
                return Some("Stop playback and finish the active preview on an unlocked layer");
            }
            let count = self.canvas.node_selection_count();
            if matches!(action, Action::NodeConnect | Action::NodeMerge) && count != 2 {
                return Some("Select two endpoints first");
            }
            if action == Action::NodeOpen && count != 1 {
                return Some("Select one anchor first");
            }
            if matches!(action, Action::NodeStraight | Action::NodeCurve) && count < 2 {
                return Some("Select both segment endpoints first");
            }
            if matches!(
                action,
                Action::NodeCorner
                    | Action::NodeSmooth
                    | Action::NodeSymmetric
                    | Action::NodeAutomatic
            ) && count == 0
            {
                return Some("Select anchors first");
            }
            if matches!(action, Action::SimplifyPath | Action::SeparateFillStroke)
                && self.canvas.selected.is_empty()
            {
                return Some("Select a path first");
            }
        }
        if matches!(action, Action::PreviousScene | Action::NextScene) {
            if self.storyboard_active() {
                return Some("Return to animation first");
            }
            if self.playing {
                return Some("Stop playback first");
            }
            let i = self.doc.extras.active_scene;
            if (action == Action::PreviousScene && i == 0)
                || (action == Action::NextScene && i + 1 >= self.doc.extras.scenes.len())
            {
                return Some("No adjacent scene");
            }
        }
        if matches!(action, Action::PreviousPanel | Action::NextPanel) {
            if !self.storyboard_active() {
                return Some("Open Storyboard first");
            }
            if self.playing || self.storyboard.recording.is_some() {
                return Some("Stop playback or recording first");
            }
            let Some(data) = self.doc.extras.storyboard.as_ref() else {
                return Some("Open Storyboard first");
            };
            let i = data.panel_at(self.frame).map_or(0, |p| p.0);
            if (action == Action::PreviousPanel && i == 0)
                || (action == Action::NextPanel && i + 1 >= data.panels.len())
            {
                return Some("No adjacent storyboard panel");
            }
        }
        if self.storyboard.recording.is_some()
            && matches!(
                action,
                Action::ExportVideo
                    | Action::ExportAnimatic
                    | Action::ExportStoryboardPdf
                    | Action::AddStoryboardPanel
                    | Action::CloneStoryboardPanel
                    | Action::AddStoryboardAudio
                    | Action::PlayAnimatic
            )
        {
            return Some("Stop recording before changing animatic structure or exporting");
        }
        if action == Action::RecordStoryboardVoice
            && self
                .storyboard
                .recording
                .as_ref()
                .is_some_and(|r| r.stopping)
        {
            return Some("Finishing recording");
        }
        if matches!(
            action,
            Action::ExportVideo | Action::ExportAnimatic | Action::ExportStoryboardPdf
        ) && self.studio.export_job.is_some()
        {
            return Some("An export is already running");
        }
        if matches!(
            action,
            Action::ExportAnimatic
                | Action::ExportStoryboardPdf
                | Action::PlayAnimatic
                | Action::AddStoryboardPanel
                | Action::CloneStoryboardPanel
                | Action::AddStoryboardAudio
                | Action::RecordStoryboardVoice
                | Action::StoryboardNotes
                | Action::FitAnimatic
        ) && !self.storyboard_active()
        {
            return Some("Open Storyboard first");
        }
        if self.storyboard_active()
            && matches!(
                action,
                Action::Scenes
                    | Action::KeyAdd
                    | Action::BlankKey
                    | Action::ExtendExposure
                    | Action::ShortenExposure
                    | Action::DeleteKey
            )
        {
            return Some("Return to animation first");
        }
        None
    }
    pub(crate) fn reset_workspace_layout(&mut self, ctx: &egui::Context) {
        let scope = ctx
            .data(|d| d.get_temp::<egui::Id>(egui::Id::unique("workspace-scope")))
            .unwrap_or(egui::Id::NULL);
        ctx.data_mut(|data| {
            let mut scopes = data
                .get_temp::<Vec<egui::Id>>(egui::Id::unique("workspace-scopes"))
                .unwrap_or_default();
            if !scopes.contains(&scope) {
                scopes.push(scope);
            }
            for scope in scopes {
                for name in [
                    "properties",
                    "timeline",
                    "character-view-timeline",
                    "storyboard-timeline-v2",
                    "layer-objects",
                    "properties-storyboard",
                    "properties-rigging",
                    "timeline-rigging",
                    "layer-objects-storyboard",
                    "layer-objects-rigging",
                ] {
                    data.remove::<egui::containers::panel::PanelState>(scope.with(name));
                }
            }
            for mode in 0..3usize {
                data.remove::<bool>(egui::Id::unique("active-workspace-layout").with(mode));
            }
        });
        ctx.memory_mut(|m| m.reset_areas());
        self.studio.prefs.sidebar_hidden = false;
        self.studio.layer_objects_open = false;
        self.canvas.fit();
        self.status = tr("Workspace layout restored").into();
    }
    pub(crate) fn inspector_context_ui(&mut self, ui: &mut egui::Ui) {
        if self.doc.layers[self.layer].options.light.is_some() || self.adjustment_active() {
            return;
        }
        let selection_tool = matches!(
            self.tool,
            Tool::Select
                | Tool::Object
                | Tool::Transform
                | Tool::Node
                | Tool::Lasso
                | Tool::PolygonSelect
                | Tool::Wand
                | Tool::Width
        );
        let text = if selection_tool && !self.canvas.selected.is_empty() {
            format!(
                "{} · {}",
                tr("Selected objects"),
                self.canvas.selected.len()
            )
        } else {
            format!("{} · {}", tr("Tool settings"), tr(self.tool.name()))
        };
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(18.), egui::Sense::hover());
            crate::design::draw(ui.painter(), r, self.tool.icon(), crate::themes::accent());
            ui.label(egui::RichText::new(text).strong());
        });
        if self.creation_style_scope() {
            ui.small(tr("Paint style controls affect new artwork. Use Apply style to selection for existing artwork."));
        }
        if self.tool == Tool::Object {
            ui.small(tr("Select whole objects. Use Selection for fragments."));
        } else if self.tool == Tool::Select {
            ui.small(tr(
                "Drag to select fragments. Use Object selection for whole shapes.",
            ));
        }
        if let Some(id) = self.doc.layers[self.layer].options.mask_id {
            ui.colored_label(crate::themes::accent(), tr("Editing mask drawing"));
            if let Some(target) = self
                .doc
                .layers
                .iter()
                .position(|l| l.options.masked_by == Some(id))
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
        }
        ui.separator();
    }
    pub(crate) fn export_result_ui(&mut self, ctx: &egui::Context) {
        let Some(result) = self.studio.export_result.clone() else {
            return;
        };
        let mut open = true;
        egui::Window::new(tr(if result.is_ok() {
            "Export complete"
        } else {
            "Export could not finish"
        }))
        .id(egui::Id::unique("export-result"))
        .open(&mut open)
        .collapsible(false)
        .default_width(420.)
        .show(ctx, |ui| match &result {
            Ok(path) => {
                ui.label(tr(if path.is_file() {
                    "Saved file"
                } else {
                    "Output location"
                }));
                if self.studio.export_outputs.len() > 1 {
                    ui.collapsing(tr("Exported destinations"), |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(120.)
                            .show(ui, |ui| {
                                for p in &self.studio.export_outputs {
                                    ui.add(
                                        egui::Label::new(p.display().to_string())
                                            .wrap()
                                            .selectable(true),
                                    );
                                }
                            });
                    });
                }
                ui.add(
                    egui::Label::new(path.display().to_string())
                        .wrap()
                        .selectable(true),
                );
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(path.is_file(), egui::Button::new(tr("Open file")))
                        .clicked()
                        && let Err(error) = open_output(path, false)
                    {
                        self.status = error.to_string();
                    }
                    if ui.button(tr("Open folder")).clicked()
                        && let Err(error) = open_output(path, true)
                    {
                        self.status = error.to_string();
                    }
                    if ui.button(tr("Copy path")).clicked() {
                        ctx.copy_text(path.display().to_string());
                    }
                });
            }
            Err(error) => {
                egui::ScrollArea::vertical()
                    .max_height(180.)
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(error).wrap().selectable(true));
                    });
                ui.horizontal(|ui| {
                    if ui.button(tr("Copy details")).clicked() {
                        ctx.copy_text(error.clone());
                    }
                    if ui.button(tr("Export settings")).clicked() {
                        self.open_export(false);
                    }
                });
            }
        });
        if !open {
            self.studio.export_result = None;
        }
    }
}

fn open_output(path: &std::path::Path, folder: bool) -> std::io::Result<()> {
    let target = if folder {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    let mut command = if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        std::process::Command::new(std::path::PathBuf::from(root).join("explorer.exe"))
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("/usr/bin/open")
    } else {
        std::process::Command::new("xdg-open")
    };
    let mut child = command.arg(target).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Color32, Pos2, Rect, Vec2};
    fn editor(ctx: &egui::Context) -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.studio.prefs = Default::default();
        e.studio.prefs.saving.enabled = false;
        e.hub.tabs.clear();
        e.hub.active = None;
        e.recovery = std::env::temp_dir().join(format!(
            "ux-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        e.add_document(crate::fresh_document(), None);
        e.hub.home = false;
        e
    }
    fn tick(e: &mut Editor, ctx: &egui::Context, size: Vec2, events: Vec<egui::Event>) -> Rect {
        let mut canvas = Rect::NOTHING;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| {
                e.workspace(ui);
                egui::CentralPanel::default().show(ui, |ui| {
                    canvas = ui.available_rect_before_wrap();
                    e.canvas_ui(ui);
                });
            },
        );
        out.textures_delta.clear();
        canvas
    }
    #[test]
    fn conflict_probe_preserves_bindings_until_explicit_replacement() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let brush = TOOLS.iter().position(|t| *t == Tool::Brush).unwrap();
        let selection = TOOLS.iter().position(|t| *t == Tool::Select).unwrap();
        let before = serde_json::to_vec(&e.studio.prefs).unwrap();
        let binding = Binding::new("V");
        assert!(e.shortcut_conflict_name(brush, &binding).is_some());
        assert_eq!(before, serde_json::to_vec(&e.studio.prefs).unwrap());
        e.assign_shortcut(brush, binding);
        assert_eq!(e.studio.prefs.bindings[brush].key, "V");
        assert!(e.studio.prefs.bindings[selection].key.is_empty());
    }
    #[test]
    fn manager_recovers_hidden_panel_and_storyboard_actions_explain_context() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.studio.prefs.sidebar_hidden = true;
        e.perform_action(Action::AnimationManager, &ctx);
        assert!(!e.studio.prefs.sidebar_hidden && e.clips.open);
        assert!(e.action_unavailable(Action::ExportAnimatic).is_some());
        e.enter_storyboard();
        assert!(e.action_unavailable(Action::ExportAnimatic).is_none());
        assert!(e.action_unavailable(Action::KeyAdd).is_some());
    }
    #[test]
    fn compact_layout_recovers_canvas_without_modifying_document() {
        for size in [
            Vec2::new(1366., 768.),
            Vec2::new(910.7, 512.),
            Vec2::new(853.3, 480.),
        ] {
            for storyboard in [false, true] {
                let ctx = egui::Context::default();
                let mut e = editor(&ctx);
                if storyboard {
                    e.enter_storyboard();
                }
                let before = serde_json::to_vec(&e.doc).unwrap();
                let mut canvas = Rect::NOTHING;
                for _ in 0..4 {
                    canvas = tick(&mut e, &ctx, size, vec![]);
                }
                assert!(
                    canvas.height() >= 165.,
                    "{size:?} storyboard={storyboard}: {canvas:?}"
                );
                assert!(canvas.width() >= 400., "{canvas:?}");
                if !storyboard {
                    let play = ctx
                        .data(|d| d.get_temp::<Rect>(egui::Id::unique("test-timeline-play")))
                        .unwrap();
                    assert!(
                        play.top() >= canvas.bottom() - 1.,
                        "transport overlaps canvas: {play:?}, {canvas:?}"
                    );
                    assert!(play.bottom() <= size.y, "transport is clipped: {play:?}");
                }
                assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
            }
        }
    }
    #[test]
    fn opening_fill_picker_preserves_transparency() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.tool = Tool::Rectangle;
        e.fill_color = Color32::from_rgba_unmultiplied(100, 50, 180, 73);
        let before = e.fill_color;
        let size = Vec2::new(1600., 1400.);
        for _ in 0..3 {
            tick(&mut e, &ctx, size, vec![]);
        }
        let rect = ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::unique("test-fill-picker")))
            .unwrap();
        assert!(
            rect.bottom() < size.y,
            "picker must be reachable for this test: {rect:?}"
        );
        let p = rect.center();
        for pressed in [true, false] {
            tick(
                &mut e,
                &ctx,
                size,
                vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert_eq!(before, e.fill_color);
    }
    #[test]
    fn export_failure_is_persistent_and_identical_failures_are_reported_again() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        for _ in 0..2 {
            let (send, recv) = std::sync::mpsc::channel();
            e.studio.export_job = Some(recv);
            send.send(Err("Cannot write output".into())).unwrap();
            let mut out = ctx.run_ui(Default::default(), |_| {
                e.export_ui(&ctx);
            });
            out.textures_delta.clear();
            assert!(
                matches!(&e.studio.export_result,Some(Err(error)) if error=="Cannot write output")
            );
            let mut out = ctx.run_ui(
                egui::RawInput {
                    time: Some(1000.),
                    ..Default::default()
                },
                |_| {
                    e.export_result_ui(&ctx);
                },
            );
            out.textures_delta.clear();
            assert!(e.studio.export_result.is_some());
            e.studio.export_result = None;
        }
    }
    #[test]
    fn command_search_arrow_navigation_and_enter_use_the_highlighted_result() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.studio.command_search = Some("storyboard".into());
        let tick = |e: &mut Editor, key: Option<egui::Key>| {
            let events = key
                .map(|key| egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                })
                .into_iter()
                .collect();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1366., 768.))),
                    events,
                    ..Default::default()
                },
                |_| {
                    e.command_search_ui(&ctx);
                },
            );
            out.textures_delta.clear();
        };
        tick(&mut e, None);
        tick(&mut e, None);
        tick(&mut e, Some(egui::Key::ArrowDown));
        assert_eq!(e.studio.command_cursor, 1);
        tick(&mut e, Some(egui::Key::Enter));
        assert!(
            e.storyboard.overlay,
            "the second matching action is Show storyboard draft"
        );
        assert!(e.studio.command_search.is_none());
    }

    #[test]
    fn recent_colors_are_bounded_shared_and_preserve_alpha_without_changing_artwork() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let before = serde_json::to_vec(&e.doc).unwrap();
        let translucent = Color32::from_rgba_unmultiplied(120, 80, 210, 75).to_array();
        for n in 0..40 {
            e.remember_recent_color([n, 10, 20, 255]);
        }
        e.remember_recent_color(translucent);
        e.remember_recent_color(translucent);
        e.remember_recent_color([0, 0, 0, 0]);
        assert_eq!(e.studio.prefs.recent_colors.len(), 32);
        assert_eq!(e.studio.prefs.recent_colors[0], translucent);
        assert_eq!(
            e.studio
                .prefs
                .recent_colors
                .iter()
                .filter(|c| **c == translucent)
                .count(),
            1
        );
        let restored: crate::studio::Preferences =
            serde_json::from_slice(&serde_json::to_vec(&e.studio.prefs).unwrap()).unwrap();
        assert_eq!(restored.recent_colors[0], translucent);
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
        e.add_document(crate::fresh_document(), None);
        assert_eq!(e.studio.prefs.recent_colors[0], translucent);
    }
    #[test]
    fn picker_drag_records_only_the_final_choice() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        for (pressed, color) in [(true, Color32::RED), (false, Color32::BLUE)] {
            let events = vec![egui::Event::PointerButton {
                pos: Pos2::new(10., 10.),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }];
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |_| {
                    e.apply_picker_color(color, true);
                    e.recent_colors_tick(&ctx);
                },
            );
            out.textures_delta.clear();
            if pressed {
                assert!(e.studio.prefs.recent_colors.is_empty());
            }
        }
        assert_eq!(e.studio.prefs.recent_colors, vec![Color32::BLUE.to_array()]);
    }
    #[test]
    fn library_search_finds_collapsed_contents_filters_types_and_cancels_internal_drops() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.doc = crate::examples::project(":builtin-pip-rig")
            .unwrap()
            .unwrap();
        let symbol = &mut e.doc.extras.symbols[0];
        symbol.name = "Hidden LEFT Arm".into();
        symbol.library_folder = Some(99);
        let id = symbol.id;
        e.doc.extras.library.folders.push(crate::library::Folder {
            id: 99,
            name: "Closed".into(),
            parent: None,
            color: [50, 90, 120, 255],
            collapsed: true,
        });
        let before = serde_json::to_vec(&e.doc).unwrap();
        assert!(
            crate::library::filtered_rows(&e, "hidden left arm", 1)
                == vec![(crate::library::Asset::Symbol(id), 0)]
        );
        assert!(crate::library::filtered_rows(&e, "hidden left arm", 2).is_empty());
        e.assets.query = "hidden left arm".into();
        for pressed in [true, false] {
            if !pressed {
                e.assets.drag = Some(crate::library::Asset::Symbol(id));
            }
            let events = vec![
                egui::Event::PointerMoved(Pos2::new(20., 200.)),
                egui::Event::PointerButton {
                    pos: Pos2::new(20., 200.),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ];
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(500., 700.))),
                    events,
                    ..Default::default()
                },
                |ui| e.asset_library_ui(ui),
            );
            out.textures_delta.clear();
        }
        assert!(e.assets.drag.is_none());
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
    }
    #[test]
    fn distinct_tool_concepts_have_distinct_icon_geometry() {
        use crate::design::Icon;
        let draw = |icon| {
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(Default::default(), |ui| {
                crate::design::draw(
                    ui.painter(),
                    Rect::from_min_size(Pos2::ZERO, Vec2::splat(20.)),
                    icon,
                    Color32::WHITE,
                )
            });
            out.textures_delta.clear();
            format!("{:?}", out.shapes)
        };
        for (a, b) in [
            (Icon::Bones, Icon::IK),
            (Icon::WeightPaint, Icon::AutoWeights),
            (Icon::Mirror, Icon::Symmetry),
            (Icon::Brush, Icon::Eyedropper),
            (Icon::Settings, Icon::PropertiesPanel),
            (Icon::Keyboard, Icon::Node),
            (Icon::Performance, Icon::Zoom),
            (Icon::PropertiesPanel, Icon::HidePanel),
            (Icon::Film, Icon::Scenes),
            (Icon::Film, Icon::AnimationClips),
            (Icon::Cut, Icon::VectorTrim),
            (Icon::DocumentSettings, Icon::Pdf),
            (Icon::Layers, Icon::ExposureSheet),
            (Icon::Width, Icon::Puppet),
        ] {
            assert_ne!(draw(a), draw(b));
        }
    }
    #[test]
    fn switching_drawing_mode_does_not_convert_existing_artwork_or_create_undo_steps() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let before = serde_json::to_vec(&e.doc).unwrap();
        let undo = e.undo.len();
        e.set_drawing_mode(crate::object_workflow::DrawingMode::Merge);
        assert!(e.studio.prefs.drawing_mode == crate::object_workflow::DrawingMode::Merge);
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
        assert_eq!(e.undo.len(), undo);
    }
    #[test]
    fn layout_reset_clears_the_scoped_panel_sizes() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        tick(&mut e, &ctx, Vec2::new(1366., 768.), vec![]);
        let scope = ctx
            .data(|d| d.get_temp::<egui::Id>(egui::Id::unique("workspace-scope")))
            .unwrap();
        assert!(
            egui::containers::panel::PanelState::load(&ctx, scope.with("properties")).is_some()
        );
        e.studio.prefs.sidebar_hidden = true;
        e.reset_workspace_layout(&ctx);
        assert!(!e.studio.prefs.sidebar_hidden);
        assert!(
            egui::containers::panel::PanelState::load(&ctx, scope.with("properties")).is_none()
        );
    }
}

#[cfg(test)]
#[path = "ux_visual_qa.rs"]
mod visual_qa;
