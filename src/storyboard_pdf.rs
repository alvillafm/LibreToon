//! Native, streamed storyboard PDF export. Raster pages preserve the editor's fonts and artwork;
//! Unicode ActualText supplies searchable/accessibility text without platform PDF dependencies.
use crate::{Document, Editor, storyboard::Data};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use std::{
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};
const W: f32 = 595.;
const H: f32 = 842.;
const M: f32 = 36.;
const TEXT: f32 = W - 2. * M;
const LINE: f32 = 14.;
const BOTTOM: f32 = H - 42.;
const SCALE: f32 = 3.;
struct Pdf {
    out: BufWriter<std::fs::File>,
    position: u64,
    offsets: Vec<u64>,
    pages: Vec<usize>,
}
impl Pdf {
    fn new(path: &Path) -> Result<Self, String> {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        let mut pdf = Self {
            out: BufWriter::new(file),
            position: 0,
            offsets: vec![0; 4],
            pages: vec![],
        };
        pdf.bytes(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n")?;
        pdf.object(3, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")?;
        Ok(pdf)
    }
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.out.write_all(bytes).map_err(|e| e.to_string())?;
        self.position += bytes.len() as u64;
        Ok(())
    }
    fn id(&mut self) -> usize {
        self.offsets.push(0);
        self.offsets.len() - 1
    }
    fn object(&mut self, id: usize, bytes: &[u8]) -> Result<(), String> {
        self.offsets[id] = self.position;
        self.bytes(format!("{id} 0 obj\n").as_bytes())?;
        self.bytes(bytes)?;
        self.bytes(b"\nendobj\n")
    }
    fn stream(&mut self, id: usize, extra: &str, bytes: &[u8]) -> Result<(), String> {
        self.offsets[id] = self.position;
        self.bytes(
            format!(
                "{id} 0 obj\n<< /Length {} {extra} >>\nstream\n",
                bytes.len()
            )
            .as_bytes(),
        )?;
        self.bytes(bytes)?;
        self.bytes(b"\nendstream\nendobj\n")
    }
    fn page(&mut self, rgb: &[u8], semantic: &str) -> Result<(), String> {
        let width = (W * SCALE) as u32;
        let height = (H * SCALE) as u32;
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 94)
            .encode(rgb, width, height, image::ExtendedColorType::Rgb8)
            .map_err(|e| e.to_string())?;
        let image = self.id();
        self.stream(image,&format!("/Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode"),&jpeg)?;
        let content = self.id();
        let text: String = std::iter::once(0xfeff)
            .chain(semantic.encode_utf16())
            .map(|v| format!("{v:04X}"))
            .collect();
        self.stream(content,"",format!("q {W} 0 0 {H} 0 0 cm /Artwork Do Q\n/Span << /ActualText <{text}> >> BDC\nBT /Text 10 Tf 3 Tr 36 36 Td (.) Tj ET\nEMC").as_bytes())?;
        let page = self.id();
        self.object(page,format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W} {H}] /Resources << /XObject << /Artwork {image} 0 R >> /Font << /Text 3 0 R >> >> /Contents {content} 0 R >>").as_bytes())?;
        self.pages.push(page);
        Ok(())
    }
    fn finish(mut self) -> Result<(), String> {
        self.object(1, b"<< /Type /Catalog /Pages 2 0 R /Lang (en) >>")?;
        let kids = self
            .pages
            .iter()
            .map(|id| format!("{id} 0 R "))
            .collect::<String>();
        self.object(
            2,
            format!(
                "<< /Type /Pages /Count {} /Kids [{kids}] >>",
                self.pages.len()
            )
            .as_bytes(),
        )?;
        let xref = self.position;
        self.bytes(format!("xref\n0 {}\n0000000000 65535 f \n", self.offsets.len()).as_bytes())?;
        for offset in self.offsets.iter().skip(1).copied().collect::<Vec<_>>() {
            self.bytes(format!("{offset:010} 00000 n \n").as_bytes())?;
        }
        self.bytes(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                self.offsets.len()
            )
            .as_bytes(),
        )?;
        self.out.flush().map_err(|e| e.to_string())?;
        self.out.get_ref().sync_all().map_err(|e| e.to_string())
    }
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
struct Item {
    title: String,
    meta: String,
    image: Arc<egui::ColorImage>,
    notes: Arc<str>,
    offset: usize,
    rows: usize,
    y: f32,
    title_height: f32,
    continued: bool,
}
struct Page {
    scene: String,
    items: Vec<Item>,
}
fn job(text: &str, size: f32, width: f32, line: Option<f32>) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    job.append(
        text,
        0.,
        egui::TextFormat {
            font_id: egui::FontId::proportional(size),
            color: Color32::from_gray(38),
            line_height: line,
            ..Default::default()
        },
    );
    job
}
fn fonts() -> egui::Context {
    let ctx = egui::Context::default();
    crate::i18n::ensure_fonts(&ctx, crate::i18n::Language::English);
    let mut initial = ctx.run_ui(Default::default(), |_| {});
    initial.textures_delta.clear();
    ctx
}
fn height(ctx: &egui::Context, text: &str, size: f32, line: Option<f32>) -> f32 {
    ctx.fonts_mut(|f| f.layout_job(job(text, size, TEXT, line)))
        .size()
        .y
}
fn header(ctx: &egui::Context, title: &str, scene: &str) -> f32 {
    44. + height(ctx, title, 18., None) + 10. + height(ctx, scene, 12., None) + 18.
}
fn paint_page(page: &Page, title: &str, fps: u32, index: usize) -> Vec<u8> {
    let ctx = egui::Context::default();
    crate::i18n::ensure_fonts(&ctx, crate::i18n::Language::English);
    let images: Vec<_> = page
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            ctx.load_texture(
                format!("panel-{i}"),
                (*item.image).clone(),
                egui::TextureOptions::LINEAR,
            )
        })
        .collect();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(W * SCALE, H * SCALE),
            )),
            ..Default::default()
        },
        |ui| {
            let p = ui.painter();
            p.rect_filled(
                Rect::from_min_size(Pos2::ZERO, Vec2::new(W * SCALE, H * SCALE)),
                0.,
                Color32::WHITE,
            );
            let text = |p: &egui::Painter,
                        pos: Pos2,
                        value: &str,
                        size: f32,
                        width: f32,
                        line: Option<f32>| {
                let galley = ui.fonts_mut(|f| {
                    f.layout_job(job(
                        value,
                        size * SCALE,
                        width * SCALE,
                        line.map(|n| n * SCALE),
                    ))
                });
                p.galley(pos * SCALE, galley, Color32::from_gray(38));
            };
            text(p, Pos2::new(M, 23.), "STORYBOARD", 9., TEXT, None);
            text(p, Pos2::new(M, 44.), title, 18., TEXT, None);
            let title_height = ui
                .fonts_mut(|f| f.layout_job(job(title, 18. * SCALE, TEXT * SCALE, None)))
                .size()
                .y
                / SCALE;
            text(
                p,
                Pos2::new(M, 44. + title_height + 10.),
                &page.scene,
                12.,
                TEXT,
                None,
            );
            for (item, texture) in page.items.iter().zip(images.iter()) {
                text(p, Pos2::new(M, item.y), &item.title, 11., TEXT, None);
                text(
                    p,
                    Pos2::new(M, item.y + item.title_height + 2.),
                    &item.meta,
                    9.,
                    TEXT,
                    None,
                );
                let top = item.y + item.title_height + 18.;
                let image_height = if item.continued { 100. } else { 225. };
                let rect = Rect::from_min_size(
                    Pos2::new(M, top) * SCALE,
                    Vec2::new(TEXT, image_height) * SCALE,
                );
                p.rect_stroke(
                    rect,
                    0.,
                    egui::Stroke::new(SCALE * 0.5, Color32::from_gray(190)),
                    egui::StrokeKind::Inside,
                );
                let scale = (rect.width() / item.image.size[0] as f32)
                    .min(rect.height() / item.image.size[1] as f32);
                let bounds = Rect::from_center_size(
                    rect.center(),
                    Vec2::new(item.image.size[0] as f32, item.image.size[1] as f32) * scale,
                );
                p.image(
                    texture.id(),
                    bounds,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                    Color32::WHITE,
                );
                let notes_top = top + image_height + 9.;
                let clip = Rect::from_min_size(
                    Pos2::new(M, notes_top) * SCALE,
                    Vec2::new(TEXT, item.rows as f32 * LINE) * SCALE,
                );
                if item.notes.is_empty() {
                    text(p, Pos2::new(M, notes_top), "Notes", 9., TEXT, None);
                } else {
                    text(
                        &p.with_clip_rect(clip),
                        Pos2::new(M, notes_top - item.offset as f32 * LINE),
                        &item.notes,
                        10.,
                        TEXT,
                        Some(LINE),
                    );
                }
                p.hline(
                    M * SCALE..=(W - M) * SCALE,
                    (notes_top + item.rows as f32 * LINE + 8.) * SCALE,
                    egui::Stroke::new(0.5 * SCALE, Color32::from_gray(210)),
                );
            }
            text(
                p,
                Pos2::new(M, H - 25.),
                &format!("LibreToon | {fps} fps"),
                8.,
                TEXT,
                None,
            );
            text(
                p,
                Pos2::new(W - M - 65., H - 25.),
                &format!("Page {index}"),
                8.,
                65.,
                None,
            );
        },
    );
    crate::exporter::raster_ui_rgb(&ctx, &mut output, (W * SCALE) as u32, (H * SCALE) as u32)
}
pub(crate) fn write(
    doc: &Document,
    data: &Data,
    title: &str,
    path: &Path,
    progress: &AtomicUsize,
    cancel: &AtomicBool,
) -> Result<usize, String> {
    if !data.valid()
        || doc
            .layers
            .first()
            .is_none_or(|l| l.frames.len() != data.duration())
    {
        return Err("Invalid storyboard snapshot".into());
    }
    let temporary = Temp(path.with_file_name(format!(
        ".libretoon-storyboard-{}.tmp",
        crate::features::id()
    )));
    let mut pdf = Pdf::new(&temporary.0)?;
    let layout = fonts();
    let art = fonts();
    let mut cache = crate::paint::RenderCache::default();
    let mut clock = 0;
    let mut count = 0;
    let flush = |page: &mut Page, pdf: &mut Pdf, count: &mut usize| -> Result<(), String> {
        if page.items.is_empty() {
            return Ok(());
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Storyboard PDF export cancelled".into());
        }
        *count += 1;
        let rgb = paint_page(page, title, doc.fps, *count);
        let mut semantic = format!("{title}\n{}\n", page.scene);
        for item in &page.items {
            semantic.push_str(&format!("{}\n{}\n", item.title, item.meta));
            if !item.continued {
                semantic.push_str(&item.notes);
                semantic.push('\n');
            }
        }
        pdf.page(&rgb, &semantic)?;
        page.items.clear();
        Ok(())
    };
    let mut page = Page {
        scene: String::new(),
        items: vec![],
    };
    let mut y = 0.;
    let mut scene_id = None;
    for (index, panel) in data.panels.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Storyboard PDF export cancelled".into());
        }
        let scene = data
            .scene_names
            .iter()
            .find(|(id, _)| *id == panel.scene)
            .map(|(_, n)| n.as_str())
            .unwrap_or("Scene");
        if scene_id != Some(panel.scene) {
            scene_id = Some(panel.scene);
            flush(&mut page, &mut pdf, &mut count)?;
            page.scene = scene.into();
            y = header(&layout, title, scene);
        }
        let width = 1260;
        let art_height = (1260. * doc.height as f32 / doc.width.max(1) as f32)
            .round()
            .clamp(1., 1260.) as u32;
        let rgb = crate::exporter::raster(doc, clock, width, art_height, &art, &mut cache);
        let image = Arc::new(egui::ColorImage::from_rgb(
            [width as usize, art_height as usize],
            &rgb,
        ));
        let rows = if panel.notes.is_empty() {
            2
        } else {
            (height_text(&layout, &panel.notes) / LINE).ceil().max(1.) as usize
        };
        let mut offset = 0;
        while offset < rows {
            let continued = offset > 0;
            let name = format!(
                "{:02}  {}{}",
                index + 1,
                panel.name,
                if continued { " (continued)" } else { "" }
            );
            let title_height = height(&layout, &name, 11., None);
            let base = title_height + 18. + if continued { 100. } else { 225. } + 9. + 18.;
            if BOTTOM - y - base < LINE {
                flush(&mut page, &mut pdf, &mut count)?;
                y = header(&layout, title, scene);
            }
            let fit = ((BOTTOM - y - base) / LINE).floor().max(1.) as usize;
            let take = fit.min(rows - offset);
            page.items.push(Item {
                title: name,
                meta: format!(
                    "Frames {}-{} | {} frames | {:.2} s",
                    clock + 1,
                    clock + panel.duration,
                    panel.duration,
                    panel.duration as f32 / doc.fps.max(1) as f32
                ),
                image: image.clone(),
                notes: panel.notes.clone(),
                offset,
                rows: take,
                y,
                title_height,
                continued,
            });
            y += base + take as f32 * LINE;
            offset += take;
            progress.store(
                (index * 1000 + offset * 1000 / rows) / data.panels.len().max(1),
                Ordering::Relaxed,
            );
            if offset < rows {
                flush(&mut page, &mut pdf, &mut count)?;
                y = header(&layout, title, scene);
            }
        }
        clock += panel.duration;
    }
    flush(&mut page, &mut pdf, &mut count)?;
    if cancel.load(Ordering::Relaxed) {
        return Err("Storyboard PDF export cancelled".into());
    }
    pdf.finish()?;
    std::fs::rename(&temporary.0, path).map_err(|e| e.to_string())?;
    progress.store(1000, Ordering::Relaxed);
    Ok(count)
}
fn height_text(ctx: &egui::Context, text: &str) -> f32 {
    height(ctx, text, 10., Some(LINE))
}
impl Editor {
    fn storyboard_pdf_snapshot(&self) -> Result<(Document, Box<Data>), String> {
        let doc = self.animatic_document();
        let mut data = self
            .doc
            .extras
            .storyboard
            .clone()
            .ok_or("No storyboard is open")?;
        // Metadata changes immediately, while persisted layers are refreshed only on save/exit.
        // Validate and render the same current workspace snapshot, without copying drawings.
        data.layers = doc.layers.clone();
        data.folders = doc.extras.folders.clone();
        data.audio = doc.extras.media.tracks.clone();
        Ok((doc, data))
    }
    pub(crate) fn export_storyboard_pdf(&mut self, ctx: &egui::Context) {
        if !self.storyboard_active() || self.studio.export_job.is_some() {
            return;
        }
        self.finish_pending_pen();
        self.finish_raster_stroke();
        self.sync_exposures();
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Storyboard PDF", &["pdf"])
            .set_file_name("storyboard.pdf")
            .save_file()
        else {
            return;
        };
        let (doc, data) = match self.storyboard_pdf_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.status = format!("PDF export failed: {error}");
                self.studio.export_result = Some(Err(self.status.clone()));
                return;
            }
        };
        let path = if path.extension().is_none() {
            path.with_extension("pdf")
        } else {
            path
        };
        let title = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Storyboard".into());
        self.studio.export_outputs = vec![path.clone()];
        self.studio.export_started = Some(std::time::Instant::now());
        self.studio.export_batch_total = 1;
        self.studio.export_batch_index.store(0, Ordering::Relaxed);
        self.studio.export_progress.store(0, Ordering::Relaxed);
        self.studio.export_cancel.store(false, Ordering::Relaxed);
        let progress = self.studio.export_progress.clone();
        let cancel = self.studio.export_cancel.clone();
        let (send, receive) = std::sync::mpsc::channel();
        self.studio.export_result = None;
        self.studio.export_job = Some(receive);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = write(&doc, &data, &title, &path, &progress, &cancel)
                .map(|_| path.clone())
                .map_err(|error| {
                    format!(
                        "PDF export failed: {error}\nDestination: {}",
                        path.display()
                    )
                });
            let _ = send.send(result);
            ctx.request_repaint();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edited_workspace_snapshot_uses_current_layers_before_saving() {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::fresh_document();
        e.studio.prefs.saving.enabled = false;
        e.enter_storyboard();
        e.storyboard_add_panel(true);
        assert!(!e.doc.extras.storyboard.as_ref().unwrap().valid());
        let (doc, data) = e.storyboard_pdf_snapshot().unwrap();
        assert!(data.valid());
        assert_eq!(doc.layers[0].frames.len(), data.duration());
        assert_eq!(data.panels.len(), 2);
        let mut panels = data.panels.to_vec();
        panels[0].duration = 31;
        assert!(e.rebuild_storyboard(panels, vec![Some(0), Some(1)]));
        let (doc, data) = e.storyboard_pdf_snapshot().unwrap();
        assert!(data.valid());
        assert_eq!(doc.layers[0].frames.len(), 55);
        assert_eq!(data.duration(), 55);
    }
    #[test]
    #[ignore = "end-to-end PDF export from an edited, unsaved storyboard workspace"]
    fn unsaved_workspace_pdf_export() {
        let mut e = Editor::new(&eframe::CreationContext::_new_kittest(
            egui::Context::default(),
        ));
        e.doc = crate::fresh_document();
        e.studio.prefs.saving.enabled = false;
        e.enter_storyboard();
        e.storyboard_add_panel(false);
        e.doc.extras.storyboard.as_mut().unwrap().panels[1].notes =
            "Unsaved panel annotation".into();
        let (doc, data) = e.storyboard_pdf_snapshot().unwrap();
        let path = Path::new("target/qa/storyboard-unsaved-export.pdf");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        assert!(
            write(
                &doc,
                &data,
                "Unsaved storyboard",
                path,
                &AtomicUsize::new(0),
                &AtomicBool::new(false)
            )
            .unwrap()
                > 0
        );
        assert!(std::fs::read(path).unwrap().starts_with(b"%PDF-1.7"));
    }
    fn fixture() -> (Document, Data) {
        let mut doc = crate::fresh_document();
        doc.width = 640;
        doc.height = 360;
        doc.fps = 24;
        let mut data = Data {
            scene_names: vec![
                (1, "Opening · Inicio".into()),
                (2, "Close-up · 接写".into()),
            ]
            .into(),
            ..Default::default()
        };
        let notes = [
            "¡Acción! El búho mira a cámara.\nDialogue: Hello!".into(),
            "Camera pans left.\nSound: wind.".into(),
            "カメラがゆっくり近づく。\n目を閉じる。".into(),
            (1..=70)
                .map(|i| format!("Line {i}: Detailed animation and dialogue direction.\n"))
                .collect::<String>()
                + "END OF ANNOTATIONS",
        ];
        doc.layers[0].frames.clear();
        doc.layers[0].options.keys.clear();
        for (i, note) in notes.into_iter().enumerate() {
            data.panels.push(crate::storyboard::Panel {
                id: i as u64 + 10,
                scene: if i < 2 { 1 } else { 2 },
                name: format!("Panel {}", i + 1),
                duration: 24,
                notes: note.into(),
            });
            let shape = crate::rectangle::create(
                Pos2::new(100., 70.),
                Pos2::new(540., 290.),
                [35.; 4],
                &crate::Mark {
                    fill: Some(
                        [
                            [90, 130, 220, 255],
                            [220, 130, 90, 255],
                            [110, 180, 120, 255],
                            [170, 110, 200, 255],
                        ][i],
                    ),
                    stroke: false,
                    ..Default::default()
                },
            );
            let marks: crate::shared::SharedVec<crate::Mark> = vec![shape].into();
            for f in 0..24 {
                doc.layers[0].frames.push(marks.clone());
                doc.layers[0].options.keys.push(f == 0);
            }
        }
        data.layers = doc.layers.clone();
        (doc, data)
    }
    #[test]
    fn cancelled_pdf_preserves_existing_file() {
        let (doc, data) = fixture();
        let path =
            std::env::temp_dir().join(format!("storyboard-cancel-{}.pdf", crate::features::id()));
        std::fs::write(&path, b"existing PDF").unwrap();
        assert!(
            write(
                &doc,
                &data,
                "Test",
                &path,
                &AtomicUsize::new(0),
                &AtomicBool::new(true)
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"existing PDF");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    #[ignore = "renders native storyboard PDF for Poppler layout and Unicode verification"]
    fn storyboard_pdf_visual_qa() {
        let (doc, data) = fixture();
        let path = Path::new("target/qa/storyboard-notes.pdf");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let progress = AtomicUsize::new(0);
        let pages = write(
            &doc,
            &data,
            "The Owl · Storyboard",
            path,
            &progress,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(pages >= 4);
        assert_eq!(progress.load(Ordering::Relaxed), 1000);
        assert!(std::fs::metadata(path).unwrap().len() > 10000);
    }
}
