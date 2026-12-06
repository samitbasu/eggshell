//! The site through the real path: built, laid out, drawn and clicked.

use eggshell_examples::common;
use eggshell_ui::testing::{Driver, Target};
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
