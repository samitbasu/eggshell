//! Scratch for #551: renders the form's Name (text, caret at the end) and
//! Email (empty, hint) fields focused, for each caret candidate.
//! `EGGSHELL_CARET_DIR=dir cargo test --features snapshots --test it caret_candidates -- --ignored`

use std::sync::atomic::Ordering;

use eggshell_examples::common;
use eggshell_ui::testing::Target;
use eggshell_ui::testing::screenshot::{self, Pixels, Scale};
use eggshell_ui::theme::ShadcnStyle;
use eggshell_ui::widget::CARET_CANDIDATE;
use egui::{Theme, vec2};

use crate::support;

#[path = "../../examples/form.rs"]
#[allow(dead_code, reason = "the example's main is not run here")]
mod form;

fn out() -> std::path::PathBuf {
    let dir = std::env::var("EGGSHELL_CARET_DIR").expect("EGGSHELL_CARET_DIR");
    std::fs::create_dir_all(&dir).expect("dir");
    dir.into()
}

fn shoot(style: ShadcnStyle, theme: Theme, scale: Scale, candidate: u8) {
    for (field, which) in [("/Profile/Name", "name"), ("/Profile/Email", "email")] {
        let state = form::State {
            name: "Ada Lovelace".into(),
            ..Default::default()
        };
        let mut d = support::prepared_driver(
            vec2(760.0, 360.0),
            common::base_text_styled(theme, style),
            state,
            form::view,
            form::prepare,
        )
        .with_harness(screenshot::builder(scale, theme, Pixels::Exact).expect("lavapipe"))
        .setup(move |ctx| common::set_style(ctx, style))
        .build();
        support::set_companion(&d, support::Companion::Alone);
        support::set_page(&d, support::Page::Themed);
        d.set_theme(theme);
        d.frames(4);
        d.click(Target::suffix(field));
        d.frames(2);
        d.press(egui::Key::End);
        d.frames(3);
        let rect = d.rect(Target::suffix(field));
        let image = screenshot::render(d.harness_mut()).expect("renders");
        let name = format!(
            "{which}_{}_{}_x{}_{candidate}",
            style.name(),
            if theme == Theme::Light { "light" } else { "dark" },
            scale.pixels_per_point()
        );
        image.save(out().join(format!("{name}.png"))).expect("saves");
        std::fs::write(
            out().join(format!("{name}.rect")),
            format!("{} {} {} {}", rect.min.x, rect.min.y, rect.max.x, rect.max.y),
        )
        .expect("rect");
    }
}

#[test]
#[ignore = "writes review images"]
fn caret_candidates() {
    for candidate in 0..=4u8 {
        CARET_CANDIDATE.store(candidate, Ordering::Relaxed);
        for style in [ShadcnStyle::Vega, ShadcnStyle::Rhea] {
            for theme in [Theme::Light, Theme::Dark] {
                for scale in [Scale::X1, Scale::X2] {
                    shoot(style, theme, scale, candidate);
                }
            }
        }
    }
    CARET_CANDIDATE.store(0, Ordering::Relaxed);
}

#[test]
#[ignore = "writes review images"]
fn caret_all_styles() {
    for candidate in [4u8, 0] {
        CARET_CANDIDATE.store(candidate, Ordering::Relaxed);
        for &style in ShadcnStyle::ALL {
            shoot(style, Theme::Light, Scale::X2, candidate);
        }
    }
    CARET_CANDIDATE.store(0, Ordering::Relaxed);
}
