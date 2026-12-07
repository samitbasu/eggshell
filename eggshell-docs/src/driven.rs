//! The site through the real path: built, laid out, drawn and clicked.

use eggshell_examples::common;
use eggshell_ui::testing::{After, Driver, Target};
use egui::{Theme, Vec2, vec2};

use crate::site::{Part, State, view};

fn driver(size: Vec2) -> Driver<State> {
    let mut d = Driver::new(State::new(), view)
        .size(size)
        .base_text(common::base_text(Theme::Light))
        .style(&common::shared_style())
        .build();
    d.frames(4);
    d
}

fn wide() -> Driver<State> {
    driver(vec2(1400.0, 900.0))
}

fn part(part: Part) -> Target {
    Target::suffix(&format!("/{part:?}"))
}

/// The id of the shown page's list.
fn list(d: &Driver<State>) -> egui::Id {
    let suffix = format!("/{:?}", Part::Page(d.app().current_index()));
    d.frame()
        .nodes()
        .find(|node| node.path().ends_with(&suffix))
        .and_then(|node| node.id())
        .expect("the page's list is laid out")
}

fn first_visible(d: &Driver<State>) -> Option<usize> {
    d.shell().first_visible_row(list(d))
}

/// Opens the page titled `title` from the outline.
fn open(d: &mut Driver<State>, title: &str) {
    d.click(Target::text(title));
    d.frames(4);
    assert_eq!(d.app().page().title, title);
}

#[test]
fn a_wide_window_shows_three_columns() {
    let d = wide();
    assert!(d.exists(part(Part::Outline)));
    assert!(d.exists(part(Part::Page(0))));
    assert!(d.exists(part(Part::Contents)));
    let outline = d.rect(part(Part::Outline));
    let page = d.rect(part(Part::Page(0)));
    let contents = d.rect(part(Part::Contents));
    assert!(outline.max.x <= page.min.x && page.max.x <= contents.min.x);
}

#[test]
fn narrower_windows_drop_the_side_columns() {
    let d = driver(vec2(1000.0, 800.0));
    assert!(d.exists(part(Part::Outline)));
    assert!(!d.exists(part(Part::Contents)));
    let d = driver(vec2(600.0, 800.0));
    assert!(!d.exists(part(Part::Outline)));
    assert!(!d.exists(part(Part::Contents)));
    assert!(d.exists(part(Part::Menu)));
    assert!(
        !d.exists(part(Part::Theme)),
        "the theme switch is in the menu"
    );
    let bar = d.rect(part(Part::Bar));
    assert!(
        d.rect(part(Part::Search)).max.x <= bar.max.x,
        "the bar fits"
    );
}

#[test]
fn in_one_column_the_menu_shows_the_outline_in_place_of_the_page() {
    let mut d = driver(vec2(600.0, 800.0));
    d.click(part(Part::Menu));
    d.frames(4);
    assert!(d.exists(part(Part::Outline)));
    assert!(d.exists(part(Part::Theme)));
    assert!(!d.exists(part(Part::Page(0))));
    d.click(part(Part::Entry(1)));
    d.frames(4);
    assert!(
        !d.exists(part(Part::Outline)),
        "choosing a page closes the menu"
    );
    assert!(d.exists(part(Part::Page(1))));
}

#[test]
fn an_outline_entry_opens_its_page() {
    let mut d = wide();
    let title = crate::content::pages().nth(1).expect("two pages").title;
    open(&mut d, title);
    assert!(d.exists(part(Part::Page(1))));
    assert!(!d.exists(part(Part::Page(0))));
}

#[test]
fn on_this_page_scrolls_to_a_heading_and_marks_it_current() {
    let mut d = wide();
    open(&mut d, "Placeholder: long page");
    let entry = 6;
    let block = d.app().contents_block(entry);
    assert!(block > 10, "precondition: the heading is far down the page");
    assert_eq!(d.app().current_entry(first_visible(&d)), 0);
    d.click(part(Part::Heading(entry)));
    d.frames(8);
    assert_eq!(first_visible(&d), Some(block));
    assert_eq!(d.app().current_entry(first_visible(&d)), entry);
}

#[test]
fn links_go_to_headings_and_other_pages() {
    let mut d = driver(vec2(1400.0, 400.0));
    open(&mut d, "Placeholder: links");
    let link = |d: &Driver<State>, text: &str| {
        d.painted()
            .texts()
            .find_map(|painted| painted.part_rect(text))
            .unwrap_or_else(|| panic!("no link {text:?}"))
    };
    let target = link(&d, "placeholder target").center();
    d.click(target);
    d.frames(8);
    let block = d.app().block_of("placeholder-target");
    assert_eq!(first_visible(&d), Some(block));

    open(&mut d, "Placeholder: links");
    assert_eq!(first_visible(&d), Some(0), "reopening a page shows its top");
    let target = link(&d, "level 3").center();
    d.click(target);
    d.frames(8);
    assert_eq!(d.app().page().title, "Placeholder: text and headings");
    let block = d.app().block_of("placeholder-heading-level-3");
    assert_eq!(first_visible(&d), Some(block));
}

/// A window tall enough for the whole highlighting page, in the light
/// theme, running `after` each action.
fn tall(after: After) -> Driver<State> {
    let mut d = Driver::new(State::new(), view)
        .size(vec2(1400.0, 2400.0))
        .theme(Theme::Light)
        .after(after)
        .base_text(common::base_text(Theme::Light))
        .style(&common::shared_style())
        .build();
    d.frames(4);
    d
}

/// The Rust fence of the highlighting page, as it is shown.
fn rust_fence() -> &'static str {
    let page = crate::content::pages()
        .find(|page| page.title == "Placeholder: highlighted code")
        .expect("the highlighting page");
    let start = page.source.find("```rust\n").expect("a Rust fence") + "```rust\n".len();
    let len = page.source[start..].find("```").expect("closed");
    page.source[start..start + len].trim_end_matches('\n')
}

/// The colour of the first `piece` of the painted `text`.
fn color_of(d: &Driver<State>, text: &str, piece: &str) -> egui::Color32 {
    let painted = d.painted();
    let shown = painted.expect(text);
    let at = text.find(piece).expect("the piece is in the text");
    let color = shown
        .galley()
        .job
        .sections
        .iter()
        .find(|section| {
            section
                .byte_range
                .contains(&egui::epaint::text::ByteIndex(at))
        })
        .expect("a section holds it")
        .format
        .color;
    if color == egui::Color32::PLACEHOLDER {
        shown.color()
    } else {
        color
    }
}

fn syntax(d: &Driver<State>, class: eggshell_ui::owned::markdown::Class) -> Option<egui::Color32> {
    let style = d.shell().style();
    style.markdown.syntax.color(class, &style.tokens)
}

#[test]
fn every_fence_of_a_known_language_was_highlighted_when_the_site_was_built() {
    use eggshell_highlight::language;
    let known = ["rust", "toml", "sh"];
    let mut seen = 0;
    for page in crate::content::pages() {
        for (info, text) in fences(page.source) {
            let highlighted = crate::content::HIGHLIGHTS.runs(&info, &text).is_some();
            assert_eq!(
                highlighted,
                known.contains(&language(&info)),
                "{info:?} on {}",
                page.slug
            );
            seen += usize::from(highlighted);
        }
    }
    assert!(seen >= 3, "precondition: a fence of each language");
}

/// The top-level fences of `markdown`, read as an author writes them: each
/// one's info string and text.
fn fences(markdown: &str) -> Vec<(String, String)> {
    let mut fences = Vec::new();
    let mut lines = markdown.lines();
    while let Some(line) = lines.next() {
        if let Some(info) = line.strip_prefix("```") {
            let text: String = lines
                .by_ref()
                .take_while(|line| *line != "```")
                .map(|line| format!("{line}\n"))
                .collect();
            fences.push((info.to_owned(), text));
        }
    }
    fences
}

#[test]
fn the_highlighting_page_colours_rust_and_leaves_python_plain() {
    use eggshell_ui::owned::markdown::Class;
    let mut d = tall(After::Settle);
    open(&mut d, "Placeholder: highlighted code");
    let code = rust_fence();
    let keyword = syntax(&d, Class::Keyword).expect("keywords are coloured");
    let foreground = d.shell().style().tokens.foreground;
    assert_ne!(keyword, foreground, "precondition");
    assert_eq!(color_of(&d, code, "struct"), keyword);
    assert_eq!(
        color_of(&d, code, "/// A counter"),
        syntax(&d, Class::Comment).expect("comments")
    );
    let python = "print(\"a language the highlighter does not know\")";
    assert_eq!(color_of(&d, python, "print"), foreground);
    assert_eq!(color_of(&d, python, "\"a language"), foreground);

    d.set_theme(Theme::Dark);
    d.frames(4);
    let dark = syntax(&d, Class::Keyword).expect("keywords are coloured");
    assert_ne!(dark, keyword, "the dark theme has its own");
    assert_eq!(color_of(&d, code, "struct"), dark);
}

#[test]
fn a_code_blocks_button_copies_its_text() {
    use egui::Role;
    let mut d = tall(After::Frames(0));
    open(&mut d, "Placeholder: highlighted code");
    let code = rust_fence();
    let block = d
        .frame()
        .nodes()
        .find(|node| node.path().ends_with("/Copy"))
        .map(|node| node.path().to_owned())
        .expect("a copy button");
    assert!(
        block.contains("Block(3)"),
        "precondition: the first is the Rust fence's, {block}"
    );
    d.click(Target::suffix(&block));
    let copied = d
        .harness()
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        });
    assert_eq!(copied.as_deref(), Some(code));
    d.frames(2);
    assert!(d.exists(Target::role(Role::Button, "Copied")));
}
