use eframe::egui::{self, Pos2, Rect, Vec2};
use std::collections::HashMap;
fn output() -> std::path::PathBuf {
    std::path::PathBuf::from(if std::env::var_os("LIBRETOON_SECOND_UX").is_some() {
        "docs/UI_UX_SECOND_BATCH_2026-12-13/evidence"
    } else {
        "docs/UI_UX_IMPLEMENTATION_2026-12-13/evidence"
    })
}
fn capture(
    name: &str,
    size: Vec2,
    scale: f32,
    setup: impl FnOnce(&egui::Context, &mut crate::Editor),
) {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(scale);
    let mut e = crate::Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    e.recovery = std::env::temp_dir().join("ux-visual-recovery.json");
    e.studio.prefs = Default::default();
    e.studio.prefs.saving.enabled = false;
    e.hub.tabs.clear();
    e.hub.active = None;
    e.add_document(
        crate::examples::project(":builtin-pip-rig")
            .unwrap()
            .unwrap(),
        None,
    );
    e.hub.home = false;
    e.onion = false;
    e.canvas.fit();
    crate::i18n::set_locale(crate::i18n::Language::English);
    crate::themes::ensure(&ctx, crate::themes::Theme::Studio);
    crate::i18n::ensure_fonts(&ctx, crate::i18n::Language::English);
    setup(&ctx, &mut e);
    let mut textures = HashMap::<egui::TextureId, egui::ColorImage>::new();
    let mut canvas = Rect::NOTHING;
    for tick in 0..20 {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                time: Some(tick as f64 / 60.),
                ..Default::default()
            },
            |ui| {
                e.workspace(ui);
                e.notice_ui(&ctx);
                if !e.hub.home {
                    egui::CentralPanel::default()
                        .frame(
                            egui::Frame::new()
                                .fill(crate::themes::palette().canvas)
                                .inner_margin(0.),
                        )
                        .show(ui, |ui| {
                            canvas = ui.available_rect_before_wrap();
                            e.canvas_ui(ui);
                        });
                }
            },
        );
        for (id, deltas) in &out.textures_delta.set {
            for delta in deltas {
                let egui::ImageData::Color(image) = &delta.image;
                if let Some([x, y]) = delta.pos {
                    if let Some(old) = textures.get_mut(id) {
                        for row in 0..image.size[1] {
                            let at = (y + row) * old.size[0] + x;
                            old.pixels[at..at + image.size[0]].copy_from_slice(
                                &image.pixels[row * image.size[0]..(row + 1) * image.size[0]],
                            );
                        }
                    }
                } else {
                    textures.insert(*id, (**image).clone());
                }
            }
        }
        if tick == 19 {
            out.textures_delta.set = textures
                .iter()
                .map(|(id, image)| {
                    (
                        *id,
                        [egui::epaint::ImageDelta::full(
                            image.clone(),
                            egui::TextureOptions::LINEAR,
                        )]
                        .into_iter()
                        .collect(),
                    )
                })
                .collect();
            let w = size.x as u32;
            let h = size.y as u32;
            let pixels = crate::exporter::raster_ui_rgb(&ctx, &mut out, w, h);
            image::save_buffer(
                output().join(format!("{name}.png")),
                &pixels,
                w,
                h,
                image::ColorType::Rgb8,
            )
            .unwrap();
        }
        out.textures_delta.clear();
    }
    println!("{name}: logical {size:?}, scale {scale}, canvas {canvas:?}");
}

#[test]
#[ignore = "Headless UI snapshots with isolated preferences"]
fn priority_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    for (name, size, board) in [
        ("animation-1366", Vec2::new(1366., 768.), false),
        (
            "animation-1366-150",
            Vec2::new(1366. / 1.5, 768. / 1.5),
            false,
        ),
        ("storyboard-1366", Vec2::new(1366., 768.), true),
        (
            "storyboard-1280-150",
            Vec2::new(1280. / 1.5, 720. / 1.5),
            true,
        ),
    ] {
        capture(name, size, 1., |_, e| {
            if board {
                e.enter_storyboard();
                e.storyboard_add_panel(true);
            }
        });
    }
    capture("export-result", Vec2::new(1366., 768.), 1., |_, e| {
        e.studio.export_result = Some(Ok(std::path::PathBuf::from("C:/Exports/My animatic.mp4")));
    });
    capture("export-error", Vec2::new(1366., 768.), 1., |_, e| {
        e.studio.export_result = Some(Err(
            "Cannot write output: access denied. Choose another destination.".into(),
        ));
    });
    capture("selection-context", Vec2::new(1366., 768.), 1., |_, e| {
        e.tool = crate::canvas::Tool::Object;
        e.layer = 0;
        e.canvas.selected = vec![(0, 0)];
    });
}

#[test]
#[ignore = "Second UI audit batch screenshots"]
fn second_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    capture("recent-colors", Vec2::new(1366., 768.), 1., |_, e| {
        e.studio.palette.open = true;
        for c in [
            [210, 60, 90, 255],
            [45, 150, 210, 255],
            [60, 180, 120, 255],
            [120, 50, 180, 255],
        ] {
            e.remember_recent_color(c);
        }
    });
    capture("library-filter", Vec2::new(1366., 768.), 1., |_, e| {
        e.feature.library = true;
        e.assets.query = "arm".into();
        e.assets.kind_filter = 1;
    });
    capture("merge-mode", Vec2::new(1366., 768.), 1., |_, e| {
        e.studio.prefs.drawing_mode = crate::object_workflow::DrawingMode::Merge;
    });
    capture("ring-thickness", Vec2::new(1366., 768.), 1., |_, e| {
        e.tool = crate::canvas::Tool::Ellipse;
        e.drawing.oval = [0., 360., 80.];
    });
    capture("mask-context", Vec2::new(1366., 768.), 1., |_, e| {
        e.layer = 0;
        e.add_shape_mask(false);
    });

    capture(
        "mask-compact",
        Vec2::new(1366. / 1.5, 768. / 1.5),
        1.,
        |_, e| {
            e.layer = 0;
            e.add_shape_mask(false);
        },
    );
    use crate::design::Icon;
    let icons = [
        ("Mirror", Icon::Mirror),
        ("Symmetry", Icon::Symmetry),
        ("Bones", Icon::Bones),
        ("IK", Icon::IK),
        ("Weight paint", Icon::WeightPaint),
        ("Auto weights", Icon::AutoWeights),
        ("Brush", Icon::Brush),
        ("Eyedropper", Icon::Eyedropper),
    ];
    let ctx = egui::Context::default();
    crate::themes::ensure(&ctx, crate::themes::Theme::Studio);
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(640., 180.))),
            ..Default::default()
        },
        |ui| {
            let p = ui.painter();
            p.rect_filled(
                Rect::from_min_size(Pos2::ZERO, Vec2::new(640., 180.)),
                0.,
                egui::Color32::from_rgb(39, 40, 44),
            );
            for (i, (name, icon)) in icons.iter().enumerate() {
                let pos = Pos2::new((i % 4) as f32 * 160. + 20., (i / 4) as f32 * 85. + 15.);
                for (dx, c) in [
                    (0., egui::Color32::LIGHT_GRAY),
                    (36., crate::themes::accent()),
                ] {
                    crate::design::draw(
                        p,
                        Rect::from_min_size(pos + Vec2::new(dx, 0.), Vec2::splat(20.)),
                        *icon,
                        c,
                    );
                }
                p.text(
                    pos + Vec2::new(0., 30.),
                    egui::Align2::LEFT_TOP,
                    *name,
                    egui::FontId::proportional(12.),
                    egui::Color32::WHITE,
                );
            }
        },
    );
    let pixels = crate::exporter::raster_ui_rgb(&ctx, &mut out, 640, 180);
    image::save_buffer(
        output().join("icon-variants.png"),
        &pixels,
        640,
        180,
        image::ColorType::Rgb8,
    )
    .unwrap();
}
