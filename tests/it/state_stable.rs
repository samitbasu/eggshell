//! Switching a widget between its two states moves nothing: every node of the
//! frame, labels included, keeps its rectangle. Driven by real clicks, in both
//! themes.

use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::Shadcn;

use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Rect, Theme, vec2};

use crate::support;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Unit {
    #[default]
    Metric,
    Imperial,
}

const UNITS: [(Unit, &str); 2] = [(Unit::Metric, "Metric"), (Unit::Imperial, "Imperial")];

#[derive(Default)]
struct App {
    toggle: bool,
    check: bool,
    radio: Unit,
    switch: bool,
    segment: Unit,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().flex_col().items_start().gap(4.0).p(4.0), |b| {
        b.toggle("toggle", "Bold", app.toggle)
            .on_change(|app: &mut App, toggle| app.toggle = toggle);
        b.checkbox("check", "Accept", app.check)
            .on_change(|app: &mut App, value| app.check = value);
        b.radio_group("radio", app.radio, UNITS)
            .on_change(|app: &mut App, unit| app.radio = unit);
        b.switch("switch", "Airplane mode", app.switch)
            .on_change(|app: &mut App, value| app.switch = value);
        b.segmented("seg", app.segment, UNITS)
            .on_change(|app: &mut App, unit| app.segment = unit);
    });
}

fn harness(theme: Theme) -> Driver<App> {
    let tokens = Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega).tokens(theme);
    let mut d = support::driver(
        vec2(500.0, 600.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        view,
    )
    .build();
    d.ctx().set_theme(theme);
    d.frames(12);
    d
}

/// The boxes and labels of the frame; the glyphs a state adds or removes come
/// and go and are not part of the layout.
fn nodes(d: &Driver<App>) -> Vec<(String, Rect)> {
    support::nodes(d)
        .iter()
        .filter(|(path, _)| !path.ends_with("/<paint>") && !path.ends_with("/<icon>"))
        .cloned()
        .collect()
}

struct Flip {
    widget: &'static str,
    click: &'static str,
    changed: fn(&App) -> bool,
}

const FLIPS: [Flip; 6] = [
    Flip {
        widget: "toggle button",
        click: "/\"toggle\"",
        changed: |app| app.toggle,
    },
    Flip {
        widget: "checkbox",
        click: "/\"check\"/Box",
        changed: |app| app.check,
    },
    Flip {
        widget: "radio",
        click: "/\"radio\"/Circle(1)",
        changed: |app| app.radio == Unit::Imperial,
    },
    Flip {
        widget: "switch",
        click: "/\"switch\"/Track",
        changed: |app| app.switch,
    },
    Flip {
        widget: "segmented",
        click: "/\"seg\"/1",
        changed: |app| app.segment == Unit::Imperial,
    },
    Flip {
        widget: "segmented (back to the first cell)",
        click: "/\"seg\"/0",
        changed: |app| app.segment == Unit::Metric,
    },
];

#[test]
fn changing_a_widgets_state_moves_no_node() {
    for theme in [Theme::Light, Theme::Dark] {
        let mut d = harness(theme);
        assert!(!nodes(&d).is_empty(), "precondition: nodes exist");
        for flip in &FLIPS {
            let before = nodes(&d);
            d.click(Target::suffix(flip.click)).frames(30);
            assert!(
                (flip.changed)(d.app()),
                "precondition: clicking the {} changes it ({theme:?})",
                flip.widget
            );
            assert_eq!(
                nodes(&d),
                before,
                "{} moved something in {theme:?}",
                flip.widget
            );
        }
    }
}
