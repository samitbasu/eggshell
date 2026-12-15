//! Control sizes: a control draws at its own size, else the one its subtree
//! inherits, else the default (#127).

use eggshell_ui::contract::{Look, Size};
use eggshell_ui::owned::button;
use eggshell_ui::prelude::*;
use eggshell_ui::sheet::When;
use eggshell_ui::theme::ShadcnStyle;
use eggshell_ui::{Builder, TextSpec, TextStyle, Weight, tw};
use egui::{Color32, FontFamily, vec2};

use crate::support;
use eggshell_ui::testing::{Driver, Target};

const SM: Size = Size("sm");
const XS: Size = Size("xs");

fn base_text() -> TextStyle {
    TextStyle::new(
        TextSpec {
            size: 14.0,
            line_height: 20.0,
            family: FontFamily::Proportional,
            weight: Weight::Normal,
        },
        Color32::BLACK,
    )
}

fn small_buttons(look: &mut Look) {
    look.sheet
        .as_app()
        .rule_when(button::Part::Root, When::always().size(SM), |t| {
            t.h_px(18.0)
        });
}

fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div_with_key("Page", tw().flex().flex_col().gap(2.0).p(2.0), |s| {
        s.button("outside", "Outside").on_click(|_| {});
        s.div_with_key("dense", tw().flex().flex_col().control_size(SM), |s| {
            s.button("inherits", "Inherits").on_click(|_| {});
            s.button("explicit", "Explicit")
                .size(Size::DEFAULT)
                .on_click(|_| {});
            s.div_with_key("nested", tw().control_size(Size::DEFAULT), |s| {
                s.button("inner", "Inner").on_click(|_| {});
            });
        });
    });
}

fn height(d: &Driver<()>, path: &str) -> f32 {
    d.rect(Target::suffix(path)).height()
}

#[test]
fn a_control_takes_its_own_size_else_its_subtrees_else_the_default() {
    let mut d = support::driver(vec2(300.0, 300.0), base_text(), (), view)
        .look(&eggshell_ui::SharedLook::new(support::shadcn_with(
            small_buttons,
        )))
        .build();
    d.frames(4);
    let default = height(&d, r#"/"Page"/"outside""#);
    let small = height(&d, r#"/"Page"/"dense"/"inherits""#);
    assert!(
        small < default,
        "{small} is the inherited size, {default} the default"
    );
    assert_eq!(
        height(&d, r#"/"Page"/"dense"/"explicit""#),
        default,
        "an explicit size beats the inherited one"
    );
    assert_eq!(
        height(&d, r#"/"Page"/"dense"/"nested"/"inner""#),
        default,
        "a nearer scope beats a farther one"
    );
}

/// What a gallery is built with: the size a subtree inherits, and the one
/// every control asks for itself.
#[derive(Clone, Copy)]
struct Gallery {
    inherited: Size,
    explicit: Option<Size>,
}

fn controls(s: &mut Builder<'_, '_, Gallery>, explicit: Option<Size>) {
    macro_rules! sized {
        ($chain:expr) => {
            match explicit {
                Some(size) => $chain.size(size),
                None => $chain,
            }
        };
    }
    sized!(s.button("button", "Button")).on_click(|_| {});
    sized!(s.checkbox("checkbox", "Check", true)).on_change(|_, _| {});
    sized!(s.radio_group("radio", 0, [(0, "One"), (1, "Two")])).on_change(|_, _| {});
    sized!(s.switch("switch", "Switch", true)).on_change(|_, _| {});
    sized!(s.segmented("segmented", 0, [(0, "A"), (1, "B")])).on_change(|_, _| {});
    sized!(s.slider("slider", 0.5, 0.0..=1.0).named("Slider")).on_change(|_, _| {});
    sized!(
        s.select("select", 0, [(0, "One"), (1, "Two")])
            .named("Select")
    )
    .on_change(|_, _| {});
    sized!(
        s.number_field("number_field", 1.0, 0.0..=9.0)
            .named("Number field")
    )
    .on_change(|_, _| {});
    sized!(s.text_field("field", "text").named("Field")).on_change(|_, _| {});
}

fn gallery(b: &mut Builder<'_, '_, Gallery>, app: &Gallery) {
    b.div_with_key("Page", tw().flex().flex_col().gap(2.0).p(2.0), |s| {
        s.div_with_key(
            "scope",
            tw().flex().flex_col().gap(2.0).control_size(app.inherited),
            |s| controls(s, app.explicit),
        );
    });
}

/// The height of each control's main box when built at `app`.
fn heights(app: Gallery) -> Vec<(&'static str, f32)> {
    let mut d =
        support::prepared_driver(vec2(400.0, 600.0), base_text(), app, gallery, |_, _| {}).build();
    d.frames(4);
    [
        "button",
        "checkbox/Box",
        "radio/Circle(0)",
        "switch/Track",
        "segmented",
        "slider/Track/Thumb",
        "select",
        "number_field",
        "field",
    ]
    .map(|control| {
        let path = control
            .split('/')
            .fold(String::from(r#"/"Page"/"scope""#), |path, part| {
                if part.contains('(') {
                    format!("{path}/{part}")
                } else {
                    format!(r#"{path}/"{part}""#)
                }
            });
        let path = path
            .replace(r#""Box""#, "Box")
            .replace(r#""Track""#, "Track")
            .replace(r#""Thumb""#, "Thumb");
        (control, d.rect(Target::suffix(&path)).height())
    })
    .to_vec()
}

#[test]
fn every_control_is_smaller_at_sm_and_smaller_again_at_xs() {
    let at = |size| {
        heights(Gallery {
            inherited: size,
            explicit: None,
        })
    };
    let (default, sm, xs) = (at(Size::DEFAULT), at(SM), at(XS));
    for ((control, d), ((_, s), (_, x))) in default.iter().zip(sm.iter().zip(&xs)) {
        assert!(d > s && s > x, "{control}: default {d}, sm {s}, xs {x}");
    }
}

#[test]
fn a_control_that_asks_for_a_size_ignores_the_one_its_subtree_inherits() {
    let own = heights(Gallery {
        inherited: XS,
        explicit: Some(SM),
    });
    let sm = heights(Gallery {
        inherited: SM,
        explicit: None,
    });
    assert_eq!(own, sm);
}

fn number_field_and_field(b: &mut Builder<'_, '_, Size>, size: &Size) {
    b.div_with_key(
        "Page",
        tw().flex().flex_col().p(2.0).gap(2.0).control_size(*size),
        |s| {
            s.number_field("number_field", 3.0, 0.0..=9.0)
                .named("Number field")
                .on_change(|_, _| {});
            s.text_field("field", "Text")
                .named("Field")
                .on_change(|_, _| {});
        },
    );
}

fn themed_at(size: Size, theme: egui::Theme) -> Driver<Size> {
    let tokens = eggshell_ui::theme::Tokens::for_theme(theme, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(300.0, 300.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        size,
        number_field_and_field,
    )
    .build();
    d.ctx().set_theme(theme);
    d.frames(6);
    d
}

/// A number field is a text field: its value sits where a field's text does, and
/// it is as tall, at every size.
#[test]
fn a_number_fields_value_sits_as_a_text_fields_does_at_every_size() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for size in [Size::DEFAULT, SM, XS] {
            let d = themed_at(size, theme);
            let number_field = d.rect(Target::suffix("/\"number_field\""));
            let field = d.rect(Target::suffix("/\"field\""));
            assert_eq!(
                support::text_left(&d, number_field, "3") - number_field.left(),
                support::text_left(&d, field, "Text") - field.left(),
                "{theme:?} {size:?}: the value's inset"
            );
            assert_eq!(number_field.height(), field.height(), "{theme:?} {size:?}");
        }
    }
}

/// shadcn names one field size; sm and xs are eggshell's own, and keep its
/// insets (#446).
#[test]
fn a_fields_text_keeps_eggshells_inset_at_sm_and_xs() {
    for (size, inset) in [(SM, 12.0), (XS, 8.0)] {
        let d = themed_at(size, egui::Theme::Light);
        let field = d.rect(Target::suffix("/\"field\""));
        assert_eq!(
            support::text_left(&d, field, "Text") - field.left(),
            inset,
            "{size:?}"
        );
    }
}
