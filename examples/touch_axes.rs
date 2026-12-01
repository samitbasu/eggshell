//! A tall page with a horizontal strip of cards in it, to try on a touch
//! screen: a swipe that starts on the strip goes the way the finger first
//! moves. Sideways it scrolls the strip; up or down it scrolls the page.
//!
//! The second strip holds a slider, which keeps any drag that starts on it.

use eggshell_examples::common;

use eggshell_ui::prelude::*;
use eggshell_ui::scroll::Axis;
use eggshell_ui::theme::Tokens;
use eggshell_ui::{Builder, Tw, tw};

type B<'b, 'f> = Builder<'b, 'f, State>;

const CARDS: u32 = 12;
const PARAGRAPHS: u32 = 12;
const CARD_HEIGHT: f32 = 120.0;

pub struct State {
    pub value: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Page,
    Strip(u32),
    Card(u32, u32),
}

fn card(t: &Tokens) -> Tw {
    tw().flex()
        .flex_col()
        .justify_center()
        .items_center()
        .gap(2.0)
        .w_px(160.0)
        .h_px(CARD_HEIGHT)
        .shrink_0()
        .rounded_md()
        .bg(t.muted)
        .text(t.foreground)
}

fn strip(b: &mut B<'_, '_>, state: &State, n: u32) {
    let t = common::tokens(b.ctx());
    b.scroll(Part::Strip(n), tw().w_full().h_px(CARD_HEIGHT + 16.0).shrink_0())
        .axis(Axis::X)
        .named(format!("Strip {}", n + 1))
        .children(|s| {
            s.div(tw().flex().gap(3.0).p(2.0).px(4.0), |s| {
                for i in 0..CARDS {
                    s.div_id(Part::Card(n, i), card(&t), |s| {
                        s.text(tw(), format!("Card {}", i + 1));
                        if n == 1 && i == 0 {
                            s.slider("slider", state.value, 0.0..=100.0)
                                .named("Slider")
                                .on_change(|state: &mut State, value| state.value = value);
                        }
                    });
                }
            });
        });
}

fn paragraphs(b: &mut B<'_, '_>) {
    let t = common::tokens(b.ctx());
    for _ in 0..PARAGRAPHS {
        b.text(
            tw().px(4.0).text(t.foreground),
            "Swipe up or down anywhere, the cards included, to scroll the page. \
             Swipe sideways on a strip to scroll its cards.",
        );
    }
}

/// ```html
/// <div class="size-full overflow-y-auto">
///   <div class="flex flex-col gap-4 py-4">
///     paragraphs, a strip of cards (overflow-x-auto), paragraphs, a strip, paragraphs
///   </div>
/// </div>
/// ```
pub fn view(b: &mut B<'_, '_>, state: &State) {
    let t = common::tokens(b.ctx());
    b.scroll(Part::Page, tw().size_full().text(t.foreground))
        .named("Page")
        .children(|s| {
            s.div(tw().flex().flex_col().gap(4.0).py(4.0), |s| {
                paragraphs(s);
                strip(s, state, 0);
                paragraphs(s);
                strip(s, state, 1);
                paragraphs(s);
            });
        });
}

fn main() -> eframe::Result {
    common::run_app("touch_axes", State { value: 50.0 }, view)
}
