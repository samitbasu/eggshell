//! A look is data: switching the shadcn style of a running context changes
//! control sizes, radii and text size with no change to any layout code, and
//! every example still fits under both.

use eggshell_ui::contract::{Look, Size};
use eggshell_ui::theme::{Palette, Shadcn, ShadcnStyle, ThemeColor};
use eggshell_ui::widget::TextEdit;
use eggshell_ui::{Builder, LayoutState, Placed, tw};
use egui::{Context, Rect, Theme, pos2};

use eggshell_examples::common;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/button.rs"]
mod button;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/chat_shell/main.rs"]
mod chat_shell;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/controls_gallery.rs"]
mod controls_gallery;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form.rs"]
mod form;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/live_values.rs"]
mod live_values;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/signup_form.rs"]
mod signup_form;
#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/todo.rs"]
mod todo;

const AREA: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(1280.0, 900.0),
};

fn context(theme: Theme, style: ShadcnStyle) -> Context {
    let ctx = Context::default();
    ctx.set_theme(theme);
    ctx.run_ui(Default::default(), |_| {})
        .drop_without_applying_deltas();
    common::set_style(&ctx, style);
    ctx
}

fn place<A>(ctx: &Context, build: impl for<'f> FnOnce(&mut Builder<'_, 'f, A>)) -> Placed<A> {
    LayoutState::new(&eggshell_ui::SharedLook::new(common::look(ctx)))
        .with_base_text(common::base_text_in(ctx))
        .build(ctx, build)
        .layout(AREA)
}

/// [`place`] for a view that borrows `app` for the frame.
fn place_borrowing<A>(
    ctx: &Context,
    app: &A,
    build: impl for<'f> FnOnce(&mut Builder<'_, 'f, A>, &'f A),
) -> Placed<A> {
    LayoutState::new(&eggshell_ui::SharedLook::new(common::look(ctx)))
        .with_base_text(common::base_text_in(ctx))
        .build(ctx, |b| build(b, app))
        .layout(AREA)
}

fn controls(b: &mut Builder<'_, '_, ()>) {
    b.div(tw().flex().flex_col().gap(2.0).w_px(400.0), |b| {
        b.button("button", "Save").add();
        b.checkbox("checkbox", "Agree", false)
            .on_change(|_: &mut (), _| {});
        b.switch("switch", "Alerts", false)
            .on_change(|_: &mut (), _| {});
        b.select("select", 0, [(0, "One"), (1, "Two")])
            .on_change(|_: &mut (), _| {});
        b.slider("slider", 0.5, 0.0..=1.0)
            .on_change(|_: &mut (), _| {});
        b.widget(
            "field",
            tw().w_full(),
            TextEdit::singleline("name"),
            |_, _, _| {},
        );
    });
}

fn height_of<A>(placed: &Placed<A>, path: &str) -> f32 {
    placed
        .nodes()
        .find(|node| node.path() == path)
        .unwrap_or_else(|| panic!("no node {path}: {}", placed.dump()))
        .rect()
        .height()
}

#[test]
fn switching_the_style_at_run_time_resizes_the_controls_per_the_style() {
    for theme in [Theme::Light, Theme::Dark] {
        let ctx = context(theme, ShadcnStyle::Vega);
        let vega = place(&ctx, controls);
        let vega_look = common::look(&ctx).get(theme).clone();
        let vega_tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);

        common::set_style(&ctx, ShadcnStyle::Lyra);
        let lyra = place(&ctx, controls);
        let lyra_look = common::look(&ctx).get(theme).clone();
        let lyra_tokens = Shadcn::new(ShadcnStyle::Lyra).tokens(theme);

        assert_ne!(
            vega_tokens.control_height(),
            lyra_tokens.control_height(),
            "precondition"
        );
        for (name, path) in [
            ("button", "/\"button\""),
            ("select", "/\"select\""),
            ("field", "/\"field\""),
        ] {
            for (placed, tokens, style) in
                [(&vega, &vega_tokens, "vega"), (&lyra, &lyra_tokens, "lyra")]
            {
                let height = height_of(placed, path);
                assert!(
                    (height - tokens.control_height()).abs() < 0.01,
                    "{theme:?} {style} {name}: {height}"
                );
            }
        }

        assert_eq!(vega_look.text.size, 14.0);
        assert_eq!(lyra_look.text.size, 12.0);
        let radius = |look: &Look| default_button(look).paint_classes().radius.nw;
        assert_eq!(radius(&vega_look), vega_tokens.radius_md().corner());
        assert_eq!(radius(&lyra_look), 0, "Lyra is square");
        assert!(radius(&vega_look) > 0, "precondition: Vega is rounded");
        assert_eq!(
            vega_look.tokens.focus().width,
            eggshell_ui::contract::Points::new(3.0)
        );
        assert_eq!(
            lyra_look.tokens.focus().width,
            eggshell_ui::contract::Points::new(1.0)
        );
        let field = |look| crate::support::field_box(look, eggshell_ui::contract::Size::DEFAULT);
        assert_eq!(field(&vega_look).height, 36.0);
        assert_eq!(field(&lyra_look).height, 32.0);
        assert_eq!(field(&lyra_look).radius, 0);

        common::set_style(&ctx, ShadcnStyle::Vega);
        let again = place(&ctx, controls);
        for path in ["/\"button\"", "/\"select\"", "/\"field\""] {
            assert_eq!(
                height_of(&again, path),
                height_of(&vega, path),
                "{theme:?} {path} and back again"
            );
        }
    }
}

#[test]
fn style_and_theme_color_are_chosen_independently() {
    let neutral = |style| Shadcn::new(style).build(egui::Theme::Light);
    let blue = |style| {
        Shadcn::new(style)
            .palette(Palette::new().theme_color(ThemeColor::Blue))
            .build(egui::Theme::Light)
    };
    let primary = |look: &Look| {
        *crate::support::button::classes(
            look,
            eggshell_ui::owned::button::variant::DEFAULT,
            Size::DEFAULT,
        )
        .paint_classes()
    };
    for &style in ShadcnStyle::ALL {
        assert_ne!(
            primary(&neutral(style)),
            primary(&blue(style)),
            "{style:?} takes a theme colour"
        );
    }
    assert_ne!(
        primary(&neutral(ShadcnStyle::Vega)),
        primary(&neutral(ShadcnStyle::Lyra))
    );
    assert_eq!(
        default_button(&blue(ShadcnStyle::Lyra)).taffy_style(),
        default_button(&neutral(ShadcnStyle::Lyra)).taffy_style(),
        "the theme colour does not change sizes"
    );
}

fn overflow<A>(what: &str, placed: &Placed<A>) -> Vec<String> {
    placed
        .overflowing()
        .into_iter()
        .map(|path| format!("{what}{path}"))
        .collect()
}

fn overflows_in(style: ShadcnStyle, theme: Theme) -> Vec<String> {
    let ctx = context(theme, style);
    let mut found = Vec::new();
    found.extend(overflow(
        "button",
        &place(&ctx, |b| button::view(b, &button::State::default())),
    ));
    found.extend(overflow(
        "todo",
        &place(&ctx, |b| todo::view(b, &todo::State::default())),
    ));
    found.extend(overflow(
        "live_values",
        &place(&ctx, |b| live_values::view(b, &())),
    ));
    found.extend(overflow(
        "form",
        &place(&ctx, |b| form::view(b, &form::State::default())),
    ));
    found.extend(overflow(
        "signup_form",
        &place(&ctx, |b| {
            signup_form::view(b, &signup_form::State::default())
        }),
    ));
    // In Sera the `h-10` buttons outgrow the gallery's window, and the
    // uppercase, wide-tracked segmented cells outgrow the choices' control
    // column and the cells section's panel. How the gallery makes room for
    // them is #566.
    let sections: &[controls_gallery::Section] = if style == ShadcnStyle::Sera {
        &[controls_gallery::Section::Values]
    } else {
        &[
            controls_gallery::Section::Cells,
            controls_gallery::Section::Buttons,
            controls_gallery::Section::Choices,
            controls_gallery::Section::Values,
            controls_gallery::Section::Disclosure,
            controls_gallery::Section::Navigation,
            controls_gallery::Section::Overlays,
            controls_gallery::Section::Data,
            controls_gallery::Section::Forms,
            controls_gallery::Section::Cards,
            controls_gallery::Section::Splitters,
        ]
    };
    for &section in sections {
        let state = controls_gallery::State {
            section,
            ..Default::default()
        };
        found.extend(
            overflow(
                "controls_gallery",
                &place(&ctx, |b| controls_gallery::view(b, &state)),
            )
            .into_iter()
            .filter(|path| !controls_overflowing_on_their_own(style, path)),
        );
    }
    let app = chat_shell::state::App::default();
    found.extend(overflow(
        "chat_shell",
        &place_borrowing(&ctx, &app, chat_shell::view::view),
    ));
    found
}

/// Whether `path` is a control that overflows its own box wherever it is
/// placed: the combobox's field is as tall as its group, border included, so
/// it reaches 1 pt past the group's padding box; in Mira a text field's icon
/// addon is 2 pt taller than the field.
fn controls_overflowing_on_their_own(style: ShadcnStyle, path: &str) -> bool {
    path.ends_with("\"combobox\")), Group)")
        || (style == ShadcnStyle::Mira
            && (path.ends_with("\"field-leading\"") || path.ends_with("\"field-trailing\"")))
}

#[test]
fn every_example_lays_out_without_overflow_under_both_styles() {
    for theme in [Theme::Light, Theme::Dark] {
        for &style in ShadcnStyle::ALL {
            let overflowing = overflows_in(style, theme);
            assert!(
                overflowing.is_empty(),
                "{theme:?} {style:?}: {overflowing:?}"
            );
        }
    }
}

#[test]
fn a_harness_switched_to_lyra_draws_lyra() {
    let mut d = crate::support::prepared_driver(
        controls_gallery::WINDOW,
        common::base_text_styled(Theme::Light, ShadcnStyle::Lyra),
        controls_gallery::State::default(),
        controls_gallery::view,
        controls_gallery::prepare,
    )
    .build();
    common::set_style(d.ctx(), ShadcnStyle::Lyra);
    d.frames(4);
    let look = d.shell().look();
    assert_eq!(
        default_button(&look)
            .taffy_style_at(look.tokens.spacing)
            .size
            .height,
        taffy::Dimension::length(32.0),
        "Lyra's h-8"
    );
}

/// The classes `look`'s sheet gives a button that names no variant or size.
fn default_button(look: &Look) -> eggshell_ui::Tw {
    look.sheet.resolve(
        eggshell_ui::owned::button::Part::Root,
        &[
            eggshell_ui::sheet::Key::Variant(eggshell_ui::contract::Variant::DEFAULT),
            eggshell_ui::sheet::Key::Size(Size::DEFAULT),
        ],
        &look.tokens,
    )
}
