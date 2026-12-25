//! Rich inline text: one wrapping text node made of styled spans.
//!
//! A link is added to the collection with [`Spans::link`], which records it
//! in the type (`Spans<NoLinks>` becomes `Spans<Links>`), so that spans with
//! links go only to a keyed node, whose key lets a link be followed.

use egui::Stroke;
use egui::epaint::text::{ByteIndex, LayoutJob, LayoutSection};
use egui::{Color32, FontFamily, FontId, Galley, Pos2, Rangef, Rect, TextFormat, pos2};
use std::marker::PhantomData;
use std::ops::Range;

use crate::contract::RichTextLook;
use crate::ink::{self, Ink};
use crate::text::{FontStyle, TextDecoration, TextSpec, TextStyle, Weight};

/// TODO(prose)
///
/// ```
/// use eggshell_ui::{Span, Weight};
///
/// let span = Span::new("bold").font_weight(Weight::Bold);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    text: String,
    weight: Option<Weight>,
    font_style: Option<FontStyle>,
    color: Option<Color32>,
    bg: Option<Color32>,
    font: SpanFont,
    link: Option<String>,
    look: LinkLook,
    shown: Shown,
    /// Space before the span, in points.
    leading: f32,
}

/// How a link shows that it is one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum LinkLook {
    /// In the look's link colour and weight, always underlined: a link in
    /// running text.
    #[default]
    Prose,
    /// In its text's own colour and weight, underlined only under the
    /// pointer, `underline_offset` points below the baseline: a heading
    /// that links to itself.
    #[cfg_attr(
        not(feature = "markdown"),
        expect(dead_code, reason = "Markdown headings use it")
    )]
    Quiet { underline_offset: f32 },
}

/// When a span's glyphs are painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shown {
    #[default]
    Always,
    /// Only while the pointer is on its link; it takes its space always.
    #[cfg_attr(
        not(feature = "markdown"),
        expect(dead_code, reason = "Markdown headings use it")
    )]
    LinkHovered,
}

/// The font a span is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SpanFont {
    #[default]
    Text,
    Monospace,
    /// Monospace on the look's inline-code tint.
    Code,
}

impl Span {
    /// TODO(prose)
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            weight: None,
            font_style: None,
            color: None,
            bg: None,
            font: SpanFont::Text,
            link: None,
            look: LinkLook::Prose,
            shown: Shown::Always,
            leading: 0.0,
        }
    }

    /// TODO(prose)
    #[must_use]
    pub fn font_weight(self, weight: Weight) -> Self {
        Self {
            weight: Some(weight),
            ..self
        }
    }

    /// TODO(prose)
    #[must_use]
    pub fn font_style(self, font_style: FontStyle) -> Self {
        Self {
            font_style: Some(font_style),
            ..self
        }
    }

    /// TODO(prose)
    #[must_use]
    pub fn text_color(self, color: Color32) -> Self {
        Self {
            color: Some(color),
            ..self
        }
    }

    /// `color` painted behind the span's glyphs, as CSS `background-color`
    /// on an inline element such as `<mark>`: one rect per line the span is
    /// on, the height of its font's box. Truncation cuts the background with
    /// the text. On a [`code`](Self::code) span it takes the place of the
    /// look's inline-code tint.
    ///
    /// ```
    /// use eggshell_ui::{Span, Spans};
    /// use egui::Color32;
    ///
    /// let spans = Spans::from("Open ")
    ///     .then(Span::new("rec").bg(Color32::YELLOW))
    ///     .then("ent files");
    /// assert_eq!(spans.text(), "Open recent files");
    /// ```
    #[must_use]
    pub fn bg(self, color: impl Into<Color32>) -> Self {
        Self {
            bg: Some(color.into()),
            ..self
        }
    }

    /// TODO(prose)
    #[must_use]
    pub fn monospace(self) -> Self {
        Self {
            font: SpanFont::Monospace,
            ..self
        }
    }

    /// TODO(prose)
    #[must_use]
    pub fn code(self) -> Self {
        Self {
            font: SpanFont::Code,
            ..self
        }
    }

    /// A link to `href`. Public code adds a link through [`Spans::link`],
    /// which records it in the type.
    #[must_use]
    pub(crate) fn link(self, href: impl Into<String>) -> Self {
        Self {
            link: Some(href.into()),
            ..self
        }
    }

    /// A link to `href` in `look`.
    #[cfg_attr(
        not(feature = "markdown"),
        expect(dead_code, reason = "Markdown headings use it")
    )]
    #[must_use]
    pub(crate) fn link_in(self, href: impl Into<String>, look: LinkLook) -> Self {
        Self {
            link: Some(href.into()),
            look,
            ..self
        }
    }

    /// Painted only while the pointer is on the span's link, as CSS
    /// `opacity-0 group-hover:opacity-100` inside the `<a>`.
    #[cfg_attr(
        not(feature = "markdown"),
        expect(dead_code, reason = "Markdown headings use it")
    )]
    #[must_use]
    pub(crate) fn shown_on_link_hover(self) -> Self {
        Self {
            shown: Shown::LinkHovered,
            ..self
        }
    }

    /// `points` of space before the span, as CSS `margin-left`.
    #[cfg_attr(
        not(feature = "markdown"),
        expect(dead_code, reason = "Markdown headings use it")
    )]
    #[must_use]
    pub(crate) fn leading(self, points: f32) -> Self {
        Self {
            leading: points,
            ..self
        }
    }

    /// TODO(prose)
    pub fn text(&self) -> &str {
        &self.text
    }

    /// TODO(prose)
    pub fn href(&self) -> Option<&str> {
        self.link.as_deref()
    }
}

impl<S: Into<String>> From<S> for Span {
    fn from(text: S) -> Self {
        Self::new(text)
    }
}

/// TODO(prose)
///
/// Empty spans are dropped. A link is added with [`link`](Spans::link),
/// which turns `Spans<NoLinks>` into `Spans<Links>`: only
/// [`Builder::spans_with_key`](crate::Builder::spans_with_key), whose key
/// lets a link be followed, takes spans with links.
///
/// ```
/// use eggshell_ui::{Span, Spans};
///
/// let spans = Spans::from("see ").link("the docs", "#docs");
/// assert_eq!(spans.text(), "see the docs");
/// ```
pub struct Spans<L = NoLinks> {
    spans: Vec<Span>,
    links: PhantomData<fn() -> L>,
}

/// The state of [`Spans`] with no link, which the plain
/// [`Builder::spans`](crate::Builder::spans) takes. [`Spans::link`] leaves it
/// for [`Links`].
#[derive(Debug)]
pub enum NoLinks {}

/// The state of [`Spans`] that may hold links, which only
/// [`Builder::spans_with_key`](crate::Builder::spans_with_key) takes.
#[derive(Debug)]
pub enum Links {}

impl Spans {
    /// TODO(prose)
    pub fn new() -> Self {
        Self::default()
    }
}

impl<L> Default for Spans<L> {
    fn default() -> Self {
        Self {
            spans: Vec::new(),
            links: PhantomData,
        }
    }
}

impl<L> Clone for Spans<L> {
    fn clone(&self) -> Self {
        Self {
            spans: self.spans.clone(),
            links: PhantomData,
        }
    }
}

impl<L> std::fmt::Debug for Spans<L> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Spans").field(&self.spans).finish()
    }
}

impl<L> PartialEq for Spans<L> {
    fn eq(&self, other: &Self) -> bool {
        self.spans == other.spans
    }
}

impl<L> Spans<L> {
    /// TODO(prose)
    pub fn push(&mut self, span: impl Into<Span>) {
        let span = span.into();
        if !span.text.is_empty() {
            self.spans.push(span);
        }
    }

    /// `self` with `span` added at the end, as [`push`](Self::push) adds it,
    /// for building in one expression.
    ///
    /// ```
    /// use eggshell_ui::{Links, Spans};
    ///
    /// let spans: Spans<Links> = Spans::from("Read ")
    ///     .link("the guide", "#guide")
    ///     .then(" or ")
    ///     .link("the source", "https://github.com/samitbasu/eggshell")
    ///     .then(".");
    /// assert_eq!(spans.text(), "Read the guide or the source.");
    /// ```
    #[must_use]
    pub fn then(mut self, span: impl Into<Span>) -> Self {
        self.push(span);
        self
    }

    /// `self` with `span` added as a link to `href`.
    ///
    /// ```
    /// use eggshell_ui::{Links, Span, Spans, Weight};
    ///
    /// let spans: Spans<Links> = Spans::from("Read ")
    ///     .link(Span::new("the guide").font_weight(Weight::Bold), "#guide")
    ///     .link("the source", "https://github.com/samitbasu/eggshell");
    /// assert_eq!(spans.iter().filter(|span| span.href().is_some()).count(), 2);
    /// ```
    #[must_use]
    pub fn link(self, span: impl Into<Span>, href: impl Into<String>) -> Spans<Links> {
        let mut spans = self.into_links();
        spans.push(span.into().link(href));
        spans
    }

    /// TODO(prose)
    pub fn len(&self) -> usize {
        self.spans.len()
    }

    /// TODO(prose)
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// TODO(prose)
    pub fn iter(&self) -> impl Iterator<Item = &Span> {
        self.spans.iter()
    }

    /// TODO(prose)
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }

    /// The same spans, in the state that may hold links.
    pub(crate) fn into_links(self) -> Spans<Links> {
        Spans {
            spans: self.spans,
            links: PhantomData,
        }
    }
}

impl<L> Spans<L> {
    /// One section per span over `style` in `rich`'s looks, and what each
    /// one marks. Inline code takes the tint's padding as layout space on
    /// both sides.
    pub(crate) fn laid_out(
        &self,
        ctx: &egui::Context,
        style: &TextStyle,
        rich: &RichTextLook,
    ) -> (LayoutJob, Vec<Mark>) {
        let mut job = LayoutJob::default();
        let mut marks = Vec::with_capacity(self.spans.len());
        let mut pad_after = 0.0;
        for span in &self.spans {
            let pad = match span.font {
                SpanFont::Code => rich.code.padding_x.into(),
                SpanFont::Text | SpanFont::Monospace => 0.0,
            };
            let text = style.case.apply(&span.text);
            let start = job.text.len();
            job.text.push_str(&text);
            let mut format = span.format(ctx, style, rich);
            let hidden = match span.shown {
                Shown::Always => None,
                Shown::LinkHovered => {
                    Some(std::mem::replace(&mut format.color, Color32::TRANSPARENT))
                }
            };
            job.sections.push(LayoutSection {
                leading_space: pad_after + pad + span.leading,
                byte_range: ByteIndex(start)..ByteIndex(job.text.len()),
                format,
            });
            marks.push(Mark {
                chars: text.chars().count(),
                font: span.font,
                bg: span.bg,
                link: span.link.clone(),
                look: span.look,
                hidden,
            });
            pad_after = pad;
        }
        (job, marks)
    }
}

impl Span {
    fn format(
        &self,
        ctx: &egui::Context,
        inherited: &TextStyle,
        rich: &RichTextLook,
    ) -> TextFormat {
        let prose = self.link.is_some() && self.look == LinkLook::Prose;
        let style = TextStyle {
            spec: TextSpec {
                weight: self.weight.unwrap_or(if prose {
                    rich.link_weight.max(inherited.spec.weight)
                } else {
                    inherited.spec.weight
                }),
                ..inherited.spec.clone()
            },
            font_style: self.font_style.unwrap_or(inherited.font_style),
            decoration: if prose {
                TextDecoration::Underline
            } else {
                inherited.decoration
            },
            ..inherited.clone()
        };
        let font_id = match self.font {
            SpanFont::Text => style.spec.font_id(ctx),
            SpanFont::Monospace | SpanFont::Code => FontId::new(
                style.spec.size * f32::from(rich.code.size),
                FontFamily::Monospace,
            ),
        };
        let mut format = crate::measure::text_format(&style, font_id);
        if let Some(color) = self.color.or(prose.then_some(rich.link)) {
            format.color = color;
            format.underline.color = if prose {
                rich.link_underline.unwrap_or(color)
            } else {
                color
            };
        }
        format
    }
}

impl<S: Into<Span>> FromIterator<S> for Spans {
    fn from_iter<I: IntoIterator<Item = S>>(iter: I) -> Self {
        let mut spans = Self::new();
        iter.into_iter().for_each(|span| spans.push(span));
        spans
    }
}

impl From<Vec<Span>> for Spans {
    fn from(spans: Vec<Span>) -> Self {
        spans.into_iter().collect()
    }
}

impl From<Span> for Spans {
    fn from(span: Span) -> Self {
        std::iter::once(span).collect()
    }
}

impl From<&str> for Spans {
    fn from(text: &str) -> Self {
        Span::new(text).into()
    }
}

impl From<String> for Spans {
    fn from(text: String) -> Self {
        Span::new(text).into()
    }
}

/// What one span of a drawn galley marks.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mark {
    chars: usize,
    font: SpanFont,
    bg: Option<Color32>,
    link: Option<String>,
    look: LinkLook,
    /// The colour of a span painted only while its link is hovered, which
    /// the galley holds transparent.
    hidden: Option<Color32>,
}

/// One row's stretch of consecutive glyphs of one span, in galley space.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Run {
    pub span: usize,
    /// From the first glyph's left edge to the last one's right edge, the
    /// height of the row.
    pub row: Rect,
    /// The same stretch, the height of the font's own box.
    pub ink: Rect,
    /// `ink` without the spaces a row hangs where it wraps, which a browser
    /// paints no background under.
    pub painted: Rect,
    /// The baseline's y.
    pub baseline: f32,
    /// Its galley row, and its glyphs within that row.
    pub glyphs: (usize, Range<usize>),
}

/// Every run of `galley`, whose sections are `marks`' spans in order.
pub(crate) fn runs(galley: &Galley, marks: &[Mark]) -> Vec<Run> {
    runs_of(galley, marks.iter().map(|mark| mark.chars))
}

/// Every run of `galley`: the glyphs of one row that belong to the same
/// owner, where owner `n` is the next `chars[n]` characters.
fn runs_of(galley: &Galley, chars: impl IntoIterator<Item = usize>) -> Vec<Run> {
    let owners: Vec<usize> = chars
        .into_iter()
        .enumerate()
        .flat_map(|(owner, chars)| std::iter::repeat_n(owner, chars))
        .collect();
    let mut runs: Vec<Run> = Vec::new();
    let mut char_at = 0;
    let rows = galley.rows.len();
    for (row_index, placed) in galley.rows.iter().enumerate() {
        let mut open: Option<Run> = None;
        let glyphs = &placed.row.glyphs;
        // A truncated galley ends in its ellipsis, which belongs to no span,
        // as a browser draws `text-overflow: ellipsis` in the block's style.
        let ellipsis = galley.elided
            && row_index + 1 == rows
            && glyphs.last().map(|glyph| glyph.chr) == galley.job.wrap.overflow_character;
        let owned = glyphs.len() - usize::from(ellipsis);
        for (glyph_index, glyph) in glyphs.iter().enumerate().take(owned) {
            let Some(&span) = owners.get(char_at) else {
                break;
            };
            char_at += 1;
            let left = placed.pos.x + glyph.pos.x;
            let right = placed.pos.x + glyph.max_x();
            let ink_top = placed.pos.y + glyph.pos.y - glyph.font_ascent;
            let ink = Rect::from_x_y_ranges(left..=right, ink_top..=ink_top + glyph.font_height);
            let row = Rect::from_x_y_ranges(left..=right, placed.rect().y_range());
            match &mut open {
                Some(run) if run.span == span => {
                    run.row = run.row.union(row);
                    run.ink = run.ink.union(ink);
                    run.painted = run.painted.union(ink);
                    run.glyphs.1.end = glyph_index + 1;
                }
                _ => {
                    runs.extend(open.take());
                    open = Some(Run {
                        span,
                        row,
                        ink,
                        painted: ink,
                        baseline: placed.pos.y + glyph.pos.y,
                        glyphs: (row_index, glyph_index..glyph_index + 1),
                    });
                }
            }
        }
        let row_start = runs.len();
        runs.extend(open);
        if row_index + 1 < rows && !placed.ends_with_newline {
            hang_trailing_spaces(runs.get_mut(row_start..).unwrap_or_default(), placed);
        }
        if placed.ends_with_newline {
            char_at += 1;
        }
    }
    runs
}

/// Leaves out of `row_runs`' painted boxes the spaces at the end of the
/// soft-wrapped row `placed`.
fn hang_trailing_spaces(row_runs: &mut [Run], placed: &egui::epaint::text::PlacedRow) {
    for run in row_runs.iter_mut().rev() {
        let kept = placed
            .row
            .glyphs
            .get(run.glyphs.1.clone())
            .unwrap_or_default()
            .iter()
            .rfind(|glyph| !glyph.chr.is_whitespace());
        match kept {
            Some(last) => {
                run.painted = run.ink.with_max_x(placed.pos.x + last.max_x());
                return;
            }
            None => run.painted = run.ink.with_max_x(run.ink.min.x),
        }
    }
}

/// A section's underline: its stroke, and where it sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Underline {
    pub stroke: Stroke,
    pub at: UnderlineAt,
}

/// Where an underline sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum UnderlineAt {
    /// Where the text's font puts it: [`AUTO_OFFSET`] below the baseline,
    /// as CSS's `text-underline-offset: auto` reads it from the font.
    Auto,
    /// Its top this many points below the baseline, CSS's
    /// `text-underline-offset`, as thick as [`Auto`](Self::Auto)'s.
    Below(f32),
}

impl From<Stroke> for Underline {
    fn from(stroke: Stroke) -> Self {
        Self {
            stroke,
            at: UnderlineAt::Auto,
        }
    }
}

/// The bundled Geist's `post` table's underline position: its top 0.1em
/// below the baseline.
const AUTO_OFFSET: f32 = 0.1;

/// An underline's thickness for text of `size`: the bundled Geist's
/// `post` table's 0.05em, rounded to whole pixels and at least one, as a
/// browser draws it.
fn underline_thickness(size: f32, pixels_per_point: f32) -> f32 {
    let pixel = 1.0 / pixels_per_point;
    (0.05 * size / pixel).round().max(1.0) * pixel
}

/// The underlines of `galley`, which was laid out without them, its
/// sections underlined by `underlines`, at `pixels_per_point`: one line per
/// run, placed from the run's baseline, broken where `ink` crosses it as
/// CSS's `text-decoration-skip-ink: auto` breaks it, a line's thickness
/// clear of the ink either side. egui's own sits at the foot of the line
/// box, which leading lowers towards the next line.
pub(crate) fn underlines(
    galley: &Galley,
    underlines: &[Underline],
    ink: &Ink,
    anchor: Pos2,
    pixels_per_point: f32,
) -> Vec<([Pos2; 2], Stroke)> {
    let job = &galley.job;
    let chars = job.sections.iter().map(|section| {
        job.text
            .get(section.byte_range.start.0..section.byte_range.end.0)
            .map_or(0, |text| text.chars().count())
    });
    let mut lines: Vec<([Pos2; 2], Stroke)> = Vec::new();
    for run in runs_of(galley, chars) {
        let Some(&underline) = underlines
            .get(run.span)
            .filter(|underline| !underline.stroke.is_empty())
        else {
            continue;
        };
        let size = job
            .sections
            .get(run.span)
            .map_or(0.0, |section| section.format.font_id.size);
        let offset = match underline.at {
            UnderlineAt::Auto => AUTO_OFFSET * size,
            UnderlineAt::Below(offset) => offset,
        };
        let thickness = underline_thickness(size, pixels_per_point);
        let top =
            ((anchor.y + run.baseline + offset) * pixels_per_point).round() / pixels_per_point;
        let (y, stroke) = (
            top + thickness / 2.0,
            Stroke::new(thickness, underline.stroke.color),
        );
        let band = Rangef::new(top, top + thickness);
        let intercepts = ink.intercepts((galley, anchor, pixels_per_point), run.glyphs, band);
        let line = Rangef::new(anchor.x + run.ink.left(), anchor.x + run.ink.right());
        for piece in ink::skip(line, &intercepts, (thickness, 1.0 / pixels_per_point)) {
            let (left, right) = (piece.min, piece.max);
            match lines.last_mut() {
                Some(([_, end], last))
                    if *last == stroke && end.y == y && (end.x - left).abs() < 0.5 =>
                {
                    end.x = right;
                }
                _ => lines.push(([pos2(left, y), pos2(right, y)], stroke)),
            }
        }
    }
    lines
}

/// A fill behind one run of a span: its own [`Span::bg`], or the look's
/// inline-code tint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Background {
    pub rect: Rect,
    pub radius: egui::CornerRadius,
    pub fill: Color32,
}

/// The backgrounds of `runs`, whose spans are `marks`, drawn at `anchor`.
pub(crate) fn backgrounds(
    runs: &[Run],
    marks: &[Mark],
    rich: &RichTextLook,
    anchor: Pos2,
) -> Vec<Background> {
    runs.iter()
        .filter_map(|run| {
            let mark = marks.get(run.span)?;
            let (rect, radius, fill) = match (mark.font, mark.bg) {
                (SpanFont::Code, bg) => (
                    run.ink.expand2(egui::vec2(
                        rich.code.padding_x.into(),
                        rich.code.padding_y.into(),
                    )),
                    rich.code.radius.into(),
                    bg.unwrap_or(rich.code.fill),
                ),
                (SpanFont::Text | SpanFont::Monospace, bg) => {
                    let fill = bg.filter(|_| run.painted.width() > 0.0)?;
                    (run.painted, egui::CornerRadius::ZERO, fill)
                }
            };
            Some(Background {
                rect: rect.translate(anchor.to_vec2()),
                radius,
                fill,
            })
        })
        .collect()
}

/// The links of a drawn galley: each a stretch of consecutive spans with
/// one href, as one `<a>` may hold several styled spans.
pub(crate) struct DrawnLinks<'m> {
    marks: &'m [Mark],
    links: Vec<Link<'m>>,
}

/// One link of a galley.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Link<'m> {
    pub spans: std::ops::Range<usize>,
    pub href: &'m str,
}

impl<'m> DrawnLinks<'m> {
    /// The links of `marks`, or none if no span is a link.
    pub(crate) fn of(marks: &'m [Mark]) -> Option<Self> {
        let mut links: Vec<Link<'m>> = Vec::new();
        for (span, mark) in marks.iter().enumerate() {
            let Some(href) = mark.link.as_deref() else {
                continue;
            };
            match links.last_mut() {
                Some(last) if last.spans.end == span && last.href == href => last.spans.end += 1,
                _ => links.push(Link {
                    spans: span..span + 1,
                    href,
                }),
            }
        }
        (!links.is_empty()).then_some(Self { marks, links })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Link<'m>> {
        self.links.iter()
    }

    /// The index of the link under `pointer`, for the galley of `runs` drawn
    /// at `anchor`.
    pub(crate) fn at(&self, runs: &[Run], anchor: Pos2, pointer: Pos2) -> Option<usize> {
        let local = pos2(pointer.x - anchor.x, pointer.y - anchor.y);
        let span = runs.iter().find(|run| run.row.contains(local))?.span;
        self.links
            .iter()
            .position(|link| link.spans.contains(&span))
    }

    /// The font boxes of link `index`, drawn at `anchor`: one per row it
    /// is on, around all its spans there, as a browser outlines each line
    /// fragment of an inline element.
    pub(crate) fn boxes(&self, index: usize, runs: &[Run], anchor: Pos2) -> Vec<Rect> {
        let Some(link) = self.links.get(index) else {
            return Vec::new();
        };
        let mut boxes: Vec<(usize, Rect)> = Vec::new();
        for run in runs.iter().filter(|run| link.spans.contains(&run.span)) {
            let ink = run.ink.translate(anchor.to_vec2());
            match boxes.last_mut() {
                Some((row, rect)) if *row == run.glyphs.0 => *rect = rect.union(ink),
                _ => boxes.push((run.glyphs.0, ink)),
            }
        }
        boxes.into_iter().map(|(_, rect)| rect).collect()
    }

    /// The text of `link`, without the spans shown only on hover.
    pub(crate) fn text(&self, link: &Link<'_>, galley: &Galley) -> String {
        let mut chars = galley.text().chars();
        let mut text = String::new();
        for (span, mark) in self.marks.iter().enumerate().take(link.spans.end) {
            let taken = chars.by_ref().take(mark.chars);
            if link.spans.contains(&span) && mark.hidden.is_none() {
                text.extend(taken);
            } else {
                taken.for_each(drop);
            }
        }
        text
    }

    /// The underlines of the galley's sections, whose own are `strokes`,
    /// with the link `hovered` under the pointer: a prose link's underline
    /// takes its text's colour, and a quiet link gains one.
    pub(crate) fn underlines(
        &self,
        strokes: &[Stroke],
        galley: &Galley,
        hovered: Option<usize>,
    ) -> Vec<Underline> {
        let mut underlines: Vec<Underline> = strokes.iter().copied().map(Underline::from).collect();
        let Some(link) = hovered.and_then(|at| self.links.get(at)) else {
            return underlines;
        };
        for span in link.spans.clone() {
            let (Some(mark), Some(underline), Some(section)) = (
                self.marks.get(span),
                underlines.get_mut(span),
                galley.job.sections.get(span),
            ) else {
                continue;
            };
            let color = section.format.color;
            match (mark.look, mark.hidden) {
                (_, Some(_)) => {}
                (LinkLook::Prose, None) => underline.stroke.color = color,
                (LinkLook::Quiet { underline_offset }, None) => {
                    *underline = Underline {
                        stroke: Stroke::new(1.0, color),
                        at: UnderlineAt::Below(underline_offset),
                    };
                }
            }
        }
        underlines
    }

    /// The spans of link `hovered` shown only on hover, each with the
    /// colour to paint it in.
    pub(crate) fn shown(&self, hovered: Option<usize>) -> Vec<(usize, Color32)> {
        let Some(link) = hovered.and_then(|at| self.links.get(at)) else {
            return Vec::new();
        };
        link.spans
            .clone()
            .filter_map(|span| Some((span, self.marks.get(span)?.hidden?)))
            .collect()
    }
}

/// Paints span `span` of `galley`, drawn at `anchor` with transparent
/// glyphs there, in `color` on its first run.
pub(crate) fn paint_span(
    painter: &egui::Painter,
    (galley, runs, anchor): (&Galley, &[Run], Pos2),
    span: usize,
    color: Color32,
) {
    let job = &galley.job;
    let (Some(section), Some(run)) = (
        job.sections.get(span),
        runs.iter().find(|run| run.span == span),
    ) else {
        return;
    };
    let Some(text) = job
        .text
        .get(section.byte_range.start.0..section.byte_range.end.0)
    else {
        return;
    };
    let alone = painter.layout_no_wrap(text.to_owned(), section.format.font_id.clone(), color);
    let Some((row, glyph)) = alone
        .rows
        .first()
        .and_then(|row| Some((row, row.row.glyphs.first()?)))
    else {
        return;
    };
    let at = anchor
        + egui::vec2(
            run.ink.left() - row.pos.x - glyph.pos.x,
            run.baseline - row.pos.y - glyph.pos.y,
        );
    painter.galley(at, alone, color);
}

/// Follows `href`: the platform opens an external link, and the node's
/// `on_link` takes an internal one.
pub(crate) fn follow(ctx: &egui::Context, node: egui::Id, href: &str) {
    if is_external(href) {
        ctx.open_url(egui::OpenUrl {
            url: href.to_owned(),
            new_tab: ctx.input(|input| input.modifiers.any()),
        });
    } else {
        record_followed(ctx, node, href);
    }
}

/// Whether `href` names a URL scheme (`https:`, `mailto:`), as RFC 3986
/// spells one, rather than a place within the application.
pub(crate) fn is_external(href: &str) -> bool {
    let Some((scheme, _)) = href.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

#[derive(Clone, Default)]
struct Followed(String);

fn followed_id(node: egui::Id) -> egui::Id {
    node.with("eggshell-followed-link")
}

/// Leaves `href` for the node's `on_link` to take this pass.
pub(crate) fn record_followed(ctx: &egui::Context, node: egui::Id, href: &str) {
    ctx.data_mut(|data| data.insert_temp(followed_id(node), Followed(href.to_owned())));
}

/// The link the node's text followed this pass, if any.
pub(crate) fn take_followed(ctx: &egui::Context, node: egui::Id) -> Option<String> {
    ctx.data_mut(|data| data.remove_temp::<Followed>(followed_id(node)))
        .map(|followed| followed.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure::testing::{body_style, fonts_ready_context};
    use crate::text::TextCase;

    #[test]
    fn runs_follow_the_cased_text() {
        let ctx = fonts_ready_context();
        let style = TextStyle {
            case: TextCase::Upper,
            ..body_style()
        };
        let spans = Spans::from(vec![Span::new("ßß"), Span::new("x").code()]);
        let (job, marks) = spans.laid_out(
            &ctx,
            &style,
            &crate::theme::Shadcn::new(crate::theme::ShadcnStyle::Vega)
                .build(egui::Theme::Light)
                .rich,
        );
        assert_eq!(job.text, "SSSSX", "precondition: casing lengthens the text");
        let galley = ctx.fonts_mut(|fonts| fonts.layout_job(job));
        let runs = runs(&galley, &marks);
        assert_eq!(runs.len(), 2);
        let glyphs = &galley.rows[0].row.glyphs;
        assert_eq!(
            runs[0].row.max.x,
            glyphs[3].max_x(),
            "SSSS is the first span"
        );
        assert_eq!(runs[1].row.min.x, glyphs[4].pos.x, "X is the code span");
    }

    fn vega_rich() -> RichTextLook {
        crate::theme::Shadcn::new(crate::theme::ShadcnStyle::Vega)
            .build(egui::Theme::Light)
            .rich
    }

    /// How a test text meets its width.
    #[derive(Clone, Copy, PartialEq)]
    enum Overflow {
        Wrap,
        Truncate,
    }

    /// `spans` laid out `width` wide as `overflow` says, and the
    /// backgrounds drawn at the origin.
    fn laid_backgrounds(
        spans: &Spans,
        width: f32,
        overflow: Overflow,
    ) -> (std::sync::Arc<Galley>, Vec<Background>) {
        let ctx = fonts_ready_context();
        let rich = vega_rich();
        let (mut job, marks) = spans.laid_out(&ctx, &body_style(), &rich);
        job.wrap.max_width = width;
        if overflow == Overflow::Truncate {
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
        }
        let galley = ctx.fonts_mut(|fonts| fonts.layout_job(job));
        let backgrounds = backgrounds(&runs(&galley, &marks), &marks, &rich, Pos2::ZERO);
        (galley, backgrounds)
    }

    fn glyph_x(galley: &Galley, row: usize, glyph: usize) -> Rangef {
        let placed = &galley.rows[row];
        let glyph = &placed.row.glyphs[glyph];
        Rangef::new(placed.pos.x + glyph.pos.x, placed.pos.x + glyph.max_x())
    }

    #[test]
    fn a_background_spans_its_glyphs_in_the_middle_of_the_text() {
        let spans = Spans::from("Open ")
            .then(Span::new("rec").bg(Color32::YELLOW))
            .then("ent files");
        let (galley, backgrounds) = laid_backgrounds(&spans, f32::INFINITY, Overflow::Wrap);
        assert_eq!(galley.rows.len(), 1, "precondition: one row");
        let [bg] = backgrounds.as_slice() else {
            panic!("one background, got {backgrounds:?}");
        };
        assert_eq!(bg.fill, Color32::YELLOW);
        assert_eq!(bg.radius, egui::CornerRadius::ZERO);
        assert_eq!(bg.rect.left(), glyph_x(&galley, 0, 5).min, "from r");
        assert_eq!(bg.rect.right(), glyph_x(&galley, 0, 7).max, "to c");
        let glyph = &galley.rows[0].row.glyphs[5];
        assert_eq!(bg.rect.height(), glyph.font_height, "the font's box");
    }

    #[test]
    fn a_background_that_wraps_takes_one_rect_per_row() {
        let spans = Spans::from("aaaa ")
            .then(Span::new("bbbb cccc").bg(Color32::YELLOW))
            .then(" dddd");
        let (unwrapped, _) = laid_backgrounds(&spans, f32::INFINITY, Overflow::Wrap);
        let width = glyph_x(&unwrapped, 0, 10).max;
        let (galley, backgrounds) = laid_backgrounds(&spans, width, Overflow::Wrap);
        assert_eq!(
            galley.rows[0]
                .row
                .glyphs
                .iter()
                .map(|g| g.chr)
                .collect::<String>()
                .trim_end(),
            "aaaa bbbb",
            "precondition: the text wraps inside the span"
        );
        let [first, second] = backgrounds.as_slice() else {
            panic!("two backgrounds, got {backgrounds:?}");
        };
        assert_eq!(first.rect.left(), glyph_x(&galley, 0, 5).min);
        assert_eq!(
            first.rect.right(),
            glyph_x(&galley, 0, 8).max,
            "to the last b, not the space the row wraps at"
        );
        assert_eq!(second.rect.left(), glyph_x(&galley, 1, 0).min);
        assert_eq!(second.rect.right(), glyph_x(&galley, 1, 3).max);
        assert!(
            second.rect.top() >= first.rect.bottom() - 0.5,
            "{first:?} above {second:?}"
        );
    }

    #[test]
    fn truncation_cuts_a_background_with_its_text() {
        let spans = Spans::from("Open ")
            .then(Span::new("recent").bg(Color32::YELLOW))
            .then(" files");
        let (unwrapped, whole) = laid_backgrounds(&spans, f32::INFINITY, Overflow::Wrap);
        let width = glyph_x(&unwrapped, 0, 8).max;
        let (galley, backgrounds) = laid_backgrounds(&spans, width, Overflow::Truncate);
        assert!(galley.elided, "precondition: the text is truncated");
        let glyphs = &galley.rows[0].row.glyphs;
        let last = glyphs.len() - 1;
        assert_eq!(
            glyphs[last].chr, '…',
            "precondition: it ends in an ellipsis"
        );
        assert!(last > 5, "precondition: the cut falls inside the span");
        let [bg] = backgrounds.as_slice() else {
            panic!("one background, got {backgrounds:?}");
        };
        assert!(bg.rect.right() < whole[0].rect.right(), "cut short");
        assert_eq!(bg.rect.left(), glyph_x(&galley, 0, 5).min);
        assert_eq!(
            bg.rect.right(),
            glyph_x(&galley, 0, last - 1).max,
            "ends with the last glyph kept, short of the ellipsis"
        );
    }

    #[test]
    fn a_background_on_code_takes_the_place_of_its_tint() {
        let rich = vega_rich();
        let spans = Spans::from(vec![
            Span::new("a").code(),
            Span::new("b").code().bg(Color32::RED),
        ]);
        let (_, backgrounds) = laid_backgrounds(&spans, f32::INFINITY, Overflow::Wrap);
        let fills: Vec<_> = backgrounds.iter().map(|bg| bg.fill).collect();
        assert_eq!(fills, [rich.code.fill, Color32::RED]);
        assert_eq!(backgrounds[1].radius, rich.code.radius.into());
    }

    #[test]
    fn a_scheme_makes_a_link_external() {
        for href in ["https://example.com", "mailto:a@b.c", "git+ssh://host/repo"] {
            assert!(is_external(href), "{href}");
        }
        for href in [
            "#anchor",
            "guide/intro.md",
            "../up",
            "/root",
            "1:2",
            ":x",
            "",
        ] {
            assert!(!is_external(href), "{href}");
        }
    }
}
