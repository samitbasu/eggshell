//! The text field's caret, drawn as a browser draws it: the height of the
//! font's ascent plus descent, centred on the row, and one point wide.
//! egui's own caret is the full row and 2pt wide and has no option for its
//! size, so a field hides egui's ([`take_over`]) and paints this one over it
//! ([`paint`]). Selection, IME and editing stay egui's.

use egui::text::{CCursor, LayoutJob};
use egui::text_edit::TextEditOutput;
use egui::text_selection::CCursorRange;
use egui::{Color32, Galley, Pos2, Rect, Ui, vec2};

/// The caret's width, in points.
const WIDTH: f32 = 1.0;

/// Where the caret sits in a row, from the row's top.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RowSpan {
    top: f32,
    height: f32,
}

/// When the caret last stopped moving, which restarts its blink.
#[derive(Clone, Copy, Debug)]
struct Blink {
    cursor: Option<CCursorRange>,
    since: f64,
}

/// Hides egui's caret in `ui`, keeping its timing, and returns the colour it
/// would have been drawn in.
pub(crate) fn take_over(ui: &mut Ui) -> Color32 {
    let stroke = &mut ui.visuals_mut().text_cursor.stroke;
    std::mem::replace(&mut stroke.color, Color32::TRANSPARENT)
}

/// Paints the caret of the field `output` describes, in `color`, if egui
/// would have painted its own this frame.
pub(crate) fn paint(ui: &Ui, output: &TextEditOutput, color: Color32) {
    let response = &output.response.response;
    let id = response.id;
    let shown = ui.is_enabled()
        && ui.memory(|memory| memory.has_focus(id))
        && ui.input(|input| input.focused);
    let cursor = output.state.cursor.range(&output.galley);
    let Some(range) = cursor.filter(|_| shown) else {
        ui.data_mut(|data| data.remove::<Blink>(id));
        return;
    };
    let now = ui.input(|input| input.time);
    let restart = response.changed() || response.is_pointer_button_down_on();
    let blink = ui.data_mut(|data| {
        let blink = data.get_temp_mut_or_insert_with(id, || Blink { cursor, since: now });
        if restart || blink.cursor != cursor {
            *blink = Blink { cursor, since: now };
        }
        *blink
    });
    // A browser shows no caret beside a selection, nor in an IME
    // composition, which egui holds as one.
    if !range.is_empty() || !blink_on(ui, now - blink.since) {
        return;
    }
    let Some(span) = row_span(ui, &output.galley) else {
        return;
    };
    let rect = place(
        &output.galley,
        output.galley_pos,
        range.primary,
        span,
        ui.pixels_per_point(),
    );
    let clip = output
        .text_clip_rect
        .expand2(vec2(WIDTH, 0.0))
        .intersect(response.rect);
    ui.painter_at(clip).rect_filled(rect, 0.0, color);
}

/// Whether the caret is in the on half of its blink, `elapsed` seconds after
/// it last moved. Asks for a repaint at the next change.
fn blink_on(ui: &Ui, elapsed: f64) -> bool {
    let cursor = &ui.visuals().text_cursor;
    if !cursor.blink {
        return true;
    }
    let cycle = cursor.on_duration + cursor.off_duration;
    let into = (elapsed % f64::from(cycle)) as f32;
    let on = into < cursor.on_duration;
    let wake = if on { cursor.on_duration } else { cycle } - into;
    ui.ctx().request_repaint_after_secs(wake);
    on
}

/// The font's box in a row of `galley`, from a letter laid out as the galley
/// lays out its text: an empty galley has no glyph to measure.
fn row_span(ui: &Ui, galley: &Galley) -> Option<RowSpan> {
    let format = galley.job.sections.first()?.format.clone();
    let reference =
        ui.fonts_mut(|fonts| fonts.layout_job(LayoutJob::single_section("H".to_owned(), format)));
    let row = reference.rows.first()?;
    let glyph = row.glyphs.first()?;
    Some(RowSpan {
        top: row.pos.y + glyph.pos.y - glyph.font_face_ascent,
        height: glyph.font_face_height,
    })
}

/// The caret's rect at `cursor` in `galley`, painted at `galley_pos` as egui
/// paints it, snapped to whole pixels.
fn place(
    galley: &Galley,
    galley_pos: Pos2,
    cursor: CCursor,
    span: RowSpan,
    pixels_per_point: f32,
) -> Rect {
    let at = galley.pos_from_cursor(cursor);
    let origin = galley_pos - vec2(galley.rect.left(), 0.0);
    let snap = |points: f32| (points * pixels_per_point).round() / pixels_per_point;
    let left = snap(origin.x + at.min.x);
    let wide = (WIDTH * pixels_per_point).round().max(1.0) / pixels_per_point;
    let top = snap(origin.y + at.min.y + span.top);
    let bottom = snap(origin.y + at.min.y + span.top + span.height);
    Rect::from_min_max(Pos2::new(left, top), Pos2::new(left + wide, bottom))
}
