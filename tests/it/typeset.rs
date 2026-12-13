//! Typeset (#352): shadcn's prose parameters generate the Markdown widget's
//! style, measured on the page as drawn. Every expected length is derived
//! from typeset.css at shadcn's defaults: 15 pt, leading 1.75, flow 1.25em.

use eggshell_ui::owned::markdown::{Directives, Typeset};
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::{Builder, Style, TextSpec, TextStyle, Weight, tw};
use egui::{Color32, FontFamily, Rect, vec2};

use crate::support;

const BASE: f32 = 15.0;
const FLOW: f32 = 1.25 * BASE;
const H2: f32 = 1.25 * BASE;

const SOURCE: &str = "First paragraph.

Second paragraph.

## Section

After heading.

---

## After rule

```probe
```
";

/// The page's own text, which a directive's output keeps.
const PAGE_TEXT: TextSpec = TextSpec {
    size: 13.0,
    line_height: 17.0,
    family: FontFamily::Proportional,
    weight: Weight::Normal,
};

fn typeset(style: &mut Style) {
    Typeset::default().apply(style);
}

fn view<'f>(b: &mut Builder<'_, 'f, ()>, app: &'f ()) {
    let directives = Directives::new().with("probe", |s, _, _| {
        s.span("probe", tw(), "probe");
    });
    b.div(tw().w_px(600.0), |b| {
        b.markdown("doc", SOURCE).directives(&directives, app).add();
    });
}

fn driver() -> Driver<()> {
    driver_with(typeset)
}

/// A viewport at shadcn's 48rem and wider: the base size.
const WIDE: f32 = 800.0;
/// A viewport below it: the base size ×1.125.
const NARROW: f32 = 700.0;

fn driver_with(edit: fn(&mut Style)) -> Driver<()> {
    driver_at(WIDE, edit)
}

fn driver_at(width: f32, edit: fn(&mut Style)) -> Driver<()> {
    let mut d = support::driver(
        vec2(width, 600.0),
        TextStyle::new(PAGE_TEXT, Color32::BLACK),
        (),
        view,
    )
    .style(&eggshell_ui::SharedStyle::new(support::shadcn_with(edit)))
    .build();
    d.frames(4);
    d
}

fn block(d: &Driver<()>, path: &str) -> Rect {
    d.rect(Target::suffix(&format!("/\"doc\"/{path}")))
}

/// The space between the bottom of `above` and the top of `below`.
fn gap(above: Rect, below: Rect) -> f32 {
    below.top() - above.bottom()
}

/// Within half a point: egui sets a line of text on whole points, so a
/// 26.25 pt line is 26, and an edge lands on the nearest tenth.
#[track_caller]
fn assert_near(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() <= 0.5,
        "{what}: {actual} is not {expected}"
    );
}

#[test]
fn a_paragraph_is_set_at_the_base_size_and_leading() {
    let d = driver();
    assert_near(
        block(&d, "Block(0)").height(),
        BASE * 1.75,
        "one line of body text",
    );
}

/// The line height of the first paragraph, as drawn in a `width`-wide
/// viewport.
fn body_line(width: f32, edit: fn(&mut Style)) -> f32 {
    block(&driver_at(width, edit), "Block(0)").height()
}

#[test]
fn below_48rem_the_body_and_everything_in_ems_is_1_125_times_larger() {
    let narrow = 1.125 * BASE;
    let d = driver_at(NARROW, typeset);
    assert_near(
        block(&d, "Block(0)").height(),
        narrow * 1.75,
        "one line of body text",
    );
    let (first, second) = (block(&d, "Block(0)"), block(&d, "Block(1)"));
    assert_near(gap(first, second), 1.25 * narrow, "a flow");
    let heading = block(&d, "Heading(\"section\")");
    assert_near(heading.height(), 1.25 * narrow * 1.4, "an h2's line");
}

#[test]
fn the_narrow_look_ends_at_48rem() {
    assert_near(body_line(767.0, typeset), 1.125 * BASE * 1.75, "at 767");
    assert_near(body_line(768.0, typeset), BASE * 1.75, "at 768");
}

#[test]
fn a_typeset_without_a_narrow_look_keeps_its_size_on_a_narrow_screen() {
    fn plain(style: &mut Style) {
        let typeset = Typeset {
            narrow: None,
            ..Typeset::default()
        };
        typeset.apply(style);
    }
    assert_near(body_line(NARROW, plain), BASE * 1.75, "one line");
}

#[test]
fn paragraphs_are_a_flow_apart() {
    let d = driver();
    let (first, second) = (block(&d, "Block(0)"), block(&d, "Block(1)"));
    assert_near(gap(first, second), FLOW, "between paragraphs");
}

#[test]
fn an_h2_takes_its_ratios_and_owns_the_space_below_it() {
    let d = driver();
    let above = block(&d, "Block(1)");
    let heading = block(&d, "Heading(\"section\")");
    let below = block(&d, "Block(3)");
    assert_near(heading.height(), H2 * 1.4, "an h2's line");
    assert_near(gap(above, heading), FLOW * 1.4 * 1.25, "above an h2");
    assert_near(gap(heading, below), BASE, "a paragraph after a heading");
}

#[test]
fn a_rule_has_2_4_flows_above_and_an_h2_after_it_one_flow_of_its_own() {
    let d = driver();
    let above = block(&d, "Block(3)");
    let rule = block(&d, "<div>");
    let heading = block(&d, "Heading(\"after-rule\")");
    assert_near(gap(above, rule), FLOW * 2.4, "above a rule");
    assert_near(gap(rule, heading), 1.25 * H2, "an h2 after a rule");
}

#[test]
fn a_directive_keeps_the_pages_text_and_sits_a_flow_below_a_heading() {
    let d = driver();
    let heading = block(&d, "Heading(\"after-rule\")");
    let directive = block(&d, "Block(6)");
    assert_near(gap(heading, directive), FLOW, "a component in the flow");
    assert_near(
        block(&d, "Block(6)/\"probe\"").height(),
        PAGE_TEXT.line_height,
        "the directive's text is the page's, not the typeset's",
    );
}

#[test]
fn the_measure_is_its_width_in_ems_of_the_base() {
    assert_near(
        Typeset::default().measure_width(),
        37.0 * BASE,
        "80 is 37em",
    );
}

/// A typeset table, inline code and a link, and a table outside the
/// document, which keeps the page's style.
const RICH: &str = "Call `run()` or read [the guide](guide).

| Name | Kind |
|---|---|
| alpha | beta |
";

fn rich_view<'f>(b: &mut Builder<'_, 'f, ()>, _: &'f ()) {
    b.div(tw().flex().flex_col().w_px(600.0), |b| {
        b.markdown("doc", RICH).add();
        b.table("outside")
            .columns([eggshell_ui::owned::table::Column::new(
                eggshell_ui::Track::auto(),
            )])
            .header(|h| h.cell_text("Head"))
            .rows(&[1], |row| *row, |cells, _| cells.cell_text("Body"))
            .add();
    });
}

fn rich_driver() -> Driver<()> {
    let mut d = support::driver(
        vec2(WIDE, 600.0),
        TextStyle::new(PAGE_TEXT, Color32::BLACK),
        (),
        rich_view,
    )
    .style(&eggshell_ui::SharedStyle::new(support::shadcn_with(
        typeset,
    )))
    .build();
    d.frames(4);
    d
}

fn cell(d: &Driver<()>, band: &str, column: usize) -> Rect {
    block(d, &format!("Block(1)/Table/({band}, {column})"))
}

#[test]
fn a_tables_cells_are_padded_in_ems_and_its_first_column_is_flush() {
    let d = rich_driver();
    let (first, second) = (cell(&d, "Row(0)", 0), cell(&d, "Row(0)", 1));
    assert_near(
        first.height(),
        1.5 * BASE + 2.0 * 0.75 * BASE,
        "a body cell",
    );
    assert_near(
        cell(&d, "Header", 0).height(),
        1.5 * BASE + 2.0 * 0.65 * BASE,
        "a header cell",
    );
    let painted = d.painted();
    let at = |text: &str| {
        let shown = painted.expect(text);
        shown.rect().min - shown.galley().rect.min.to_vec2()
    };
    let (alpha, beta) = (at("alpha"), at("beta"));
    assert_near(alpha.x - first.left(), 0.0, "the first column is flush");
    assert_near(beta.x - second.left(), BASE, "the others are padded an em");
}

#[test]
fn a_table_outside_the_document_keeps_the_pages_style() {
    let d = rich_driver();
    let page = d.shell().style();
    let page_padding = crate::support::part(&page, eggshell_ui::owned::table::Part::Cell)
        .style_at(page.tokens.spacing)
        .padding
        .left
        .into_raw()
        .value();
    let body = d.rect(Target::suffix("/\"outside\"/(Row(1), 0)"));
    let body_text = d.painted().expect("Body");
    let text = body_text.rect().min - body_text.galley().rect.min.to_vec2();
    assert_near(text.x - body.left(), page_padding, "the page's padding");
}

#[test]
fn inline_code_is_0_85_em_and_a_links_underline_is_a_faint_foreground() {
    let d = rich_driver();
    let source = "Call run() or read the guide.";
    let galley = d.painted().expect(source).galley().clone();
    let code = support::section_of(&galley, "run()");
    assert_near(code.font_id.size, 0.85 * BASE, "inline code");
    let link = support::section_of(&galley, "the guide");
    let foreground = d.shell().style().tokens.foreground;
    assert_eq!(link.color, foreground, "a link is the text's colour");
    let faint = foreground.gamma_multiply(0.3);
    let underline = support::shapes(&d).into_iter().any(|shape| {
        matches!(shape, egui::epaint::Shape::LineSegment { stroke, .. } if stroke.color == faint)
    });
    assert!(underline, "the link's underline is the foreground at 30%");
}

/// The docs site's sample table (eggshell-docs/content/placeholder-a/code.md).
const DOCS_TABLE: &str = "| Lorem | Ipsum | Dolor |
|:------|:-----:|------:|
| sit   | amet  | 1     |
| consectetur | adipiscing | 22 |
| elit  | `sed` | 333 |
";

/// The docs site's article is 632 pt wide at a 1280 pt window.
const ARTICLE: f32 = 632.0;

fn docs_table_view<'f>(b: &mut Builder<'_, 'f, ()>, _: &'f ()) {
    b.div(tw().w_px(ARTICLE), |b| {
        b.markdown("doc", DOCS_TABLE).add();
    });
}

fn docs_table_driver() -> Driver<()> {
    let mut d = support::driver(
        vec2(WIDE, 600.0),
        TextStyle::new(PAGE_TEXT, Color32::BLACK),
        (),
        docs_table_view,
    )
    .style(&eggshell_ui::SharedStyle::new(support::shadcn_with(
        typeset,
    )))
    .build();
    d.frames(4);
    d
}

fn docs_cell(d: &Driver<()>, band: &str, column: usize) -> Rect {
    block(d, &format!("Block(0)/Table/({band}, {column})"))
}

/// Chrome lays the docs site's table out at 232.03 / 237.61 / 162.36 pt
/// (shadcn-docs-ref, 1280 px window): auto table layout shares the room left
/// past the columns' max-content widths in their proportion (#628).
#[test]
fn a_tables_columns_share_its_width_by_content_as_a_browsers() {
    let d = docs_table_driver();
    let table = block(&d, "Block(0)");
    assert_near(
        table.width(),
        ARTICLE,
        "precondition: the table fills the article",
    );
    let widths: Vec<f32> = (0..3).map(|c| docs_cell(&d, "Header", c).width()).collect();
    let sum: f32 = widths.iter().sum();
    assert_near(sum, ARTICLE, "precondition: the columns fill the table");
    for (width, chrome) in widths.iter().zip([232.031, 237.609, 162.359]) {
        assert_near(*width, chrome, "a column's width");
    }
    for band in ["Row(0)", "Row(1)", "Row(2)"] {
        for (column, width) in widths.iter().enumerate() {
            assert_near(docs_cell(&d, band, column).width(), *width, "a body cell");
        }
    }
}

/// Chrome lays the docs site's table out 181 pt tall (shadcn-docs-ref,
/// 1280 px window): a 42 pt header, and body rows of a 1 pt rule and 45 pt
/// of cell, with the table's own rule below. A row's rule takes room in the
/// row (#629): each band is its cells and its rule.
#[test]
fn a_tables_row_rules_take_room_in_their_rows() {
    let d = docs_table_driver();
    let bands = ["Header", "Row(0)", "Row(1)", "Row(2)"];
    let band = |name: &str| block(&d, &format!("Block(0)/Table/{name}"));
    assert_near(
        docs_cell(&d, "Header", 0).height(),
        42.0,
        "precondition: a header cell",
    );
    for name in &bands[1..] {
        assert_near(
            docs_cell(&d, name, 0).height(),
            45.0,
            "precondition: a body cell",
        );
    }
    for name in bands {
        let (row, cell) = (band(name), docs_cell(&d, name, 0));
        assert_near(
            row.height(),
            cell.height() + 1.0,
            "a band is its cells and its rule",
        );
        assert_near(row.top(), cell.top(), "its cells start at its top");
    }
    for pair in bands.windows(2) {
        assert_near(band(pair[1]).top(), band(pair[0]).bottom(), "bands abut");
    }
    assert_near(block(&d, "Block(0)").height(), 181.0, "the table");
}
