//! The text field's caret, drawn as a browser draws it: the height of the
//! font, not of the row, and about a pixel wide. egui's own caret is the full
//! row and 2pt wide and has no option for its size, so a field hides egui's
//! ([`Caret::take_over`]) and paints this one over it ([`Caret::paint`]).
//! Selection, IME and editing stay egui's.

use egui::text::{CCursor, LayoutJob};
use egui::text_edit::TextEditOutput;
use egui::text_selection::CCursorRange;
use egui::{Color32, Galley, Pos2, Rect, Ui, vec2};

/// How tall the caret is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaretHeight {
    /// The font's ascent plus descent, centred on the row as a browser draws it.
    Font,
    /// From the baseline to the top of a capital.
    Cap,
}

/// The caret's width, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CaretWidth(f32);

impl From<CaretWidth> for f32 {
    fn from(width: CaretWidth) -> f32 {
        width.0
    }
}

/// The caret a text field draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Caret {
    height: CaretHeight,
    width: CaretWidth,
}

#[doc(hidden)]
pub static CARET_CANDIDATE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Where the caret sits in a row, from the row's top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowSpan {
    top: f32,
    height: f32,
}

/// When the caret last stopped moving, which restarts its blink.
#[derive(Clone, Copy, Debug)]
struct Blink {
    cursor: Option<CCursorRange>,
    since: f64,
}

impl Caret {
    pub(crate) fn current() -> Option<Self> {
        let candidate = CARET_CANDIDATE.load(std::sync::atomic::Ordering::Relaxed);
        if candidate == 4 {
            return None;
        }
        Some(Self {
            height: if candidate & 1 == 0 {
                CaretHeight::Font
            } else {
                CaretHeight::Cap
            },
            width: CaretWidth(if candidate & 2 == 0 { 1.0 } else { 1.5 }),
        })
    }

    /// Hides egui's caret in `ui`, keeping its timing, and returns the colour
    /// it would have been drawn in.
    pub(crate) fn take_over(ui: &mut Ui) -> Color32 {
        let stroke = &mut ui.visuals_mut().text_cursor.stroke;
        std::mem::replace(&mut stroke.color, Color32::TRANSPARENT)
    }

    /// Paints the caret of the field `output` describes, in `color`, if egui
    /// would have painted its own this frame.
    pub(crate) fn paint(self, ui: &Ui, output: &TextEditOutput, color: Color32) {
        let id = output.response.response.id;
        let shown = ui.is_enabled()
            && ui.memory(|memory| memory.has_focus(id))
            && ui.input(|input| input.focused);
        let cursor = output.state.cursor.range(&output.galley);
        let Some(range) = cursor.filter(|_| shown) else {
            ui.data_mut(|data| data.remove::<Blink>(id));
            return;
        };
        let now = ui.input(|input| input.time);
        let restart = output.response.response.changed() || output.response.response.is_pointer_button_down_on();
        let blink = ui.data_mut(|data| {
            let blink = data.get_temp_mut_or_insert_with(id, || Blink {
                cursor,
                since: now,
            });
            if restart || blink.cursor != cursor {
                *blink = Blink { cursor, since: now };
            }
            *blink
        });
        // A browser shows no caret beside a selection, nor in an IME
        // composition, which egui holds as one.
        if !range.is_empty() || !self.blink_on(ui, now - blink.since) {
            return;
        }
        let Some(span) = self.row_span(ui, &output.galley) else {
            return;
        };
        let rect = place(
            &output.galley,
            output.galley_pos,
            range.primary,
            span,
            self.width,
            ui.pixels_per_point(),
        );
        let clip = output
            .text_clip_rect
            .expand2(vec2(f32::from(self.width), 0.0))
            .intersect(output.response.response.rect);
        ui.painter_at(clip).rect_filled(rect, 0.0, color);
    }

    /// Whether the caret is in the on half of its blink, `elapsed` seconds
    /// after it last moved. Asks for a repaint at the next change.
    fn blink_on(&self, ui: &Ui, elapsed: f64) -> bool {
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

    /// The caret's span in a row of `galley`'s font, from a capital laid out
    /// as the galley lays out its text.
    fn row_span(self, ui: &Ui, galley: &Galley) -> Option<RowSpan> {
        let format = galley.job.sections.first()?.format.clone();
        let reference = ui.fonts_mut(|fonts| {
            fonts.layout_job(LayoutJob::single_section("H".to_owned(), format))
        });
        let row = reference.rows.first()?;
        let glyph = row.glyphs.first()?;
        let baseline = row.pos.y + glyph.pos.y;
        Some(match self.height {
            CaretHeight::Font => RowSpan {
                top: baseline - glyph.font_face_ascent,
                height: glyph.font_face_height,
            },
            CaretHeight::Cap => RowSpan {
                top: baseline + glyph.uv_rect.offset.y,
                height: -glyph.uv_rect.offset.y,
            },
        })
    }
}

/// The caret's rect at `cursor` in `galley`, painted at `galley_pos` as egui
/// paints it, snapped to whole pixels.
pub(crate) fn place(
    galley: &Galley,
    galley_pos: Pos2,
    cursor: CCursor,
    span: RowSpan,
    width: CaretWidth,
    pixels_per_point: f32,
) -> Rect {
    let at = galley.pos_from_cursor(cursor);
    let origin = galley_pos - vec2(galley.rect.left(), 0.0);
    let snap = |points: f32| (points * pixels_per_point).round() / pixels_per_point;
    let left = snap(origin.x + at.min.x);
    let wide = (f32::from(width) * pixels_per_point).round().max(1.0) / pixels_per_point;
    let top = snap(origin.y + at.min.y + span.top);
    let bottom = snap(origin.y + at.min.y + span.top + span.height);
    Rect::from_min_max(Pos2::new(left, top), Pos2::new(left + wide, bottom))
}
