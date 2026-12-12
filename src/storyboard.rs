//! Independent sketch panels. Normal animation and animatic exports never share layers.
use crate::{
    Document, Editor,
    design::{Icon, button},
    document::Layer,
    shared::SharedVec,
};
use eframe::egui::{self, Pos2, Vec2};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Panel {
    pub id: u64,
    pub scene: u64,
    pub name: String,
    pub duration: usize,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Data {
    pub scene_names: SharedVec<(u64, String)>,
    pub panels: SharedVec<Panel>,
    pub layers: SharedVec<Layer>,
    pub audio: SharedVec<crate::media::Track>,
    pub folders: SharedVec<crate::features::Folder>,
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
    drag: Option<u64>,
    cache: crate::paint::RenderCache,
}
impl Data {
    pub fn valid(&self) -> bool {
        !self.scene_names.is_empty()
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
                scene_names: root
                    .extras
                    .scenes
                    .iter()
                    .map(|s| (s.id, s.name.clone()))
                    .collect(),
            })
        });
        draft.layers = data.layers.clone();
        draft.extras.folders = data.folders.clone();
        draft.extras.media.tracks = data.audio.clone();
        draft.extras.storyboard = Some(data);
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
        for layer in &data.layers {
            if layer.visible {
                for mark in crate::animation::marks(layer, f).iter() {
                    let mut mark = mark.clone();
                    let matrix = crate::folder_groups::matrix(&data.folders, layer.options.folder);
                    mark = crate::folder_groups::mark(&mark, matrix);
                    if mark.style.media_image.is_some() {
                        mark.color[3] = (f32::from(mark.color[3]) * 0.25).round() as u8;
                        self.paint_media_image(painter, view, &mark);
                    } else {
                        crate::paint::draw(painter, &mark, view, true, false, None);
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
    fn rebuild_storyboard_named(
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
        self.doc.extras.storyboard.as_mut().unwrap().scene_names = scene_names.into();
        self.frame = self.frame.min(self.doc.layers[0].frames.len() - 1);
        self.canvas.clear_selection();
        self.recover();
        true
    }
    pub(crate) fn storyboard_ui(&mut self, ui: &mut egui::Ui) {
        if !self.storyboard_active() {
            self.animation.storyboard_open = false;
            return;
        }
        self.storyboard.cache.begin_frame();
        let data = self.doc.extras.storyboard.as_ref().unwrap().clone();
        let total = data.duration();
        let current = data.panel_at(self.frame).map_or(0, |p| p.0);
        struct Heading {
            id: u64,
            name: String,
        }
        let scenes: Vec<_> = data
            .scene_names
            .iter()
            .map(|(id, name)| Heading {
                id: *id,
                name: name.clone(),
            })
            .collect();
        let mut scene_names = data.scene_names.to_vec();
        let mut new_scene = false;
        let mut rename_scene = None;
        let mut delete_panel = None;
        let mut edit = None;
        let mut add = None;
        let mut reorder = None;
        let mut scene_move = None;
        let mut selected = None;
        egui::Panel::bottom("storyboard")
            .default_size(380.)
            .min_size(300.)
            .max_size((ui.available_height()*0.65).max(300.))
            .resizable(true)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if button(
                        ui,
                        Icon::Plus,
                        "Scene",
                        "Add a scene with a blank storyboard panel",
                        false,
                        scenes.len() < 100,
                    )
                    .clicked()
                    {
                        new_scene = true;
                    }

                    if button(
                        ui,
                        Icon::Film,
                        "Return to animation",
                        "Restore animation without sketch artwork",
                        false,
                        true,
                    )
                    .clicked()
                    {
                        self.exit_storyboard();
                    }
                    if button(
                        ui,
                        if self.playing {
                            Icon::Pause
                        } else {
                            Icon::Play
                        },
                        if self.playing {
                            "Pause Animatic"
                        } else {
                            "Play Animatic"
                        },
                        "Play sketches with global sound",
                        self.playing,
                        true,
                    )
                    .clicked()
                    {
                        self.animation.play_all = false;
                        self.playing = !self.playing;
                        self.tick = std::time::Instant::now();
                    }
                    if button(
                        ui,
                        Icon::Export,
                        "Export Animatic",
                        "Export storyboard sketches and soundtrack",
                        false,
                        true,
                    )
                    .clicked()
                    {
                        self.open_export(false);
                    }
                    if button(
                        ui,
                        Icon::Audio,
                        "Import sound",
                        "Add a sound clip to the animatic soundtrack",
                        false,
                        true,
                    )
                    .clicked()
                    {
                        self.import_media(ui.ctx());
                    }
                });
                if !self.storyboard_active() {
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label("Animatic frame");
                    ui.add(
                        egui::Slider::new(&mut self.frame, 0..=total.saturating_sub(1))
                            .custom_formatter(|n, _| format!("{}", n as usize + 1)),
                    );
                    ui.label(format!(
                        "{} frames · {:.2} s",
                        total,
                        total as f32 / self.doc.fps.max(1) as f32
                    ));
                });
                egui::ScrollArea::horizontal()
                    .id_salt("storyboard-strip")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (scene_index, scene) in scenes.iter().enumerate() {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        let mut title = scene.name.clone();
                                        if ui
                                            .add(
                                                egui::TextEdit::singleline(&mut title)
                                                    .desired_width(140.)
                                                    .char_limit(120),
                                            )
                                            .changed()
                                        {
                                            rename_scene = Some((scene.id, title));
                                        }

                                        let response = ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(format!(
                                                    "SCENE {} · {}",
                                                    scene_index + 1,
                                                    scene.name
                                                ))
                                                .strong(),
                                            )
                                            .sense(egui::Sense::drag()),
                                        );
                                        let response = response.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Drag this scene title onto another scene to reorder");
                                        if response.drag_started() {
                                            self.storyboard.drag = Some(scene.id);
                                        }
                                        if ui
                                            .input(|i| i.pointer.latest_pos())
                                            .is_some_and(|p| response.rect.contains(p))
                                            && ui.input(|i| i.pointer.any_released())
                                            && let Some(id) = self.storyboard.drag.take()
                                        {
                                            scene_move = Some((id, scene.id));
                                        }
                                        if button(
                                            ui,
                                            Icon::Plus,
                                            "Panel",
                                            "New blank sketch panel",
                                            false,
                                            true,
                                        )
                                        .clicked()
                                        {
                                            add = Some((scene.id, None));
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        let mut start = 0;
                                        for (i, panel) in data.panels.iter().enumerate() {
                                            let f = start;
                                            start += panel.duration;
                                            if panel.scene != scene.id {
                                                continue;
                                            }
                                            ui.push_id(panel.id, |ui| {
                                                egui::Frame::group(ui.style())
                                                    .stroke(egui::Stroke::new(
                                                        if i == current { 2. } else { 1. },
                                                        if i == current {
                                                            crate::themes::accent()
                                                        } else {
                                                            crate::themes::muted()
                                                        },
                                                    ))
                                                    .show(ui, |ui| {
                                                        ui.vertical(|ui| {
                                                        ui.set_width(180.);
                                                        let response = ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(&panel.name)
                                                                    .strong(),
                                                            )
                                                            .sense(egui::Sense::click_and_drag()),
                                                        );
                                                        let response = response.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Drag this panel title onto another panel to reorder");
                                                        if self.storyboard.drag.is_some() && ui.input(|i|i.pointer.latest_pos()).is_some_and(|p|response.rect.contains(p)) {
                                                            ui.painter().hline(response.rect.x_range(),response.rect.bottom()+2.,egui::Stroke::new(2.,crate::themes::accent()));
                                                        }
                                                        if response.drag_started() {
                                                            self.storyboard.drag = Some(panel.id);
                                                        }
                                                        if response.clicked() {
                                                            selected = Some(f);
                                                        }
                                                        if ui
                                                            .input(|i| i.pointer.latest_pos())
                                                            .is_some_and(|p| {
                                                                response.rect.contains(p)
                                                            })
                                                            && ui
                                                                .input(|i| i.pointer.any_released())
                                                            && let Some(id) =
                                                                self.storyboard.drag.take()
                                                        {
                                                            reorder = Some((id, panel.id));
                                                        }
                                                        let (preview, hit) = ui
                                                            .allocate_exact_size(
                                                                Vec2::new(176., 99.),
                                                                egui::Sense::click(),
                                                            );
                                                        ui.painter().rect_filled(
                                                            preview,
                                                            3.,
                                                            egui::Color32::WHITE,
                                                        );
                                                        let view = crate::canvas::View {
                                                            center: preview.center(),
                                                            stage_center: Pos2::new(
                                                                self.doc.width as f32 / 2.,
                                                                self.doc.height as f32 / 2.,
                                                            ),
                                                            scale: (preview.width()
                                                                / self.doc.width as f32)
                                                                .min(
                                                                    preview.height()
                                                                        / self.doc.height as f32,
                                                                ),
                                                            angle: 0.,
                                                        };
                                                        let painter =
                                                            ui.painter().with_clip_rect(preview);
                                                        if ui.is_rect_visible(preview) {
                                                            let layers=self.doc.layers.clone();
                                                            for layer in &layers {
                                                                if !layer.visible {continue;}
                                                                if let Some(marks) =
                                                                    layer.frames.get(f)
                                                                {
                                                                    for mark in
                                                                        marks.iter().take(500)
                                                                    {
                                                                        if mark.style.media_image.is_some() {
                                                                            self.paint_media_image(&painter,view,mark);
                                                                            continue;
                                                                        }
                                                                        crate::paint::draw(
                                                                            &painter,
                                                                            mark,
                                                                            view,
                                                                            false,
                                                                            false,
                                                                            Some(
                                                                                &mut self
                                                                                    .storyboard
                                                                                    .cache,
                                                                            ),
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        if hit.clicked() {
                                                            selected = Some(f);
                                                        }
                                                        let mut name = panel.name.clone();
                                                        let mut duration = panel.duration;
                                                        ui.add(egui::TextEdit::singleline(&mut name).desired_width(176.).char_limit(120));
                                                        ui.horizontal(|ui| {
                                                            if button(
                                                                ui,
                                                                Icon::Trash,
                                                                "",
                                                                "Delete this panel",
                                                                false,
                                                                data.panels.len() > 1,
                                                            )
                                                            .clicked()
                                                            {
                                                                delete_panel = Some(i);
                                                            }
                                                            ui.label("Frames");
                                                            ui.add(
                                                                egui::DragValue::new(&mut duration)
                                                                    .range(1..=10000),
                                                            );
                                                            if button(
                                                                ui,
                                                                Icon::Copy,
                                                                "",
                                                                "Clone this panel",
                                                                false,
                                                                true,
                                                            )
                                                            .clicked()
                                                            {
                                                                add = Some((scene.id, Some(i)));
                                                            }
                                                        });
                                                        if name != panel.name
                                                            || duration != panel.duration
                                                        {
                                                            edit = Some((i, name, duration));
                                                        }
                                                        });
                                                    });
                                            });
                                        }
                                    });
                                });
                            }
                        });
                    });
                ui.separator();
                ui.label("GLOBAL SOUNDTRACK · drag clips to move; drag their edges to trim");
                egui::ScrollArea::both()
                    .max_height(90.)
                    .id_salt("animatic-sound")
                    .show(ui, |ui| {
                        let width = (total as f32 * 8. + 170.).max(ui.available_width());
                        let (ruler,response)=ui.allocate_exact_size(Vec2::new(width,18.),egui::Sense::click_and_drag());
                        let clip=ui.clip_rect();
                        let first=((clip.left()-ruler.left()-170.)/8.).max(0.) as usize;
                        let last=(((clip.right()-ruler.left()-170.)/8.).max(0.) as usize+1).min(total);
                        for f in (first..last).filter(|f| f%self.doc.fps.max(1) as usize==0) {
                            let x=ruler.left()+170.+f as f32*8.;
                            ui.painter().text(Pos2::new(x,ruler.top()),egui::Align2::LEFT_TOP,format!("{}",f+1),egui::FontId::proportional(10.),crate::themes::muted());
                        }
                        if (response.clicked() || response.dragged()) && let Some(p)=response.interact_pointer_pos() {
                            self.frame=(((p.x-ruler.left()-170.)/8.).max(0.) as usize).min(total-1);
                        }
                        if self.doc.extras.media.tracks.is_empty(){ui.small("Import sound to add a waveform track.");}
                        for t in 0..self.doc.extras.media.tracks.len() {
                            if t>=self.doc.extras.media.tracks.len(){break;}
                            let (row, _) =
                                ui.allocate_exact_size(Vec2::new(width, 42.), egui::Sense::hover());
                            self.media_track_ui(ui, t, row, 170., 8., total, |_| {
                                Some((t, row.top()))
                            });
                            ui.painter().vline(row.left()+170.+self.frame as f32*8.,row.y_range(),egui::Stroke::new(1.,crate::themes::accent()));
                        }
                    });
            });
        if !self.storyboard_active() {
            return;
        }
        if let Some(f) = selected {
            self.frame = f;
            self.canvas.clear_selection();
        }
        let mut panels = data.panels.to_vec();
        let mut sources: Vec<_> = (0..panels.len()).map(Some).collect();
        let mut changed = false;
        if let Some((i, name, duration)) = edit {
            panels[i].name = name;
            panels[i].duration = duration;
            changed = true;
        }
        if let Some((scene, source)) = add {
            let at = source.map_or_else(
                || {
                    panels
                        .iter()
                        .rposition(|p| p.scene == scene)
                        .map_or(panels.len(), |i| i + 1)
                },
                |i| i + 1,
            );
            panels.insert(
                at,
                Panel {
                    id: crate::features::id(),
                    scene,
                    name: format!(
                        "Panel {}",
                        panels.iter().filter(|p| p.scene == scene).count() + 1
                    ),
                    duration: source.map_or(24, |i| panels[i].duration),
                },
            );
            sources.insert(at, source);
            changed = true;
        }
        if let Some((from, to)) = reorder
            && let (Some(a), Some(b)) = (
                panels.iter().position(|p| p.id == from),
                panels.iter().position(|p| p.id == to),
            )
            && a != b
            && panels[a].scene == panels[b].scene
        {
            let p = panels.remove(a);
            let s = sources.remove(a);
            panels.insert(b, p);
            sources.insert(b, s);
            changed = true;
        }
        if let Some((from, to)) = scene_move
            && let (Some(a), Some(b)) = (
                scenes.iter().position(|s| s.id == from),
                scenes.iter().position(|s| s.id == to),
            )
            && a != b
        {
            let mut order: Vec<_> = scenes.iter().map(|s| s.id).collect();
            let id = order.remove(a);
            order.insert(b, id);
            let mut zipped: Vec<_> = panels.into_iter().zip(sources).collect();
            zipped.sort_by_key(|(p, _)| {
                order
                    .iter()
                    .position(|id| *id == p.scene)
                    .unwrap_or(usize::MAX)
            });
            (panels, sources) = zipped.into_iter().unzip();
            changed = true;
            scene_names = order
                .iter()
                .filter_map(|id| data.scene_names.iter().find(|(i, _)| i == id).cloned())
                .collect();
        }
        if let Some((id, name)) = rename_scene
            && let Some((_, title)) = scene_names.iter_mut().find(|(i, _)| *i == id)
        {
            *title = name;
            changed = true;
        }
        if new_scene {
            let id = crate::features::id();
            scene_names.push((id, format!("Scene {}", scene_names.len() + 1)));
            panels.push(Panel {
                id: crate::features::id(),
                scene: id,
                name: "Panel A".into(),
                duration: 24,
            });
            sources.push(None);
            changed = true;
        }
        if let Some(i) = delete_panel
            && panels.len() > 1
        {
            panels.remove(i);
            sources.remove(i);
            changed = true;
        }
        if changed {
            self.rebuild_storyboard_named(panels, sources, scene_names);
        }

        if ui.input(|i| i.pointer.any_released()) {
            self.storyboard.drag = None;
        }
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
        panels.insert(at + 1, panel);
        let mut sources: Vec<_> = (0..data.panels.len()).map(Some).collect();
        sources.insert(at + 1, duplicate.then_some(at));
        self.rebuild_storyboard_named(panels, sources, data.scene_names.to_vec());
    }
    pub(crate) fn storyboard_play(&mut self) {
        if self.storyboard_active() {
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
            },
        );
    }
}
