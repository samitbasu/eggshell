//! The site through the real path: built, laid out, drawn and clicked.

use std::cell::RefCell;
use std::rc::Rc;

use eggshell_examples::common;
use eggshell_ui::testing::{After, Driver, Focused, Target};
use egui::{Theme, Vec2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::address::{Address, Entry as Recorded, Inbox, Request, Stepping, Window};
use crate::route::{Route, Step};
use crate::site::{Part, State, view};

fn driver(size: Vec2) -> Driver<State> {
    let mut d = Driver::builder(State::new(), view)
        .size(size)
        .base_text(common::base_text(Theme::Light))
        .look(&common::shared_look())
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
fn every_heading_lands_at_the_top_or_the_page_scrolls_to_its_end() {
    let opened = || {
        let mut d = wide();
        open(&mut d, "Placeholder: long page");
        d
    };
    let entries = opened().app().contents_len();
    assert!(entries > 10, "precondition: a long page");
    for entry in 0..entries {
        let mut d = opened();
        d.click(part(Part::Heading(entry)));
        d.frames(8);
        let block = d.app().contents_block(entry);
        let view = d.shell().viewport(list(&d)).expect("the page is laid out");
        let end = view.content.height() - view.rect.height();
        let at_end = view.offset().y >= end - 1.0;
        let first = first_visible(&d);
        assert!(
            first == Some(block) || (at_end && first < Some(block)),
            "heading {entry} (block {block}): first visible {first:?}, offset {} of {end}",
            view.offset().y
        );
    }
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
    let mut d = Driver::builder(State::new(), view)
        .size(vec2(1400.0, 2400.0))
        .theme(Theme::Light)
        .after(after)
        .base_text(common::base_text(Theme::Light))
        .look(&common::shared_look())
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

/// GitHub's colours, which the site's code is in: keywords in the light
/// theme and the dark, and comments in the light.
const KEYWORD_LIGHT: egui::Color32 = egui::Color32::from_rgb(0xcf, 0x22, 0x2e);
const KEYWORD_DARK: egui::Color32 = egui::Color32::from_rgb(0xff, 0x7b, 0x72);
const COMMENT_LIGHT: egui::Color32 = egui::Color32::from_rgb(0x6e, 0x77, 0x81);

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
fn the_highlighting_page_colors_rust_and_leaves_python_plain() {
    let mut d = tall(After::Settle);
    open(&mut d, "Placeholder: highlighted code");
    let code = rust_fence();
    let foreground = d.shell().look().tokens.foreground;
    assert_eq!(color_of(&d, code, "struct"), KEYWORD_LIGHT);
    assert_eq!(color_of(&d, code, "/// A counter"), COMMENT_LIGHT);
    let python = "print(\"a language the highlighter does not know\")";
    assert_eq!(color_of(&d, python, "print"), foreground);
    assert_eq!(color_of(&d, python, "\"a language"), foreground);

    d.set_theme(Theme::Dark);
    d.frames(4);
    assert_eq!(color_of(&d, code, "struct"), KEYWORD_DARK);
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

fn search_shortcut() -> egui::KeyboardShortcut {
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::K)
}

fn search_dialog() -> Target {
    Target::role(egui::Role::Dialog, "Search documentation...")
}

/// The rows of the search dialog's list, by their names.
fn results(d: &Driver<State>) -> Vec<String> {
    d.harness()
        .query_all_by_role(egui::accesskit::Role::ListBoxOption)
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

/// Opens the search dialog with its shortcut and types `query` into it.
fn search(d: &mut Driver<State>, query: &str) {
    d.press(search_shortcut());
    d.frames(4);
    assert!(d.app().searching(), "precondition: the shortcut opened it");
    d.type_text(query);
    d.frames(4);
}

#[test]
fn the_shortcut_opens_the_search_dialog_listing_the_pages() {
    let mut d = wide();
    assert!(!d.exists(search_dialog()));
    d.press(search_shortcut());
    d.frames(4);
    assert!(d.exists(search_dialog()));
    let titles: Vec<String> = crate::content::pages()
        .map(|page| page.title.to_owned())
        .collect();
    assert_eq!(results(&d), titles, "with no query, every page");
}

#[test]
fn cmd_f_and_ctrl_f_open_it_too_and_keep_the_browsers_find_off() {
    let find = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::F);
    let mac_cmd = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    let ctrl = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    for held in [mac_cmd, ctrl] {
        let mut d = wide();
        assert!(!d.exists(search_dialog()));
        assert!(
            eggshell_ui::web::ClaimedChords::of(d.ctx()).claims(find),
            "the web build prevents the browser's find"
        );
        d.press(egui::KeyboardShortcut::new(held, egui::Key::F));
        d.frames(4);
        assert!(d.exists(search_dialog()), "{held:?}");
    }
}

/// shadcn's `rounded-lg` is the theme's `--radius`, not Tailwind's fixed
/// 0.5rem.
#[test]
fn the_search_buttons_corners_are_the_themes_large_radius() {
    for size in [vec2(1400.0, 900.0), vec2(1000.0, 800.0)] {
        let d = driver(size);
        let search = d
            .frame()
            .nodes()
            .find(|node| node.path().ends_with("/Search"))
            .expect("the bar's search button");
        let lg = d.shell().look().tokens.radius.lg();
        assert!(
            lg > 8.0,
            "precondition: the theme's radius is not Tailwind's 8"
        );
        assert_eq!(f32::from(search.paint().radius.nw), lg, "{size:?}");
        assert_eq!(f32::from(search.paint().radius.se), lg, "{size:?}");
    }
}

/// The bar's theme switch sits on the page, where its track is shadcn's
/// `bg-muted`.
#[test]
fn the_theme_switchs_track_is_muted_in_both_themes() {
    let mut d = wide();
    for theme in [Theme::Light, Theme::Dark] {
        d.set_theme(theme);
        d.frames(2);
        let tokens = d.shell().look().tokens.clone();
        assert_ne!(tokens.muted, tokens.input, "{theme:?}: precondition");
        let track = d
            .frame()
            .nodes()
            .find(|node| node.path().ends_with("/Theme"))
            .expect("the bar's theme switch");
        assert_eq!(track.paint().background, Some(tokens.muted), "{theme:?}");
    }
}

/// The reference's sidebar sections are collapsible `SidebarGroup`s, `p-2`
/// in the outline's `gap-2`: the next label sits 24px under the last entry,
/// as Chrome lays the reference out.
#[test]
fn the_next_section_header_sits_the_groups_padding_and_gap_under_the_last_entry() {
    let d = wide();
    let last = crate::content::SECTIONS[0].pages.len() - 1;
    assert!(
        d.exists(part(Part::Entry(last))),
        "precondition: the first section is open"
    );
    let entry = d.rect(part(Part::Entry(last)));
    let next = d.rect(part(Part::Section(1)));
    assert_eq!(next.min.y - entry.max.y, 24.0);
}

#[test]
fn cmd_k_and_cmd_f_close_the_open_dialog_and_give_the_focus_back() {
    let claims = |d: &Driver<State>, key| {
        eggshell_ui::web::ClaimedChords::of(d.ctx())
            .claims(egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key))
    };
    for key in [egui::Key::K, egui::Key::F] {
        let mut d = wide();
        d.focus(part(Part::Search));
        d.frames(2);
        let button = d.focused();
        assert!(
            matches!(&button, Some(Focused::Node(path)) if path.ends_with("/Search")),
            "precondition: the button has the focus: {button:?}"
        );
        d.click(part(Part::Search));
        d.frames(4);
        assert!(d.app().searching(), "precondition: the button opened it");
        d.type_text("sub");
        d.frames(4);
        assert!(
            claims(&d, egui::Key::K) && claims(&d, egui::Key::F),
            "the open dialog keeps the browser off both"
        );
        d.press(egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key));
        d.frames(8);
        assert!(!d.app().searching(), "{key:?}");
        assert!(!d.exists(search_dialog()), "{key:?}");
        assert_eq!(d.focused(), button, "{key:?}");
    }
}

#[test]
fn the_bars_search_button_opens_it_in_every_layout() {
    for size in [vec2(1400.0, 900.0), vec2(1000.0, 800.0), vec2(360.0, 700.0)] {
        let mut d = driver(size);
        let bar = d.rect(part(Part::Bar));
        let button = d.rect(part(Part::Search));
        assert!(
            bar.contains_rect(button),
            "{size:?}: the button fits the bar"
        );
        if size.x < 800.0 {
            assert!(
                d.exists(Target::role(egui::Role::Button, "Search documentation")),
                "in one column, an icon button named for what it does"
            );
        }
        d.click(part(Part::Search));
        d.frames(4);
        assert!(d.exists(search_dialog()), "{size:?}");
    }
}

#[test]
fn typing_filters_the_results_to_the_matching_headings_and_text() {
    let mut d = wide();
    search(&mut d, "subsection 9");
    assert_eq!(results(&d), ["Placeholder subsection 9.1"]);
    d.type_text("x");
    d.frames(4);
    assert_eq!(results(&d), Vec::<String>::new());
    assert!(
        d.painted().shows("No results found."),
        "shadcn's empty state"
    );
}

#[test]
fn text_is_found_and_grouped_under_its_page() {
    let mut d = wide();
    search(&mut d, "placeholder target");
    let shown = results(&d);
    assert_eq!(
        shown.first().map(String::as_str),
        Some("Placeholder target")
    );
    assert!(
        d.painted().shows("Placeholder: links"),
        "the page's title heads its group"
    );
    let mut d = wide();
    search(&mut d, "eiusmod");
    assert!(
        results(&d).iter().all(|row| row.contains("eiusmod")),
        "every row has the word: {:?}",
        results(&d)
    );
    assert!(!results(&d).is_empty());
}

#[test]
fn enter_goes_to_the_highlighted_results_page_and_heading() {
    let mut d = wide();
    search(&mut d, "subsection 9");
    assert_eq!(results(&d), ["Placeholder subsection 9.1"]);
    d.press(egui::Key::Enter);
    d.frames(8);
    assert!(!d.app().searching(), "a pick closes the dialog");
    assert!(!d.exists(search_dialog()));
    assert_eq!(d.app().page().title, "Placeholder: long page");
    let block = d.app().block_of("placeholder-subsection-91");
    assert!(
        block > 30,
        "precondition: the heading is near the page's end"
    );
    assert_eq!(first_visible(&d), Some(block));
}

#[test]
fn the_arrows_move_through_the_results() {
    let mut d = wide();
    search(&mut d, "subsection");
    let shown = results(&d);
    assert!(shown.len() > 2, "precondition: several results: {shown:?}");
    d.press(egui::Key::ArrowDown);
    d.press(egui::Key::Enter);
    d.frames(8);
    let block = d.app().block_of("placeholder-subsection-61");
    assert_eq!(shown[1], "Placeholder subsection 6.1");
    assert_eq!(first_visible(&d), Some(block));
}

#[test]
fn escape_closes_the_dialog_and_gives_the_focus_back() {
    let mut d = wide();
    d.focus(part(Part::Search));
    d.frames(2);
    let before = d.focused();
    assert!(
        matches!(&before, Some(Focused::Node(path)) if path.ends_with("/Search")),
        "precondition: the button has the focus: {before:?}"
    );
    search(&mut d, "sub");
    d.press(egui::Key::Escape);
    d.frames(8);
    assert!(!d.app().searching());
    assert!(!d.exists(search_dialog()));
    assert_eq!(d.focused(), before);
    d.press(search_shortcut());
    d.frames(4);
    assert_eq!(
        results(&d).len(),
        crate::content::pages().count(),
        "it opens afresh"
    );
}

/// An address bar that keeps what the site records, and leaves back and
/// forward to the browser, which the test plays by sending
/// [`Request::Popped`].
#[derive(Clone, Default)]
struct Browser {
    recorded: Rc<RefCell<Vec<(usize, String, Recorded)>>>,
}

impl Address for Browser {
    fn record(&self, index: usize, route: &Route, entry: Recorded) {
        self.recorded
            .borrow_mut()
            .push((index, route.href(), entry));
    }

    fn title(&self, _: &str) {}

    fn step(&self, _: Step) -> Stepping {
        Stepping::Browser
    }
}

impl Browser {
    fn last(&self) -> Option<(usize, String, Recorded)> {
        self.recorded.borrow().last().cloned()
    }
}

fn opened_at(hash: &str, address: Box<dyn Address>, inbox: Inbox) -> Driver<State> {
    let mut d = Driver::builder(State::opened(hash, address, inbox), view)
        .size(vec2(1400.0, 900.0))
        .base_text(common::base_text(Theme::Light))
        .look(&common::shared_look())
        .build();
    d.frames(8);
    d
}

fn native_at(hash: &str) -> Driver<State> {
    opened_at(hash, Box::new(Window), Inbox::default())
}

const LONG: &str = "Placeholder: long page";

fn page_index(title: &str) -> usize {
    crate::content::pages()
        .position(|page| page.title == title)
        .expect("a page of the site")
}

fn back() -> egui::KeyboardShortcut {
    egui::KeyboardShortcut::new(egui::Modifiers::ALT, egui::Key::ArrowLeft)
}

fn forward() -> egui::KeyboardShortcut {
    egui::KeyboardShortcut::new(egui::Modifiers::ALT, egui::Key::ArrowRight)
}

#[test]
fn a_deep_link_opens_its_page_with_the_heading_at_the_top() {
    for anchor in ["placeholder-section-6", "placeholder-subsection-121"] {
        let d = native_at(&format!("#/placeholder-b/long#{anchor}"));
        assert_eq!(d.app().page().title, LONG);
        let block = d.app().block_of(anchor);
        assert!(block > 10, "precondition: far down the page");
        let view = d.shell().viewport(list(&d)).expect("the page is laid out");
        let at_end = view.offset().y >= view.content.height() - view.rect.height() - 1.0;
        let first = first_visible(&d);
        assert!(
            first == Some(block) || (at_end && first < Some(block)),
            "{anchor}: block {block}, first visible {first:?}"
        );
    }
    let d = native_at("#/placeholder-b/long#placeholder-section-6");
    assert_eq!(
        first_visible(&d),
        Some(d.app().block_of("placeholder-section-6")),
        "a heading with room below it is at the top"
    );
}

#[test]
fn a_route_the_site_lacks_opens_the_first_page_at_its_top() {
    let first = crate::content::pages().next().expect("a page").title;
    for hash in ["", "#/nowhere/page", "#/placeholder-b/long#nowhere"] {
        let d = native_at(hash);
        let expected = if hash.contains("long") { LONG } else { first };
        assert_eq!(d.app().page().title, expected, "{hash:?}");
        assert_eq!(first_visible(&d), Some(0), "{hash:?}");
    }
}

#[test]
fn going_to_a_page_or_heading_records_a_new_entry_at_its_route() {
    let browser = Browser::default();
    let mut d = opened_at("", Box::new(browser.clone()), Inbox::default());
    assert_eq!(
        browser.last(),
        Some((0, Route::page(0).href(), Recorded::Current)),
        "the entry the site opened at"
    );

    open(&mut d, LONG);
    let long = page_index(LONG);
    assert_eq!(
        browser.last(),
        Some((1, "#/placeholder-b/long".to_owned(), Recorded::New))
    );
    assert_eq!(d.app().route(), &Route::page(long));

    let entry = 6;
    let block = d.app().contents_block(entry);
    d.click(part(Part::Heading(entry)));
    d.frames(8);
    let (index, href, how) = browser.last().expect("recorded");
    assert_eq!((index, how), (2, Recorded::New));
    assert!(
        href.starts_with("#/placeholder-b/long#placeholder-"),
        "On this page goes to the heading's route: {href}"
    );
    assert_eq!(first_visible(&d), Some(block));

    let before = browser.recorded.borrow().len();
    d.click(part(Part::Heading(entry)));
    d.frames(4);
    assert_eq!(
        browser.recorded.borrow().len(),
        before,
        "the route shown again is no new entry"
    );

    search(&mut d, "subsection 9");
    d.press(egui::Key::Enter);
    d.frames(8);
    assert_eq!(
        browser.last(),
        Some((
            3,
            "#/placeholder-b/long#placeholder-subsection-91".to_owned(),
            Recorded::New
        )),
        "a search result goes to its heading's route"
    );
}

#[test]
fn back_and_forward_return_to_the_page_and_row_left() {
    let mut d = wide();
    open(&mut d, LONG);
    let entry = 6;
    let block = d.app().contents_block(entry);
    d.click(part(Part::Heading(entry)));
    d.frames(8);
    assert_eq!(first_visible(&d), Some(block), "precondition: scrolled");
    let other = "Placeholder: links";
    open(&mut d, other);
    assert_eq!(first_visible(&d), Some(0));

    d.press(back());
    d.frames(8);
    assert_eq!(d.app().page().title, LONG);
    assert_eq!(first_visible(&d), Some(block), "back where the reader was");

    d.press(back());
    d.frames(8);
    assert_eq!(first_visible(&d), Some(0), "the visit before the heading's");

    d.press(forward());
    d.frames(8);
    assert_eq!(first_visible(&d), Some(block));
    d.press(egui::KeyboardShortcut::new(
        egui::Modifiers::COMMAND,
        egui::Key::CloseBracket,
    ));
    d.frames(8);
    assert_eq!(d.app().page().title, other, "Cmd+] as on macOS");
    d.press(egui::KeyboardShortcut::new(
        egui::Modifiers::COMMAND,
        egui::Key::OpenBracket,
    ));
    d.frames(8);
    assert_eq!(d.app().page().title, LONG, "Cmd+[ as on macOS");
}

/// Presses and releases the mouse button `button` over the page.
fn mouse(d: &mut Driver<State>, button: egui::PointerButton) {
    let pos = d.rect(part(Part::Page(d.app().current_index()))).center();
    for pressed in [true, false] {
        d.event(egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    d.frames(8);
}

#[test]
fn the_mouses_back_and_forward_buttons_move_through_the_history() {
    let mut d = wide();
    let first = d.app().page().title;
    open(&mut d, LONG);
    mouse(&mut d, egui::PointerButton::Extra1);
    assert_eq!(d.app().page().title, first);
    mouse(&mut d, egui::PointerButton::Extra2);
    assert_eq!(d.app().page().title, LONG);
}

#[test]
fn on_the_web_the_browser_moves_and_the_site_follows() {
    let browser = Browser::default();
    let inbox = Inbox::default();
    let mut d = opened_at("", Box::new(browser.clone()), inbox.clone());
    let first = d.app().page().title;
    open(&mut d, LONG);
    let entry = 6;
    let block = d.app().contents_block(entry);
    d.click(part(Part::Heading(entry)));
    d.frames(8);
    let heading = d.app().route().href();

    d.press(back());
    d.frames(8);
    assert_eq!(
        d.app().route().href(),
        heading,
        "the browser goes back, not the site"
    );

    let popped = |d: &mut Driver<State>, index, hash: &str| {
        inbox.borrow_mut().push(Request::Popped {
            index,
            hash: hash.to_owned(),
        });
        d.frames(8);
    };
    popped(&mut d, Some(1), "#/placeholder-b/long");
    assert_eq!(d.app().page().title, LONG);
    assert_eq!(first_visible(&d), Some(0));
    popped(&mut d, Some(2), &heading);
    assert_eq!(first_visible(&d), Some(block));
    popped(&mut d, Some(0), "");
    assert_eq!(d.app().page().title, first);

    popped(
        &mut d,
        Some(7),
        "#/placeholder-b/long#placeholder-section-6",
    );
    assert_eq!(d.app().history().at(), None, "an entry of an earlier load");
    assert_eq!(
        first_visible(&d),
        Some(d.app().block_of("placeholder-section-6")),
        "shown by its hash"
    );

    let before = browser.recorded.borrow().len();
    popped(&mut d, None, "#/placeholder-b/links");
    assert_eq!(d.app().page().title, "Placeholder: links");
    assert_eq!(
        browser.recorded.borrow().len(),
        before + 1,
        "an address the reader typed is marked as the site's"
    );
    let (index, href, how) = browser.last().expect("recorded");
    assert_eq!(
        (href.as_str(), how),
        ("#/placeholder-b/links", Recorded::Current)
    );
    assert_eq!(d.app().history().at(), Some(index));
}

#[test]
fn links_go_to_routes() {
    let mut d = driver(vec2(1400.0, 400.0));
    open(&mut d, "Placeholder: links");
    let links = page_index("Placeholder: links");
    let state = d.app();
    assert_eq!(
        state.link("#placeholder-target"),
        Some(Route::heading(links, "placeholder-target"))
    );
    assert_eq!(state.link("#nowhere"), None);
    assert_eq!(state.link("long.md"), Some(Route::page(page_index(LONG))));
    assert_eq!(
        state.link("#/placeholder-b/long#placeholder-section-6"),
        Some(Route::heading(page_index(LONG), "placeholder-section-6")),
        "a route, as a heading's own link gives it"
    );
    assert_eq!(state.link("https://example.com"), None);
}

#[test]
fn going_back_from_the_page_with_the_focus_gives_it_to_the_page_shown() {
    let mut d = wide();
    open(&mut d, LONG);
    d.focus(part(Part::Page(page_index(LONG))));
    d.frames(2);
    let focused = d.focused();
    assert!(
        matches!(&focused, Some(Focused::Node(path)) if path.ends_with(&format!("/{:?}", Part::Page(page_index(LONG))))),
        "precondition: the page has the focus: {focused:?}"
    );
    d.press(back());
    d.frames(8);
    let focused = d.focused();
    assert!(
        matches!(&focused, Some(Focused::Node(path)) if path.ends_with(&format!("/{:?}", Part::Page(0)))),
        "the page shown has it: {focused:?}"
    );
}

#[test]
fn the_outline_and_on_this_page_are_links_with_a_pointing_hand() {
    let mut d = wide();
    let title = crate::content::pages().nth(1).expect("two pages").title;
    let link = d
        .harness()
        .query_all_by_role(egui::accesskit::Role::Link)
        .find(|node| node.accesskit_node().label().as_deref() == Some(title))
        .expect("the outline's entry is a link");
    assert_eq!(
        link.accesskit_node().url(),
        Some(Route::page(1).href().as_str())
    );
    let overview = d
        .harness()
        .query_all_by_role(egui::accesskit::Role::Link)
        .find(|node| node.accesskit_node().label().as_deref() == Some("Overview"))
        .expect("On this page's entries are links");
    assert_eq!(
        overview.accesskit_node().url(),
        Some(Route::page(0).href().as_str())
    );

    for target in [part(Part::Entry(1)), part(Part::Heading(0))] {
        d.hover(target);
        d.frames(1);
        assert_eq!(
            d.harness().output().platform_output.cursor_icon,
            egui::CursorIcon::PointingHand
        );
    }
    d.hover(part(Part::Title));
    d.frames(1);
    assert_ne!(
        d.harness().output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand,
        "precondition: not everywhere"
    );
}

/// The links page, wide, with `text` in its body clicked: a reader
/// clicking into the page before reaching for Tab.
fn clicked_into_links_page(text: &str) -> Driver<State> {
    let mut d = Driver::builder(
        State::opened("#/placeholder-b/links", Box::new(Window), Inbox::default()),
        view,
    )
    .size(vec2(1400.0, 900.0))
    .base_text(common::base_text(Theme::Light))
    .look(&common::shared_look())
    .build();
    d.frames(4);
    let at = d
        .painted()
        .texts()
        .find_map(|painted| painted.part_rect(text))
        .unwrap_or_else(|| panic!("no text {text:?}"));
    d.click(at.left_center() + vec2(2.0, 0.0));
    d.frames(4);
    assert_eq!(d.focused(), None, "precondition: the click focused nothing");
    d
}

/// The list item of the links page whose link has the focus.
fn focused_item(d: &Driver<State>) -> Option<String> {
    match d.focused()? {
        Focused::Widget { within: Some(path) } => path
            .split('/')
            .find(|part| part.starts_with("Item("))
            .map(str::to_owned),
        _ => None,
    }
}

#[test]
fn tab_after_a_click_in_the_text_goes_to_the_next_link_there() {
    let mut d = clicked_into_links_page("Placeholder page for the link machinery.");
    d.press(egui::Key::Tab);
    d.frames(2);
    assert_eq!(
        focused_item(&d).as_deref(),
        Some("Item(0)"),
        "{:?}",
        d.focused()
    );
    d.press(egui::Key::Tab);
    d.frames(2);
    assert_eq!(
        focused_item(&d).as_deref(),
        Some("Item(1)"),
        "{:?}",
        d.focused()
    );
}

#[test]
fn tab_from_a_click_before_a_link_in_its_paragraph_goes_to_that_link() {
    let mut d = clicked_into_links_page("A link to another page");
    d.press(egui::Key::Tab);
    d.frames(2);
    assert_eq!(
        focused_item(&d).as_deref(),
        Some("Item(1)"),
        "{:?}",
        d.focused()
    );
}

#[test]
fn shift_tab_from_a_click_goes_to_the_link_before_it() {
    let mut d = clicked_into_links_page("A link to another page");
    d.press(egui::KeyboardShortcut::new(
        egui::Modifiers::SHIFT,
        egui::Key::Tab,
    ));
    d.frames(2);
    assert_eq!(
        focused_item(&d).as_deref(),
        Some("Item(0)"),
        "{:?}",
        d.focused()
    );
}

/// The unclipped rings painted in `color` around `part`'s box.
fn rings_around(
    d: &Driver<State>,
    part: Target,
    color: egui::Color32,
) -> Vec<egui::epaint::RectShape> {
    fn flatten<'a>(shape: &'a egui::Shape, all: &mut Vec<&'a egui::Shape>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| flatten(shape, all)),
            shape => all.push(shape),
        }
    }
    let around = d.rect(part);
    let mut rings = Vec::new();
    for clipped in &d.harness().output().shapes {
        let mut shapes = Vec::new();
        flatten(&clipped.shape, &mut shapes);
        rings.extend(shapes.into_iter().filter_map(|shape| {
            match shape {
                egui::Shape::Rect(rect)
                    if rect.stroke.color == color
                        && rect.stroke.width > 0.0
                        && rect.rect.expand(2.5).contains_rect(around)
                        && around.expand(2.5).contains_rect(rect.rect)
                        && clipped
                            .clip_rect
                            .contains_rect(rect.rect.expand(rect.stroke.width)) =>
                {
                    Some(rect.clone())
                }
                _ => None,
            }
        }));
    }
    rings
}

fn text_page(theme: Theme) -> Driver<State> {
    let mut d = Driver::builder(
        State::opened("#/placeholder-a/text", Box::new(Window), Inbox::default()),
        view,
    )
    .size(vec2(1400.0, 900.0))
    .theme(theme)
    .base_text(common::base_text(theme))
    .look(&common::shared_look())
    .build();
    d.frames(4);
    d
}

/// The outline's entries take shadcn's sidebar-menu-button ring.
#[test]
fn an_outline_entry_shows_the_sidebar_ring_when_focused() {
    for theme in [Theme::Light, Theme::Dark] {
        let mut d = text_page(theme);
        let ring = common::tokens(d.ctx()).ring;
        let target = part(Part::Entry(1));
        assert!(
            rings_around(&d, target.clone(), ring).is_empty(),
            "{theme:?}"
        );
        d.focus(target.clone());
        d.frames(3);
        let rings = rings_around(&d, target.clone(), ring);
        assert_eq!(rings.len(), 1, "{theme:?}");
        assert_eq!(
            rings[0].rect,
            d.rect(target),
            "round the entry's box, {theme:?}"
        );
        assert_eq!(rings[0].stroke.width, 2.0);
    }
}

/// "On this page" is shadcn's docs-toc: plain links whose focus is Chrome's
/// own ring, measured in Chrome at 2x: 2px of `ring/50` hugging the box,
/// over 2px of white 1px further out, corners of 1px and 2px; the box spans
/// the column, 0.8rem text on text-sm's leading, a level-3 entry inset 16px
/// inside it.
#[test]
fn an_on_this_page_entry_shows_chromes_focus_ring_round_its_box() {
    for theme in [Theme::Light, Theme::Dark] {
        let mut d = text_page(theme);
        let tokens = common::tokens(d.ctx());
        let inner = tokens.ring.gamma_multiply(0.5);
        let contents = d.rect(part(Part::Contents));
        let h2 = d.rect(part(Part::Heading(1)));
        let h3 = d.rect(part(Part::Heading(2)));
        assert!((h2.height() - 12.8 * 20.0 / 14.0).abs() < 0.01, "{h2:?}");
        assert_eq!(
            (h2.min.x, h2.max.x),
            (h3.min.x, h3.max.x),
            "both span the column"
        );
        assert_eq!(h2.min.x - contents.min.x, 16.0, "{h2:?} in {contents:?}");
        let text = d.painted().expect("Placeholder heading level 3").rect();
        assert_eq!(text.min.x - h3.min.x, 16.0, "level 3 inset inside its box");
        for at in [1, 2] {
            let target = part(Part::Heading(at));
            assert!(
                rings_around(&d, target.clone(), inner).is_empty(),
                "{theme:?}"
            );
            d.focus(target.clone());
            d.frames(3);
            let box_ = d.rect(target.clone());
            let ring = rings_around(&d, target.clone(), inner);
            let halo = rings_around(&d, target.clone(), egui::Color32::WHITE);
            assert_eq!(ring.len(), 1, "{at} {theme:?}");
            assert_eq!(halo.len(), 1, "{at} {theme:?}");
            // Painted rects are snapped to the pixel grid.
            let near = |a: egui::Rect, b: egui::Rect| {
                (a.min - b.min).length() < 0.75 && (a.max - b.max).length() < 0.75
            };
            assert!(
                near(ring[0].rect, box_),
                "{:?} round {box_:?}",
                ring[0].rect
            );
            assert!(
                near(halo[0].rect, box_.expand(1.0)),
                "{:?} round {box_:?}",
                halo[0].rect
            );
            assert_eq!((ring[0].stroke.width, halo[0].stroke.width), (2.0, 2.0));
            assert_eq!(ring[0].corner_radius, egui::CornerRadius::same(1));
            assert_eq!(halo[0].corner_radius, egui::CornerRadius::same(2));
        }
    }
}
