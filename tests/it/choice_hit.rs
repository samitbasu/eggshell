//! Where a click works a checkbox, radio button or switch beside its label
//! (#647), as in Chrome on shadcn's horizontal `Field`: the control's own
//! `after:absolute after:-inset-x-3 after:-inset-y-2` box, which covers the
//! gap before the label, and the label's box, which fills a full-width field.

use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{Shadcn, ShadcnStyle, Tokens};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Pos2, Rect, Theme, pos2, vec2};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Unit {
    #[default]
    Metric,
    Imperial,
}

#[derive(Default)]
struct App {
    terms: bool,
    inline: bool,
    unit: Unit,
    airplane: bool,
    locked: bool,
}

/// shadcn's `after:-inset-x-3 after:-inset-y-2` at Vega's 4 pt spacing unit.
const OUTSET: egui::Vec2 = vec2(12.0, 8.0);

/// egui takes a click this close to a widget as on it, wherever the widget
/// is; a point meant to miss lies further out.
const RADIUS: f32 = 5.0;

/// ```html
/// <div class="flex w-[280px] flex-col gap-10 p-4">
///   <div data-slot="field" data-orientation="horizontal">
///     <button role="checkbox" id="terms" /><label for="terms">Accept terms</label>
///   </div>
///   <div class="flex">
///     <div data-slot="field" data-orientation="horizontal" class="w-auto">
///       <button role="checkbox" id="inline" /><label for="inline">Inline</label>
///     </div>
///   </div>
///   <div role="radiogroup">Metric, Imperial, each a field as above</div>
///   <div data-slot="field" data-orientation="horizontal">
///     <button role="switch" id="airplane" /><label for="airplane">Airplane mode</label>
///   </div>
///   <div data-slot="field" data-orientation="horizontal" data-disabled>
///     <button role="checkbox" id="locked" disabled /><label for="locked">Locked</label>
///   </div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().flex_col().gap(10.0).p(4.0).w_px(280.0), |b| {
        b.checkbox("terms", "Accept terms", app.terms)
            .on_change(|app: &mut App, on| app.terms = on);
        b.div(tw().flex(), |b| {
            b.checkbox("inline", "Inline", app.inline)
                .classes(tw().w_auto())
                .on_change(|app: &mut App, on| app.inline = on);
        });
        b.radio_group(
            "unit",
            app.unit,
            [(Unit::Metric, "Metric"), (Unit::Imperial, "Imperial")],
        )
        .on_change(|app: &mut App, unit| app.unit = unit);
        b.switch("airplane", "Airplane mode", app.airplane)
            .on_change(|app: &mut App, on| app.airplane = on);
        b.checkbox("locked", "Locked", app.locked)
            .enablement(false)
            .on_change(|app: &mut App, on| app.locked = on);
    });
}

fn driver() -> Driver<App> {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = crate::support::driver(
        vec2(360.0, 400.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        view,
    )
    .build();
    d.ctx().set_theme(Theme::Light);
    d.set_look(&eggshell_ui::SharedLook::new(
        eggshell_ui::contract::Themed::both(std::sync::Arc::new(
            Shadcn::for_theme(Theme::Light, ShadcnStyle::Vega).build(),
        )),
    ));
    d.frames(6);
    d
}

/// One control beside its label, and how to read whether a click worked it.
struct Row {
    control: &'static str,
    label: &'static str,
    text: &'static str,
    worked: fn(&App) -> bool,
}

const TERMS: Row = Row {
    control: "/\"terms\"/Box",
    label: "/\"terms\"/Label",
    text: "Accept terms",
    worked: |app| app.terms,
};
const INLINE: Row = Row {
    control: "/\"inline\"/Box",
    label: "/\"inline\"/Label",
    text: "Inline",
    worked: |app| app.inline,
};
const IMPERIAL: Row = Row {
    control: "/\"unit\"/Circle(1)",
    label: "/\"unit\"/Label(1)",
    text: "Imperial",
    worked: |app| app.unit == Unit::Imperial,
};
const AIRPLANE: Row = Row {
    control: "/\"airplane\"/Track",
    label: "/\"airplane\"/Label",
    text: "Airplane mode",
    worked: |app| app.airplane,
};
const LOCKED: Row = Row {
    control: "/\"locked\"/Box",
    label: "/\"locked\"/Label",
    text: "Locked",
    worked: |app| app.locked,
};

/// The control's box, its label's box and the label's painted text.
fn rects(d: &Driver<App>, row: &Row) -> (Rect, Rect, Rect) {
    let text = d.painted().expect(row.text).rect();
    (
        d.rect(Target::suffix(row.control)),
        d.rect(Target::suffix(row.label)),
        text,
    )
}

/// Whether a click at `at` works the control of `row`, on a fresh app.
fn works(row: &Row, at: impl Fn(Rect, Rect, Rect) -> Pos2) -> bool {
    let mut d = driver();
    let (control, label, text) = rects(&d, row);
    let at = at(control, label, text);
    assert!(
        !(row.worked)(d.app()),
        "precondition: {} starts off",
        row.text
    );
    d.hover(at);
    crate::support::press_and_release(&mut d, at);
    d.frames(4);
    (row.worked)(d.app())
}

fn gutter(control: Rect, _: Rect, text: Rect) -> Pos2 {
    pos2((control.right() + text.left()) / 2.0, control.center().y)
}

fn on_the_text(_: Rect, _: Rect, text: Rect) -> Pos2 {
    text.center()
}

fn past_the_text(control: Rect, _: Rect, text: Rect) -> Pos2 {
    pos2(text.right() + 30.0, control.center().y)
}

#[test]
fn the_gap_between_a_control_and_its_label_works_the_control() {
    for row in [TERMS, IMPERIAL, AIRPLANE] {
        assert!(works(&row, gutter), "{}: the gap", row.text);
    }
}

#[test]
fn the_label_text_works_the_control() {
    for row in [TERMS, INLINE, IMPERIAL, AIRPLANE] {
        assert!(works(&row, on_the_text), "{}: the text", row.text);
    }
}

#[test]
fn past_the_text_a_full_width_label_still_works_the_control() {
    for row in [TERMS, IMPERIAL, AIRPLANE] {
        let d = driver();
        let (_, label, text) = rects(&d, &row);
        assert!(
            label.right() > text.right() + 30.0 + RADIUS,
            "precondition: the label of {} fills its field",
            row.text
        );
        assert!(works(&row, past_the_text), "{}: past the text", row.text);
    }
}

#[test]
fn past_the_text_of_a_content_sized_field_misses() {
    let d = driver();
    let (_, label, text) = rects(&d, &INLINE);
    assert!(
        label.right() + RADIUS < text.right() + 30.0,
        "precondition: the label ends with its text"
    );
    assert!(!works(&INLINE, past_the_text));
}

#[test]
fn the_control_takes_the_pointer_out_to_shadcns_outset() {
    for row in [TERMS, IMPERIAL, AIRPLANE] {
        let left = |c: Rect, _: Rect, _: Rect| pos2(c.left() - OUTSET.x + 0.5, c.center().y);
        assert!(works(&row, left), "{}: left of the control", row.text);
    }
    for row in [TERMS, AIRPLANE] {
        let above = |c: Rect, _: Rect, _: Rect| pos2(c.center().x, c.top() - OUTSET.y + 0.5);
        assert!(works(&row, above), "{}: above the control", row.text);
        let above_the_gap = |c: Rect, _: Rect, t: Rect| {
            pos2((c.right() + t.left()) / 2.0, c.top() - OUTSET.y + 0.5)
        };
        assert!(works(&row, above_the_gap), "{}: above the gap", row.text);
    }
}

#[test]
fn beyond_the_outset_and_beside_the_label_misses() {
    for row in [TERMS, AIRPLANE] {
        let left =
            |c: Rect, _: Rect, _: Rect| pos2(c.left() - OUTSET.x - RADIUS - 1.0, c.center().y);
        assert!(!works(&row, left), "{}: left of the outset", row.text);
        let above =
            |c: Rect, _: Rect, _: Rect| pos2(c.center().x, c.top() - OUTSET.y - RADIUS - 1.0);
        assert!(!works(&row, above), "{}: above the outset", row.text);
        let above_the_text = |_: Rect, l: Rect, t: Rect| pos2(t.center().x, l.top() - RADIUS - 1.0);
        assert!(!works(&row, above_the_text), "{}: above the text", row.text);
    }
}

#[test]
fn a_disabled_control_ignores_its_gap_and_label() {
    assert!(!works(&LOCKED, gutter), "the gap");
    assert!(!works(&LOCKED, on_the_text), "the text");
}

#[test]
fn the_outset_leaves_the_controls_own_box_to_assistive_technology() {
    let d = driver();
    let control = d.rect(Target::suffix(TERMS.control));
    let node = d.rect(Target::role(egui::Role::CheckBox, "Accept terms"));
    assert_eq!(node.size(), control.size());
    assert!(node.center().distance(control.center()) < 1.0);
}
