use crate::{Editor, canvas::Tool};
use eframe::egui::{self, Pos2, Rect, Vec2};
fn editor(ctx: &egui::Context) -> Editor {
    let mut e = Editor::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    e.doc = crate::fresh_document();
    e.hub.home = false;
    e.layer = 0;
    e.frame = 0;
    e.studio.prefs = Default::default();
    e.studio.prefs.saving.enabled = false;
    e.recovery = std::env::temp_dir().join(format!("ux-close-{}.json", crate::features::id()));
    e
}
#[test]
fn icon_buttons_support_keyboard_activation_and_disabled_parents() {
    for enabled in [true, false] {
        let ctx = egui::Context::default();
        let mut clicked = false;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                crate::design::button(
                    ui,
                    crate::design::Icon::Save,
                    "",
                    "Save project",
                    false,
                    true,
                )
                .request_focus();
            });
        });
        out.textures_delta.clear();
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    clicked = crate::design::button(
                        ui,
                        crate::design::Icon::Save,
                        "",
                        "Save project",
                        false,
                        true,
                    )
                    .clicked();
                });
            },
        );
        out.textures_delta.clear();
        assert_eq!(clicked, enabled);
    }
}
#[test]
fn repeated_errors_reopen_and_brief_success_does_not_replace_the_document() {
    let ctx = egui::Context::default();
    let mut e = editor(&ctx);
    let before = serde_json::to_value(&e.doc).unwrap();
    e.show_application_message("Same error", false);
    e.studio.notice.clear();
    e.show_application_message("Same error", false);
    assert_eq!(e.studio.notice, "Same error");
    assert!(e.studio.notice_until.is_none());
    e.show_application_message("Saved", true);
    e.studio.notice_until = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
    let mut out = ctx.run_ui(Default::default(), |_| e.notice_ui(&ctx));
    out.textures_delta.clear();
    assert!(e.studio.notice.is_empty());
    assert_eq!(e.studio.last_status, "Saved");
    assert_eq!(serde_json::to_value(&e.doc).unwrap(), before);
}
#[test]
fn workspace_modes_keep_independent_sidebar_state_and_reset_all() {
    let ctx = egui::Context::default();
    let mut e = editor(&ctx);
    e.tool = Tool::Brush;
    let tick = |e: &mut Editor| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1366., 900.))),
                ..Default::default()
            },
            |ui| e.workspace(ui),
        );
        out.textures_delta.clear();
    };
    tick(&mut e);
    e.studio.prefs.sidebar_hidden = true;
    e.tool = Tool::Bones;
    tick(&mut e);
    assert!(!e.studio.prefs.sidebar_hidden);
    e.tool = Tool::Brush;
    tick(&mut e);
    assert!(e.studio.prefs.sidebar_hidden);
    e.reset_workspace_layout(&ctx);
    assert!(!e.studio.prefs.sidebar_hidden);
    e.tool = Tool::Bones;
    tick(&mut e);
    assert!(!e.studio.prefs.sidebar_hidden);
}
#[test]
fn release_identity_uses_the_package_version_everywhere() {
    assert_eq!(env!("CARGO_PKG_VERSION"), "1.2.0");
    assert_eq!(crate::EDITION, "UI & Workflow Edition");
    assert_eq!(
        crate::application_title(),
        "LibreToon 1.2.0 — UI & Workflow Edition"
    );
}
#[test]
fn readable_theme_text_keeps_contrast_on_panel_backgrounds() {
    let luminance = |color: egui::Color32| {
        let c = color.to_srgba_unmultiplied();
        let linear = |v: u8| {
            let n = v as f32 / 255.;
            if n <= 0.04045 {
                n / 12.92
            } else {
                ((n + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])
    };
    for theme in crate::themes::Theme::ALL {
        let p = theme.palette();
        for color in [p.text, p.muted] {
            let (a, b) = (luminance(color), luminance(p.panel));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(ratio >= 4.5, "{:?}: {}", theme, ratio);
        }
    }
}

#[test]
fn draft_opacity_changes_overlay_pixels_without_changing_animation_or_export() {
    let ctx = egui::Context::default();
    let mut e = editor(&ctx);
    e.doc.width = 320;
    e.doc.height = 180;
    e.enter_storyboard();
    e.doc.layers[0].frames[0].push(crate::rectangle::create(
        Pos2::new(30., 30.),
        Pos2::new(160., 130.),
        [0.; 4],
        &crate::Mark {
            fill: Some([220, 40, 70, 255]),
            stroke: false,
            ..Default::default()
        },
    ));
    e.exit_storyboard();
    e.storyboard.overlay = true;
    let before = serde_json::to_value(&e.doc).unwrap();
    let render = |e: &mut Editor, alpha: f32| {
        e.studio.prefs.storyboard_draft_opacity = alpha;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            e.paint_storyboard_overlay(
                ui.painter(),
                crate::canvas::View {
                    center: Pos2::new(160., 90.),
                    stage_center: Pos2::new(160., 90.),
                    scale: 1.,
                    angle: 0.,
                },
            )
        });
        out.textures_delta.clear();
        format!("{:?}", out.shapes)
    };
    assert_ne!(render(&mut e, 0.), render(&mut e, 1.));
    assert_eq!(serde_json::to_value(&e.doc).unwrap(), before);
}
