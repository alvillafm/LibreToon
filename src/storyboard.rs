//! A visual overview of the existing movie; scenes remain the source of truth.
use crate::Editor;
use eframe::egui::{self, Pos2, Vec2};
impl Editor {
    pub(crate) fn storyboard_ui(&mut self, ui: &mut egui::Ui) {
        let count = self.doc.extras.scenes.len();
        egui::Panel::bottom("storyboard").default_size(285.).resizable(true).show(ui,|ui|{
 ui.horizontal(|ui|{if crate::design::button(ui,crate::design::Icon::Tween,"Animate","Return to drawing timeline",false,true).clicked(){self.animation.storyboard_open=false;}ui.strong("Storyboard");if crate::design::button(ui,crate::design::Icon::Film,"Manage scenes","Add, rename and organize scenes",false,true).clicked(){self.animation.scenes_open=true;}
if crate::design::button(ui,crate::design::Icon::Play,"Play movie","Preview all scenes",self.playing,true).clicked(){self.animation.play_all=true;self.playing = !self.playing;self.tick=std::time::Instant::now();}});
 if count==0{ui.label("Use Manage scenes to add your first scene. Scenes become storyboard cards automatically.");return;}
 let total=crate::animation::movie_count(&self.doc);let mut global=crate::animation::movie_offset(&self.doc,self.frame);
 if ui.add(egui::Slider::new(&mut global,0..=total.saturating_sub(1)).text("Movie frame")).changed(){let (scene,frame)=crate::animation::locate(&self.doc,global);if scene!=self.doc.extras.active_scene{self.switch_scene(scene);}self.frame=frame;}
 let mut choose=None;let mut move_scene=None;let mut note=None;
 egui::ScrollArea::horizontal().id_salt("storyboard-cards").show_viewport(ui,|ui,viewport|{ui.horizontal(|ui|{for i in 0..count{let s=&self.doc.extras.scenes[i];let id=s.id;let name=s.name.clone();let doc=crate::animation::scene_doc(&self.doc,i);let frames=doc.layers.first().map_or(0,|l|l.frames.len());
 let (rect,response)=ui.allocate_exact_size(Vec2::new(220.,220.),egui::Sense::click());if !rect.intersects(viewport.translate(ui.min_rect().min.to_vec2())){continue;}
 let mut card=ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(5.)).layout(egui::Layout::top_down(egui::Align::Min)));
 card.horizontal(|ui|{ui.strong(format!("{} · {}",i+1,name));});
 let (preview,_)=card.allocate_exact_size(Vec2::new(200.,100.),egui::Sense::hover());card.painter().rect_filled(preview,4.,egui::Color32::WHITE);
 let scale=(preview.width()/doc.width as f32).min(preview.height()/doc.height as f32);let view=crate::canvas::View{center:preview.center(),stage_center:Pos2::new(doc.width as f32/2.,doc.height as f32/2.),scale,angle:0.};let painter=card.painter().with_clip_rect(preview);
 let preview_id=egui::Id::unique(("storyboard-preview",id));
 let version=(doc.layers.identity(),doc.extras.cameras.identity(),doc.extras.symbols.identity(),doc.extras.rig.bones.identity());
 type Preview=( (usize,usize,usize,usize), std::sync::Arc<Vec<(usize,usize,crate::Mark)>> );
 let cached=card.data(|d| d.get_temp::<Preview>(preview_id));
 let marks=if let Some((old,marks))=cached.filter(|(v,_)|*v==version){let _=old;marks}else{let marks=std::sync::Arc::new(crate::features::resolve_export(&doc,0,true));card.data_mut(|d|d.insert_temp(preview_id,(version,marks.clone())));marks};
 for (_,_,mark) in marks.iter().take(1000){crate::paint::draw(&painter,mark,view,false,false,None);}
 card.label(format!("{} frames · {:.2} s",frames,frames as f32/self.doc.fps.max(1) as f32));
 let mut text=self.doc.extras.storyboard_notes.get(&id).cloned().unwrap_or_default();if card.add(egui::TextEdit::singleline(&mut text).char_limit(2000).hint_text("Shot notes")).changed(){note=Some((id,text));}
 card.horizontal(|ui|{if crate::design::button(ui,crate::design::Icon::Previous,"","Move scene earlier",false,i>0).clicked(){move_scene=Some((i,i-1));}
if crate::design::button(ui,crate::design::Icon::Next,"","Move scene later",false,i+1<count).clicked(){move_scene=Some((i,i+1));}
if crate::design::button(ui,crate::design::Icon::Pen,"Edit","Animate this scene",false,true).clicked(){choose=Some(i);}});
 if response.double_clicked(){choose=Some(i);}
 }});});
 if let Some((id,text))=note{self.begin_property_edit(("shot-note",id));self.doc.extras.storyboard_notes.insert(id,text);self.recover();}
 if let Some((a,b))=move_scene{self.checkpoint();crate::animation::store_scene(&mut self.doc);let id=self.doc.extras.scenes[self.doc.extras.active_scene].id;self.doc.extras.scenes.swap(a,b);self.doc.extras.active_scene=self.doc.extras.scenes.iter().position(|s|s.id==id).unwrap_or(0);self.recover();}
 if let Some(i)=choose{self.switch_scene(i);self.animation.storyboard_open=false;}
 });
    }
}
