//! The Markdown widget's code blocks (#255, #270) through the real path:
//! coloured from a document's highlights, plain without them, kept to their
//! lines and scrolled sideways, and copied by their button.

use eggshell_highlight::{Class, Highlights, key, pack};
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, PaintedText, Target};
use egui::{Color32, Rect, Role, Theme, vec2};
use egui_kittest::kittest::Queryable as _;

use eggshell_examples::common;

use crate::support;

/// A line far longer than the window is wide, and a short one.
const RUST: &str = "fn long() { let words = \"lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut labore et dolore magna aliqua\"; }\nlet end = 1;\n";
const LONG_LINE_END: &str = "aliqua\"; }";

fn source() -> String {
    format!(
        "```rust\n{RUST}```\n\n```text\nno highlights for this one\n```\n\n<div>an HTML block whose source runs on far past the edge of the window, lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor</div>\n"
    )
}

struct App {
    source: String,
    highlights: Highlights,
}

/// The highlights a build script would write for [`RUST`]: its first word a
/// keyword, the rest plain.
fn highlights() -> Highlights {
    let runs: &'static [u32] = Box::leak(Box::new([
        pack(2, Class::Keyword),
        pack(RUST.len() - 2, Class::Plain),
    ]));
    Highlights::new(Box::leak(Box::new([(key("rust", RUST), runs)])))
}

fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    b.div_id("Doc", tw().flex().flex_col().w_px(500.0), |s| {
        s.markdown("Md", &app.source)
            .highlights(&app.highlights)
            .add();
    });
}

fn driver() -> Driver<App> {
    let app = App {
        source: source(),
        highlights: highlights(),
    };
    let mut d = support::driver(
        vec2(700.0, 700.0),
        common::base_text(Theme::Light),
        app,
        view,
    )
    .theme(Theme::Light)
    .build();
    d.frames(4);
    d
}

const BLOCK: &str = r#"/"Md"/Block(0)"#;

fn block(index: usize) -> Target {
    Target::suffix(&format!(r#"/"Md"/Block({index})"#))
}

fn shown() -> &'static str {
    RUST.trim_end_matches('\n')
}

/// The colour the painted `text` gives the byte at `at`: its section's,
/// or the text's own where the section leaves it to the painter.
fn color_at(text: &PaintedText<'_>, at: usize) -> Color32 {
    let color = text
        .galley()
        .job
        .sections
        .iter()
        .find(|section| {
            section
                .byte_range
                .contains(&egui::epaint::text::ByteIndex(at))
        })
        .unwrap_or_else(|| panic!("no section holds byte {at}"))
        .format
        .color;
    if color == Color32::PLACEHOLDER {
        text.color()
    } else {
        color
    }
}

/// GitHub's keyword colour in the light theme and in the dark.
const KEYWORD_LIGHT: Color32 = Color32::from_rgb(0xcf, 0x22, 0x2e);
const KEYWORD_DARK: Color32 = Color32::from_rgb(0xff, 0x7b, 0x72);

#[test]
fn a_fence_the_highlights_hold_is_coloured_by_class() {
    let d = driver();
    let painted = d.painted();
    let code = painted.expect(shown());
    let keyword = KEYWORD_LIGHT;
    let plain = color_at(&code, 3);
    assert_ne!(keyword, plain, "precondition: a keyword stands out");
    assert_eq!(color_at(&code, 0), keyword, "`fn`");
    assert_eq!(
        plain,
        d.shell().style().tokens.foreground,
        "the rest is in the text's colour"
    );
}

#[test]
fn a_fence_they_do_not_hold_is_one_colour() {
    let d = driver();
    let painted = d.painted();
    let code = painted.expect("no highlights for this one");
    assert_eq!(code.galley().job.sections.len(), 1, "one run");
    assert_eq!(color_at(&code, 0), d.shell().style().tokens.foreground);
    assert_eq!(
        code.galley().job.sections[0].format.font_id.family,
        egui::FontFamily::Monospace
    );
}

#[test]
fn the_dark_theme_colours_from_its_own_palette() {
    let mut d = driver();
    assert_eq!(color_at(&d.painted().expect(shown()), 0), KEYWORD_LIGHT);
    d.set_theme(Theme::Dark);
    d.frames(4);
    let style = d.shell().style();
    assert_eq!(style.tokens.theme, Theme::Dark, "precondition: dark tokens");
    let painted = d.painted();
    assert_eq!(color_at(&painted.expect(shown()), 0), KEYWORD_DARK);
}

#[test]
fn a_long_line_scrolls_sideways_and_the_block_is_as_tall_as_its_lines() {
    let mut d = driver();
    let block = d.rect(Target::suffix(BLOCK));
    let code = d.painted().expect(shown()).rect();
    let rows = d.painted().expect(shown()).rows();
    assert_eq!(rows, 2, "one row per line: the long line does not wrap");
    assert!(
        code.width() > block.width(),
        "precondition: the line is longer than the block"
    );
    let (above, below) = (code.top() - block.top(), block.bottom() - code.bottom());
    assert!(
        above > 0.0 && (above - below).abs() < 0.5,
        "padding {above} above, {below} below"
    );

    let suffix = format!("{BLOCK}/Scroll");
    let scroll = d
        .frame()
        .nodes()
        .find(|node| node.path().ends_with(&suffix))
        .and_then(|node| node.id())
        .expect("the block's scroller");
    let end = |d: &Driver<App>| {
        let painted = d.painted();
        let code = painted.expect(shown());
        (
            code.part_rect(LONG_LINE_END).expect("on one row"),
            code.clip(),
        )
    };
    let (before, clip) = end(&d);
    assert!(
        before.right() > clip.right(),
        "precondition: the line's end is cut off"
    );
    d.wheel(block.center(), vec2(-5000.0, 0.0));
    d.frames(8);
    let offset = d.shell().viewport(scroll).expect("laid out").offset();
    assert!(offset.x > 0.0 && offset.y == 0.0, "scrolled {offset:?}");
    let (after, clip) = end(&d);
    assert!(
        clip.contains_rect(after),
        "the line's end {after:?} is in view in {clip:?}"
    );
    assert_eq!(
        d.rect(Target::suffix(BLOCK)),
        block,
        "scrolling keeps the block"
    );
}

#[test]
fn the_source_of_what_is_not_shown_keeps_to_one_line_too() {
    let d = driver();
    let painted = d.painted();
    let source = painted
        .texts()
        .find(|text| text.text().starts_with("<div>an HTML block"))
        .expect("the source is shown");
    assert_eq!(source.rows(), 1);
    let boxed: Rect = d.rect(block(2));
    assert!(
        source.rect().width() > boxed.width(),
        "precondition: longer than its box"
    );
    assert!(boxed.contains(source.rect().left_center()));
}

fn copied(d: &Driver<App>) -> Option<String> {
    d.harness()
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
}

#[test]
fn the_copy_button_copies_the_code_and_says_so_for_a_while() {
    let mut d = driver();
    let button = Target::suffix(&format!("{BLOCK}/Copy"));
    let named = |d: &Driver<App>, name: &str| {
        d.harness()
            .query_all_by_role_and_label(Role::Button, name)
            .count()
    };
    assert_eq!(named(&d, "Copy"), 2, "precondition: a button per fence");
    d.click(button);
    assert_eq!(copied(&d).as_deref(), Some(shown()));
    d.frames(2);
    assert_eq!((named(&d, "Copy"), named(&d, "Copied")), (1, 1));
    d.advance(std::time::Duration::from_secs(3));
    d.frames(2);
    assert_eq!((named(&d, "Copy"), named(&d, "Copied")), (2, 0));
}

#[test]
fn the_copy_button_shows_on_hover() {
    let mut d = driver();
    let button = Target::suffix(&format!("{BLOCK}/Copy"));
    let away = d.rect(block(1)).center();
    d.hover(away).frames(4);
    let hidden = d.rect(button.clone());
    let painted_at = |d: &Driver<App>| {
        support::shapes(d).into_iter().any(|shape| match shape {
            egui::epaint::Shape::Rect(rect) => {
                rect.rect == hidden && rect.fill == d.shell().style().tokens.background
            }
            _ => false,
        })
    };
    assert!(
        !painted_at(&d),
        "away from the block, the button is not shown"
    );
    d.hover(Target::suffix(BLOCK)).frames(4);
    assert!(painted_at(&d), "over the block, it is");
}

/// What a Copy command copies now: the selection, if there is one.
fn copy_selection(d: &mut Driver<App>) -> Option<String> {
    d.event(egui::Event::Copy);
    copied(d)
}

#[test]
fn a_drag_across_a_code_blocks_text_selects_it() {
    let mut d = driver();
    let line = {
        let painted = d.painted();
        painted
            .expect(shown())
            .part_rect("let end = 1;")
            .expect("on one row")
    };
    let block = d.rect(Target::suffix(BLOCK));
    assert!(
        block.contains_rect(line),
        "precondition: the line is in view in its block"
    );
    d.drag(
        line.left_center() + vec2(1.0, 0.0),
        line.right_center() - vec2(1.0, 0.0),
    );
    let selected = copy_selection(&mut d);
    assert!(
        selected
            .as_deref()
            .is_some_and(|text| text.contains("end = 1")),
        "selected {selected:?}"
    );
}

#[test]
fn the_copy_button_starts_no_selection() {
    let mut d = driver();
    let button = d.rect(Target::suffix(&format!("{BLOCK}/Copy")));
    let first_line = d
        .painted()
        .expect(shown())
        .part_rect("fn long()")
        .expect("on one row");
    assert!(
        button.top() < first_line.bottom() && first_line.top() < button.bottom(),
        "precondition: the button lies across the first line's row"
    );
    d.click(Target::suffix(&format!("{BLOCK}/Copy")));
    assert_eq!(copied(&d).as_deref(), Some(shown()));
    d.frames(2);
    assert_eq!(copy_selection(&mut d), None, "nothing is selected");
}
