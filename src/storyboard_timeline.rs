//! A shared frame ruler for shots and multitrack sound. Geometry is painted only when visible.
use crate::{
    Editor,
    design::{Icon, button},
    storyboard::Panel,
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
#[derive(Clone)]
pub(crate) struct Gesture {
    id: u64,
    edge: i8,
    origin: f32,
    scroll: f32,
    duration: usize,
    base: Vec<Panel>,
}
fn color(data: &crate::storyboard::Data, id: u64) -> Color32 {
    let rgb = data
        .scene_colors
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, c)| *c)
        .unwrap_or_else(|| {
            [
                [104, 162, 210],
                [179, 138, 209],
                [100, 181, 160],
                [216, 162, 102],
            ][id as usize % 4]
        });
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}
fn resize(panels: &mut [Panel], id: u64, duration: usize) -> bool {
    let total: usize = panels.iter().map(|p| p.duration).sum();
    let Some(panel) = panels.iter_mut().find(|p| p.id == id) else {
        return false;
    };
    let available = 10000 - total + panel.duration;
    panel.duration = duration.clamp(1, available);
    true
}
fn reorder(panels: &mut Vec<Panel>, id: u64, target: u64) -> bool {
    let (Some(a), Some(b)) = (
        panels.iter().position(|p| p.id == id),
        panels.iter().position(|p| p.id == target),
    ) else {
        return false;
    };
    if a == b {
        return false;
    }
    let scene = panels[b].scene;
    let mut panel = panels.remove(a);
    panel.scene = scene;
    panels.insert(b, panel);
    true
}
impl Editor {
    pub(crate) fn storyboard_ui(&mut self, ui: &mut egui::Ui) {
        if !self.storyboard_active() {
            self.animation.storyboard_open = false;
            return;
        }
        self.poll_storyboard_recording();
        self.storyboard.cache.begin_frame();
        if self.storyboard.zoom == 0. {
            self.storyboard.zoom = 6.;
        }
        let data = self.doc.extras.storyboard.as_ref().unwrap().clone();
        let total = data.duration();
        let extent = self
            .doc
            .extras
            .media
            .tracks
            .iter()
            .map(crate::media::Track::timeline_end)
            .max()
            .unwrap_or(0)
            .max(total);
        let selected = data.panel_at(self.frame).map_or(0, |p| p.0);
        let panel = &data.panels[selected];
        let mut scene = self
            .storyboard
            .selected_scene
            .filter(|id| data.scene_names.iter().any(|(i, _)| i == id))
            .unwrap_or(panel.scene);
        let mut panels = data.panels.to_vec();
        let mut names = data.scene_names.to_vec();
        let mut changed = false;
        let mut new_scene = false;
        let mut add = false;
        let mut clone = false;
        let mut delete = false;
        let mut return_to_animation = false;
        let mut scene_color = None;
        let mut scene_move = None;
        let mut drop_panel = None;
        let mut duration_edit = None;
        let mut select = None;
        let mut fit = false;
        let mut focus_panel = None;
        let mut edit_note = None;
        let minimum = if ui.available_height() < 330. {
            90.
        } else {
            135.
        };
        egui::Panel::bottom("storyboard-timeline-v2").default_size(crate::ux::timeline_height(ui.available_height(), true)).min_size(minimum).max_size((ui.available_height()-180.).clamp(minimum,700.)).resizable(true).show(ui,|ui|{
            egui::ScrollArea::horizontal().id_salt("storyboard-transport-scroll").show(ui,|ui|{ ui.horizontal(|ui|{
                return_to_animation=button(ui,Icon::Film,if ui.available_width()<700. {""} else {"Return to animation"},"Return to the finished animation",false,true).clicked();
                if button(ui,if self.playing{Icon::Pause}else{Icon::Play},if self.playing{"Pause"}else{"Play Animatic"},"Preview panels and audio",self.playing,self.storyboard.recording.is_none()).clicked(){self.storyboard_play();}
                let recording=self.storyboard.recording.is_some();
                if button(ui,if recording{Icon::Stop}else{Icon::Microphone},if recording{"Stop recording"}else{"Record"},"Record the default microphone from the playhead. Stop to insert the take.",recording,true).clicked(){
                    self.toggle_storyboard_recording(ui.ctx());
                }
                if let Some(r)=&self.storyboard.recording {
                    ui.colored_label(Color32::LIGHT_RED,format!("● {:.1}s",r.clock.map_or(0.,|t|t.elapsed().as_secs_f32())));
                    ui.add(egui::ProgressBar::new(f32::from_bits(r.peak.load(std::sync::atomic::Ordering::Relaxed))).desired_width(70.)).on_hover_text(&r.device);
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(30));
                }
                if ui.available_width() < 500. {
                    ui.menu_button(crate::i18n::tr("Export"), |ui| { self.storyboard_export_buttons(ui); });
                    ui.menu_button(crate::i18n::tr("Audio"), |ui| { self.storyboard_audio_buttons(ui); });
                } else { self.storyboard_export_buttons(ui); self.storyboard_audio_buttons(ui); }
            }); });
            egui::ScrollArea::horizontal().id_salt("storyboard-properties-scroll").show(ui,|ui|{ ui.horizontal(|ui|{
                new_scene=button(ui,Icon::Plus,"Scene","Add a scene",false,names.len()<100).clicked();
                egui::ComboBox::from_id_salt("storyboard-scene").width(110.).selected_text(names.iter().find(|(id,_)|*id==scene).map_or("Scene",|(_,s)|s.as_str())).show_ui(ui,|ui|{for(id,name)in &names{if ui.selectable_value(&mut scene,*id,name).changed(){self.storyboard.selected_scene=Some(scene);}}});
                let mut title=names.iter().find(|(id,_)|*id==scene).map(|(_,s)|s.clone()).unwrap_or_default();
                if ui.add(egui::TextEdit::singleline(&mut title).desired_width(100.).char_limit(120)).changed()&& let Some((_,s))=names.iter_mut().find(|(id,_)|*id==scene){*s=title;changed=true;}
                let mut rgb=color(&data,scene).to_array()[..3].try_into().unwrap();
                if ui.color_edit_button_srgb(&mut rgb).on_hover_text("Scene outline color").changed(){scene_color=Some((scene,rgb));}
                add=button(ui,Icon::Plus,"Panel","New blank panel",false,panels.len()<1000).clicked();
                clone=button(ui,Icon::Copy,"","Clone selected panel",false,panels.len()<1000&&panel.scene==scene).clicked();
                delete=button(ui,Icon::Trash,"","Delete selected panel",false,panels.len()>1&&panel.scene==scene).clicked();
                let mut name=panel.name.clone();if ui.add_enabled(panel.scene==scene,egui::TextEdit::singleline(&mut name).desired_width(110.).char_limit(120)).changed(){panels[selected].name=name;changed=true;}
                let mut duration=panel.duration;
                ui.add_enabled(panel.scene==scene,egui::DragValue::new(&mut duration).range(1..=10000).suffix(" fr")).on_hover_text("Panel duration · also drag either panel edge");
                if duration!=panel.duration{resize(&mut panels,panel.id,duration);changed=true;}
                ui.separator();
                fit=button(ui,Icon::Fit,"","Fit all panels and audio",false,true).clicked();
                ui.add(egui::Slider::new(&mut self.storyboard.zoom,0.1..=32.).logarithmic(true).show_value(false).text("Zoom"));
                ui.label(format!("{} / {} · {:.2}s",self.frame+1,total,total as f32/self.doc.fps.max(1) as f32));
            }); });
            let label_width=if ui.available_width()<650. {100.} else {150.};let available=ui.available_width();
            if fit{self.storyboard.zoom=((available-label_width-16.)/extent as f32).clamp(0.1,32.);self.storyboard.scroll=0.;}
            let zoom=self.storyboard.zoom;
            // Pan at the viewport edge while dragging shots or audio, even beyond the last visible shot.
            let area=ui.available_rect_before_wrap();
            if ui.input(|i|i.pointer.primary_down()) && let Some(p)=ui.input(|i|i.pointer.latest_pos()){
                let step=if area.contains(p)&&p.x>area.right()-28.{14.}else if area.contains(p)&&p.x<area.left()+28.{-14.}else{0.};
                if step!=0.{self.storyboard.scroll=(self.storyboard.scroll+step).max(0.);ui.ctx().request_repaint();}
            }
            let scroll=egui::ScrollArea::both().id_salt("animatic-shared-timeline").min_scrolled_height(0.).auto_shrink([false,false]).horizontal_scroll_offset(self.storyboard.scroll).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).show(ui,|ui|{
                let width=(label_width+extent as f32*zoom+80.).max(available);
                let (ruler,response)=ui.allocate_exact_size(Vec2::new(width,22.),Sense::click_and_drag());
                let x0=ruler.left()+label_width;let clip=ui.clip_rect();
                let first=((clip.left()-x0)/zoom).max(0.) as usize;
                let last=(((clip.right()-x0)/zoom).max(0.) as usize+1).min(extent);
                let step=((50./zoom).ceil() as usize).max(1);
                for f in (first..last).filter(|f|f%step==0){let x=x0+f as f32*zoom;ui.painter().text(Pos2::new(x,ruler.top()+2.),egui::Align2::LEFT_TOP,format!("{}",f+1),egui::FontId::proportional(10.),crate::themes::muted());}
                if (response.clicked()||response.dragged())&&let Some(p)=response.interact_pointer_pos(){self.playing=false;self.frame=(((p.x-x0)/zoom).max(0.)as usize).min(total-1);}
                let (shots,_)=ui.allocate_exact_size(Vec2::new(width,133.),Sense::hover());
                crate::design::draw(ui.painter(),Rect::from_center_size(Pos2::new(shots.left()+14.,shots.top()+20.),Vec2::splat(18.)),Icon::StoryboardDraft,crate::themes::muted());
                ui.painter().text(Pos2::new(shots.left()+30.,shots.top()+20.),egui::Align2::LEFT_CENTER,"Panels",egui::FontId::proportional(12.),crate::themes::muted());
                let mut starts=Vec::with_capacity(data.panels.len()+1);starts.push(0);for p in &data.panels{starts.push(starts.last().unwrap()+p.duration);}
                for (id,name) in &data.scene_names {
                    let Some(a)=data.panels.iter().position(|p|p.scene==*id)else{continue;};let b=data.panels.iter().rposition(|p|p.scene==*id).unwrap()+1;
                    let rect=Rect::from_min_max(Pos2::new(x0+starts[a]as f32*zoom,shots.top()),Pos2::new(x0+starts[b]as f32*zoom-1.,shots.bottom()));
                    if !rect.intersects(clip){continue;}
                    let tint=color(&data,*id);
                    ui.painter().rect_stroke(rect,4.,Stroke::new(1.,tint.gamma_multiply(0.75)),egui::StrokeKind::Inside);
                    let header=Rect::from_min_max(rect.min,Pos2::new(rect.right(),rect.top()+22.));
                    ui.painter().rect_filled(header,3.,tint.gamma_multiply(0.12));
                    ui.painter().with_clip_rect(header.intersect(clip)).text(header.left_center()+Vec2::new(6.,0.),egui::Align2::LEFT_CENTER,name,egui::FontId::proportional(11.),tint);
                    let response=ui.interact(header,ui.scope_id().with(("scene",id)),Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Drag to reorder scenes · choose the scene color above");
                    if response.clicked(){select=Some(starts[a]);}
                    if response.drag_started(){self.storyboard.drag=Some(*id);}
                    if ui.input(|i|i.pointer.any_released()&&i.pointer.latest_pos().is_some_and(|p|header.contains(p)))&&let Some(source)=self.storyboard.drag.take(){scene_move=Some((source,*id));}
                }
                for (i,panel) in data.panels.iter().enumerate(){
                    let rect=Rect::from_min_max(Pos2::new(x0+starts[i]as f32*zoom+2.,shots.top()+25.),Pos2::new((x0+starts[i+1]as f32*zoom-2.).max(x0+starts[i]as f32*zoom+2.75),shots.bottom()-3.));
                    if !rect.intersects(clip){continue;}
                    let tint=color(&data,panel.scene);
                    ui.painter().rect_filled(rect,3.,if i==selected{tint.gamma_multiply(0.23)}else{Color32::from_gray(43)});
                    ui.painter().rect_stroke(rect,3.,Stroke::new(if i==selected{2.}else{1.},tint),egui::StrokeKind::Inside);
                    let pen=ui.painter().with_clip_rect(rect.intersect(clip));
                    pen.text(rect.left_top()+Vec2::splat(6.),egui::Align2::LEFT_TOP,format!("{} · {} fr",panel.name,panel.duration),egui::FontId::proportional(11.),Color32::WHITE);
                    if rect.width()>35. {
                        let preview=Rect::from_min_max(rect.min+Vec2::new(6.,24.),rect.max-Vec2::new(6.,6.));
                        pen.rect_filled(preview,2.,Color32::WHITE);
                        let view=crate::canvas::View{center:preview.center(),stage_center:Pos2::new(self.doc.width as f32/2.,self.doc.height as f32/2.),scale:(preview.width()/self.doc.width as f32).min(preview.height()/self.doc.height as f32),angle:0.};
                        let layers=self.doc.layers.clone();let painter=pen.with_clip_rect(preview.intersect(clip));
                        for layer in &layers{if !layer.visible{continue;}
if let Some(marks)=layer.frames.get(starts[i]){for mark in marks.iter().take(500){if !self.paint_media_image(&painter,view,mark){crate::paint::draw(&painter,mark,view,false,false,Some(&mut self.storyboard.cache));}}}}
                    }
                    let response=ui.interact(rect,ui.scope_id().with(("panel",panel.id)),Sense::click_and_drag()).on_hover_text("Drag to reorder · drag either edge to trim · Shift+wheel to scroll");
                    let pointer=ui.input(|i|i.pointer.latest_pos());
                    if response.hovered(){ui.ctx().set_cursor_icon(if pointer.is_some_and(|p|(p.x-rect.left()).min(rect.right()-p.x)<7.){egui::CursorIcon::ResizeHorizontal}else{egui::CursorIcon::Grab});}
                    if response.clicked(){select=Some(starts[i]);}
                    if response.drag_started(){let origin=ui.input(|i|i.pointer.press_origin()).unwrap_or(rect.center());let edge=if origin.x-rect.left()<7.{-1}else if rect.right()-origin.x<7.{1}else{0};self.storyboard.gesture=Some(Gesture{id:panel.id,edge,origin:origin.x,scroll:self.storyboard.scroll,duration:panel.duration,base:data.panels.to_vec()});self.playing=false;}
                    if let Some(g)=self.storyboard.gesture.as_ref().filter(|g|g.id==panel.id)
                        && g.edge!=0 && let Some(pos)=pointer {let delta=((pos.x-g.origin+self.storyboard.scroll-g.scroll)/zoom).round()as isize;let duration=g.duration.saturating_add_signed(if g.edge<0{-delta}else{delta}).max(1);duration_edit=Some((g.base.clone(),g.id,duration));}
                    if ui.input(|i|i.pointer.any_released())&&pointer.is_some_and(|p|rect.contains(p))&&let Some(g)=&self.storyboard.gesture&& g.edge==0{drop_panel=Some((g.id,panel.id));}
                }
                let (notes_row,_)=ui.allocate_exact_size(Vec2::new(width,66.),Sense::hover());
                ui.painter().text(Pos2::new(clip.left()+10.,notes_row.top()+10.),egui::Align2::LEFT_TOP,"Notes",egui::FontId::proportional(11.),crate::themes::muted());
                for(i,panel)in data.panels.iter().enumerate(){
                    let rect=Rect::from_min_max(Pos2::new(x0+starts[i]as f32*zoom+2.,notes_row.top()),Pos2::new((x0+starts[i+1]as f32*zoom-2.).max(x0+starts[i]as f32*zoom+3.),notes_row.bottom()-3.));
                    if !rect.intersects(clip){continue;}
                    if rect.width()<70.{ui.interact(rect,ui.scope_id().with(("note-tip",panel.id)),Sense::click()).on_hover_text(if panel.notes.is_empty(){"Zoom in to add panel notes"}else{&panel.notes});continue;}
                    let mut note=panel.notes.to_string();
                    ui.scope_builder(egui::UiBuilder::new().id_salt(("panel-notes",panel.id)).max_rect(rect),|ui|{
                        ui.set_clip_rect(rect.intersect(clip));
                        egui::ScrollArea::vertical().id_salt("note-scroll").max_height(rect.height()).auto_shrink([false,false]).show(ui,|ui|{
                            if ui.add(egui::TextEdit::multiline(&mut note).hint_text("Panel notes…").desired_rows(3).desired_width(rect.width()-12.).char_limit(20000)).changed(){edit_note=Some((panel.id,note));}
                        });
                    });
                }
                let count=self.doc.extras.media.tracks.len();
                let mut rows=Vec::with_capacity(count);
                for _ in 0..count{rows.push(ui.allocate_exact_size(Vec2::new(width,42.),Sense::hover()).0);}
                for(t,row)in rows.iter().copied().enumerate(){if t>=self.doc.extras.media.tracks.len(){break;}
if !row.intersects(clip)&&!ui.input(|i|i.pointer.any_down()||i.pointer.any_released()){continue;}ui.push_id(("audio-lane",t),|ui|self.media_track_ui(ui,t,row,label_width,zoom,total,|p|rows.iter().enumerate().find(|(_,r)|r.contains(p)).map(|(i,r)|(i,r.top()))));}
                if count==0{ui.small("+ Audio track · drop audio from the Library or import sound");}
                let x=x0+self.frame as f32*zoom;ui.painter().vline(x,ruler.top()..=ui.min_rect().bottom(),Stroke::new(1.2,crate::themes::accent()));
            });
            self.storyboard.scroll=scroll.state.clamped_offset().x;
        });
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.storyboard.gesture = None;
            self.storyboard.drag = None;
            return;
        }
        if let Some(f) = select {
            self.frame = f;
            self.storyboard.selected_scene = None;
            self.canvas.clear_selection();
        }
        if let Some((base, id, duration)) = duration_edit {
            panels = base;
            if resize(&mut panels, id, duration) {
                changed = panels
                    .iter()
                    .zip(data.panels.iter())
                    .any(|(a, b)| a.duration != b.duration);
            }
        }
        if let Some((id, target)) = drop_panel {
            let moved = reorder(&mut panels, id, target);
            changed |= moved;
            if moved {
                focus_panel = Some(id);
            }
        }
        if let Some((source, target)) = scene_move
            && let (Some(a), Some(b)) = (
                names.iter().position(|(id, _)| *id == source),
                names.iter().position(|(id, _)| *id == target),
            )
            && a != b
        {
            let item = names.remove(a);
            names.insert(b, item);
            panels.sort_by_key(|p| {
                names
                    .iter()
                    .position(|(id, _)| *id == p.scene)
                    .unwrap_or(usize::MAX)
            });
            changed = true;
        }
        if add || clone {
            let mut p = panel.clone();
            p.id = crate::features::id();
            p.name = if clone {
                format!("{} copy", panel.name)
            } else {
                "New panel".into()
            };
            p.scene = scene;
            if !clone {
                p.notes = Default::default();
            }
            let at = panels.iter().rposition(|p| p.scene == scene).map_or_else(
                || {
                    let rank = names.iter().position(|(id, _)| *id == scene).unwrap_or(0);
                    panels
                        .iter()
                        .position(|p| {
                            names
                                .iter()
                                .position(|(id, _)| *id == p.scene)
                                .is_some_and(|r| r > rank)
                        })
                        .unwrap_or(panels.len())
                },
                |i| {
                    if panel.scene == scene {
                        selected + 1
                    } else {
                        i + 1
                    }
                },
            );
            focus_panel = Some(p.id);
            panels.insert(at, p);
            changed = true;
        }
        if delete && panels.len() > 1 {
            panels.remove(selected);
            changed = true;
        }
        if new_scene {
            let id = crate::features::id();
            names.push((id, format!("Scene {}", names.len() + 1)));
            let panel_id = crate::features::id();
            focus_panel = Some(panel_id);
            panels.push(Panel {
                id: panel_id,
                scene: id,
                name: "Panel A".into(),
                duration: 24,
                notes: Default::default(),
            });
            changed = true;
        }
        if changed {
            let sources = panels
                .iter()
                .map(|p| {
                    data.panels
                        .iter()
                        .position(|old| old.id == p.id)
                        .or(if clone { Some(selected) } else { None })
                })
                .collect();
            self.rebuild_storyboard_named(panels, sources, names);
            if let Some(id) = focus_panel {
                let mut start = 0;
                for panel in &self.doc.extras.storyboard.as_ref().unwrap().panels {
                    if panel.id == id {
                        self.frame = start;
                        self.storyboard.selected_scene = None;
                        break;
                    }
                    start += panel.duration;
                }
            }
        }
        if let Some((id, note)) = edit_note {
            self.begin_property_edit(("panel-notes", id));
            if let Some(panel) = self
                .doc
                .extras
                .storyboard
                .as_mut()
                .unwrap()
                .panels
                .iter_mut()
                .find(|p| p.id == id)
            {
                panel.notes = note.into();
            }
            self.recover();
        }
        if let Some((id, rgb)) = scene_color {
            self.begin_property_edit(("scene-color", id));
            let colors = &mut self.doc.extras.storyboard.as_mut().unwrap().scene_colors;
            if let Some((_, c)) = colors.iter_mut().find(|(i, _)| *i == id) {
                *c = rgb;
            } else {
                colors.push((id, rgb));
            }
            self.recover();
        }
        if ui.input(|i| i.pointer.any_released()) {
            self.storyboard.gesture = None;
            self.storyboard.drag = None;
        }
        if return_to_animation {
            self.exit_storyboard();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn p(id: u64, scene: u64, duration: usize) -> Panel {
        Panel {
            id,
            scene,
            duration,
            notes: Default::default(),
            name: format!("Panel {id}"),
        }
    }
    #[test]
    fn many_panels_only_paint_visible_shots() {
        let count_shapes = |count: usize| {
            let ctx = egui::Context::default();
            let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
            e.doc = crate::fresh_document();
            e.studio.prefs.saving.enabled = false;
            e.enter_storyboard();
            let data = e.doc.extras.storyboard.as_ref().unwrap().clone();
            let scene = data.scene_names[0].0;
            let panels = (0..count)
                .map(|_| Panel {
                    id: crate::features::id(),
                    scene,
                    name: "Shot".into(),
                    duration: 24,
                    notes: Default::default(),
                })
                .collect();
            assert!(e.rebuild_storyboard_named(
                panels,
                vec![None; count],
                data.scene_names.to_vec()
            ));
            let mut size = 0;
            for _ in 0..2 {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 800.))),
                        ..Default::default()
                    },
                    |ui| e.storyboard_ui(ui),
                );
                size = out.shapes.len();
                out.textures_delta.clear();
            }
            size
        };
        let small = count_shapes(10);
        let large = count_shapes(400);
        assert!(
            large <= small + 100,
            "visible work grew from {small} to {large}"
        );
    }
    #[test]
    fn shot_edges_keep_duration_valid() {
        let mut v = vec![p(1, 1, 24), p(2, 1, 12)];
        assert!(resize(&mut v, 1, 10000));
        assert_eq!(v[0].duration, 9988);
        resize(&mut v, 2, 0);
        assert_eq!(v[1].duration, 1);
    }
    #[test]
    fn shots_move_between_scenes_without_losing_identity() {
        let mut v = vec![p(1, 1, 24), p(2, 2, 12), p(3, 2, 14)];
        assert!(reorder(&mut v, 1, 3));
        assert_eq!(v[2].id, 1);
        assert_eq!(v[2].scene, 2);
        assert_eq!(v[2].duration, 24);
    }
}
