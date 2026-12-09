//! Galley rows stacked at the pixel nearest their exact offset.
//!
//! epaint rounds each row's height to whole pixels and stacks the rounded
//! heights, so a block of text drifts away from where a browser draws it by up
//! to half a pixel a row. A browser puts row `n` at the pixel nearest
//! `n × line height`, so the error never passes a pixel, and keeps a block's
//! exact height, so the blocks below it do not drift either.

use std::sync::Arc;

use egui::emath::GuiRounding as _;
use egui::epaint::FontsView;
use egui::epaint::text::{ByteIndex, LayoutJob};
use egui::{Galley, Rect};

use crate::draw::PixelGrid;

/// `job` laid out by epaint, its rows restacked at their exact offsets and
/// its height the exact sum of theirs. Rows stay on whole pixels; the
/// galley's height need not be.
pub(crate) fn layout(fonts: &mut FontsView<'_>, job: LayoutJob) -> Arc<Galley> {
    let galley = fonts.layout_job(job);
    let heights = exact_heights(fonts, &galley);
    restack(galley, &heights)
}

/// Each row's height before epaint rounded it: its tallest glyph's line
/// height, or for an empty row that of the section whose newline opened it.
fn exact_heights(fonts: &mut FontsView<'_>, galley: &Galley) -> Vec<f32> {
    let job = &galley.job;
    let mut start: usize = 0;
    galley
        .rows
        .iter()
        .enumerate()
        .map(|(index, placed)| {
            let tallest = placed
                .row
                .glyphs
                .iter()
                .map(|glyph| glyph.line_height)
                .reduce(f32::max);
            let height =
                tallest.unwrap_or_else(|| empty_row_height(fonts, job, start.saturating_sub(1)));
            start += placed.char_count_including_newline().0;
            if index == 0 {
                height.max(job.first_row_min_height)
            } else {
                height
            }
        })
        .collect()
}

fn empty_row_height(fonts: &mut FontsView<'_>, job: &LayoutJob, char_index: usize) -> f32 {
    let byte = job
        .text
        .char_indices()
        .nth(char_index)
        .map_or(job.text.len(), |(byte, _)| byte);
    let Some(section) = job
        .sections
        .iter()
        .find(|section| section.byte_range.contains(&ByteIndex(byte)))
        .or(job.sections.last())
    else {
        return 0.0;
    };
    let format = &section.format;
    format
        .line_height
        .unwrap_or_else(|| fonts.row_height(&format.font_id))
}

fn restack(mut galley: Arc<Galley>, heights: &[f32]) -> Arc<Galley> {
    let grid = PixelGrid {
        pixels_per_point: galley.pixels_per_point,
    };
    let round_to_gui = galley.job.round_output_to_gui;
    let to_gui = |points: f32| {
        if round_to_gui {
            points.round_ui()
        } else {
            points
        }
    };
    let mut exact = 0.0;
    let edges: Vec<f32> = std::iter::once(0.0)
        .chain(heights.iter().map(|height| {
            exact += height;
            grid.coord(exact)
        }))
        .collect();
    let spans: Vec<(f32, f32)> = edges
        .iter()
        .zip(edges.iter().skip(1))
        .map(|(&top, &bottom)| (top, to_gui(bottom - top)))
        .collect();
    let moved = |a: f32, b: f32| (a - b).abs() > 1e-3;
    let total = to_gui(exact);
    let unchanged = !moved(galley.rect.max.y, total)
        && galley
            .rows
            .iter()
            .zip(&spans)
            .all(|(row, &(top, height))| !moved(row.pos.y, top) && !moved(row.size.y, height));
    if unchanged {
        return galley;
    }
    let restacked = Arc::make_mut(&mut galley);
    let mut mesh_bounds = Rect::NOTHING;
    for (placed, &(top, height)) in restacked.rows.iter_mut().zip(&spans) {
        placed.pos.y = top;
        if moved(placed.row.size.y, height) {
            Arc::make_mut(&mut placed.row).size.y = height;
        }
        mesh_bounds |= placed.visuals.mesh_bounds.translate(placed.pos.to_vec2());
    }
    restacked.mesh_bounds = mesh_bounds;
    restacked.rect.max.y = total;
    galley
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::epaint::text::TextWrapping;
    use egui::{Color32, FontId, TextFormat};

    const LINE: f32 = 26.25;

    fn context(pixels_per_point: f32) -> egui::Context {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(pixels_per_point);
        ctx.run_ui(Default::default(), |_| {})
            .drop_without_applying_deltas();
        assert_eq!(ctx.pixels_per_point(), pixels_per_point);
        ctx
    }

    fn format(size: f32, line_height: f32) -> TextFormat {
        TextFormat {
            font_id: FontId::proportional(size),
            line_height: Some(line_height),
            color: Color32::BLACK,
            ..TextFormat::default()
        }
    }

    fn paragraph() -> LayoutJob {
        let text = "The quick brown fox jumps over the lazy dog. ".repeat(40);
        LayoutJob {
            wrap: TextWrapping::wrap_at_width(200.0),
            ..LayoutJob::single_section(text, format(15.0, LINE))
        }
    }

    fn galleys(ctx: &egui::Context, job: LayoutJob) -> (Arc<Galley>, Arc<Galley>) {
        ctx.fonts_mut(|fonts| (fonts.layout_job(job.clone()), layout(fonts, job)))
    }

    fn on_pixels(ctx: &egui::Context, points: f32) -> f32 {
        PixelGrid {
            pixels_per_point: ctx.pixels_per_point(),
        }
        .coord(points)
    }

    #[test]
    fn rows_sit_at_their_rounded_exact_offsets() {
        for pixels_per_point in [1.0, 2.0] {
            let ctx = context(pixels_per_point);
            let (epaint, galley) = galleys(&ctx, paragraph());
            let rows = galley.rows.len();
            assert!(rows > 20, "precondition: a long paragraph ({rows} rows)");
            let drifted = epaint.rows.last().unwrap().pos.y;
            let exact = (rows - 1) as f32 * LINE;
            assert!(
                (drifted - exact).abs() > 1.0,
                "precondition: epaint drifts at {pixels_per_point}x ({drifted} vs {exact})"
            );
            for (n, row) in galley.rows.iter().enumerate() {
                let top = on_pixels(&ctx, n as f32 * LINE);
                let bottom = on_pixels(&ctx, (n + 1) as f32 * LINE);
                assert_eq!(row.pos.y, top, "row {n} top at {pixels_per_point}x");
                assert_eq!(row.size.y, bottom - top, "row {n} height");
                assert_eq!(row.row.glyphs, epaint.rows[n].row.glyphs, "row {n} glyphs");
            }
            assert_eq!(galley.size().y, rows as f32 * LINE);
            assert_eq!(galley.size().x, epaint.size().x);
        }
    }

    #[test]
    fn empty_rows_take_their_sections_line_height() {
        let ctx = context(2.0);
        let mut job = LayoutJob::default();
        job.append("one\n\n\n", 0.0, format(15.0, LINE));
        job.append("two\n\nthree", 0.0, format(12.0, LINE));
        let (_, galley) = galleys(&ctx, job);
        let tops: Vec<f32> = galley.rows.iter().map(|row| row.pos.y).collect();
        let expected: Vec<f32> = (0..tops.len())
            .map(|n| on_pixels(&ctx, n as f32 * LINE))
            .collect();
        assert_eq!(tops, expected);
    }

    #[test]
    fn a_single_row_keeps_its_pixels_and_takes_its_exact_height() {
        let ctx = context(2.0);
        let (epaint, galley) = galleys(
            &ctx,
            LayoutJob::single_section("one".into(), format(15.0, LINE)),
        );
        assert_eq!(epaint.size().y, 26.5, "precondition: epaint rounds the row");
        assert_eq!(galley.rows, epaint.rows);
        assert_eq!(galley.size().y, LINE);
    }

    #[test]
    fn a_galley_already_on_its_exact_offsets_is_epaints() {
        let ctx = context(2.0);
        let (epaint, galley) = galleys(
            &ctx,
            LayoutJob::single_section("one\ntwo".into(), format(15.0, 26.0)),
        );
        assert!(Arc::ptr_eq(&epaint, &galley));
    }

    #[test]
    fn hit_tests_follow_the_moved_rows() {
        let ctx = context(1.0);
        let (epaint, galley) = galleys(&ctx, paragraph());
        let n = galley.rows.len() - 1;
        let row = &galley.rows[n];
        assert_ne!(
            row.pos.y, epaint.rows[n].pos.y,
            "precondition: the last row moved"
        );
        let start: usize = galley.rows[..n]
            .iter()
            .map(|row| row.char_count_including_newline().0)
            .sum();
        let cursor = galley.cursor_from_pos(egui::vec2(row.pos.x + 0.5, row.rect().center().y));
        assert_eq!(cursor.index.0, start, "a click in the row lands in it");
        let caret = galley.pos_from_cursor(cursor);
        assert_eq!((caret.min.y, caret.max.y), (row.min_y(), row.max_y()));
    }
}
