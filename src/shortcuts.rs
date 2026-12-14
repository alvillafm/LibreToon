//! Shared, exact-modifier shortcut routing for tools and document actions.
use crate::{Editor, design::Icon, studio::Binding};
use eframe::egui;
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Action {
    Undo,
    Redo,
    Depth,
    Blur,
    Stage,
    Scenes,
    ImportMedia,
    Properties,
    Library,
    AddCamera,
    CameraKey,
    Front,
    Forward,
    Backward,
    Back,
    ShiftTrace,
    ExposureSheet,
    BatchTransform,
    AnimationManager,
    ColorPanel,
    PostProcessing,
    Lights,
    Onion,
    LayerObjects,
    CommandHelper,
    PreparePreview,
    CreateClip,
    KeyAdd,
    BlankKey,
    ExtendExposure,
    ShortenExposure,
    DeleteKey,
    FitCanvas,
    ToggleSidebar,
    Storyboard,
    StoryboardDraft,
    PropertyCurves,
    ExportAnimatic,
    PlayAnimatic,
    AddStoryboardPanel,
    CloneStoryboardPanel,
    AddStoryboardAudio,
    RecordStoryboardVoice,
    ExportStoryboardPdf,
    NewProject,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    ExportVideo,
    CloseProject,
    ResetLayout,
    StoryboardNotes,
    FitAnimatic,
    GroupSelection,
    UngroupSelection,
    NodeCorner,
    NodeSmooth,
    NodeSymmetric,
    NodeAutomatic,
    NodeConnect,
    NodeMerge,
    NodeOpen,
    NodeStraight,
    NodeCurve,
    SimplifyPath,
    SeparateFillStroke,
    PreviousScene,
    NextScene,
    PreviousPanel,
    NextPanel,
    RestorePreview,
}
// Append new entries: preferences from older versions keep their action indices.
pub const ACTIONS: &[Action] = &[
    Action::Undo,
    Action::Redo,
    Action::Depth,
    Action::Blur,
    Action::Stage,
    Action::Scenes,
    Action::ImportMedia,
    Action::Properties,
    Action::Library,
    Action::AddCamera,
    Action::CameraKey,
    Action::Front,
    Action::Forward,
    Action::Backward,
    Action::Back,
    Action::ShiftTrace,
    Action::ExposureSheet,
    Action::BatchTransform,
    Action::AnimationManager,
    Action::ColorPanel,
    Action::PostProcessing,
    Action::Lights,
    Action::Onion,
    Action::LayerObjects,
    Action::CommandHelper,
    Action::PreparePreview,
    Action::CreateClip,
    Action::KeyAdd,
    Action::BlankKey,
    Action::ExtendExposure,
    Action::ShortenExposure,
    Action::DeleteKey,
    Action::FitCanvas,
    Action::ToggleSidebar,
    Action::Storyboard,
    Action::StoryboardDraft,
    Action::PropertyCurves,
    Action::ExportAnimatic,
    Action::PlayAnimatic,
    Action::AddStoryboardPanel,
    Action::CloneStoryboardPanel,
    Action::AddStoryboardAudio,
    Action::RecordStoryboardVoice,
    Action::ExportStoryboardPdf,
    Action::NewProject,
    Action::OpenProject,
    Action::SaveProject,
    Action::SaveProjectAs,
    Action::ExportVideo,
    Action::CloseProject,
    Action::ResetLayout,
    Action::StoryboardNotes,
    Action::FitAnimatic,
    Action::GroupSelection,
    Action::UngroupSelection,
    Action::NodeCorner,
    Action::NodeSmooth,
    Action::NodeSymmetric,
    Action::NodeAutomatic,
    Action::NodeConnect,
    Action::NodeMerge,
    Action::NodeOpen,
    Action::NodeStraight,
    Action::NodeCurve,
    Action::SimplifyPath,
    Action::SeparateFillStroke,
    Action::PreviousScene,
    Action::NextScene,
    Action::PreviousPanel,
    Action::NextPanel,
    Action::RestorePreview,
];
impl Action {
    pub fn name(self) -> &'static str {
        match self {
            Self::Undo => "Deshacer",
            Self::Redo => "Rehacer",
            Self::Depth => "Profundidad de capas",
            Self::Blur => "Toggle viewport camera blur",
            Self::Stage => "Solo escenario",
            Self::Scenes => "Scene manager",
            Self::ImportMedia => "Importar medios…",
            Self::Properties => "Propiedades",
            Self::Library => "Biblioteca",
            Self::AddCamera => "Añadir cámara",
            Self::CameraKey => "Insertar clave de cámara",
            Self::Front => "Traer al frente",
            Self::Forward => "Traer adelante",
            Self::Backward => "Enviar atrás",
            Self::Back => "Enviar al fondo",
            Self::ShiftTrace => "Shift & Trace",
            Self::ExposureSheet => "Exposure sheet",
            Self::BatchTransform => "Transform keyframes",
            Self::AnimationManager => "Animation Manager",
            Self::ColorPanel => "Color palettes",
            Self::PostProcessing => "Toggle viewport effects",
            Self::Lights => "Toggle viewport lights",
            Self::Onion => "Papel cebolla",
            Self::LayerObjects => "Layer objects",
            Self::CommandHelper => "COMMAND HELPER",
            Self::PreparePreview => "Prepare preview",
            Self::CreateClip => "Create Animation Clip…",
            Self::KeyAdd => "Insert keyframe",
            Self::BlankKey => "Insert blank keyframe",
            Self::ExtendExposure => "Ampliar duración de fotograma",
            Self::ShortenExposure => "Reducir duración de fotograma",
            Self::DeleteKey => "Eliminar fotograma clave",
            Self::FitCanvas => "Fit canvas",
            Self::ToggleSidebar => "Show / Hide Properties panel",
            Self::Storyboard => "Storyboard editor",
            Self::StoryboardDraft => "Show storyboard draft",
            Self::PropertyCurves => "Property Curves",
            Self::ExportAnimatic => "Export Animatic Video",
            Self::PlayAnimatic => "Play / Pause Animatic",
            Self::AddStoryboardPanel => "New storyboard panel",
            Self::CloneStoryboardPanel => "Clone storyboard panel",
            Self::AddStoryboardAudio => "Add storyboard audio track",
            Self::RecordStoryboardVoice => "Record / Stop storyboard voice-over",
            Self::ExportStoryboardPdf => "Export Storyboard PDF",
            Self::NewProject => "Nuevo",
            Self::OpenProject => "Abrir proyecto…",
            Self::SaveProject => "Guardar",
            Self::SaveProjectAs => "Guardar como…",
            Self::ExportVideo => "Export video…",
            Self::CloseProject => "Close project",
            Self::ResetLayout => "Reset workspace layout",
            Self::StoryboardNotes => "Edit storyboard panel notes",
            Self::FitAnimatic => "Fit animatic timeline",
            Self::GroupSelection => "Group",
            Self::UngroupSelection => "Ungroup",
            Self::NodeCorner => "Corner nodes",
            Self::NodeSmooth => "Smooth nodes",
            Self::NodeSymmetric => "Symmetric nodes",
            Self::NodeAutomatic => "Automatic nodes",
            Self::NodeConnect => "Connect endpoints",
            Self::NodeMerge => "Merge endpoints",
            Self::NodeOpen => "Break / Open path",
            Self::NodeStraight => "Straight segment",
            Self::NodeCurve => "Curve segment",
            Self::SimplifyPath => "Simplify path…",
            Self::SeparateFillStroke => "Separate fill / stroke",
            Self::PreviousScene => "Previous scene",
            Self::NextScene => "Next scene",
            Self::PreviousPanel => "Previous storyboard panel",
            Self::NextPanel => "Next storyboard panel",
            Self::RestorePreview => "Restore full preview",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::Undo => Icon::Undo,
            Self::Redo => Icon::Redo,
            Self::Depth => Icon::Depth,
            Self::Blur => Icon::Blur,
            Self::Stage => Icon::Stage,
            Self::Scenes => Icon::Scenes,
            Self::ImportMedia => Icon::Open,
            Self::Properties => Icon::PropertiesPanel,
            Self::Library => Icon::Library,
            Self::AddCamera => Icon::Camera,
            Self::CameraKey => Icon::Keyframe,
            Self::Front => Icon::BringFront,
            Self::Forward => Icon::StepFront,
            Self::Backward => Icon::StepBack,
            Self::Back => Icon::SendBack,
            Self::ShiftTrace => Icon::Reference,
            Self::ExposureSheet => Icon::ExposureSheet,
            Self::BatchTransform => Icon::Transform,
            Self::AnimationManager => Icon::AnimationClips,
            Self::ColorPanel => Icon::Eyedropper,
            Self::PostProcessing => Icon::Fx,
            Self::Lights => Icon::Bulb,
            Self::Onion => Icon::Onion,
            Self::LayerObjects => Icon::Layers,
            Self::CommandHelper => Icon::CommandHelper,
            Self::PreparePreview => Icon::Play,
            Self::CreateClip => Icon::AnimationClips,
            Self::KeyAdd => Icon::KeyAdd,
            Self::BlankKey => Icon::BlankKeyAdd,
            Self::ExtendExposure => Icon::FrameExtend,
            Self::ShortenExposure => Icon::FrameShorten,
            Self::DeleteKey => Icon::KeyRemove,
            Self::FitCanvas => Icon::Fit,
            Self::ToggleSidebar => Icon::HidePanel,
            Self::Storyboard => Icon::StoryboardDraft,
            Self::StoryboardDraft => Icon::StoryboardDraft,
            Self::PropertyCurves => Icon::Tween,
            Self::ExportAnimatic => Icon::Export,
            Self::PlayAnimatic => Icon::Play,
            Self::AddStoryboardPanel => Icon::Plus,
            Self::CloneStoryboardPanel => Icon::Copy,
            Self::AddStoryboardAudio => Icon::LayerAdd,
            Self::RecordStoryboardVoice => Icon::Microphone,
            Self::ExportStoryboardPdf => Icon::Pdf,
            Self::NewProject => Icon::New,
            Self::OpenProject => Icon::Open,
            Self::SaveProject => Icon::Save,
            Self::SaveProjectAs => Icon::SaveAs,
            Self::ExportVideo => Icon::Export,
            Self::CloseProject => Icon::Close,
            Self::ResetLayout => Icon::Fit,
            Self::StoryboardNotes => Icon::Text,
            Self::FitAnimatic => Icon::Fit,
            Self::GroupSelection => Icon::FolderPlus,
            Self::UngroupSelection => Icon::FolderRemove,
            Self::NodeCorner => Icon::NodeCorner,
            Self::NodeSmooth => Icon::NodeSmooth,
            Self::NodeSymmetric => Icon::NodeSymmetric,
            Self::NodeAutomatic => Icon::NodeAuto,
            Self::NodeConnect => Icon::JoinNodes,
            Self::NodeMerge => Icon::JoinNodes,
            Self::NodeOpen => Icon::SplitNodes,
            Self::NodeStraight => Icon::Line,
            Self::NodeCurve => Icon::NodeSmooth,
            Self::SimplifyPath => Icon::Simplify,
            Self::SeparateFillStroke => Icon::Layers,
            Self::PreviousScene => Icon::Previous,
            Self::NextScene => Icon::Next,
            Self::PreviousPanel => Icon::Previous,
            Self::NextPanel => Icon::Next,
            Self::RestorePreview => Icon::Eye,
        }
    }
}
fn command(key: &str, shift: bool) -> Binding {
    Binding {
        key: key.into(),
        ctrl: true,
        shift,
        alt: false,
    }
}
pub fn defaults() -> Vec<Binding> {
    let mut bindings = vec![Binding::new(""); ACTIONS.len()];
    bindings[0] = command("Z", false);
    bindings[1] = if cfg!(target_os = "macos") {
        command("Z", true)
    } else {
        command("Y", false)
    };
    for (index, action) in ACTIONS.iter().enumerate() {
        match action {
            Action::NewProject => bindings[index] = command("N", false),
            Action::OpenProject => bindings[index] = command("O", false),
            Action::SaveProject => bindings[index] = command("S", false),
            Action::SaveProjectAs => bindings[index] = command("S", true),
            Action::ExportVideo => bindings[index] = command("E", true),
            Action::CloseProject => bindings[index] = command("W", false),
            Action::GroupSelection => bindings[index] = command("G", false),
            Action::UngroupSelection => bindings[index] = command("G", true),
            Action::KeyAdd => bindings[index] = Binding::new("F6"),
            Action::BlankKey => bindings[index] = Binding::new("F7"),
            Action::ExtendExposure => bindings[index] = Binding::new("F5"),
            Action::ShortenExposure => {
                bindings[index] = Binding::new("F5");
                bindings[index].shift = true;
            }
            Action::DeleteKey => {
                bindings[index] = Binding::new("F6");
                bindings[index].shift = true;
            }
            Action::FitCanvas => bindings[index] = command("0", false),
            Action::ToggleSidebar => bindings[index] = command("P", true),
            Action::Front => bindings[index] = command("]", true),
            Action::Forward => bindings[index] = command("]", false),
            Action::Backward => bindings[index] = command("[", false),
            Action::Back => bindings[index] = command("[", true),
            _ => {}
        }
    }
    bindings
}
fn canonical_key(key: egui::Key, shift: bool) -> egui::Key {
    match (key, shift) {
        (egui::Key::OpenCurlyBracket, true) => egui::Key::OpenBracket,
        (egui::Key::CloseCurlyBracket, true) => egui::Key::CloseBracket,
        _ => key,
    }
}
pub(crate) fn migrate_defaults(prefs: &mut crate::studio::Preferences) {
    if prefs.shortcut_defaults_version >= 3 {
        return;
    }
    let next = defaults();
    for (i, action) in ACTIONS.iter().enumerate() {
        if matches!(
            action,
            Action::NewProject
                | Action::OpenProject
                | Action::SaveProject
                | Action::SaveProjectAs
                | Action::ExportVideo
                | Action::CloseProject
        ) && prefs.actions.get(i).is_some_and(|b| b.key.is_empty())
            && !prefs
                .bindings
                .iter()
                .chain(&prefs.actions)
                .any(|b| b.same_chord(&next[i]))
        {
            prefs.actions[i] = next[i].clone();
        }
    }
    if prefs.shortcut_defaults_version >= 2 {
        prefs.shortcut_defaults_version = 3;
        return;
    }
    let previous_version = prefs.shortcut_defaults_version;
    let defaults = defaults();
    for (index, action) in ACTIONS.iter().enumerate() {
        if !(matches!(action, Action::FitCanvas | Action::ToggleSidebar)
            || previous_version == 0
                && matches!(
                    action,
                    Action::Front | Action::Forward | Action::Backward | Action::Back
                ))
            || prefs.actions.get(index).is_none_or(|b| !b.key.is_empty())
        {
            continue;
        }
        let candidate = &defaults[index];
        let taken = prefs
            .bindings
            .iter()
            .chain(&prefs.actions)
            .any(|binding| binding.same_chord(candidate));
        if !taken {
            prefs.actions[index] = candidate.clone();
        }
    }
    if let Some(index) = crate::studio::TOOLS
        .iter()
        .position(|t| *t == crate::canvas::Tool::Object)
    {
        let binding = Binding::new("G");
        let taken = prefs
            .bindings
            .iter()
            .chain(&prefs.actions)
            .any(|b| b.same_chord(&binding));
        if !taken && prefs.bindings[index].key.is_empty() {
            prefs.bindings[index] = binding;
        }
    }
    prefs.shortcut_defaults_version = 3;
}
impl Binding {
    pub(crate) fn same_chord(&self, other: &Self) -> bool {
        !self.key.is_empty()
            && self.ctrl == other.ctrl
            && self.alt == other.alt
            && self.shift == other.shift
            && egui::Key::from_name(&self.key).map(|k| canonical_key(k, self.shift))
                == egui::Key::from_name(&other.key).map(|k| canonical_key(k, other.shift))
    }
    fn matches(&self, key: egui::Key, m: egui::Modifiers) -> bool {
        egui::Key::from_name(&self.key).map(|wanted| canonical_key(wanted, self.shift))
            == Some(canonical_key(key, m.shift))
            && self.ctrl == (m.command || m.ctrl)
            && self.shift == m.shift
            && self.alt == m.alt
    }
    pub(crate) fn take_pressed(&self, ctx: &egui::Context) -> bool {
        if self.key.is_empty() {
            return false;
        }
        ctx.input_mut(|i| {
   let index=i.events.iter().position(|e|matches!(e,egui::Event::Key {key,modifiers,pressed:true,..} if self.matches(*key,*modifiers)));
   if let Some(index)=index {i.events.remove(index);true} else {false}
  })
    }
}
pub(crate) fn redo_alias(prefs: &crate::studio::Preferences) -> Option<Binding> {
    if prefs.actions.get(1) != defaults().get(1) {
        return None;
    }
    let alias = if cfg!(target_os = "macos") {
        command("Y", false)
    } else {
        command("Z", true)
    };
    if prefs
        .bindings
        .iter()
        .chain(&prefs.actions)
        .any(|b| *b == alias)
    {
        None
    } else {
        Some(alias)
    }
}
#[derive(Clone, Copy)]
enum Command {
    Tool(crate::canvas::Tool),
    Action(Action),
}

impl Editor {
    pub(crate) fn command_search_ui(&mut self, ctx: &egui::Context) {
        use crate::{canvas::Tool, design::button, i18n::tr, studio::TOOLS};

        if self.hub.home
            || self.studio.preferences_open
            || self.studio.export.is_some()
            || self.document_settings.is_some()
        {
            self.studio.command_search = None;
            return;
        }
        let id = egui::Id::unique("command-search-input");
        if !ctx.egui_wants_keyboard_input()
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::K))
        {
            self.studio.command_search = Some(String::new());
            self.studio.command_cursor = 0;
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        let Some(mut query) = self.studio.command_search.take() else {
            return;
        };
        let mut selected = None;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::unique("command-search")).show(ctx, |ui| {
            ui.set_width(380.);
            ui.heading(tr("Find a command…"));
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            let down = ui.input(|i| i.key_pressed(egui::Key::ArrowDown));
            let up = ui.input(|i| i.key_pressed(egui::Key::ArrowUp));
            cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
            let input = ui.add(
                egui::TextEdit::singleline(&mut query)
                    .id(id)
                    .desired_width(f32::INFINITY)
                    .hint_text(tr("Buscar herramienta o acción…")),
            );
            if input.changed() {
                self.studio.command_cursor = 0;
            }
            if query.is_empty() && !input.has_focus() && !input.lost_focus() {
                input.request_focus();
            }
            let query = query.to_lowercase();
            let rows = TOOLS
                .iter()
                .copied()
                .zip(&self.studio.prefs.bindings)
                .filter(|(tool, _)| *tool != Tool::Airbrush)
                .map(|(tool, binding)| {
                    (
                        tool.name(),
                        tool.icon(),
                        binding.label(),
                        Command::Tool(tool),
                    )
                })
                .chain(ACTIONS.iter().copied().map(|action| {
                    (
                        action.name(),
                        action.icon(),
                        self.action_hint(action),
                        Command::Action(action),
                    )
                }))
                .filter(|(name, _, _, command)| {
                    let aliases = match command {
                        Command::Tool(Tool::Bucket) => {
                            "fill gap gaps close rellenar cerrar huecos bote"
                        }
                        Command::Action(Action::PreparePreview) => {
                            "prepare scene cache preparar escena caché"
                        }
                        _ => "",
                    };
                    let searchable = format!("{} {} {aliases}", tr(name), name).to_lowercase();
                    query
                        .split_whitespace()
                        .all(|word| searchable.contains(word))
                })
                .collect::<Vec<_>>();
            if !rows.is_empty() {
                let mut cursor = self.studio.command_cursor.min(rows.len() - 1);
                if down {
                    cursor = (cursor + 1).min(rows.len() - 1);
                }
                if up {
                    cursor = cursor.saturating_sub(1);
                }
                self.studio.command_cursor = cursor;
                egui::ScrollArea::vertical()
                    .max_height(300.)
                    .show(ui, |ui| {
                        egui::Grid::new("command-search-results")
                            .num_columns(2)
                            .show(ui, |ui| {
                                for (row, (name, icon, shortcut, command)) in
                                    rows.into_iter().enumerate()
                                {
                                    let reason = match command {
                                        Command::Action(a) => self.action_unavailable(a),
                                        Command::Tool(_) => None,
                                    };
                                    let response = button(
                                        ui,
                                        icon,
                                        name,
                                        reason.map(tr).unwrap_or(""),
                                        row == cursor,
                                        reason.is_none(),
                                    );
                                    if row == cursor
                                        && (input.changed()
                                            || ui.input(|i| {
                                                i.key_pressed(egui::Key::ArrowDown)
                                                    || i.key_pressed(egui::Key::ArrowUp)
                                            }))
                                    {
                                        response.scroll_to_me(Some(egui::Align::Center));
                                    }
                                    if reason.is_none()
                                        && (response.clicked() || enter && row == cursor)
                                    {
                                        selected = Some(command);
                                    }
                                    ui.weak(reason.map(tr).unwrap_or(&shortcut));
                                    ui.end_row();
                                }
                            });
                    });
            } else {
                ui.label(tr("No matching commands."));
            }
        });
        if !cancel && !response.should_close() && selected.is_none() {
            self.studio.command_search = Some(query);
        }
        match selected {
            Some(Command::Tool(tool)) => self.activate_tool(tool),
            Some(Command::Action(action)) => self.perform_action(action, ctx),
            None => {}
        }
    }

    pub(crate) fn drawing_command_menu(&mut self, ui: &mut egui::Ui) {
        for action in ACTIONS
            .iter()
            .copied()
            .filter(|a| matches!(a.family(), 3 | 4) && !matches!(a, Action::Undo | Action::Redo))
        {
            let reason = self.action_unavailable(action);
            let tip = reason
                .map(crate::i18n::tr)
                .map(str::to_owned)
                .unwrap_or_else(|| self.action_tip(action));
            if crate::design::button(
                ui,
                action.icon(),
                action.name(),
                &tip,
                false,
                reason.is_none(),
            )
            .clicked()
            {
                self.perform_action(action, ui.ctx());
                ui.close();
            }
        }
    }
    pub(crate) fn action_hint(&self, action: Action) -> String {
        let index = ACTIONS.iter().position(|&a| a == action).unwrap();
        let mut text = self
            .studio
            .prefs
            .actions
            .get(index)
            .map(Binding::label)
            .unwrap_or_default();
        if action == Action::Redo {
            if let Some(alias) = redo_alias(&self.studio.prefs) {
                text.push_str(" / ");
                text.push_str(&alias.label());
            }
        }
        if text.is_empty() { "—".into() } else { text }
    }
    pub(crate) fn action_tip(&self, action: Action) -> String {
        format!(
            "{} · {}",
            crate::i18n::tr(action.name()),
            self.action_hint(action)
        )
    }
    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.canvas.can_undo_pen()
    }
    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty() || self.canvas.can_redo_pen()
    }
    pub(crate) fn action_shortcuts(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        }) {
            return;
        }

        if self.studio.preferences_open
            || self.studio.command_search.is_some()
            || self.studio.export.is_some()
            || self.document_settings.is_some()
            || self.view_options.draft.is_some()
            || self.folder_groups.dialog.is_some()
            || self.animation.picker.is_some()
        {
            return;
        }
        let action = ACTIONS
            .iter()
            .copied()
            .zip(&self.studio.prefs.actions)
            .find_map(|(a, b)| {
                (!b.key.is_empty()
                    && self.action_unavailable(a).is_none()
                    && (!ctx.egui_wants_keyboard_input()
                        || b.ctrl
                            && matches!(
                                a,
                                Action::NewProject
                                    | Action::OpenProject
                                    | Action::SaveProject
                                    | Action::SaveProjectAs
                                    | Action::ExportVideo
                                    | Action::CloseProject
                            ))
                    && b.take_pressed(ctx))
                .then_some(a)
            })
            .or_else(|| {
                redo_alias(&self.studio.prefs)
                    .filter(|b| !ctx.egui_wants_keyboard_input() && b.take_pressed(ctx))
                    .map(|_| Action::Redo)
            });
        if let Some(action) = action {
            self.perform_action(action, ctx);
            ctx.request_repaint();
        }
    }
    pub(crate) fn perform_action(&mut self, action: Action, ctx: &egui::Context) {
        if (action.family() == 4
            || matches!(
                action,
                Action::GroupSelection
                    | Action::UngroupSelection
                    | Action::PreviousScene
                    | Action::NextScene
                    | Action::PreviousPanel
                    | Action::NextPanel
                    | Action::RestorePreview
            ))
            && let Some(reason) = self.action_unavailable(action)
        {
            self.status = crate::i18n::tr(reason).into();
            return;
        }

        if matches!(action, Action::Undo | Action::Redo) {
            self.playing = false;
            self.restart_media_audio();
        }
        if self.storyboard_active()
            && matches!(
                action,
                Action::KeyAdd
                    | Action::BlankKey
                    | Action::ExtendExposure
                    | Action::ShortenExposure
                    | Action::DeleteKey
                    | Action::Scenes
            )
        {
            return;
        }
        match action {
            Action::GroupSelection | Action::UngroupSelection => {
                self.group_selection(action == Action::UngroupSelection)
            }
            Action::NodeCorner => self.node_mode(crate::node_edit::Mode::Corner),
            Action::NodeSmooth => self.node_mode(crate::node_edit::Mode::Smooth),
            Action::NodeSymmetric => self.node_mode(crate::node_edit::Mode::Symmetric),
            Action::NodeAutomatic => self.node_mode(crate::node_edit::Mode::Automatic),
            Action::NodeConnect => self.join_nodes(false),
            Action::NodeMerge => self.join_nodes(true),
            Action::NodeOpen => self.split_node(),
            Action::NodeStraight => self.node_segment(true),
            Action::NodeCurve => self.node_segment(false),
            Action::SimplifyPath => self.begin_simplify(),
            Action::SeparateFillStroke => self.separate_fill_stroke(),
            Action::RestorePreview => self.restore_compositing_preview(),
            Action::PreviousScene | Action::NextScene => {
                let current = self.doc.extras.active_scene;
                let next = if action == Action::NextScene {
                    current + 1
                } else {
                    current.saturating_sub(1)
                };
                if next != current && next < self.doc.extras.scenes.len() {
                    self.switch_scene(next);
                }
            }
            Action::PreviousPanel | Action::NextPanel => {
                if let Some(data) = self.doc.extras.storyboard.as_ref() {
                    let current = data.panel_at(self.frame).map_or(0, |p| p.0);
                    let next = if action == Action::NextPanel {
                        current + 1
                    } else {
                        current.saturating_sub(1)
                    };
                    if next != current && next < data.panels.len() {
                        self.finish_pending_pen();
                        let data = self.doc.extras.storyboard.as_ref().unwrap();
                        self.frame = data.panels.iter().take(next).map(|p| p.duration).sum();
                        self.storyboard.selected_scene = Some(data.panels[next].scene);
                        self.canvas.clear_selection();
                    }
                }
            }
            Action::NewProject => self.new_document(),
            Action::OpenProject => self.open(),
            Action::SaveProject => self.save_project(false),
            Action::SaveProjectAs => self.save_project(true),
            Action::ExportVideo => self.open_export(false),
            Action::CloseProject => self.request_close_project(),
            Action::ResetLayout => self.reset_workspace_layout(ctx),
            Action::StoryboardNotes => {
                if self.storyboard_active() {
                    self.storyboard.notes_open = !self.storyboard.notes_open;
                }
            }
            Action::FitAnimatic => {
                if self.storyboard_active() {
                    self.storyboard.fit_requested = true;
                }
            }
            Action::Undo => {
                if !self.canvas.undo_pen() {
                    self.history(false);
                }
            }
            Action::Redo => {
                if !self.canvas.redo_pen() {
                    self.history(true);
                }
            }
            Action::Depth => self.depth.open = !self.depth.open,
            Action::Blur => {
                if crate::depth::camera(&self.doc, self.frame)
                    .is_some_and(|c| crate::animation::camera_optics(c, self.frame).strength > 0.)
                {
                    self.depth.hide_blur = !self.depth.hide_blur;
                }
            }
            Action::ExportStoryboardPdf => self.export_storyboard_pdf(ctx),
            Action::AddStoryboardAudio => self.add_storyboard_audio_track(),
            Action::RecordStoryboardVoice => self.toggle_storyboard_recording(ctx),
            Action::PlayAnimatic => self.storyboard_play(),
            Action::AddStoryboardPanel => self.storyboard_add_panel(false),
            Action::CloneStoryboardPanel => self.storyboard_add_panel(true),
            Action::Storyboard => {
                if self.storyboard_active() {
                    self.exit_storyboard();
                } else {
                    self.enter_storyboard();
                }
            }
            Action::StoryboardDraft => self.toggle_storyboard_overlay(),
            Action::PropertyCurves => self.open_property_curves(),
            Action::ExportAnimatic => {
                if self.storyboard_active() {
                    self.open_export(false);
                }
            }
            Action::FitCanvas => self.canvas.fit(),
            Action::ToggleSidebar => self.studio.prefs.sidebar_hidden ^= true,
            Action::Stage => self.studio.stage_only = !self.studio.stage_only,
            Action::Scenes => self.animation.scenes_open = !self.animation.scenes_open,
            Action::ImportMedia => self.import_media(ctx),
            Action::Properties | Action::Library => {
                self.studio.prefs.sidebar_hidden = false;
                self.feature.library = action == Action::Library;
                self.clips.open = false;
                self.studio.palette.open = false;
            }
            Action::ShiftTrace => self.toggle_shift_trace(),
            Action::ExposureSheet => self.animation.exposure_sheet ^= true,
            Action::BatchTransform => self.open_batch_transform(),
            Action::AnimationManager => {
                self.studio.prefs.sidebar_hidden = false;
                self.clips.open = true;
                self.studio.palette.open = false;
            }
            Action::ColorPanel => {
                self.studio.prefs.sidebar_hidden = false;
                self.studio.palette.open = true;
            }
            Action::PostProcessing => self.post.hidden ^= true,
            Action::Lights => self.post.hide_lights ^= true,
            Action::Onion => self.onion ^= true,
            Action::LayerObjects => self.studio.layer_objects_open ^= true,
            Action::CommandHelper => self.studio.command_helper ^= true,
            Action::PreparePreview => self.prepare_preview(None),
            Action::CreateClip => self.begin_animation_clip(),
            Action::KeyAdd
            | Action::BlankKey
            | Action::ExtendExposure
            | Action::ShortenExposure
            | Action::DeleteKey => {
                if crate::frame_workflow::editable(&self.doc.layers[self.layer]) {
                    let operation = match action {
                        Action::KeyAdd => 0,
                        Action::BlankKey => 1,
                        Action::ExtendExposure => 2,
                        Action::ShortenExposure => 3,
                        _ => 4,
                    };
                    self.timeline_edit(operation);
                }
            }
            Action::AddCamera => self.add_camera(),
            Action::CameraKey => {
                if let Some(id) = crate::depth::camera(&self.doc, self.frame)
                    .map(|c| c.id)
                    .or(self.feature.selected_camera)
                {
                    self.camera_timeline_action(id, self.frame, 0);
                }
            }
            Action::Front | Action::Forward | Action::Backward | Action::Back => {
                let op = match action {
                    Action::Front => crate::ordering::Order::Front,
                    Action::Forward => crate::ordering::Order::Forward,
                    Action::Backward => crate::ordering::Order::Backward,
                    _ => crate::ordering::Order::Back,
                };
                let mut state = std::mem::take(&mut self.canvas);
                self.arrange_selection(&mut state, op);
                self.canvas = state;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Mark, canvas::Tool, studio::Preferences};
    fn editor(ctx: &egui::Context) -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = Document::default();
        e.undo.clear();
        e.redo.clear();
        e.hub.home = false;
        e.studio.prefs = Preferences::default();
        e.recovery = std::env::temp_dir().join(format!(
            "shortcuts-{}-{:?}.json",
            std::process::id(),
            std::thread::current().id()
        ));
        e
    }
    #[test]
    fn command_search_accepts_bucket_workflow_terms() {
        let ctx = egui::Context::default();
        let mut editor = editor(&ctx);
        editor.studio.command_search = Some("cerrar huecos".into());
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {
            editor.command_search_ui(&ctx)
        });
        output.textures_delta.clear();
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..Default::default()
            },
            |_| editor.command_search_ui(&ctx),
        );
        output.textures_delta.clear();
        assert!(editor.tool == Tool::Bucket);
        assert!(editor.studio.command_search.is_none());
    }

    fn press(ctx: &egui::Context, e: &mut Editor, key: egui::Key, modifiers: egui::Modifiers) {
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            },
            |_| {
                e.action_shortcuts(ctx);
                e.tool_shortcuts(ctx);
            },
        );
        out.textures_delta.clear();
    }
    fn add_mark(e: &mut Editor, x: f32) {
        e.checkpoint();
        e.doc.layers[0].frames[0].push(Mark {
            points: vec![[x, 20.], [x + 10., 40.]].into(),
            fill: Some([0, 0, 0, 255]),
            ..Default::default()
        });
    }
    #[test]
    fn undo_and_both_standard_redo_shortcuts_move_in_opposite_directions() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        add_mark(&mut e, 10.);
        add_mark(&mut e, 30.);
        let command = egui::Modifiers {
            command: true,
            ..Default::default()
        };
        press(&ctx, &mut e, egui::Key::Z, command);
        assert_eq!(e.doc.layers[0].frames[0].len(), 1);
        press(
            &ctx,
            &mut e,
            egui::Key::Z,
            egui::Modifiers {
                shift: true,
                ..command
            },
        );
        assert_eq!(e.doc.layers[0].frames[0].len(), 2);
        e.perform_action(Action::Undo, &ctx);
        assert_eq!(e.doc.layers[0].frames[0].len(), 1);
        press(
            &ctx,
            &mut e,
            egui::Key::Y,
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        );
        assert_eq!(e.doc.layers[0].frames[0].len(), 2);
        e.perform_action(Action::Undo, &ctx);
        e.perform_action(Action::Redo, &ctx);
        assert_eq!(e.doc.layers[0].frames[0].len(), 2);
    }
    #[test]
    fn custom_actions_use_exact_event_modifiers_and_do_not_steal_claimed_redo_aliases() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        add_mark(&mut e, 10.);
        press(
            &ctx,
            &mut e,
            egui::Key::Z,
            egui::Modifiers {
                ctrl: true,
                command: true,
                alt: true,
                ..Default::default()
            },
        );
        assert_eq!(e.doc.layers[0].frames[0].len(), 1);
        e.studio.prefs.actions[0] = Binding {
            key: "G".into(),
            ctrl: false,
            shift: false,
            alt: true,
        };
        press(
            &ctx,
            &mut e,
            egui::Key::Z,
            egui::Modifiers {
                command: true,
                ..Default::default()
            },
        );
        assert_eq!(e.doc.layers[0].frames[0].len(), 1);
        press(
            &ctx,
            &mut e,
            egui::Key::G,
            egui::Modifiers {
                alt: true,
                ..Default::default()
            },
        );
        assert!(e.doc.layers[0].frames[0].is_empty());
        let alias = redo_alias(&e.studio.prefs).unwrap();
        let index = crate::studio::TOOLS
            .iter()
            .position(|&t| t == Tool::Bones)
            .unwrap();
        e.studio.prefs.bindings[index] = alias.clone();
        press(
            &ctx,
            &mut e,
            egui::Key::from_name(&alias.key).unwrap(),
            egui::Modifiers {
                command: true,
                ctrl: true,
                shift: alias.shift,
                ..Default::default()
            },
        );
        assert!(e.doc.layers[0].frames[0].is_empty());
        assert!(e.tool == Tool::Bones);
    }
    #[test]
    fn old_preferences_keep_tool_bindings_and_gain_actions_without_reassigning_tools() {
        let mut prefs = Preferences::default();
        prefs.bindings[33] = Binding {
            key: "J".into(),
            ctrl: false,
            shift: true,
            alt: true,
        };
        let mut value = serde_json::to_value(&prefs).unwrap();
        value.as_object_mut().unwrap().remove("actions");
        let restored: Preferences = serde_json::from_value(value).unwrap();
        assert!(restored.bindings == prefs.bindings);
        assert!(restored.actions == defaults());
        for tool in [
            Tool::Bones,
            Tool::Puppet,
            Tool::Mannequin,
            Tool::Text,
            Tool::SketchBrush,
            Tool::Camera,
        ] {
            assert!(crate::studio::TOOLS.contains(&tool));
        }
        for action in [
            Action::Depth,
            Action::Blur,
            Action::ImportMedia,
            Action::Scenes,
            Action::CameraKey,
            Action::Front,
        ] {
            assert!(ACTIONS.contains(&action));
        }
    }
    #[test]
    fn history_restoration_ends_transactions_and_new_edits_clear_redo() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        add_mark(&mut e, 10.);
        add_mark(&mut e, 30.);
        e.style_transaction = true;
        e.profile_transaction = true;
        e.drawing.text.transaction = true;
        e.animation.timing_transaction = true;
        e.perform_action(Action::Undo, &ctx);
        assert!(
            !e.style_transaction
                && !e.profile_transaction
                && !e.drawing.text.transaction
                && !e.animation.timing_transaction
        );
        assert!(e.can_redo());
        e.canvas.selected = vec![(0, 0)];
        e.fill_color = egui::Color32::RED;
        e.change_selected_style(true, false, false, false);
        assert!(!e.can_redo());
        e.perform_action(Action::Undo, &ctx);
        assert_eq!(e.doc.layers[0].frames[0][0].fill, Some([0, 0, 0, 255]));
    }
    #[test]
    fn newer_actions_can_be_bound_and_persisted_independently() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        let index = ACTIONS.iter().position(|&a| a == Action::Depth).unwrap();
        e.studio.prefs.actions[index] = Binding {
            key: "G".into(),
            ctrl: false,
            shift: true,
            alt: true,
        };
        e.studio.prefs =
            serde_json::from_slice(&serde_json::to_vec(&e.studio.prefs).unwrap()).unwrap();
        let before = serde_json::to_vec(&e.doc).unwrap();
        press(
            &ctx,
            &mut e,
            egui::Key::G,
            egui::Modifiers {
                shift: true,
                alt: true,
                ..Default::default()
            },
        );
        assert!(e.depth.open);
        assert_eq!(before, serde_json::to_vec(&e.doc).unwrap());
    }
    #[test]
    fn bracket_shortcuts_reorder_selection_and_shift_reaches_the_ends() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        add_mark(&mut e, 10.);
        add_mark(&mut e, 20.);
        add_mark(&mut e, 30.);
        e.canvas.selected = vec![(0, 0)];
        let cmd = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        press(&ctx, &mut e, egui::Key::CloseBracket, cmd);
        assert_eq!(e.canvas.selected, vec![(0, 1)]);
        press(
            &ctx,
            &mut e,
            egui::Key::CloseCurlyBracket,
            egui::Modifiers { shift: true, ..cmd },
        );
        assert_eq!(e.canvas.selected, vec![(0, 2)]);
        press(&ctx, &mut e, egui::Key::OpenBracket, cmd);
        assert_eq!(e.canvas.selected, vec![(0, 1)]);
        press(
            &ctx,
            &mut e,
            egui::Key::OpenCurlyBracket,
            egui::Modifiers { shift: true, ..cmd },
        );
        assert_eq!(e.canvas.selected, vec![(0, 0)]);
    }
    #[test]
    fn new_order_defaults_migrate_without_overwriting_custom_keys_or_later_clears() {
        let mut prefs = Preferences::default();
        prefs.shortcut_defaults_version = 0;
        let ix = |a| {
            ACTIONS
                .iter()
                .position(|candidate| *candidate == a)
                .unwrap()
        };
        for a in [
            Action::Front,
            Action::Forward,
            Action::Backward,
            Action::Back,
        ] {
            prefs.actions[ix(a)] = Binding::new("");
        }
        prefs.bindings[0] = command("]", false);
        let custom = Binding {
            key: "B".into(),
            ctrl: false,
            shift: false,
            alt: true,
        };
        prefs.actions[ix(Action::Back)] = custom.clone();
        migrate_defaults(&mut prefs);
        assert!(prefs.actions[ix(Action::Forward)].key.is_empty());
        assert!(prefs.actions[ix(Action::Back)] == custom);
        assert!(prefs.actions[ix(Action::Backward)] == command("[", false));
        prefs.actions[ix(Action::Backward)] = Binding::new("");
        migrate_defaults(&mut prefs);
        assert!(prefs.actions[ix(Action::Backward)].key.is_empty());
        let value = serde_json::to_value(&prefs).unwrap();
        let restored: Preferences = serde_json::from_value(value).unwrap();
        assert_eq!(restored.shortcut_defaults_version, 3);
    }
}

#[cfg(test)]
mod document_command_tests {
    use super::*;
    #[test]
    fn save_and_save_as_use_exact_modifiers() {
        let defaults = defaults();
        let binding = |a| &defaults[ACTIONS.iter().position(|v| *v == a).unwrap()];
        let cmd = egui::Modifiers {
            command: true,
            ctrl: true,
            ..Default::default()
        };
        assert!(binding(Action::SaveProject).matches(egui::Key::S, cmd));
        assert!(
            !binding(Action::SaveProject)
                .matches(egui::Key::S, egui::Modifiers { shift: true, ..cmd })
        );
        assert!(
            binding(Action::SaveProjectAs)
                .matches(egui::Key::S, egui::Modifiers { shift: true, ..cmd })
        );
        assert!(!binding(Action::SaveProjectAs).matches(
            egui::Key::S,
            egui::Modifiers {
                alt: true,
                shift: true,
                ..cmd
            }
        ));
    }
    #[test]
    fn document_defaults_preserve_custom_bindings_and_cleared_keys() {
        let mut p = crate::studio::Preferences::default();
        let ix = |a| ACTIONS.iter().position(|v| *v == a).unwrap();
        p.shortcut_defaults_version = 2;
        for a in [
            Action::NewProject,
            Action::OpenProject,
            Action::SaveProject,
            Action::SaveProjectAs,
            Action::ExportVideo,
            Action::CloseProject,
        ] {
            p.actions[ix(a)] = Binding::new("");
        }
        p.bindings[0] = command("N", false);
        migrate_defaults(&mut p);
        assert!(p.actions[ix(Action::NewProject)].key.is_empty());
        assert_eq!(p.bindings[0].key, "N");
        assert_eq!(p.actions[ix(Action::SaveProject)].key, "S");
        p.actions[ix(Action::SaveProject)].key.clear();
        migrate_defaults(&mut p);
        assert!(p.actions[ix(Action::SaveProject)].key.is_empty());
    }
}

#[cfg(test)]
mod seventh_ux_tests {
    use super::*;
    use crate::{canvas::Tool, studio::Preferences};
    fn editor(ctx: &egui::Context) -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        e.doc = crate::fresh_document();
        e.layer = 0;
        e.frame = 0;
        e.hub.home = false;
        e.studio.prefs = Preferences::default();
        e.recovery = std::env::temp_dir().join("seventh-ux-shortcut-tests.json");
        e.undo.clear();
        e.redo.clear();
        e
    }
    #[test]
    fn grouping_command_preserves_selection_and_geometry_and_undoes() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.tool = Tool::Object;
        let mark = crate::rectangle::create(
            egui::pos2(10., 10.),
            egui::pos2(80., 60.),
            [10.; 4],
            &crate::Mark {
                fill: Some([220, 80, 30, 180]),
                ..Default::default()
            },
        );
        e.doc.layers[0].frames[0] = vec![mark.clone(), mark].into();
        e.canvas.selected = vec![(0, 0), (0, 1)];
        let before = serde_json::to_value(&e.doc).unwrap();
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: egui::Key::G,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND,
                }],
                ..Default::default()
            },
            |_| {
                e.action_shortcuts(&ctx);
                e.tool_shortcuts(&ctx);
            },
        );
        output.textures_delta.clear();
        assert_eq!(e.canvas.selected, vec![(0, 0), (0, 1)]);
        let a = &e.doc.layers[0].frames[0];
        assert!(a[0].style.drawing_group.is_some());
        assert_eq!(a[0].style.drawing_group, a[1].style.drawing_group);
        assert!(a[0].style.object_drawing);
        e.perform_action(Action::UngroupSelection, &ctx);
        assert!(
            e.doc.layers[0].frames[0]
                .iter()
                .all(|m| m.style.drawing_group.is_none())
        );
        e.history(false);
        assert!(e.doc.layers[0].frames[0][0].style.drawing_group.is_some());
        e.history(false);
        assert_eq!(serde_json::to_value(&e.doc).unwrap(), before);
    }
    #[test]
    fn new_commands_respect_text_focus_and_report_wrong_context() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.tool = Tool::Brush;
        assert!(e.action_unavailable(Action::NodeConnect).is_some());
        assert!(e.action_unavailable(Action::NextPanel).is_some());
        let before = serde_json::to_value(&e.doc).unwrap();
        e.perform_action(Action::NodeConnect, &ctx);
        assert_eq!(serde_json::to_value(&e.doc).unwrap(), before);
        e.tool = Tool::Object;
        e.doc.layers[0].frames[0] = vec![crate::Mark::default(), crate::Mark::default()].into();
        e.canvas.selected = vec![(0, 0), (0, 1)];
        assert!(e.action_unavailable(Action::GroupSelection).is_none());
        let before = serde_json::to_value(&e.doc).unwrap();
        let mut text = String::new();
        let event = egui::Event::Key {
            key: egui::Key::G,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.text_edit_singleline(&mut text).request_focus();
        });
        output.textures_delta.clear();
        let mut output = ctx.run_ui(
            egui::RawInput {
                events: vec![event],
                ..Default::default()
            },
            |ui| {
                ui.text_edit_singleline(&mut text);
                e.action_shortcuts(&ctx);
            },
        );
        output.textures_delta.clear();
        assert_eq!(serde_json::to_value(&e.doc).unwrap(), before);
    }
    #[test]
    fn profile_indices_keep_legacy_actions_and_default_bindings_have_no_collisions() {
        assert!(
            ACTIONS[0] == Action::Undo
                && ACTIONS[43] == Action::ExportStoryboardPdf
                && ACTIONS[52] == Action::FitAnimatic
        );
        let p = Preferences::default();
        let rows: Vec<_> = p.bindings.iter().chain(&p.actions).collect();
        for (i, b) in rows.iter().enumerate() {
            assert!(!rows.iter().skip(i + 1).any(|other| b.same_chord(other)));
        }
        assert!(ACTIONS.len() > 53);
    }
    #[test]
    fn navigation_commands_follow_panel_durations_and_do_not_create_undo_entries() {
        let ctx = egui::Context::default();
        let mut e = editor(&ctx);
        e.enter_storyboard();
        e.storyboard_add_panel(true);
        let first_duration = e.doc.extras.storyboard.as_ref().unwrap().panels[0].duration;
        e.frame = 0;
        e.undo.clear();
        let before = serde_json::to_value(&e.doc).unwrap();
        e.perform_action(Action::NextPanel, &ctx);
        assert_eq!(e.frame, first_duration);
        e.perform_action(Action::PreviousPanel, &ctx);
        assert_eq!(e.frame, 0);
        assert!(e.undo.is_empty());
        assert_eq!(serde_json::to_value(&e.doc).unwrap(), before);
        assert!(e.action_unavailable(Action::PreviousPanel).is_some());
        e.exit_storyboard();
        e.doc.extras.scenes = vec![
            crate::animation::scene_from(&e.doc, 1, "A".into()),
            crate::animation::scene_from(&e.doc, 2, "B".into()),
        ]
        .into();
        e.doc.extras.active_scene = 0;
        e.undo.clear();
        e.perform_action(Action::NextScene, &ctx);
        assert_eq!(e.doc.extras.active_scene, 1);
        e.perform_action(Action::PreviousScene, &ctx);
        assert_eq!(e.doc.extras.active_scene, 0);
        assert!(e.undo.is_empty());
    }
}
