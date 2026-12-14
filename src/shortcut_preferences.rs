//! Shortcut-only, bounded profiles and a searchable command catalogue.
use crate::{
    Editor,
    canvas::Tool,
    design::{Icon, button},
    i18n::tr,
    shortcuts::{ACTIONS, Action},
    studio::{Binding, Preferences, TOOLS},
};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::io::Read;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) family: usize,
    pub(crate) unassigned: bool,
    pub(crate) conflicts: bool,
    pending: Option<Profile>,
    message: String,
}
#[derive(Clone, Serialize, Deserialize)]
struct ToolBinding {
    tool: Tool,
    binding: Binding,
}
#[derive(Clone, Serialize, Deserialize)]
struct ActionBinding {
    action: Action,
    binding: Binding,
}
#[derive(Clone, Serialize, Deserialize)]
struct Profile {
    version: u32,
    tools: Vec<ToolBinding>,
    actions: Vec<ActionBinding>,
}
const LIMIT: usize = 256 * 1024;
const FAMILIES: &[&str] = &[
    "All commands",
    "Tools",
    "File",
    "Editing",
    "Nodes",
    "Animation",
    "Storyboard",
    "View and panels",
];
impl Action {
    pub(crate) fn family(self) -> usize {
        match self {
            Self::NewProject
            | Self::OpenProject
            | Self::SaveProject
            | Self::SaveProjectAs
            | Self::CloseProject
            | Self::ExportVideo
            | Self::ImportMedia => 2,
            Self::Undo
            | Self::Redo
            | Self::GroupSelection
            | Self::UngroupSelection
            | Self::Front
            | Self::Forward
            | Self::Backward
            | Self::Back => 3,
            Self::NodeCorner
            | Self::NodeSmooth
            | Self::NodeSymmetric
            | Self::NodeAutomatic
            | Self::NodeConnect
            | Self::NodeMerge
            | Self::NodeOpen
            | Self::NodeStraight
            | Self::NodeCurve
            | Self::SimplifyPath
            | Self::SeparateFillStroke => 4,
            Self::KeyAdd
            | Self::BlankKey
            | Self::ExtendExposure
            | Self::ShortenExposure
            | Self::DeleteKey
            | Self::CameraKey
            | Self::AddCamera
            | Self::BatchTransform
            | Self::PreviousScene
            | Self::NextScene
            | Self::CreateClip => 5,
            Self::Storyboard
            | Self::StoryboardDraft
            | Self::ExportAnimatic
            | Self::PlayAnimatic
            | Self::AddStoryboardPanel
            | Self::CloneStoryboardPanel
            | Self::AddStoryboardAudio
            | Self::RecordStoryboardVoice
            | Self::ExportStoryboardPdf
            | Self::StoryboardNotes
            | Self::FitAnimatic
            | Self::PreviousPanel
            | Self::NextPanel => 6,
            _ => 7,
        }
    }
}
impl Profile {
    fn current(prefs: &Preferences) -> Self {
        Self {
            version: 1,
            tools: TOOLS
                .iter()
                .copied()
                .zip(&prefs.bindings)
                .map(|(tool, binding)| ToolBinding {
                    tool,
                    binding: binding.clone(),
                })
                .collect(),
            actions: ACTIONS
                .iter()
                .copied()
                .zip(&prefs.actions)
                .map(|(action, binding)| ActionBinding {
                    action,
                    binding: binding.clone(),
                })
                .collect(),
        }
    }
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > LIMIT {
            return Err("Shortcut profile exceeds 256 KiB".into());
        }
        let profile: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if profile.version != 1
            || profile.tools.len() > TOOLS.len()
            || profile.actions.len() > ACTIONS.len()
        {
            return Err("Unsupported shortcut profile".into());
        }
        Ok(profile)
    }
    fn candidate(&self, prefs: &Preferences) -> Result<(Vec<Binding>, Vec<Binding>), String> {
        let mut tools = prefs.bindings.clone();
        let mut actions = prefs.actions.clone();
        let mut seen = std::collections::HashSet::new();
        for entry in &self.tools {
            let index = TOOLS
                .iter()
                .position(|t| *t == entry.tool)
                .ok_or("Unknown tool in shortcut profile")?;
            if !seen.insert(index) {
                return Err("Repeated tool in shortcut profile".into());
            }
            tools[index] = entry.binding.clone();
        }
        seen.clear();
        for entry in &self.actions {
            let index = ACTIONS
                .iter()
                .position(|a| *a == entry.action)
                .ok_or("Unknown action in shortcut profile")?;
            if !seen.insert(index) {
                return Err("Repeated action in shortcut profile".into());
            }
            actions[index] = entry.binding.clone();
        }
        let bindings: Vec<_> = tools.iter().chain(&actions).collect();
        for (i, binding) in bindings.iter().enumerate() {
            if binding.key.is_empty() {
                continue;
            }
            if binding.key.len() > 32
                || egui::Key::from_name(&binding.key).is_none()
                || crate::studio::reserved(binding)
            {
                return Err("Profile contains an invalid or reserved shortcut".into());
            }
            if bindings.iter().skip(i + 1).any(|b| binding.same_chord(b)) {
                return Err("Profile contains conflicting shortcuts; no changes applied".into());
            }
        }
        Ok((tools, actions))
    }
}
fn conflict_flags(prefs: &Preferences) -> Vec<bool> {
    let rows: Vec<_> = prefs.bindings.iter().chain(&prefs.actions).collect();
    rows.iter()
        .enumerate()
        .map(|(i, b)| {
            rows.iter()
                .enumerate()
                .any(|(j, other)| i != j && b.same_chord(other))
        })
        .collect()
}
impl Editor {
    pub(crate) fn shortcut_preferences_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let mut state = std::mem::take(&mut self.studio.shortcut_ui);
        let mut save = false;
        ui.heading(tr("Atajos de teclado"));
        ui.small(tr(
            "Click a binding, then press the new keys. Escape cancels; Delete clears it.",
        ));
        ui.small(tr(
            "Global bindings pause while typing. Context gestures stay with the focused editor.",
        ));
        ui.add(
            egui::TextEdit::singleline(&mut self.studio.shortcut_filter)
                .desired_width(f32::INFINITY)
                .hint_text(tr("Search command or shortcut…")),
        );
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("shortcut-family")
                .selected_text(tr(FAMILIES[state.family.min(FAMILIES.len() - 1)]))
                .show_ui(ui, |ui| {
                    for (i, label) in FAMILIES.iter().enumerate() {
                        ui.selectable_value(&mut state.family, i, tr(label));
                    }
                });
            ui.checkbox(&mut state.unassigned, tr("Unassigned only"));
            ui.checkbox(&mut state.conflicts, tr("Conflicts only"));
        });
        let conflicts = conflict_flags(&self.studio.prefs);
        let filter = self.studio.shortcut_filter.to_lowercase();
        let rows: Vec<_> = TOOLS
            .iter()
            .enumerate()
            .filter(|(_, t)| **t != Tool::Airbrush)
            .map(|(i, t)| (i, t.name(), t.icon(), 1usize))
            .chain(
                ACTIONS
                    .iter()
                    .enumerate()
                    .map(|(i, a)| (TOOLS.len() + i, tr(a.name()), a.icon(), a.family())),
            )
            .filter(|(index, name, _, family)| {
                let binding = if *index < TOOLS.len() {
                    &self.studio.prefs.bindings[*index]
                } else {
                    &self.studio.prefs.actions[*index - TOOLS.len()]
                };
                (state.family == 0 || state.family == *family)
                    && (!state.unassigned || binding.key.is_empty())
                    && (!state.conflicts || conflicts[*index])
                    && crate::command_helper::matches_filter(
                        &format!("{} {} {}", name, binding.label(), tr(FAMILIES[*family])),
                        &filter,
                    )
            })
            .collect();
        ui.small(format!("{} {}", rows.len(), tr("matching commands")));
        let height = (ui.ctx().content_rect().height() - 390.).clamp(90., 330.);
        egui::ScrollArea::vertical()
            .id_salt("shortcut-catalogue")
            .max_height(height)
            .show_rows(ui, 46., rows.len(), |ui, range| {
                for i in range {
                    let (index, name, icon, family) = rows[i];
                    ui.horizontal(|ui| {
                        let (r, _) =
                            ui.allocate_exact_size(egui::Vec2::splat(20.), egui::Sense::hover());
                        crate::design::draw(ui.painter(), r, icon, crate::themes::muted());
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 122.).max(60.));
                            ui.add(egui::Label::new(name).truncate())
                                .on_hover_text(name);
                            let scope = if conflicts[index] {
                                format!("{} · {}", tr(FAMILIES[family]), tr("Conflict"))
                            } else {
                                tr(FAMILIES[family]).into()
                            };
                            ui.add(
                                egui::Label::new(egui::RichText::new(scope).small().color(
                                    if conflicts[index] {
                                        ui.visuals().warn_fg_color
                                    } else {
                                        crate::themes::muted()
                                    },
                                ))
                                .truncate(),
                            );
                        });
                        let binding = if index < TOOLS.len() {
                            &self.studio.prefs.bindings[index]
                        } else {
                            &self.studio.prefs.actions[index - TOOLS.len()]
                        };
                        let label = if self.studio.capture == Some(index) {
                            tr("Press keys…").into()
                        } else if binding.key.is_empty() {
                            tr("Unassigned").into()
                        } else {
                            binding.label()
                        };
                        let response = ui.add_sized([110., 30.], egui::Button::new(label));
                        if response.clicked() {
                            self.studio.capture = Some(index);
                        }
                        if conflicts[index] {
                            response.on_hover_text(tr(
                                "Shortcut conflict: assign another binding or replace its owner.",
                            ));
                        }
                    });
                }
            });
        if rows.is_empty() {
            ui.small(tr("No commands match these filters."));
        }
        ui.collapsing(tr("Context commands (fixed gestures)"),|ui| {
            ui.small(tr("Reserved gestures depend on the focused editor. They cannot be replaced by global bindings."));
            egui::ScrollArea::vertical().id_salt("fixed-shortcut-reference").max_height(130.).show(ui,|ui|self.fixed_shortcuts_ui(ui,&filter));
        });
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                Icon::Open,
                "Import shortcuts…",
                "Review a shortcut-only profile before applying it",
                false,
                true,
            )
            .clicked()
            {
                self.studio.capture = None;
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("LibreToon shortcuts", &["json"])
                    .pick_file()
                {
                    let mut bytes = Vec::new();
                    let result = std::fs::File::open(path)
                        .map_err(|e| e.to_string())
                        .and_then(|f| {
                            f.take((LIMIT + 1) as u64)
                                .read_to_end(&mut bytes)
                                .map_err(|e| e.to_string())
                        })
                        .and_then(|_| Profile::decode(&bytes))
                        .and_then(|p| {
                            p.candidate(&self.studio.prefs)?;
                            Ok(p)
                        });
                    match result {
                        Ok(profile) => {
                            state.pending = Some(profile);
                            state.message.clear();
                        }
                        Err(error) => {
                            state.pending = None;
                            state.message = error;
                        }
                    }
                }
            }
            if button(
                ui,
                Icon::Save,
                "Export shortcuts…",
                "Export only key bindings; other preferences stay private",
                false,
                true,
            )
            .clicked()
                && let Some(mut path) = rfd::FileDialog::new()
                    .add_filter("LibreToon shortcuts", &["json"])
                    .set_file_name("libretoon-shortcuts.json")
                    .save_file()
            {
                if path.extension().is_none() {
                    path.set_extension("json");
                }
                let result = serde_json::to_vec_pretty(&Profile::current(&self.studio.prefs))
                    .map_err(|e| e.to_string())
                    .and_then(|b| std::fs::write(path, b).map_err(|e| e.to_string()));
                state.message = match result {
                    Ok(()) => "Shortcut profile exported".into(),
                    Err(e) => e,
                };
            }
        });
        if let Some(profile) = &state.pending {
            ui.small(format!(
                "{}: {} {} · {} {}",
                tr("Import replaces listed bindings only"),
                profile.tools.len(),
                tr("Tools"),
                profile.actions.len(),
                tr("Actions")
            ));
            let (apply, cancel) = ui
                .horizontal(|ui| {
                    (
                        ui.button(tr("Apply imported shortcuts")).clicked(),
                        ui.button(tr("Cancelar")).clicked(),
                    )
                })
                .inner;
            if apply {
                match profile.candidate(&self.studio.prefs) {
                    Ok((tools, actions)) => {
                        self.studio.prefs.bindings = tools;
                        self.studio.prefs.actions = actions;
                        save = true;
                        state.message = "Shortcut profile applied".into();
                    }
                    Err(e) => state.message = e,
                }
            }
            if apply || cancel {
                state.pending = None;
            }
        }
        if !state.message.is_empty() {
            ui.label(tr(&state.message));
        }
        ui.small(tr("Reset restores all tool and action bindings, including custom ones. Other preferences are unchanged."));
        if ui.button(tr("Reset all shortcuts")).clicked() {
            self.studio.prefs.bindings = Preferences::default().bindings;
            self.studio.prefs.actions = crate::shortcuts::defaults();
            self.studio.capture = None;
            state.pending = None;
            save = true;
        }
        self.studio.shortcut_ui = state;
        save
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_profiles_roundtrip_only_bindings_and_preserve_new_or_unlisted_preferences() {
        let prefs = Preferences::default();
        let data = serde_json::to_vec(&Profile::current(&prefs)).unwrap();
        let json = std::str::from_utf8(&data).unwrap();
        assert!(
            !json.contains("ffmpeg") && !json.contains("saving") && !json.contains("recent_colors")
        );
        let p = Profile::decode(&data).unwrap();
        let (tools, actions) = p.candidate(&prefs).unwrap();
        assert!(tools == prefs.bindings && actions == prefs.actions);
        let mut partial = Profile {
            version: 1,
            tools: vec![],
            actions: vec![],
        };
        partial.actions.push(ActionBinding {
            action: Action::RestorePreview,
            binding: Binding {
                key: "F10".into(),
                ctrl: true,
                shift: false,
                alt: false,
            },
        });
        let (_, changed) = partial.candidate(&prefs).unwrap();
        let index = ACTIONS
            .iter()
            .position(|a| *a == Action::RestorePreview)
            .unwrap();
        for (i, binding) in changed.iter().enumerate() {
            if i != index {
                assert!(*binding == prefs.actions[i]);
            }
        }
        assert_eq!(
            changed[index].label(),
            if cfg!(target_os = "macos") {
                "Cmd+F10"
            } else {
                "Ctrl+F10"
            }
        );
    }
    #[test]
    fn invalid_or_conflicting_profiles_are_rejected_atomically() {
        let prefs = Preferences::default();
        let mut profile = Profile::current(&prefs);
        profile.tools[0].binding = profile.tools[1].binding.clone();
        assert!(
            profile
                .candidate(&prefs)
                .err()
                .unwrap()
                .contains("conflicting")
        );
        assert!(prefs.bindings == Preferences::default().bindings);
        profile = Profile::current(&prefs);
        profile.tools[0].binding = Binding::new("Backspace");
        assert!(profile.candidate(&prefs).is_err());
        profile = Profile::current(&prefs);
        profile.tools[0].binding = Binding::new("NotAKey");
        assert!(profile.candidate(&prefs).is_err());
        profile = Profile::current(&prefs);
        profile.tools.push(profile.tools[0].clone());
        assert!(profile.candidate(&prefs).is_err());
        assert!(Profile::decode(&vec![b' '; LIMIT + 1]).is_err());
        assert!(Profile::decode(br#"{"version":99,"tools":[],"actions":[]}"#).is_err());
        assert!(
            Profile::decode(
                br#"{"version":1,"tools":[],"actions":[{"action":"Unknown","binding":{}}]}"#
            )
            .is_err()
        );
    }
    #[test]
    fn conflicts_include_both_owners_and_ignore_unassigned_rows() {
        let mut prefs = Preferences::default();
        assert!(conflict_flags(&prefs).iter().all(|c| !*c));
        prefs.bindings[0] = prefs.bindings[1].clone();
        let flags = conflict_flags(&prefs);
        assert!(flags[0] && flags[1]);
        prefs.bindings[0] = Binding::new("");
        assert!(!conflict_flags(&prefs)[0]);
    }
}
