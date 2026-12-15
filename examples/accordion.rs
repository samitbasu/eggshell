//! An accordion: three sections, one open at a time, over a list.
//!
//! Click a header, or focus it and press Enter or Space, to open its section
//! and close the open one; the chevron turns with the section. The sections
//! open and close by their height over 200 ms, ease-out, and the list below
//! moves with them: layout is what animates, so nothing is scaled and no text
//! stretches. Toggle a section while it moves and it turns round from where it
//! is.
//!
//! F12 toggles the layout debug overlay and its frame-timing readout.

use eggshell_examples::common;

use eggshell_ui::owned::accordion::Single;
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, tw};

#[derive(Clone, Copy, Debug, Hash)]
pub enum Part {
    Page,
    Accordion,
    List,
    Row(usize),
}

pub const SECTIONS: [(&str, &str); 3] = [
    (
        "Is it accessible?",
        "Yes. Every box is a real node, so the accessibility tree is the layout tree.",
    ),
    (
        "Is it animated?",
        "Yes. A section is as tall as its content wants times how far it has opened, so what follows it moves with it.",
    ),
    (
        "Does it stretch the text?",
        "No. The content keeps its own size and is clipped, so text never reflows while a section moves.",
    ),
];

pub const ROWS: usize = 4;

#[derive(Default)]
pub struct State {
    pub open: Option<usize>,
}

impl State {
    pub fn toggle(&mut self, section: usize) {
        self.open = if self.open == Some(section) {
            None
        } else {
            Some(section)
        };
    }
}

/// ```html
/// <div class="flex w-[360px] flex-col gap-4 p-4">
///   <Accordion type="single" collapsible> <!-- shadcn's -->
///     <AccordionItem> <AccordionTrigger>Title</AccordionTrigger> <AccordionContent>Body</AccordionContent> </AccordionItem>
///   </Accordion>
///   <div class="flex flex-col gap-1"> <div>Row 1</div> … </div>
/// </div>
/// ```
pub fn view<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State) {
    b.div_with_key(
        Part::Page,
        tw().flex().flex_col().gap(4.0).w_px(360.0).p(4.0),
        |s| {
            s.accordion(Part::Accordion, Single::collapsible(state.open))
                .on_change(|state: &mut State, open| state.open = open)
                .items(|items| {
                    for (index, (title, body)) in SECTIONS.into_iter().enumerate() {
                        items.item(index, title).children(|s| s.text(tw(), body));
                    }
                });
            s.div_with_key(Part::List, tw().flex().flex_col().gap(1.0), |s| {
                for row in 0..ROWS {
                    s.div_with_key(Part::Row(row), tw().px(2.0).py(1.0), |s| {
                        s.text(tw(), format!("Row {}", row + 1));
                    });
                }
            });
        },
    );
}

fn main() -> eframe::Result {
    common::run_app("accordion", State::default(), view)
}
