use eframe::egui::{self, Pos2, Rect, Vec2};
use std::collections::HashMap;
fn output() -> std::path::PathBuf {
    std::path::PathBuf::from(if std::env::var_os("LIBRETOON_EIGHTH_UX").is_some() {
        "docs/UI_UX_EIGHTH_BATCH_2026-12-14/evidence"
    } else if std::env::var_os("LIBRETOON_SEVENTH_UX").is_some() {
        "docs/UI_UX_SEVENTH_BATCH_2026-12-14/evidence"
    } else if std::env::var_os("LIBRETOON_SIXTH_UX").is_some() {
        "docs/UI_UX_SIXTH_BATCH_2026-12-14/evidence"
    } else if std::env::var_os("LIBRETOON_FIFTH_UX").is_some() {
        "docs/UI_UX_FIFTH_BATCH_2026-12-14/evidence"
    } else if std::env::var_os("LIBRETOON_FOURTH_UX").is_some() {
        "docs/UI_UX_FOURTH_BATCH_2026-12-13/evidence"
    } else if std::env::var_os("LIBRETOON_THIRD_UX").is_some() {
        "docs/UI_UX_THIRD_BATCH_2026-12-13/evidence"
    } else if std::env::var_os("LIBRETOON_SECOND_UX").is_some() {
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
        let events = if name == "corner-focus" && tick > 2 {
            ctx.data(|d| d.get_temp::<Rect>(egui::Id::unique("test-corner-field").with(0usize)))
                .map_or_else(Vec::new, |r| vec![egui::Event::PointerMoved(r.center())])
        } else if name == "delete-preview" && (tick == 3 || tick == 4) {
            ctx.data(|d| d.get_temp::<Rect>(egui::Id::unique("test-delete-preview-checkbox")))
                .map_or_else(Vec::new, |r| {
                    let pos = r.center();
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed: tick == 3,
                            modifiers: Default::default(),
                        },
                    ]
                })
        } else {
            vec![]
        };
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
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

#[test]
#[ignore = "Headless Property Curves review"]
fn third_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    for (name, width, empty, timing) in [
        ("values-1366", 1366., false, false),
        ("values-compact", 1024., false, false),
        ("values-light", 1366., false, false),
        ("empty-values", 1366., true, false),
        ("timing", 1366., false, true),
    ] {
        capture(name, Vec2::new(width, 768.), 1., |ctx, e| {
            if name == "values-light" {
                e.studio.prefs.theme = crate::themes::Theme::Paper;
                crate::themes::ensure(ctx, crate::themes::Theme::Paper);
            }
            e.doc = crate::fresh_document();
            e.layer = 0;
            e.frame = 0;
            e.tool = crate::canvas::Tool::Select;
            let mut mark = crate::rectangle::create(
                Pos2::new(180., 180.),
                Pos2::new(600., 450.),
                [40.; 4],
                &crate::Mark {
                    fill: Some([90, 70, 210, 255]),
                    ..Default::default()
                },
            );
            mark.style.track = 42;
            e.doc.layers[0].frames[0] = vec![mark].into();
            e.doc.layers[0].options.property_channels = vec![crate::property_channels::Object {
                track: 42,
                channels: vec![crate::property_channels::Channel {
                    property: 0,
                    interpolation: crate::property_channels::Interpolation::Bezier,
                    keys: vec![
                        crate::property_channels::Key {
                            frame: 0,
                            value: 390.,
                            incoming: 0.,
                            outgoing: 25.,
                            linked: true,
                        },
                        crate::property_channels::Key {
                            frame: 23,
                            value: 700.,
                            incoming: 0.,
                            outgoing: 0.,
                            linked: true,
                        },
                    ]
                    .into(),
                    ..Default::default()
                }]
                .into(),
            }]
            .into();
            e.canvas.selected = if empty { vec![] } else { vec![(0, 0)] };
            if timing {
                e.doc.layers[0].options.tweens = vec![crate::animation::Tween {
                    start: 0,
                    end: 23,
                    shape: false,
                    curve: Default::default(),
                }]
                .into();
                e.animation.graph_open = true;
                e.animation.graph_values = false;
            } else {
                ctx.data_mut(|d| d.insert_temp(egui::Id::unique("absolute-curves-open"), true));
            }
        });
    }
}

#[test]
#[ignore = "Fourth UX batch storyboard and audio snapshots"]
fn fourth_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    for (name, size, notes, light, zoom) in [
        ("storyboard-audio", Vec2::new(1366., 900.), false, false, 6.),
        (
            "storyboard-compact",
            Vec2::new(1024., 768.),
            false,
            false,
            2.,
        ),
        ("full-notes", Vec2::new(1366., 900.), true, false, 1.),
        ("storyboard-light", Vec2::new(1366., 900.), false, true, 6.),
    ] {
        capture(name, size, 1., |ctx, e| {
            if light {
                e.studio.prefs.theme = crate::themes::Theme::Paper;
                crate::themes::ensure(ctx, crate::themes::Theme::Paper);
            }
            e.enter_storyboard();
            e.storyboard_add_panel(true);
            e.storyboard_add_panel(true);
            let data = e.doc.extras.storyboard.as_ref().unwrap().clone();
            let mut panels = data.panels.to_vec();
            panels[0].name = "Wide shot".into();
            panels[0].notes="Establish the forest. A distant voice calls.\nCamera slowly moves towards the character.".into();
            panels[1].name = "Reaction".into();
            panels[1].notes = "Hold expression. Pause before the reply.".into();
            panels[1].duration = 12;
            panels[2].name = "Close up".into();
            panels[2].duration = 48;
            e.rebuild_storyboard_named(
                panels,
                (0..data.panels.len()).map(Some).collect(),
                data.scene_names.to_vec(),
            );
            e.frame = 0;
            e.storyboard.zoom = zoom;
            e.storyboard.notes_open = notes;
            e.add_storyboard_audio_track();
            let mut wav = b"RIFF".to_vec();
            wav.extend(16036_u32.to_le_bytes());
            wav.extend(b"WAVEfmt ");
            wav.extend(16_u32.to_le_bytes());
            wav.extend(1_u16.to_le_bytes());
            wav.extend(1_u16.to_le_bytes());
            wav.extend(8000_u32.to_le_bytes());
            wav.extend(16000_u32.to_le_bytes());
            wav.extend(2_u16.to_le_bytes());
            wav.extend(16_u16.to_le_bytes());
            wav.extend(b"data");
            wav.extend(16000_u32.to_le_bytes());
            wav.resize(16044, 0);
            let asset = crate::media::imported_audio(wav, "Narration.wav".into()).unwrap();
            let mut data = serde_json::to_value(&asset).unwrap();
            data["peaks"] = serde_json::json!(
                (0..128)
                    .map(|i| ((i as f32 * 0.7).sin().abs() * 200.) as u8)
                    .collect::<Vec<_>>()
            );
            let asset = serde_json::from_value(data).unwrap();
            e.doc.extras.media.tracks[0] = crate::media::imported_sound_track(
                "Dialogue — narration".into(),
                vec![(&asset, 0, 0, 24), (&asset, 36, 0, 24)],
                e.doc.fps,
            )
            .unwrap();
            e.doc.extras.media.assets.push(asset);
            for (name, key) in [("Music", "hidden"), ("Ambience", "locked")] {
                let mut data =
                    serde_json::to_value(crate::media::empty_audio_track(name.into())).unwrap();
                data[key] = serde_json::json!(true);
                e.doc
                    .extras
                    .media
                    .tracks
                    .push(serde_json::from_value(data).unwrap());
            }
        });
    }
}

#[test]
#[ignore = "Fifth UX batch inspector and drawing snapshots"]
fn fifth_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    for (name, width, tool) in [
        ("brush-basics", 1366., crate::canvas::Tool::Brush),
        ("mixed-selection", 1366., crate::canvas::Tool::Select),
        ("corner-focus", 1366., crate::canvas::Tool::Select),
        ("delete-preview", 1366., crate::canvas::Tool::Select),
        ("mixed-light", 1366., crate::canvas::Tool::Select),
        ("width-controls", 1366., crate::canvas::Tool::Width),
        ("rectangle-corners", 1024., crate::canvas::Tool::Rectangle),
        ("node-controls", 1366., crate::canvas::Tool::Node),
        ("fill-trim", 1366., crate::canvas::Tool::Trim),
        ("bucket-scope", 1024., crate::canvas::Tool::Bucket),
        ("text-compact", 1024., crate::canvas::Tool::Text),
    ] {
        capture(
            name,
            Vec2::new(width, if name == "corner-focus" { 1100. } else { 900. }),
            1.,
            |ctx, e| {
                if name == "mixed-light" {
                    e.studio.prefs.theme = crate::themes::Theme::Paper;
                    crate::themes::ensure(ctx, crate::themes::Theme::Paper);
                }
                e.doc = crate::fresh_document();
                e.layer = 0;
                e.frame = 0;
                e.tool = tool;
                let a = crate::rectangle::create(
                    Pos2::new(200., 120.),
                    Pos2::new(460., 380.),
                    [20., 40., 60., 30.],
                    &crate::Mark {
                        fill: Some([96, 83, 195, 170]),
                        width: 4.,
                        ..Default::default()
                    },
                );
                let b = crate::rectangle::create(
                    Pos2::new(520., 120.),
                    Pos2::new(780., 380.),
                    [50., 10., 40., 10.],
                    &crate::Mark {
                        fill: Some([45, 160, 180, 255]),
                        width: 8.,
                        ..Default::default()
                    },
                );
                e.doc.layers[0].frames[0] = vec![a, b].into();
                if matches!(
                    tool,
                    crate::canvas::Tool::Select
                        | crate::canvas::Tool::Node
                        | crate::canvas::Tool::Width
                ) {
                    e.canvas.selected = vec![(0, 0), (0, 1)];
                }
                if name == "corner-focus" {
                    e.doc.layers[0].frames[0].truncate(1);
                    e.doc.layers[0].frames[0][0].stroke = false;
                    e.doc.layers[0].frames[0][0].style.linked_outline_fill = false;
                    e.canvas.selected = vec![(0, 0)];
                }
                if tool == crate::canvas::Tool::Node {
                    e.select_all_nodes();
                }
                if tool == crate::canvas::Tool::Rectangle {
                    e.drawing.corner_radii = Some([20., 40., 60., 30.]);
                }
                if tool == crate::canvas::Tool::Trim {
                    e.vector_trim.remove_fill = true;
                }
                if tool == crate::canvas::Tool::Bucket {
                    e.feature.frame_selection = Some((0, 0, 12));
                    e.doc.layers[0].init_keys();
                    e.doc.layers[0].options.keys[12] = true;
                    e.feature.bucket_range_armed = true;
                }
            },
        );
    }
}

#[test]
#[ignore = "Sixth UX batch rigging, lighting and effect snapshots"]
fn sixth_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    for (name, width) in [
        ("rig-build", 1366.),
        ("rig-pose", 1024.),
        ("rig-weights", 1366.),
        ("point-light", 1366.),
        ("spot-light-compact", 1024.),
        ("fx-order", 1366.),
        ("fx-preview-light", 1024.),
    ] {
        capture(name, Vec2::new(width, 900.), 1., |ctx, e| {
            e.frame = 0;
            if name.starts_with("rig-") {
                e.tool = crate::canvas::Tool::Bones;
                e.rigging.bone = e.doc.extras.rig.bones.first().map(|b| b.id);
                e.rigging.create = name == "rig-build";
                e.rigging.paint = name == "rig-weights";
            } else {
                e.doc = crate::fresh_document();
                e.layer = 0;
                e.doc.layers[0].frames[0].push(crate::rectangle::create(
                    Pos2::new(200., 120.),
                    Pos2::new(580., 400.),
                    [35.; 4],
                    &crate::Mark {
                        fill: Some([130, 105, 205, 255]),
                        ..Default::default()
                    },
                ));
                let mut layer = e.doc.layers[0].clone();
                layer.frames.iter_mut().for_each(|f| f.clear());
                if name.contains("light") && !name.starts_with("fx") {
                    layer.name = "Key light".into();
                    layer.options.light = Some(crate::light::Light::new(
                        e.doc.width,
                        e.doc.height,
                        if name.starts_with("spot") {
                            crate::light::Kind::Spot
                        } else {
                            crate::light::Kind::Point
                        },
                    ));
                } else {
                    layer.name = "Character grade".into();
                    layer.options.adjustment = Some(
                        vec![
                            crate::post::Effect::new(crate::post::Kind::Hue),
                            crate::post::Effect::new(crate::post::Kind::Glow),
                            crate::post::Effect::new(crate::post::Kind::Gaussian),
                        ]
                        .into(),
                    );
                }
                e.doc.layers.push(layer);
                e.layer = 1;
                if name == "fx-preview-light" {
                    e.post.hidden = true;
                    e.studio.prefs.theme = crate::themes::Theme::Paper;
                    crate::themes::ensure(ctx, crate::themes::Theme::Paper);
                }
            }
        });
    }
}

#[test]
#[ignore = "Seventh UX batch shortcuts, preferences and icon snapshots"]
fn seventh_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    let prefs = crate::studio::Preferences::default();
    let mut inventory = "Family\tCommand\tBinding\n".to_string();
    for (tool, binding) in crate::studio::TOOLS.iter().zip(&prefs.bindings) {
        inventory.push_str(&format!("Tools\t{}\t{}\n", tool.name(), binding.label()));
    }
    for (action, binding) in crate::shortcuts::ACTIONS.iter().zip(&prefs.actions) {
        inventory.push_str(&format!(
            "{}\t{}\t{}\n",
            action.family(),
            action.name(),
            binding.label()
        ));
    }
    std::fs::write(output().join("COMMANDS.tsv"), inventory).unwrap();

    for (name, width, filter, family, unassigned, conflicts) in [
        ("shortcuts-all", 1366., "", 0, false, false),
        ("shortcuts-nodes", 1024., "", 4, true, false),
        ("shortcuts-search", 1024., "Ctrl+G", 0, false, false),
        ("shortcuts-conflict", 1366., "", 0, false, true),
        ("preferences-compact", 700., "", 7, false, false),
        ("shortcuts-light", 1366., "", 6, false, false),
    ] {
        capture(
            name,
            Vec2::new(width, if width < 800. { 600. } else { 900. }),
            1.,
            |ctx, e| {
                e.studio.preferences_open = true;
                e.studio.preference_category = 1;
                e.studio.shortcut_filter = filter.into();
                e.studio.shortcut_ui.family = family;
                e.studio.shortcut_ui.unassigned = unassigned;
                e.studio.shortcut_ui.conflicts = conflicts;
                if conflicts {
                    e.studio.prefs.bindings[0] = e.studio.prefs.bindings[1].clone();
                }
                if name == "shortcuts-light" {
                    e.studio.prefs.theme = crate::themes::Theme::Paper;
                    crate::themes::ensure(ctx, crate::themes::Theme::Paper);
                }
            },
        );
    }
    capture("drawing-icons", Vec2::new(1366., 900.), 1., |_, e| {
        e.tool = crate::canvas::Tool::Trim;
    });
}

#[test]
#[ignore = "Seventh UX icon atlas at actual UI sizes"]
fn seventh_icon_atlas() {
    use crate::design::Icon;
    std::fs::create_dir_all(output()).unwrap();
    let ctx = egui::Context::default();
    crate::themes::ensure(&ctx, crate::themes::Theme::Studio);
    let icons = [
        ("Properties panel", Icon::PropertiesPanel),
        ("Hide panel", Icon::HidePanel),
        ("Scenes", Icon::Scenes),
        ("Animation clips", Icon::AnimationClips),
        ("Vector trim", Icon::VectorTrim),
        ("PDF", Icon::Pdf),
        ("Exposure sheet", Icon::ExposureSheet),
        ("Width", Icon::Width),
        ("Puppet pins", Icon::Puppet),
        ("Character", Icon::Head),
        ("Keyboard", Icon::Keyboard),
        ("Performance", Icon::Performance),
    ];
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 300.))),
            ..Default::default()
        },
        |ui| {
            let p = ui.painter();
            p.rect_filled(
                Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 300.)),
                0.,
                crate::themes::panel(),
            );
            for (i, (name, icon)) in icons.iter().enumerate() {
                let pos = Pos2::new(22. + (i % 4) as f32 * 200., 18. + (i / 4) as f32 * 94.);
                crate::design::draw(
                    p,
                    Rect::from_min_size(pos, Vec2::splat(18.)),
                    *icon,
                    crate::themes::palette().text,
                );
                crate::design::draw(
                    p,
                    Rect::from_min_size(pos + Vec2::new(38., 0.), Vec2::splat(24.)),
                    *icon,
                    crate::themes::accent(),
                );
                p.text(
                    pos + Vec2::new(0., 36.),
                    egui::Align2::LEFT_TOP,
                    *name,
                    egui::FontId::proportional(12.),
                    crate::themes::palette().text,
                );
            }
        },
    );
    let pixels = crate::exporter::raster_ui_rgb(&ctx, &mut out, 800, 300);
    image::save_buffer(
        output().join("changed-icons.png"),
        &pixels,
        800,
        300,
        image::ColorType::Rgb8,
    )
    .unwrap();
}

#[test]
#[ignore = "Final UI closure screenshots"]
fn eighth_ux_visual_qa() {
    std::fs::create_dir_all(output()).unwrap();
    for (name, size) in [
        ("home-1.2", Vec2::new(1366., 900.)),
        ("library-usage", Vec2::new(1366., 900.)),
        ("pdf-options", Vec2::new(1024., 900.)),
        ("audio-solo", Vec2::new(1366., 900.)),
        ("preferences-draft", Vec2::new(1024., 900.)),
        ("compact-150", Vec2::new(1366. / 1.5, 768. / 1.5)),
        ("light-theme", Vec2::new(1366., 900.)),
    ] {
        capture(name, size, 1., |ctx, e| {
            if name == "home-1.2" {
                e.hub.home = true;
            }
            if name == "library-usage" {
                e.feature.library = true;
                e.assets.usage_filter = 1;
                e.refresh_library_usage(ctx);
            }
            if name == "pdf-options" {
                e.enter_storyboard();
                e.storyboard_add_panel(true);
                e.doc.extras.storyboard.as_mut().unwrap().panels[0].notes =
                    "Hold the pose. Camera moves toward the character.".into();
                e.export_storyboard_pdf(ctx);
            }
            if name == "audio-solo" {
                e.enter_storyboard();
                e.add_storyboard_audio_track();
                e.add_storyboard_audio_track();
                e.toggle_audio_solo(0);
            }
            if name == "preferences-draft" {
                e.studio.preferences_open = true;
                e.studio.preference_category = 0;
            }
            if name == "light-theme" {
                e.studio.prefs.theme = crate::themes::Theme::Paper;
                crate::themes::ensure(ctx, crate::themes::Theme::Paper);
                e.tool = crate::canvas::Tool::Object;
            }
        });
    }
}
