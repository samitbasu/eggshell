//! The checks gated on `debug_assertions` are off in release (#336). These
//! tests are ignored in a debug build; `cargo xtask ci`'s `release` step runs
//! them in the `release-gates` profile, which has no debug assertions.
//!
//! A test of what release builds do belongs here, under `release::`, so the
//! step's filter finds it. The `inspect` feature (on in these tests) is not
//! gated on the profile, so its test runs in both.

use eggshell_ui::testing::{Headless, assert_no_reports};
use eggshell_ui::{Builder, LayoutState, tw};
use egui::{Context, Rect, pos2, vec2};

fn context() -> Context {
    let ctx = Context::default();
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .drop_without_applying_deltas();
    ctx
}

#[cfg_attr(
    debug_assertions,
    ignore = "release-only: `cargo xtask ci` runs it in the release-gates profile"
)]
#[test]
fn an_unnamed_button_is_not_reported() {
    let mut headless = Headless::new(vec2(200.0, 100.0));
    headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
        b.button("nameless", "").add();
    });
    assert_no_reports(headless.ctx());
}

#[cfg_attr(
    debug_assertions,
    ignore = "release-only: `cargo xtask ci` runs it in the release-gates profile"
)]
#[test]
fn a_duplicate_key_path_is_not_reported() {
    let mut headless = Headless::new(vec2(200.0, 100.0));
    headless.layout(&(), |b: &mut Builder<'_, '_, ()>, _| {
        b.scope("outer", |b| {
            b.text_with_key("dup", tw(), "x");
            b.text_with_key("dup", tw(), "y");
        });
    });
    assert_no_reports(headless.ctx());
}

#[cfg_attr(
    debug_assertions,
    ignore = "release-only: `cargo xtask ci` runs it in the release-gates profile"
)]
#[test]
fn two_unnamed_layouts_sharing_a_top_level_key_are_not_reported() {
    let ctx = context();
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0));
    for mut layout in [
        LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn())),
        LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn())),
    ] {
        layout
            .build(&ctx, |b: &mut Builder<'_, '_, ()>| {
                b.div_with_key("title", tw(), |_| {});
            })
            .layout(area);
    }
    assert_no_reports(&ctx);
}

#[test]
fn inspect_records_where_a_class_was_written_in_every_profile() {
    let line = line!() + 1;
    let classes = tw().bg(egui::Color32::RED);
    let source = classes
        .origin_of(eggshell_ui::Property::Background)
        .expect("`inspect` records the class that set the background")
        .source;
    assert!(
        matches!(source, eggshell_ui::Source::Rust(at)
            if at.line() == line && at.file().ends_with("release.rs")),
        "{source:?}"
    );
}
