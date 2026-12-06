//! Scratch: #596 selection colour candidates. Not to be committed.
//! `EGGSHELL_SEL_DIR=dir cargo test --features snapshots --test it selection_candidates -- --ignored`

use std::sync::atomic::Ordering;

use eggshell_examples::common;
use eggshell_ui::contract::SELECTION_CANDIDATE;
use eggshell_ui::testing::screenshot::{self, Pixels, Scale};
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::ShadcnStyle;
use egui::{Theme, Vec2, pos2};

use crate::support;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form.rs"]
mod form;

fn out() -> std::path::PathBuf {
    let dir = std::env::var("EGGSHELL_SEL_DIR").expect("EGGSHELL_SEL_DIR");
    std::fs::create_dir_all(&dir).expect("dir");
    dir.into()
}

fn driver(style: ShadcnStyle, theme: Theme, scale: Scale) -> Driver<form::State> {
    let state = form::State {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        bio: "Wrote the first program for the Analytical Engine.".into(),
        ..Default::default()
    };
    let mut d = support::prepared_driver(
        Vec2::new(760.0, 520.0),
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
    d
}

fn save(d: &mut Driver<form::State>, name: &str) {
    d.frames(4);
    let image = screenshot::render(d.harness_mut()).expect("renders");
    image.save(out().join(format!("{name}.png"))).expect("saves");
}

fn shots(style: ShadcnStyle, theme: Theme, scale: Scale, candidate: &str) {
    let tag = format!(
        "{}_{}_{}_{candidate}",
        style.name(),
        if theme == Theme::Light { "light" } else { "dark" },
        if matches!(scale, Scale::X1) { "1x" } else { "2x" },
    );
    let mut d = driver(style, theme, scale);
    let field = d.rect(Target::Role(egui::Role::TextInput, "Name".into()));
    let y = field.center().y;
    let bio = d.rect(Target::Role(egui::Role::MultilineTextInput, "Bio".into()));
    std::fs::write(
        out().join(format!("{tag}.rects")),
        format!(
            "{} {} {} {}\n",
            field.min.x, field.min.y, bio.max.x, bio.max.y
        ),
    )
    .expect("rects");
    d.drag(
        Target::Point(pos2(field.min.x + 14.0, y)),
        Target::Point(pos2(field.min.x + 62.0, y)),
    );
    save(&mut d, &format!("field_{tag}"));
    let mut d = driver(style, theme, scale);
    let heading = d.rect(Target::Text("Profile".into()));
    let label = d.rect(Target::Text("Email".into()));
    d.drag(
        Target::Point(pos2(heading.min.x + 1.0, heading.center().y)),
        Target::Point(pos2(label.max.x - 1.0, label.center().y)),
    );
    save(&mut d, &format!("page_{tag}"));
}

#[test]
#[ignore = "writes review images"]
fn selection_candidates() {
    for (n, candidate) in ["main", "A", "B"].into_iter().enumerate() {
        SELECTION_CANDIDATE.store(n as u8, Ordering::Relaxed);
        for style in [ShadcnStyle::Vega, ShadcnStyle::Lyra, ShadcnStyle::Sera] {
            for theme in [Theme::Light, Theme::Dark] {
                for scale in [Scale::X1, Scale::X2] {
                    shots(style, theme, scale, candidate);
                }
            }
        }
    }
    SELECTION_CANDIDATE.store(0, Ordering::Relaxed);
}
