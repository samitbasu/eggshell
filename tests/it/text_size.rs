//! `Tw::text_px` and `Tw::leading_px` through the real path: the text is
//! painted at its size, and its node is one line of its line height tall.

use std::sync::Arc;

use eggshell_ui::contract::Themed;
use eggshell_ui::owned::badge::Ext as _;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{Shadcn, ShadcnStyle, size};
use eggshell_ui::{Builder, SharedLook, tw};
use egui::epaint::Shape;
use egui::{Theme, Vec2};

use crate::support;

use eggshell_examples::common;

fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div(tw().flex().flex_col().items_start().p(4.0), |b| {
        b.div_with_key("small", tw(), |b| {
            b.text(tw().text_px(12.0).leading_px(16.0), "small")
        });
        b.div_with_key("large", tw(), |b| {
            b.text(tw().text_px(20.0).leading_px(28.0), "large")
        });
        b.div_with_key("tiny", tw().text_px(14.0).leading_px(20.0), |b| {
            b.text(tw().text_px(10.0), "tiny")
        });
    });
}

fn driver() -> Driver<()> {
    let mut d = support::driver(
        Vec2::new(300.0, 200.0),
        common::base_text(Theme::Light),
        (),
        view,
    )
    .build();
    d.frames(3);
    d
}

/// The font size `text` was painted at.
fn painted_size(d: &Driver<()>, text: &str) -> f32 {
    support::shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.galley.job.sections[0].format.font_id.size)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text:?} was painted"))
}

#[test]
fn text_is_painted_at_its_size_in_a_line_of_its_height() {
    let d = driver();
    let base = common::base_text(Theme::Light).spec;
    assert_ne!(
        (base.size, base.line_height),
        (12.0, 16.0),
        "precondition: the base text is another size"
    );
    for (key, size, line) in [("small", 12.0, 16.0), ("large", 20.0, 28.0)] {
        assert_eq!(painted_size(&d, key), size, "{key}");
        let rect = d.rect(Target::suffix(&format!("{key:?}")));
        assert!((rect.height() - line).abs() < 0.01, "{key}: {rect:?}");
    }
}

#[test]
fn text_px_sets_the_size_and_keeps_the_inherited_line_height() {
    let d = driver();
    assert_eq!(painted_size(&d, "tiny"), 10.0);
    let rect = d.rect(Target::suffix("\"tiny\""));
    assert!((rect.height() - 20.0).abs() < 0.01, "{rect:?}");
}

fn badge_and_small_button(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div(tw().flex().flex_col().items_start().gap(2.0).p(4.0), |b| {
        b.badge("badge", "Badge").add();
        b.button("small", "Small").size(size::SM).on_click(|_| {});
    });
}

fn styled_driver(style: ShadcnStyle) -> Driver<()> {
    let half = |preset: Shadcn| Arc::new(preset.build());
    let themed = Themed {
        light: half(Shadcn::light(style)),
        dark: half(Shadcn::dark(style)),
    };
    let mut d = support::driver(
        Vec2::new(300.0, 200.0),
        common::base_text(Theme::Light),
        (),
        badge_and_small_button,
    )
    .look(&SharedLook::new(themed))
    .build();
    d.frames(3);
    d
}

#[test]
fn shadcn_arbitrary_text_sizes_reach_the_painted_text() {
    let mira = styled_driver(ShadcnStyle::Mira);
    assert_eq!(painted_size(&mira, "Badge"), 10.0, "text-[0.625rem]");
    let nova = styled_driver(ShadcnStyle::Nova);
    assert_eq!(painted_size(&nova, "Small"), 12.8, "text-[0.8rem]");
}
