//! A scoped look (#355): `b.with_look(edit, body)` gives the nodes `body`
//! builds a look edited from their parent's, read at build, measure and
//! draw, and leaves every node outside it alone.

use eggshell_ui::owned::table::{self, Column};
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::Shadcn;
use eggshell_ui::theme::ShadcnStyle;
use eggshell_ui::{Builder, Links, NodeUi as _, Span, Spans, TextStyle, Track, tw};
use egui::{Color32, Theme, Vec2, vec2};

use crate::support::{self, rest_for_tooltip};

const WINDOW: Vec2 = vec2(900.0, 600.0);
const PADDING: f32 = 20.0;
const MORE: f32 = 10.0;
const CODE_PADDING: f32 = 12.0;
const LINK: Color32 = Color32::from_rgb(200, 30, 40);

fn table(b: &mut Builder<'_, '_, ()>, key: &'static str) {
    b.table(key)
        .columns([Column::new(Track::auto())])
        .header(|h| h.cell_text("Head"))
        .rows(&[1], |row| *row, |cells, _| cells.cell_text("Body"))
        .add();
}

fn spans() -> Spans<Links> {
    [
        Span::new("call "),
        Span::new("run()").code(),
        Span::new(" or "),
    ]
    .into_iter()
    .collect::<Spans>()
    .link("read the guide", "guide")
}

/// Notes the table rule width a draw closure's node is drawn with.
fn seen(ui: &egui::Ui, at: &'static str) {
    let padding = f32::from(ui.node_look().scroll.width);
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::NULL.with(at), padding));
}

fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div(tw().flex().flex_col().items_start().gap(4.0).p(4.0), |b| {
        table(b, "plain");
        b.with_look(
            |look| {
                look.sheet.rule(table::Part::Cell, |t| t.py_px(PADDING));
            },
            |b| {
                table(b, "scoped");
                b.with_look(
                    |look| {
                        // Only the bottom: the top is the scope around's.
                        look.sheet
                            .rule(table::Part::Cell, |t| t.pb_px(PADDING + 2.0 * MORE));
                    },
                    |b| table(b, "nested"),
                );
            },
        );
        b.text_with_key("probe", tw(), "probe")
            .draw(|_, ui| seen(ui, "outside"));
        b.with_look(
            |look| {
                look.scroll.width = eggshell_ui::contract::Points::new(PADDING);
            },
            |b| {
                b.text_with_key("scoped probe", tw(), "probe")
                    .draw(|_, ui| seen(ui, "inside"));
            },
        );
        b.spans_with_key("outside", tw(), spans());
        b.with_look(
            |look| {
                look.rich.code.padding_x = eggshell_ui::contract::Points::new(CODE_PADDING);
                look.rich.link = LINK;
            },
            |b| {
                b.spans_with_key("inside", tw(), spans());
            },
        );
    });
}

fn harness() -> Driver<()> {
    let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
    let mut d = support::driver(
        WINDOW,
        TextStyle::new(tokens.text_role(), tokens.foreground),
        (),
        view,
    )
    .build();
    d.frames(3);
    d
}

/// The padding above a body cell in `look`.
fn cell_padding(look: &eggshell_ui::Look) -> f32 {
    support::part(look, table::Part::Cell)
        .taffy_style_at(look.tokens.spacing)
        .padding
        .top
        .into_raw()
        .value()
}

/// The height of the body cell of the table `key`.
fn body_cell(d: &Driver<()>, key: &str) -> f32 {
    d.rect(Target::suffix(&format!("/\"{key}\"/(Row(1), 0)")))
        .height()
}

#[test]
fn a_table_inside_with_look_takes_the_override_and_one_outside_does_not() {
    let d = harness();
    let global = cell_padding(&d.shell().look());
    assert_ne!(global, PADDING, "precondition: the override differs");
    let (plain, scoped) = (body_cell(&d, "plain"), body_cell(&d, "scoped"));
    assert!(
        (scoped - plain - 2.0 * (PADDING - global)).abs() < 0.6,
        "{scoped} is {plain} with {PADDING} for {global} padding"
    );
    assert_eq!(
        cell_padding(&d.shell().look()),
        global,
        "the context's look is untouched"
    );
}

#[test]
fn a_nested_scope_edits_the_look_of_the_one_around_it() {
    let d = harness();
    let (scoped, nested) = (body_cell(&d, "scoped"), body_cell(&d, "nested"));
    assert!(
        (nested - scoped - 2.0 * MORE).abs() < 0.6,
        "{nested} is {scoped} with {MORE} more padding on each side"
    );
}

#[test]
fn rich_text_inside_with_look_is_measured_and_drawn_with_the_override() {
    let d = harness();
    let global = d.shell().look().rich.clone();
    assert_ne!(
        f32::from(global.code.padding_x),
        CODE_PADDING,
        "precondition"
    );
    assert_ne!(global.link, LINK, "precondition");
    let (outside, inside) = (
        d.rect(Target::suffix("/\"outside\"")).width(),
        d.rect(Target::suffix("/\"inside\"")).width(),
    );
    assert!(
        (inside - outside - 2.0 * (CODE_PADDING - f32::from(global.code.padding_x))).abs() < 0.6,
        "the code's padding is layout space: {inside} against {outside}"
    );
    let colors: Vec<Color32> = d
        .painted()
        .all(&spans().text())
        .iter()
        .map(|text| support::section_of(text.galley(), "read the guide").color)
        .collect();
    assert_eq!(colors.len(), 2, "precondition: both paragraphs are drawn");
    assert!(colors.contains(&LINK), "the scoped link: {colors:?}");
    assert!(colors.contains(&global.link), "the global link: {colors:?}");
}

#[test]
fn a_draw_closure_reads_the_look_its_node_was_built_in() {
    let d = harness();
    let seen = |at: &str| {
        d.ctx()
            .data(|data| data.get_temp::<f32>(egui::Id::NULL.with(at)))
    };
    assert_eq!(seen("inside"), Some(PADDING));
    assert_eq!(seen("outside"), Some(d.shell().look().scroll.width.into()));
}

const TIP_PADDING: Vec2 = vec2(40.0, 20.0);
const TIP_OFFSET: f32 = 9.0;

fn tooltips(b: &mut Builder<'_, '_, ()>, _: &()) {
    fn tip(b: &mut Builder<'_, '_, ()>) {
        b.text_with_key("tip", tw(), "Tip").draw(|_, ui| {
            let offset = f32::from(ui.node_look().tooltip.gap);
            ui.ctx()
                .data_mut(|data| data.insert_temp(egui::Id::NULL.with("tip"), offset));
        });
    }
    b.div(tw().flex().gap(16.0).p(16.0).pt(24.0), |b| {
        b.button("outside", "Outside").tooltip_with(tip).add();
        b.with_look(
            |look| {
                let mut tooltip = look.tooltip.clone();
                tooltip.gap = eggshell_ui::overlay::Distance::new(TIP_OFFSET);
                look.tooltip = tooltip;
                look.sheet
                    .rule(eggshell_ui::owned::tooltip::Part::Content, |t| {
                        t.px_px(TIP_PADDING.x).py_px(TIP_PADDING.y)
                    });
            },
            |b| {
                b.button("inside", "Inside").tooltip_with(tip).add();
            },
        );
    });
}

/// The box of the one tooltip open after resting on `trigger`, the tooltip
/// offset its content was drawn with, and the context's offset and padding.
fn tooltip_of(trigger: &str) -> (egui::Rect, Option<f32>, (f32, Vec2)) {
    let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
    let mut d = support::driver(
        WINDOW,
        TextStyle::new(tokens.text_role(), tokens.foreground),
        (),
        tooltips,
    )
    .build();
    d.frames(3);
    d.hover(Target::suffix(&format!("/\"{trigger}\"")));
    rest_for_tooltip(&mut d);
    let boxes: Vec<egui::Rect> = support::nodes(&d)
        .into_iter()
        .filter(|(path, _)| path.contains("Tooltip(") && path.ends_with("/\"Box\""))
        .map(|(_, rect)| rect)
        .collect();
    assert_eq!(boxes.len(), 1, "precondition: one tooltip is open");
    let seen = d
        .ctx()
        .data(|data| data.get_temp::<f32>(egui::Id::NULL.with("tip")));
    let look = d.shell().look();
    let padding = support::part(&look, eggshell_ui::owned::tooltip::Part::Content)
        .taffy_style_at(look.tokens.spacing)
        .padding;
    let padding = vec2(
        padding.left.into_raw().value(),
        padding.top.into_raw().value(),
    );
    (boxes[0], seen, (f32::from(look.tooltip.gap), padding))
}

#[test]
fn a_tooltip_inside_with_look_draws_with_the_override_and_one_outside_does_not() {
    let (outside, outside_seen, (offset, padding)) = tooltip_of("outside");
    let (inside, inside_seen, _) = tooltip_of("inside");
    assert_eq!(outside_seen, Some(offset), "the content outside");
    assert_ne!(offset, TIP_OFFSET, "precondition: the override differs");
    assert_ne!(padding, TIP_PADDING, "precondition: the override differs");
    assert_eq!(inside_seen, Some(TIP_OFFSET), "the content inside");
    let grown = inside.size() - outside.size();
    let expected = 2.0 * (TIP_PADDING - padding);
    assert!(
        (grown - expected).length() < 0.6,
        "the box grows by the padding: {grown:?} against {expected:?}"
    );
}
