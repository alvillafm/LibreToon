//! Independent sketch panels. Normal animation and animatic exports never share layers.
use crate::{Document, Editor, document::Layer, shared::SharedVec};
use eframe::egui;
#[cfg(test)]
use eframe::egui::Pos2;
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Panel {
    pub id: u64,
    pub scene: u64,
    pub name: String,
    pub duration: usize,
    #[serde(default, skip_serializing_if = "empty_notes")]
    pub notes: std::sync::Arc<str>,
}
fn empty_notes(value: &std::sync::Arc<str>) -> bool {
    value.is_empty()
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Data {
    pub scene_names: SharedVec<(u64, String)>,
    pub panels: SharedVec<Panel>,
    pub layers: SharedVec<Layer>,
    pub audio: SharedVec<crate::media::Track>,
    pub folders: SharedVec<crate::features::Folder>,
    pub scene_colors: SharedVec<(u64, [u8; 3])>,
}
#[derive(Default)]
pub(crate) struct State {
    parent: Option<Document>,
    frame: usize,
    layer: usize,
    tool: Option<crate::canvas::Tool>,
    undo: Vec<Document>,
    redo: Vec<Document>,
    pub overlay: bool,
    pub(crate) drag: Option<u64>,
    pub(crate) zoom: f32,
    pub(crate) selected_scene: Option<u64>,
    pub(crate) notes_open: bool,
    pub(crate) pdf: Option<crate::storyboard_pdf::Dialog>,
    pub(crate) fit_requested: bool,
    pub(crate) scroll: f32,
    pub(crate) gesture: Option<crate::storyboard_timeline::Gesture>,
    pub(crate) recording: Option<crate::voice_recording::Recorder>,
    pub(crate) cache: crate::paint::RenderCache,
}
impl Data {
    pub fn valid(&self) -> bool {
        self.scene_colors.len() <= 100
            && self
                .scene_colors
                .iter()
                .all(|(id, _)| self.scene_names.iter().any(|(i, _)| i == id))
            && !self.scene_names.is_empty()
            && self.scene_names.len() <= 100
            && self
                .scene_names
                .iter()
                .map(|(id, _)| *id)
                .collect::<std::collections::HashSet<_>>()
                .len()
                == self.scene_names.len()
            && self
                .panels
                .iter()
                .all(|p| self.scene_names.iter().any(|(id, _)| *id == p.scene))
            && self
                .panels
                .iter()
                .map(|p| p.id)
                .collect::<std::collections::HashSet<_>>()
                .len()
                == self.panels.len()
            && !self.panels.is_empty()
            && self.panels.len() <= 1000
            && self
                .panels
                .iter()
                .all(|p| p.duration > 0 && p.duration <= 10000)
            && self.panels.iter().map(|p| p.duration).sum::<usize>() <= 10000
            && !self.layers.is_empty()
            && self.layers.len() <= 100
            && self
                .layers
                .iter()
                .all(|l| l.frames.len() == self.duration())
    }
    pub fn duration(&self) -> usize {
        self.panels.iter().map(|p| p.duration).sum()
    }
    pub fn panel_at(&self, frame: usize) -> Option<(usize, usize)> {
        let mut start = 0;
        for (i, p) in self.panels.iter().enumerate() {
            if frame < start + p.duration {
                return Some((i, start));
            }
            start += p.duration;
        }
        None
    }
    pub fn reference_frame(&self, scene: u64, local: usize) -> Option<usize> {
        let mut global = 0;
        let mut clock = 0;
        for p in &self.panels {
            if p.scene == scene {
                if local < clock + p.duration {
                    return Some(global + local - clock);
                }
                clock += p.duration;
            }
            global += p.duration;
        }
        None
    }
}
impl Editor {
    pub(crate) fn storyboard_active(&self) -> bool {
        self.storyboard.parent.is_some()
    }
    pub(crate) fn enter_storyboard(&mut self) {
        if self.storyboard_active() {
            return;
        }
        self.leave_symbol_context_for_document_change();
        self.finish_pending_pen();
        self.finish_raster_stroke();
        self.playing = false;
        if self.doc.extras.scenes.is_empty() {
            let scene =
                crate::animation::scene_from(&self.doc, crate::features::id(), "Scene 1".into());
            self.doc.extras.scenes.push(scene);
        }
        crate::animation::store_scene(&mut self.doc);
        let root = self.doc.clone();
        let mut draft = root.clone();
        draft.extras.scenes = Default::default();
        draft.extras.active_scene = 0;
        draft.extras.cameras = Default::default();
        draft.extras.rig = Default::default();
        draft.extras.folders = Default::default();
        draft.extras.tags = Default::default();
        draft.extras.markers = Default::default();
        let data = root.extras.storyboard.clone().unwrap_or_else(|| {
            let mut layer = crate::fresh_document().layers[0].clone();
            layer.name = "Storyboard sketches".into();
            let panels: Vec<_> = root
                .extras
                .scenes
                .iter()
                .map(|s| Panel {
                    id: crate::features::id(),
                    scene: s.id,
                    name: "Panel A".into(),
                    duration: 24,
                    notes: Default::default(),
                })
                .collect();
            let n = panels.len() * 24;
            layer.frames = vec![SharedVec::default(); n].into();
            layer.options.keys = (0..n).map(|f| f % 24 == 0).collect();
            Box::new(Data {
                panels: panels.into(),
                layers: vec![layer].into(),
                audio: Default::default(),
                folders: Default::default(),
                scene_colors: Default::default(),
                scene_names: root
                    .extras
                    .scenes
                    .iter()
                    .map(|s| (s.id, s.name.clone()))
                    .collect(),
            })
        });
        let mut data = data;
        let mut visited = std::collections::HashSet::new();
        for p in &mut data.panels {
            if visited.insert(p.scene)
                && p.notes.is_empty()
                && let Some(note) = root.extras.storyboard_notes.get(&p.scene).or_else(|| {
                    if root.extras.scenes.first().is_some_and(|s| s.id == p.scene) {
                        root.extras.storyboard_notes.get(&0)
                    } else {
                        None
                    }
                })
            {
                p.notes = note.as_str().into();
            }
        }
        draft.layers = data.layers.clone();
        draft.extras.folders = data.folders.clone();
        draft.extras.media.tracks = data.audio.clone();
        draft.extras.storyboard = Some(data);
        self.storyboard.gesture = None;
        self.storyboard.drag = None;
        self.storyboard.selected_scene = None;
        self.storyboard.tool = Some(self.tool);
        self.storyboard.frame = self.frame;
        self.storyboard.layer = self.layer;
        self.storyboard.undo = std::mem::take(&mut self.undo);
        self.storyboard.redo = std::mem::take(&mut self.redo);
        self.storyboard.parent = Some(root);
        self.doc = draft;
        self.frame = 0;
        self.layer = 0;
        self.canvas.clear_selection();
        self.property_edit = None;
        self.animation.scenes_open = false;
        self.animation.storyboard_open = true;
        self.tool = crate::canvas::Tool::Brush;
        // Manage Scenes remains the source of scene identity, names and order.
        let catalogue: Vec<_> = self
            .storyboard
            .parent
            .as_ref()
            .unwrap()
            .extras
            .scenes
            .iter()
            .map(|s| (s.id, s.name.clone()))
            .collect();
        let data = self.doc.extras.storyboard.as_ref().unwrap();
        if data.scene_names.as_slice() != catalogue.as_slice() {
            let mut panels = Vec::new();
            let mut sources = Vec::new();
            for (scene, _) in &catalogue {
                let mut found = false;
                for (i, p) in data
                    .panels
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.scene == *scene)
                {
                    panels.push(p.clone());
                    sources.push(Some(i));
                    found = true;
                }
                if !found {
                    panels.push(Panel {
                        id: crate::features::id(),
                        scene: *scene,
                        name: "Panel A".into(),
                        duration: 24,
                        notes: Default::default(),
                    });
                    sources.push(None);
                }
            }
            self.rebuild_storyboard_named(panels, sources, catalogue);
            self.undo.clear();
            self.redo.clear();
            self.property_edit = None;
        }
    }
    pub(crate) fn storyboard_project(&self, draft: Document) -> Document {
        let Some(parent) = self.storyboard.parent.as_ref() else {
            return draft;
        };
        let mut root = parent.clone();
        let mut data = draft.extras.storyboard.clone().unwrap_or_default();
        data.layers = draft.layers.clone();
        data.folders = draft.extras.folders.clone();
        data.audio = draft.extras.media.tracks.clone();
        let active = root
            .extras
            .scenes
            .get(root.extras.active_scene)
            .map(|s| s.id);
        root.extras.scenes = data
            .scene_names
            .iter()
            .map(|(id, name)| {
                let mut scene = root
                    .extras
                    .scenes
                    .iter()
                    .find(|s| s.id == *id)
                    .cloned()
                    .unwrap_or_else(|| {
                        let mut blank = crate::fresh_document();
                        blank.width = root.width;
                        blank.height = root.height;
                        blank.fps = root.fps;
                        crate::animation::scene_from(&blank, *id, name.clone())
                    });
                scene.name = name.clone();
                scene
            })
            .collect();
        root.extras.active_scene = active
            .and_then(|id| root.extras.scenes.iter().position(|s| s.id == id))
            .unwrap_or(0);
        for panel in &data.panels {
            root.extras.storyboard_notes.remove(&panel.scene);
        }
        if !data.panels.is_empty() {
            root.extras.storyboard_notes.remove(&0);
        }
        root.extras.storyboard = Some(data);
        root.extras.media.assets = draft.extras.media.assets.clone();
        root.extras.symbols = draft.extras.symbols.clone();
        root.extras.palette = draft.extras.palette.clone();
        root.extras.main_palettes = draft.extras.main_palettes.clone();
        root
    }
    pub(crate) fn exit_storyboard(&mut self) {
        if !self.storyboard_active() {
            return;
        }
        self.finish_pending_pen();
        self.finish_raster_stroke();
        self.finish_storyboard_recording();
        self.storyboard.gesture = None;
        self.storyboard.drag = None;
        let root = self.project_document();
        let previous = self.storyboard.parent.take().unwrap();
        self.doc = root;
        self.frame = self
            .storyboard
            .frame
            .min(self.doc.layers[0].frames.len() - 1);
        self.layer = self.storyboard.layer.min(self.doc.layers.len() - 1);
        self.undo = std::mem::take(&mut self.storyboard.undo);
        self.undo.push(previous);
        self.redo.clear();
        self.storyboard.redo.clear();
        self.tool = self
            .storyboard
            .tool
            .take()
            .unwrap_or(crate::canvas::Tool::Select);
        self.canvas.clear_selection();
        self.property_edit = None;
        self.playing = false;
        self.animation.storyboard_open = false;
        self.recover();
    }
    pub(crate) fn animatic_document(&self) -> Document {
        let mut draft = crate::advanced::assemble_project(&self.doc, &self.feature);
        draft.extras.storyboard = None;
        draft
    }
    pub(crate) fn toggle_storyboard_overlay(&mut self) {
        self.storyboard.overlay ^= true;
    }
    pub(crate) fn paint_storyboard_overlay(
        &mut self,
        painter: &egui::Painter,
        view: crate::canvas::View,
    ) {
        if !self.storyboard.overlay || self.storyboard_active() {
            return;
        }
        let Some(data) = self.doc.extras.storyboard.clone() else {
            return;
        };
        let scene = self
            .doc
            .extras
            .scenes
            .get(self.doc.extras.active_scene)
            .map_or(0, |s| s.id);
        let Some(f) = data.reference_frame(scene, self.frame) else {
            return;
        };
        let mut draft_painter = painter.clone();
        draft_painter.multiply_opacity(if self.studio.prefs.storyboard_draft_opacity.is_finite() {
            self.studio.prefs.storyboard_draft_opacity.clamp(0., 1.)
        } else {
            0.25
        });
        for layer in &data.layers {
            if layer.visible {
                for mark in crate::animation::marks(layer, f).iter() {
                    let mut mark = mark.clone();
                    let matrix = crate::folder_groups::matrix(&data.folders, layer.options.folder);
                    mark = crate::folder_groups::mark(&mark, matrix);
                    if mark.style.media_image.is_some() {
                        self.paint_media_image(&draft_painter, view, &mark);
                    } else {
                        crate::paint::draw(&draft_painter, &mark, view, false, false, None);
                    }
                }
            }
        }
    }
    // A panel edit changes only exposure timing. Its source drawing is retained by COW.
    #[cfg(test)]
    pub(crate) fn rebuild_storyboard(
        &mut self,
        panels: Vec<Panel>,
        sources: Vec<Option<usize>>,
    ) -> bool {
        let scene_names = self
            .doc
            .extras
            .storyboard
            .as_ref()
            .map(|b| b.scene_names.to_vec())
            .unwrap_or_default();
        self.rebuild_storyboard_named(panels, sources, scene_names)
    }
    pub(crate) fn rebuild_storyboard_named(
        &mut self,
        panels: Vec<Panel>,
        sources: Vec<Option<usize>>,
        scene_names: Vec<(u64, String)>,
    ) -> bool {
        if panels.len() != sources.len()
            || panels.is_empty()
            || panels.len() > 1000
            || panels.iter().any(|p| p.duration == 0)
            || panels.iter().map(|p| p.duration).sum::<usize>() > 10000
        {
            return false;
        }
        let Some(old) = self.doc.extras.storyboard.clone() else {
            return false;
        };
        let mut starts = Vec::new();
        let mut clock = 0;
        for p in &old.panels {
            starts.push(clock);
            clock += p.duration;
        }
        self.begin_property_edit("storyboard-structure");
        for layer in &mut self.doc.layers {
            let original = layer.frames.clone();
            let mut frames = Vec::new();
            let mut keys = Vec::new();
            for (p, source) in panels.iter().zip(&sources) {
                let mut marks = source
                    .and_then(|i| starts.get(i))
                    .and_then(|f| original.get(*f))
                    .cloned()
                    .unwrap_or_default();
                if source.is_some_and(|i| {
                    old.panels
                        .get(i)
                        .is_some_and(|original| original.id != p.id)
                }) {
                    let mut boundaries = std::collections::HashMap::new();
                    let mut tracks = std::collections::HashMap::new();
                    let mut groups = std::collections::HashMap::new();
                    for mark in &mut marks {
                        if mark.style.track != 0 {
                            mark.style.track = *tracks
                                .entry(mark.style.track)
                                .or_insert_with(crate::features::id);
                        }
                        if let Some(g) = mark.style.drawing_group {
                            mark.style.drawing_group =
                                Some(*groups.entry(g).or_insert_with(crate::features::id));
                        }
                        crate::linked_fill::remap_ids(mark, &mut |id| {
                            *boundaries.entry(id).or_insert_with(crate::features::id)
                        });
                    }
                }
                for f in 0..p.duration {
                    frames.push(marks.clone());
                    keys.push(f == 0);
                }
            }
            layer.frames = frames.into();
            layer.options.keys = keys.into();
            layer.options.tweens = Default::default();
        }
        self.doc.extras.storyboard.as_mut().unwrap().panels = panels.into();
        let data = self.doc.extras.storyboard.as_mut().unwrap();
        data.scene_colors
            .retain(|(id, _)| scene_names.iter().any(|(i, _)| i == id));
        data.scene_names = scene_names.into();
        self.frame = self.frame.min(self.doc.layers[0].frames.len() - 1);
        self.canvas.clear_selection();
        self.recover();
        true
    }
}

impl Editor {
    pub(crate) fn storyboard_add_panel(&mut self, duplicate: bool) {
        if !self.storyboard_active() {
            return;
        }
        let data = self.doc.extras.storyboard.as_ref().unwrap().clone();
        let at = data.panel_at(self.frame).map_or(0, |p| p.0);
        let mut panels = data.panels.to_vec();
        let mut panel = panels[at].clone();
        panel.id = crate::features::id();
        panel.name = if duplicate {
            format!("{} copy", panel.name)
        } else {
            "New panel".into()
        };
        if !duplicate {
            panel.notes = Default::default();
        }
        panels.insert(at + 1, panel);
        let mut sources: Vec<_> = (0..data.panels.len()).map(Some).collect();
        sources.insert(at + 1, duplicate.then_some(at));
        self.rebuild_storyboard_named(panels, sources, data.scene_names.to_vec());
    }
    pub(crate) fn storyboard_play(&mut self) {
        if self.storyboard_active() && self.storyboard.recording.is_none() {
            self.animation.play_all = false;
            self.playing = !self.playing;
            self.tick = std::time::Instant::now();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn editor() -> Editor {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::fresh_document();
        e.hub.home = false;
        e.studio.prefs.saving.enabled = false;
        e
    }
    fn ink() -> crate::Mark {
        crate::rectangle::create(
            Pos2::new(10., 10.),
            Pos2::new(80., 80.),
            [0.; 4],
            &crate::Mark {
                fill: Some([220, 50, 60, 255]),
                ..Default::default()
            },
        )
    }
    #[test]
    fn legacy_unscened_note_is_restored_to_the_first_panel() {
        let mut e = editor();
        e.doc
            .extras
            .storyboard_notes
            .insert(0, "Old single-scene note".into());
        e.enter_storyboard();
        assert_eq!(
            &*e.doc.extras.storyboard.as_ref().unwrap().panels[0].notes,
            "Old single-scene note"
        );
    }
    #[test]
    fn legacy_annotations_migrate_and_clearing_does_not_restore_them() {
        let mut e = editor();
        let scene = crate::animation::scene_from(&e.doc, 42, "Opening".into());
        e.doc.extras.scenes.push(scene);
        e.doc
            .extras
            .storyboard_notes
            .insert(42, "Legacy dialogue".into());
        e.enter_storyboard();
        assert_eq!(
            &*e.doc.extras.storyboard.as_ref().unwrap().panels[0].notes,
            "Legacy dialogue"
        );
        e.doc.extras.storyboard.as_mut().unwrap().panels[0].notes = "".into();
        e.exit_storyboard();
        e.enter_storyboard();
        assert!(
            e.doc.extras.storyboard.as_ref().unwrap().panels[0]
                .notes
                .is_empty()
        );
    }
    #[test]
    fn panel_annotations_survive_cloning_and_native_save() {
        let mut e = editor();
        e.enter_storyboard();
        e.doc.extras.storyboard.as_mut().unwrap().panels[0].notes = "¡Acción! カメラ".into();
        e.storyboard_add_panel(true);
        assert_eq!(
            &*e.doc.extras.storyboard.as_ref().unwrap().panels[1].notes,
            "¡Acción! カメラ"
        );
        e.doc.extras.storyboard.as_mut().unwrap().panels[1].notes = "Independent note".into();
        let doc = crate::native_project::decode_if_native(
            &crate::native_project::encode(&e.project_document()).unwrap(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            &*doc.extras.storyboard.as_ref().unwrap().panels[0].notes,
            "¡Acción! カメラ"
        );
        e.storyboard_add_panel(false);
        assert!(
            e.doc.extras.storyboard.as_ref().unwrap().panels[1]
                .notes
                .is_empty()
        );
    }
    #[test]
    fn scene_outline_colors_and_empty_audio_lanes_survive_native_save() {
        let mut e = editor();
        e.enter_storyboard();
        let scene = e.doc.extras.storyboard.as_ref().unwrap().scene_names[0].0;
        e.doc
            .extras
            .storyboard
            .as_mut()
            .unwrap()
            .scene_colors
            .push((scene, [140, 200, 120]));
        e.doc
            .extras
            .media
            .tracks
            .push(crate::media::empty_audio_track("Dialogue".into()));
        let saved = crate::native_project::decode_if_native(
            &crate::native_project::encode(&e.project_document()).unwrap(),
        )
        .unwrap()
        .unwrap();
        saved.validate().unwrap();
        let board = saved.extras.storyboard.unwrap();
        assert_eq!(board.scene_colors[0].1, [140, 200, 120]);
        assert_eq!(board.audio.len(), 1);
    }
    #[test]
    fn sketches_do_not_change_animation_and_save_correctly_while_editing() {
        let mut e = editor();
        e.doc.layers[0].frames[0] = vec![ink()].into();
        let normal = e.doc.layers[0].frames[0].clone();
        e.enter_storyboard();
        assert!(e.doc.layers[0].frames[0].is_empty());
        e.checkpoint();
        e.commit_paint(0, 0, vec![ink()]);
        e.recover();
        let project = e.project_document();
        assert!(project.layers[0].frames[0] == normal);
        assert_eq!(
            project.extras.storyboard.as_ref().unwrap().layers[0].frames[0].len(),
            1
        );
        let copy = crate::native_project::decode_if_native(
            &crate::native_project::encode(&project).unwrap(),
        )
        .unwrap()
        .unwrap();
        copy.validate().unwrap();
        let animatic = e.animatic_document();
        assert!(animatic.extras.storyboard.is_none());
        assert_eq!(animatic.layers[0].frames[0].len(), 1);
        e.exit_storyboard();
        assert!(!e.storyboard_active());
        assert!(e.doc.layers[0].frames[0] == normal);
        e.enter_storyboard();
        assert_eq!(e.doc.layers[0].frames[0].len(), 1);
    }
    #[test]
    fn panel_durations_clone_independence_and_undo() {
        let mut e = editor();
        e.enter_storyboard();
        e.checkpoint();
        e.commit_paint(0, 0, vec![ink()]);
        e.recover();
        let original = e.doc.extras.storyboard.as_ref().unwrap().panels[0].clone();
        let mut b = original.clone();
        b.id = crate::features::id();
        b.name = "Panel B".into();
        b.duration = 12;
        let mut c = b.clone();
        c.id = crate::features::id();
        c.duration = 14;
        assert!(e.rebuild_storyboard(vec![original.clone(), b, c], vec![Some(0), Some(0), None]));
        assert_eq!(e.doc.layers[0].frames.len(), 50);
        assert_eq!(e.doc.layers[0].frames[24].len(), 1);
        assert!(e.doc.layers[0].frames[36].is_empty());
        e.doc.layers[0].frames[24][0].color = [1, 2, 3, 255];
        assert_ne!(e.doc.layers[0].frames[0][0].color, [1, 2, 3, 255]);
        let board = e.project_document();
        board.validate().unwrap();
        assert_eq!(
            board
                .extras
                .storyboard
                .as_ref()
                .unwrap()
                .reference_frame(original.scene, 30),
            Some(30)
        );
        assert_eq!(
            board
                .extras
                .storyboard
                .as_ref()
                .unwrap()
                .reference_frame(original.scene, 60),
            None
        );
        e.history(false);
        assert_eq!(e.doc.layers[0].frames.len(), 24);
    }
    #[test]
    fn short_animation_never_gets_extended_by_storyboard() {
        let mut e = editor();
        let length = e.doc.layers[0].frames.len();
        e.enter_storyboard();
        let mut panel = e.doc.extras.storyboard.as_ref().unwrap().panels[0].clone();
        panel.duration = 80;
        assert!(e.rebuild_storyboard(vec![panel], vec![Some(0)]));
        e.exit_storyboard();
        assert_eq!(e.doc.layers[0].frames.len(), length);
        assert_eq!(e.doc.extras.storyboard.as_ref().unwrap().duration(), 80);
    }
    #[test]
    fn invalid_panel_edits_are_rejected_without_mutating_the_document() {
        let mut e = editor();
        e.enter_storyboard();
        let before = serde_json::to_vec(&e.doc).unwrap();
        let mut panel = e.doc.extras.storyboard.as_ref().unwrap().panels[0].clone();
        panel.duration = 10001;
        assert!(!e.rebuild_storyboard(vec![panel], vec![Some(0)]));
        assert_eq!(serde_json::to_vec(&e.doc).unwrap(), before);
    }
    #[test]
    fn manage_scenes_order_and_names_sync_without_losing_sketches() {
        let mut e = editor();
        e.enter_storyboard();
        e.checkpoint();
        e.commit_paint(0, 0, vec![ink()]);
        e.recover();
        e.exit_storyboard();
        let original = e.doc.extras.scenes[0].id;
        let new_id = crate::features::id();
        let blank =
            crate::animation::scene_from(&crate::fresh_document(), new_id, "New scene".into());
        e.doc.extras.scenes.insert(0, blank);
        e.doc.extras.active_scene = 1;
        e.doc.extras.scenes[1].name = "Renamed".into();
        e.enter_storyboard();
        let data = e.doc.extras.storyboard.as_ref().unwrap();
        assert_eq!(data.scene_names[0].0, new_id);
        assert_eq!(data.scene_names[1].1, "Renamed");
        assert!(e.doc.layers[0].frames[0].is_empty());
        assert_eq!(e.doc.layers[0].frames[24].len(), 1);
        assert_eq!(data.reference_frame(original, 0), Some(24));
        e.project_document().validate().unwrap();
    }
    #[test]
    #[ignore = "requires FFmpeg; encoded animatic video and soundtrack"]
    fn storyboard_export_has_panel_timing_and_sound() {
        use crate::exporter::{ExportSettings, ffmpeg_path, run_export};
        let mut e = editor();
        e.doc.width = 64;
        e.doc.height = 48;
        e.doc.fps = 24;
        e.enter_storyboard();
        let mut panel = e.doc.extras.storyboard.as_ref().unwrap().panels[0].clone();
        panel.duration = 2;
        let mut b = panel.clone();
        b.id = crate::features::id();
        assert!(e.rebuild_storyboard(vec![panel, b], vec![None, None]));
        for (frame, color) in [(0, [230, 30, 20, 255]), (2, [20, 30, 230, 255])] {
            e.frame = frame;
            e.checkpoint();
            e.commit_paint(
                0,
                frame,
                vec![crate::rectangle::create(
                    Pos2::ZERO,
                    Pos2::new(64., 48.),
                    [0.; 4],
                    &crate::Mark {
                        fill: Some(color),
                        stroke: false,
                        ..Default::default()
                    },
                )],
            );
            e.recover();
        }
        let mut wav = crate::media::test_wav();
        for bytes in wav[44..].as_chunks_mut::<2>().0 {
            bytes.copy_from_slice(&12000_i16.to_le_bytes());
        }
        let asset = crate::media::imported_audio(wav, "Tone.wav".into()).unwrap();
        let track = crate::media::imported_sound_track("Sound".into(), vec![(&asset, 0, 0, 4)], 24)
            .unwrap();
        e.doc.extras.media.assets.push(asset);
        e.doc.extras.media.tracks.push(track);
        let draft = e.animatic_document();
        draft.validate().unwrap();
        let folder = std::path::Path::new("target/qa");
        std::fs::create_dir_all(folder).unwrap();
        let path = folder.join("storyboard-animatic-test.mp4");
        let settings = ExportSettings {
            name: "storyboard-animatic-test".into(),
            folder: folder.to_string_lossy().into(),
            format: 0,
            first: 1,
            last: 4,
            width: 64,
            height: 48,
            fps: 24,
            quality: 100,
            loops: 0,
            colors: 64,
            dither: true,
            svg_sequence: false,
            transparent_video: false,
            gif: Default::default(),
            sheet: Default::default(),
        };
        run_export(
            &draft,
            &settings,
            0,
            &path,
            ffmpeg_path(""),
            Default::default(),
            Default::default(),
        )
        .unwrap();
        let decoded = std::process::Command::new(ffmpeg_path(""))
            .args(["-v", "error", "-i"])
            .arg(&path)
            .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "pipe:1"])
            .output()
            .unwrap();
        assert!(decoded.status.success());
        assert_eq!(decoded.stdout.len(), 64 * 48 * 3 * 4);
        for f in 0..4 {
            let p = &decoded.stdout[f * 64 * 48 * 3 + (24 * 64 + 32) * 3..][..3];
            assert!(p[if f < 2 { 0 } else { 2 }] > 180, "frame {f}: {p:?}");
        }
        let audio = std::process::Command::new(ffmpeg_path(""))
            .args(["-v", "error", "-i"])
            .arg(&path)
            .args(["-vn", "-f", "s16le", "pipe:1"])
            .output()
            .unwrap();
        assert!(audio.status.success());
        assert!(
            audio
                .stdout
                .as_chunks::<2>()
                .0
                .iter()
                .any(|p| i16::from_le_bytes([p[0], p[1]]).unsigned_abs() > 1000)
        );
    }
    #[test]
    #[ignore = "Storyboard Edition headless visual QA"]
    fn storyboard_edition_visual_qa() {
        let doc = crate::fresh_document();
        crate::manual_visuals::screenshot_setup(
            doc,
            0,
            crate::canvas::Tool::Brush,
            false,
            std::path::Path::new("target/qa/storyboard-edition.png"),
            |_, e| {
                e.enter_storyboard();
                e.checkpoint();
                e.commit_paint(
                    0,
                    0,
                    vec![crate::vector::transform(&ink(), |p| {
                        Pos2::new(300. + p.x * 5., 150. + p.y * 5.)
                    })],
                );
                e.recover();
                e.doc.extras.storyboard.as_mut().unwrap().panels[0].notes =
                    "Action: the character looks up.\nDialogue: Hello!".into();
                e.storyboard_add_panel(true);
                let asset =
                    crate::media::imported_audio(crate::media::test_wav(), "Dialogue.wav".into())
                        .unwrap();
                let track = crate::media::imported_sound_track(
                    "Dialogue".into(),
                    vec![(&asset, 0, 0, 24)],
                    e.doc.fps,
                )
                .unwrap();
                e.doc.extras.media.assets.push(asset);
                e.doc.extras.media.tracks.push(track);
                e.add_storyboard_audio_track();
            },
        );
    }
}
