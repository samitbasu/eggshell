//! A Markdown document built a block at a time, as the rows of a virtual
//! list: spaced as the whole document is, its headings found by block, and
//! its heading links passed to `on_link`.

use eggshell_ui::owned::markdown::{
    BlockHeading, Level, block_count, block_texts, headings_by_block,
};
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::{Builder, tw};
use egui::{Theme, vec2};

use eggshell_examples::common;

use crate::support::{self, press_and_release};

const SOURCE: &str = "# First\n\nLorem ipsum, [see the second](#second).\n\n\
## Second\n\n### Third\n\nDolor sit amet.\n\n- one\n- two\n\n> ## Quoted\n>\n> quoted text\n\n\
---\n\n## After the rule\n\n```\ncode\n```\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Whole,
    Blocks,
}

struct App {
    mode: Mode,
    rows: Vec<usize>,
    followed: Vec<String>,
}

impl App {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            rows: (0..block_count(SOURCE)).collect(),
            followed: Vec::new(),
        }
    }
}

fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    let page = tw().w_px(480.0).h_px(1400.0);
    match app.mode {
        Mode::Whole => {
            b.scroll("page", page).children(|s| {
                s.markdown("doc", SOURCE).add();
            });
        }
        Mode::Blocks => {
            b.virtual_list("page", page, &app.rows).items(|s, index| {
                s.markdown("doc", SOURCE)
                    .on_link(|app: &mut App, href: &str| app.followed.push(href.to_owned()))
                    .block(index);
            });
        }
    }
}

fn driver(mode: Mode) -> Driver<App> {
    let mut d = support::driver(
        vec2(600.0, 1500.0),
        common::base_text(Theme::Light),
        App::new(mode),
        view,
    )
    .build();
    d.frames(4);
    for _ in 0..10 {
        if !d.ctx().has_requested_repaint() {
            break;
        }
        d.frames(1);
    }
    d
}

fn heading_top(d: &Driver<App>, anchor: &str) -> f32 {
    d.rect(Target::suffix(&format!("/Heading({anchor:?})")))
        .min
        .y
}

#[test]
fn headings_are_found_with_the_top_level_block_they_are_in() {
    let found: Vec<(usize, Level, String)> = headings_by_block(SOURCE)
        .into_iter()
        .map(|BlockHeading { block, heading, .. }| (block, heading.level, heading.anchor))
        .collect();
    assert_eq!(
        found,
        vec![
            (0, Level::H1, "first".to_owned()),
            (2, Level::H2, "second".to_owned()),
            (3, Level::H3, "third".to_owned()),
            (6, Level::H2, "quoted".to_owned()),
            (8, Level::H2, "after-the-rule".to_owned()),
        ]
    );
    assert_eq!(block_count(SOURCE), 10);
}

#[test]
fn each_blocks_text_is_what_a_reader_reads_in_it() {
    assert_eq!(
        block_texts(SOURCE),
        [
            "First",
            "Lorem ipsum, see the second.",
            "Second",
            "Third",
            "Dolor sit amet.",
            "one two",
            "Quoted quoted text",
            "",
            "After the rule",
            "code",
        ]
    );
    assert_eq!(
        block_texts("| a | b |\n|---|---|\n| `c` | d |\n\n![alt text](x.png)\n\n<div>html</div>\n"),
        ["a b c d", "alt text", ""]
    );
}

#[test]
fn rows_of_blocks_are_spaced_as_the_whole_document() {
    let whole = driver(Mode::Whole);
    let blocks = driver(Mode::Blocks);
    let last = whole.rect(Target::suffix("/\"page\"")).max.y;
    assert!(
        heading_top(&whole, "after-the-rule") < last,
        "precondition: the whole document is in view"
    );
    for anchor in ["first", "second", "third", "quoted", "after-the-rule"] {
        let (at, want) = (heading_top(&blocks, anchor), heading_top(&whole, anchor));
        assert!(
            (at - want).abs() < 0.01,
            "{anchor}: {at} in rows, {want} whole"
        );
    }
}

#[test]
fn a_link_to_a_heading_goes_to_on_link() {
    let mut d = driver(Mode::Blocks);
    let link = d
        .painted()
        .expect("Lorem ipsum, see the second.")
        .part_rect("see the second")
        .expect("the part is on one row");
    press_and_release(&mut d, link.center());
    d.frames(2);
    assert_eq!(d.app().followed, ["#second"]);
}
