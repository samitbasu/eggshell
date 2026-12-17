//! A focused text field's caret is drawn as a browser draws it (#551): the
//! height of the font, centred on the cursor's row, one point wide, inside
//! the field, blinking, and hidden beside a selection.

use std::time::Duration;

use eggshell_ui::owned::text_field::Field;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::{Builder, TextSpec, TextStyle, Weight, tw};
use egui::epaint::Shape;
use egui::{Color32, FontFamily, Rect, vec2};

use crate::support::{self, shapes};

const LONG: &str = "A line of text much longer than the narrow field shows at once";
const NOTES: &str = "one\ntwo\nthree";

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

fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
    b.div_with_key("Page", tw().flex().flex_col().gap(4.0).p(4.0), |s| {
        s.text_field("plain", "Pedro")
            .named("plain")
            .classes(tw().w_px(200.0))
            .on_change(|_, _| {});
        s.text_field("long", LONG)
            .named("long")
            .classes(tw().w_px(120.0))
            .on_change(|_, _| {});
        s.text_field("right", "42")
            .named("right")
            .classes(tw().w_px(200.0).text_right())
            .on_change(|_, _| {});
        s.text_field("center", "42")
            .named("center")
            .classes(tw().w_px(200.0).text_center())
            .on_change(|_, _| {});
        s.text_field_with("notes", Field::multiline(NOTES, 3))
            .named("notes")
            .classes(tw().w_px(200.0))
            .on_change(|_, _| {});
        s.text_field("secret", "hunter2")
            .named("secret")
            .masked()
            .classes(tw().w_px(200.0))
            .on_change(|_, _| {});
    });
}

fn field(key: &str) -> Target {
    Target::suffix(&format!(r#"/"Page"/"{key}""#))
}

fn harness() -> Driver<()> {
    let mut d = support::driver(vec2(320.0, 400.0), base_text(), (), view).build();
    d.frames(4);
    d
}

/// The field `key` focused, its cursor at the end of its text.
fn focused_at_end(key: &str) -> Driver<()> {
    let mut d = harness();
    d.click(field(key));
    d.frames(2);
    for _ in 0..2 {
        d.press(egui::Key::ArrowDown);
    }
    d.press(egui::Key::End);
    d.frames(2);
    d
}

/// The caret painted inside `field`: a filled rect no wider than a point.
fn caret(d: &Driver<()>, field: Rect) -> Option<Rect> {
    let carets: Vec<Rect> = shapes(d)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(r)
                if r.fill.a() > 0
                    && r.rect.width() <= 1.0
                    && r.rect.height() > 4.0
                    && field.expand(1.0).contains_rect(r.rect) =>
            {
                Some(r.rect)
            }
            _ => None,
        })
        .collect();
    assert!(carets.len() <= 1, "one caret at most: {carets:?}");
    carets.first().copied()
}

/// Where the text `text` was painted in `field`: each row's rect on screen.
fn rows(d: &Driver<()>, text: &str, field: Rect) -> Vec<Rect> {
    shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(t) if t.galley.text() == text && field.y_range().contains(t.pos.y) => Some(
                t.galley
                    .rows
                    .iter()
                    .map(|row| row.rect().translate(t.pos.to_vec2()))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text:?} was painted"))
}

/// The caret of the field `key`, focused with its cursor at the end of its
/// text, and the row it should sit on: the last of `text`'s.
fn end_caret(key: &str, text: &str) -> (Driver<()>, Rect, Rect, Rect) {
    let d = focused_at_end(key);
    let field = d.rect(field(key));
    let caret = caret(&d, field).expect("a caret is painted");
    let row = *rows(&d, text, field).last().expect("a row");
    (d, field, caret, row)
}

/// The caret is no taller than its row, centred on it, at its end, and
/// inside the field. egui's caret stood 1.5pt out of the row at each end.
fn assert_at_row_end(caret: Rect, row: Rect, field: Rect) {
    assert!(
        caret.height() <= row.height(),
        "{caret:?} is no taller than the row {row:?}"
    );
    assert!(
        (caret.center().y - row.center().y).abs() <= 0.5,
        "{caret:?} is centered on the row {row:?}"
    );
    assert!(
        (caret.left() - row.right()).abs() <= 1.0,
        "{caret:?} is at the end of the row {row:?}"
    );
    assert!(field.contains_rect(caret), "{caret:?} is inside {field:?}");
}

#[test]
fn the_caret_is_the_fonts_height_centered_on_its_row_and_one_point_wide() {
    let (_, field, caret, row) = end_caret("plain", "Pedro");
    assert_eq!(caret.width(), 1.0);
    assert!(
        caret.height() >= 14.0,
        "{caret:?} is at least the font size"
    );
    assert_at_row_end(caret, row, field);
}

#[test]
fn egui_paints_no_caret_of_its_own() {
    let d = focused_at_end("plain");
    let field = d.rect(field("plain"));
    let lines = shapes(&d)
        .into_iter()
        .filter(|shape| {
            matches!(shape, Shape::LineSegment { points, stroke }
                if stroke.color.a() > 0 && points.iter().all(|p| field.contains(*p)))
        })
        .count();
    assert_eq!(lines, 0, "no line segment inside the field");
}

#[test]
fn a_field_without_focus_shows_no_caret() {
    let d = harness();
    let field = d.rect(field("plain"));
    assert_eq!(caret(&d, field), None);
}

#[test]
fn the_caret_blinks_and_a_move_shows_it_again() {
    let mut d = harness();
    d.ctx()
        .all_styles_mut(|style| style.visuals.text_cursor.blink = true);
    d.click(field("plain"));
    d.frames(2);
    let field = d.rect(field("plain"));
    assert!(caret(&d, field).is_some(), "on as the cursor stops");
    d.advance(Duration::from_millis(700));
    assert_eq!(caret(&d, field), None, "off in the second half second");
    d.advance(Duration::from_millis(400));
    assert!(caret(&d, field).is_some(), "on again after a second");
    d.advance(Duration::from_millis(500));
    assert_eq!(caret(&d, field), None, "precondition: off again");
    d.press(egui::Key::ArrowLeft);
    d.frames(1);
    assert!(caret(&d, field).is_some(), "a move restarts the blink");
}

#[test]
fn a_scrolled_one_line_field_keeps_the_caret_at_the_text_end_inside_the_field() {
    let (_, field, caret, row) = end_caret("long", LONG);
    assert!(
        row.right() <= field.right() && row.left() < field.left(),
        "precondition: the text is scrolled to its end, {row:?} in {field:?}"
    );
    assert_at_row_end(caret, row, field);
}

#[test]
fn the_caret_follows_right_and_center_aligned_text() {
    for key in ["right", "center"] {
        let (_, field, caret, row) = end_caret(key, "42");
        assert!(
            caret.left() > field.center().x - 20.0,
            "{key}: precondition: the text is not at the left, {row:?}"
        );
        assert_at_row_end(caret, row, field);
    }
}

#[test]
fn a_multi_line_fields_caret_sits_on_the_cursors_row() {
    let (_, field, caret, row) = end_caret("notes", NOTES);
    let first = rows(&focused_at_end("notes"), NOTES, field)[0];
    assert!(
        row.top() > first.bottom(),
        "precondition: the cursor is on a later row"
    );
    assert_at_row_end(caret, row, field);
}

#[test]
fn a_masked_fields_caret_is_after_the_dots() {
    let d = focused_at_end("secret");
    let field = d.rect(field("secret"));
    let caret = caret(&d, field).expect("a caret is painted");
    let dots = shapes(&d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(t) if t.galley.text().chars().count() == 7 && field.contains(t.pos) => {
                Some(t.galley.rect.translate(t.pos.to_vec2()))
            }
            _ => None,
        })
        .expect("the dots are painted");
    assert_at_row_end(caret, dots, field);
}

#[test]
fn a_selection_hides_the_caret() {
    let mut d = focused_at_end("plain");
    let field = d.rect(field("plain"));
    assert!(caret(&d, field).is_some(), "precondition: a caret");
    d.select_all();
    d.frames(2);
    assert_eq!(caret(&d, field), None);
}
