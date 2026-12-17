//! Rows of a long paragraph sit where a browser puts them (issue #627): row
//! `n` at the pixel nearest `n × line height` from the paragraph's top, the
//! paragraph exactly `rows × line height` tall, and selection following the
//! rows where they are drawn.

use std::sync::Arc;

use eggshell_ui::testing::{Driver, PixelsPerPoint, Target};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Event, Galley, OutputCommand, Pos2, Rect, Shape, pos2, vec2};

use crate::support;

const LINE: f32 = 26.25;

fn words() -> String {
    (0..110)
        .map(|n| format!("w{n:03}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// ```html
/// <div class="p-4 w-[220px]">
///   <p class="text-[15px]/[26.25px]">w000 w001 … w109</p>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, ()>, (): &()) {
    b.div(tw().p(4.0).w_px(220.0), |b| {
        b.div_with_key("para", tw(), |b| {
            b.text(tw().text_px(15.0).leading_px(LINE), words());
        })
        .draw(|_, _| {});
    });
}

fn base() -> TextStyle {
    let tokens = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
        .tokens(egui::Theme::Light);
    TextStyle::new(tokens.text_role(), tokens.foreground)
}

fn harness(scale: f32) -> Driver<()> {
    let mut d = support::driver(vec2(260.0, 1000.0), base(), (), view)
        .pixels_per_point(PixelsPerPoint::new(scale))
        .build();
    d.frames(4);
    d
}

/// The paragraph's galley as drawn, and where it was drawn.
fn drawn(d: &Driver<()>) -> (Arc<Galley>, Pos2) {
    d.harness()
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text().starts_with("w000") => {
                Some((text.galley.clone(), text.pos))
            }
            _ => None,
        })
        .expect("the paragraph is drawn")
}

fn on_pixels(scale: f32, points: f32) -> f32 {
    (points * scale).round() / scale
}

fn copied(d: &mut Driver<()>) -> Option<String> {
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

fn rows_sit_at_their_exact_offsets(scale: f32) {
    let d = harness(scale);
    let (galley, _) = drawn(&d);
    let rows = galley.rows.len();
    assert!(rows > 20, "precondition: a long paragraph ({rows} rows)");
    let rounded_each = on_pixels(scale, LINE);
    assert!(
        ((rows - 1) as f32 * rounded_each - (rows - 1) as f32 * LINE).abs() >= 1.0,
        "precondition: stacking rounded rows would drift a point by the last row"
    );
    for (n, row) in galley.rows.iter().enumerate() {
        assert_eq!(
            row.pos.y,
            on_pixels(scale, n as f32 * LINE),
            "row {n} at {scale}x"
        );
    }
    let text = d.rect(Target::suffix("/\"para\"/<text>"));
    assert_eq!(text.height(), rows as f32 * LINE);
}

#[test]
fn rows_sit_at_their_exact_offsets_at_1x() {
    rows_sit_at_their_exact_offsets(1.0);
}

#[test]
fn rows_sit_at_their_exact_offsets_at_2x() {
    rows_sit_at_their_exact_offsets(2.0);
}

/// A drag across a late row, where it is drawn, copies that row's words.
fn a_drag_along_a_late_row_copies_it(scale: f32) {
    let mut d = harness(scale);
    let (galley, origin) = drawn(&d);
    let n = galley.rows.len() - 2;
    let row = &galley.rows[n];
    let start: usize = galley.rows[..n]
        .iter()
        .map(|row| row.char_count_including_newline().0)
        .sum();
    let expected: String = galley
        .text()
        .chars()
        .skip(start)
        .take(row.char_count_excluding_newline().0)
        .collect();
    let rect: Rect = row.rect().translate(origin.to_vec2());
    assert!(
        rect.height() < LINE + 1.0 && rect.width() > 60.0,
        "precondition: a row to drag along ({rect:?})"
    );
    d.drag(
        pos2(rect.min.x + 1.0, rect.min.y + 2.0),
        pos2(rect.max.x - 0.5, rect.max.y - 2.0),
    );
    assert_eq!(
        copied(&mut d).as_deref().map(str::trim_end),
        Some(expected.trim_end())
    );
}

#[test]
fn a_drag_along_a_late_row_copies_it_at_1x() {
    a_drag_along_a_late_row_copies_it(1.0);
}

#[test]
fn a_drag_along_a_late_row_copies_it_at_2x() {
    a_drag_along_a_late_row_copies_it(2.0);
}
