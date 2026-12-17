//! Selectable text across the rows of a virtual list, which builds only the
//! rows near its viewport: a selection outlives the scrolling that takes its
//! ends out of view, and copying it copies every row it spans.

use eggshell_ui::testing::Driver;
use eggshell_ui::vlist::RowHeight;
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Event, OutputCommand, Pos2, Rect, pos2, vec2};

use crate::support;

const ROWS: u32 = 60;
const ROW: f32 = 24.0;
const VIEWPORT: f32 = 120.0;

struct App {
    rows: Vec<u32>,
}

fn line(row: u32) -> String {
    format!("Row {row} alpha bravo")
}

/// ```html
/// <div class="h-[120px] overflow-y-auto"> <p>Row 0 alpha bravo</p> … </div>
/// ```
fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    b.virtual_list("list", tw().w_px(280.0).h_px(VIEWPORT), &app.rows)
        .row_height(RowHeight::fixed_px(ROW))
        .overscan_px(0.0)
        .items(|s, row| {
            s.text(tw().h_px(ROW), line(row));
        });
}

fn base() -> TextStyle {
    let tokens = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
        .tokens(egui::Theme::Light);
    TextStyle::new(tokens.text_role(), tokens.foreground)
}

fn harness() -> Driver<App> {
    let mut d = support::driver(
        vec2(300.0, 200.0),
        base(),
        App {
            rows: (0..ROWS).collect(),
        },
        view,
    )
    .build();
    d.frames(6);
    d
}

fn text_of(d: &Driver<App>, row: u32) -> Option<Rect> {
    d.frame()
        .try_at("list")
        .and_then(|list| list.try_at(row))
        .map(|row| row.rect())
}

fn row_rect(d: &Driver<App>, row: u32) -> Rect {
    text_of(d, row).unwrap_or_else(|| panic!("row {row} is built"))
}

fn copied(d: &mut Driver<App>) -> Option<String> {
    d.event(Event::Copy);
    d.harness()
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
}

fn start_of(rect: Rect) -> Pos2 {
    pos2(rect.min.x + 1.0, rect.center().y)
}

fn end_of(rect: Rect, text: &str, d: &Driver<App>) -> Pos2 {
    let width = d.painted().expect(text).rect().width();
    pos2(rect.min.x + width - 1.0, rect.center().y)
}

fn lines(rows: std::ops::RangeInclusive<u32>) -> Vec<String> {
    rows.map(line).collect()
}

fn copied_lines(copied: &str) -> Vec<String> {
    copied
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn dragging_across_rows_copies_them() {
    let mut d = harness();
    let (first, third) = (row_rect(&d, 0), row_rect(&d, 2));
    d.drag(start_of(first), end_of(third, &line(2), &d));
    let copied = copied(&mut d).expect("something was copied");
    assert_eq!(copied_lines(&copied), lines(0..=2));
}

#[test]
fn a_selection_survives_scrolling_its_rows_out_of_view() {
    let mut d = harness();
    let (first, third) = (row_rect(&d, 0), row_rect(&d, 2));
    d.drag(start_of(first), end_of(third, &line(2), &d));
    d.wheel(first.center(), vec2(0.0, -40.0 * ROW)).frames(10);
    let list = d.frame().at("list").rect();
    assert!(
        [0, 2]
            .iter()
            .all(|&row| text_of(&d, row).is_none_or(|rect| rect.max.y <= list.min.y)),
        "precondition: the selected rows are scrolled away: {:?}",
        (0..ROWS)
            .filter_map(|row| Some((row, text_of(&d, row)?.min.y)))
            .collect::<Vec<_>>()
    );
    let copied = copied(&mut d).expect("something was copied");
    assert_eq!(copied_lines(&copied), lines(0..=2));
}

#[test]
fn cmd_a_selects_every_row_and_copies_the_unbuilt_ones() {
    let mut d = harness();
    assert!(
        text_of(&d, ROWS - 1).is_none(),
        "precondition: the last row is not built"
    );
    assert!(
        !d.ctx().text_edit_focused(),
        "precondition: no field has the keyboard"
    );
    d.select_all();
    d.frames(2);
    let all = copied(&mut d).expect("everything is selected");
    assert_eq!(copied_lines(&all), lines(0..=ROWS - 1));
}

#[test]
fn a_selection_dragged_past_unbuilt_rows_copies_them_too() {
    let mut d = harness();
    let first = row_rect(&d, 0);
    d.pointer_down(start_of(first));
    d.wheel(first.center(), vec2(0.0, -20.0 * ROW)).frames(10);
    let built: Vec<u32> = (0..ROWS)
        .filter(|&row| text_of(&d, row).is_some())
        .collect();
    assert!(
        text_of(&d, 10).is_none(),
        "precondition: the rows in between are not built: {built:?}"
    );
    let target = (20..ROWS)
        .find(|row| text_of(&d, *row).is_some_and(|rect| rect.min.y > 0.0))
        .unwrap_or_else(|| {
            panic!(
                "a row is in view: {:?}",
                (0..ROWS)
                    .filter_map(|row| Some((row, text_of(&d, row)?.min.y)))
                    .collect::<Vec<_>>()
            )
        });
    let rect = row_rect(&d, target);
    d.carry_to(end_of(rect, &line(target), &d));
    d.pointer_up(end_of(rect, &line(target), &d));
    let copied = copied(&mut d).expect("something was copied");
    assert_eq!(copied_lines(&copied), lines(0..=target));
}

/// A Markdown page whose top-level blocks are the rows of a virtual list, as
/// the documentation site renders one.
mod page {
    use super::*;
    use eggshell_ui::prelude::*;

    const SOURCE: &str =
        "Alpha **bravo** `charlie` delta.\n\nEcho *foxtrot* golf.\n\nHotel india.\n";

    /// ```html
    /// <div class="h-[120px] overflow-y-auto"><p>Alpha <b>bravo</b> <code>charlie</code> delta.</p> …</div>
    /// ```
    fn view<'f>(b: &mut Builder<'_, 'f, Vec<usize>>, rows: &'f Vec<usize>) {
        b.virtual_list("page", tw().w_px(280.0).h_px(VIEWPORT), rows)
            .row_height(RowHeight::estimate_px(ROW))
            .items(|s, block| {
                s.div(tw().w_full(), |b| b.markdown("doc", SOURCE).block(block));
            });
    }

    #[test]
    fn a_drag_across_blocks_and_their_spans_copies_their_text() {
        let blocks = eggshell_ui::owned::markdown::block_count(SOURCE);
        assert_eq!(blocks, 3, "precondition: one row per paragraph");
        let mut d =
            support::driver(vec2(300.0, 200.0), base(), (0..blocks).collect(), view).build();
        d.frames(6);
        let starting = |start: &str| {
            d.painted()
                .texts()
                .find(|painted| painted.text().starts_with(start))
                .unwrap_or_else(|| panic!("{start:?} is painted"))
                .rect()
        };
        let (first, second) = (starting("Alpha"), starting("Echo"));
        assert!(
            first.max.y < second.min.y,
            "precondition: the blocks are stacked"
        );
        d.drag(
            pos2(first.min.x + 1.0, first.center().y),
            pos2(second.max.x + 20.0, second.center().y),
        );
        d.event(Event::Copy);
        let copied = d
            .harness()
            .output()
            .platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .expect("something was copied");
        assert_eq!(
            copied_lines(&copied),
            ["Alpha bravo charlie delta.", "Echo foxtrot golf."]
        );
    }
}
