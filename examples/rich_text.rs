//! Rich inline text: paragraphs of styled spans, each one wrapping node,
//! with links, weights, italics, inline code and highlighted matches.

use eggshell_examples::common;

use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, FontStyle, Span, Spans, Weight, tw};

pub struct State {
    pub followed: Option<String>,
    /// The article's width, in points, which the slider sets.
    pub width: f32,
}

impl State {
    pub const WIDTHS: std::ops::RangeInclusive<f32> = 160.0..=640.0;
}

impl Default for State {
    fn default() -> Self {
        Self {
            followed: None,
            width: 392.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash)]
pub enum Part {
    Width,
    Article,
    Intro,
    Wrapping,
    Followed,
}

/// ```html
/// <main class="flex flex-col gap-4 p-6">
/// <div class="flex items-center gap-2 w-[320px]"><input type="range" min="160" max="640"> …</div>
/// <article class="flex flex-col gap-4" style="width: {width}px">
///   <p>Spans of <b>bold</b>, <strong class="font-medium">medium</strong>, <i>italic</i>
///      and <code>inline_code()</code> text, with an <a href="#links">internal link</a>
///      and an <a href="https://github.com/samitbasu/eggshell">external one</a>.</p>
///   <p>A longer paragraph … <code>a_long_function_name(with, arguments)</code> …</p>
///   <p class="truncate">A filter's <mark>match</mark> keeps its <mark>highlight …</mark> …</p>
///   <p class="text-muted-foreground">Followed: …</p>
/// </article>
/// </main>
/// ```
pub fn view(b: &mut Builder<'_, '_, State>, state: &State) {
    let muted = common::tokens(b.ctx()).muted_foreground;
    b.div(tw().flex().flex_col().gap(4.0).p(6.0), |b| {
        b.div(tw().flex().items_center().gap(2.0).w_px(320.0), |b| {
            let (min, max) = (*State::WIDTHS.start(), *State::WIDTHS.end());
            b.slider(
                Part::Width,
                f64::from(state.width),
                f64::from(min)..=f64::from(max),
            )
            .named("Width")
            .on_change(|state: &mut State, width| state.width = width as f32);
            b.text(
                tw().w_px(56.0).shrink_0().text_color(muted),
                format!("{:.0} pt", state.width),
            );
        });
        b.div_with_key(
            Part::Article,
            tw().flex().flex_col().gap(4.0).w_px(state.width),
            |b| {
                let intro = Spans::from(vec![
                    Span::new("Spans of "),
                    Span::new("bold").font_weight(Weight::Bold),
                    Span::new(", "),
                    Span::new("medium").font_weight(Weight::Medium),
                    Span::new(", "),
                    Span::new("italic").font_style(FontStyle::Italic),
                    Span::new(" and "),
                    Span::new("inline_code()").code(),
                    Span::new(" text, with an "),
                ])
                .link("internal link", "#links")
                .then(" and an ")
                .link("external one", "https://github.com/samitbasu/eggshell")
                .then(".");
                b.spans_with_key(Part::Intro, tw(), intro)
                    .on_link(|state: &mut State, href| state.followed = Some(href.to_owned()));
                let wrapping = Spans::from(vec![
                    Span::new(
                        "A longer paragraph wraps as one node: its spans flow across rows, and ",
                    ),
                    Span::new("a_long_function_name(with, arguments)").code(),
                    Span::new(" keeps its tint on every row it reaches, while "),
                ])
                .link("a link that wraps", "#wrapped")
                .then(" stays one link.");
                b.spans_with_key(Part::Wrapping, tw(), wrapping)
                    .on_link(|state: &mut State, href| state.followed = Some(href.to_owned()));
                // A browser's `<mark>`, see-through so it reads in both modes.
                let mark = egui::Color32::from_rgba_unmultiplied(250, 204, 21, 102);
                let highlight = Spans::from("A filter's ")
                    .then(Span::new("match").bg(mark))
                    .then(" keeps its ")
                    .then(Span::new("highlight in a line that truncates as one text").bg(mark))
                    .then(", the highlight cut with it.");
                b.spans(tw().truncate(), highlight);
                let followed = state.followed.as_deref().unwrap_or("nothing yet");
                b.text_with_key(
                    Part::Followed,
                    tw().text_color(muted),
                    format!("Followed: {followed}"),
                );
            },
        );
    });
}

#[allow(dead_code, reason = "the snapshot tests include this file for `view`")]
fn main() -> eframe::Result {
    common::run("rich_text", State::default(), view)
}
