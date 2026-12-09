//! The site's layout: the bar, the outline, the page and "On this page".
//!
//! The page is a virtual list of the page's top-level Markdown blocks, so
//! a heading is a row: "On this page" scrolls to a heading's row, and the
//! current section is the last heading at or above the list's first
//! visible row.

use std::rc::Rc;

use eggshell_examples::common;
use eggshell_ui::overlay::Shown;
use eggshell_ui::owned::command::{Filtering, Items, Open, Pending};
use eggshell_ui::owned::markdown::{self, Level};
use eggshell_ui::prelude::*;
use eggshell_ui::theme::{size, variant};
use eggshell_ui::{Builder, Chord, Command, Commands, Icon, Scope, Shell, Tw, icons, tw};
use egui::{Align, Color32, Id, Key, Modifiers, Shadow};

use crate::content::{self, Page};
use crate::search::{self, Kind};

/// The widths from which the side columns show, and the columns' sizes:
/// Starlight's 50rem and 72rem, its 18.75rem sidebar, 45rem content and
/// 4rem bar.
const OUTLINE_FROM: f32 = 800.0;
const CONTENTS_FROM: f32 = 1152.0;
const SIDEBAR_WIDTH: f32 = 300.0;
const CONTENT_WIDTH: f32 = 720.0;
const BAR_HEIGHT: f32 = 64.0;

/// Which columns the site shows at its width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Columns {
    /// The page alone; the bar's menu button shows the outline in its place.
    One,
    /// The outline and the page.
    Two,
    /// The outline, the page and "On this page".
    Three,
}

impl Columns {
    pub fn for_width(width: f32) -> Self {
        if width >= CONTENTS_FROM {
            Self::Three
        } else if width >= OUTLINE_FROM {
            Self::Two
        } else {
            Self::One
        }
    }

    /// The page's padding either side, in tailwind units.
    fn page_padding(self) -> f32 {
        match self {
            Self::One => 4.0,
            Self::Two | Self::Three => 6.0,
        }
    }
}

/// The keys of the site's nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Site,
    Bar,
    Menu,
    Title,
    Search,
    SearchDialog,
    /// A page's group of results, by its index in outline order.
    Results(usize),
    Theme,
    Outline,
    Section(usize),
    /// A page's entry in the outline, by its index in outline order.
    Entry(usize),
    /// A page's virtual list, by its index in outline order.
    Page(usize),
    Doc,
    Contents,
    ContentsTitle,
    /// An entry of "On this page", by its index there.
    Heading(usize),
}

/// An entry of "On this page".
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    text: String,
    level: Level,
    /// The top-level block the heading is in: its row in the page's list.
    block: usize,
}

/// A page, with what the site derives from its Markdown once.
struct Loaded {
    page: &'static Page,
    /// The page's rows: the indices of its top-level blocks.
    rows: Vec<usize>,
    /// Every heading's anchor, and its row.
    anchors: Vec<(String, usize)>,
    /// "On this page": the top of the page, then the level 2 and 3
    /// headings, as Starlight lists them.
    contents: Vec<Entry>,
}

impl Loaded {
    fn new(page: &'static Page) -> Self {
        let headings = markdown::headings_by_block(page.source);
        let anchors = headings
            .iter()
            .map(|found| (found.heading.anchor.clone(), found.block))
            .collect();
        let top = Entry {
            text: "Overview".to_owned(),
            level: Level::H2,
            block: 0,
        };
        let contents = std::iter::once(top)
            .chain(
                headings
                    .into_iter()
                    .filter(|found| matches!(found.heading.level, Level::H2 | Level::H3))
                    .map(|found| Entry {
                        text: found.heading.text(),
                        level: found.heading.level,
                        block: found.block,
                    }),
            )
            .collect();
        Self {
            page,
            rows: (0..markdown::block_count(page.source)).collect(),
            anchors,
            contents,
        }
    }

    fn block_of(&self, anchor: &str) -> Option<usize> {
        self.anchors
            .iter()
            .find(|(known, _)| known == anchor)
            .map(|&(_, block)| block)
    }

    /// The index in `contents` of the current section: the last entry at or
    /// above `first`, the first visible row.
    fn current_entry(&self, first: Option<usize>) -> usize {
        let first = first.unwrap_or(0);
        self.contents
            .iter()
            .rposition(|entry| entry.block <= first)
            .unwrap_or(0)
    }
}

/// The site's state: the pages, which one is shown, and the outline's
/// folds.
pub struct State {
    pages: Vec<Loaded>,
    current: usize,
    sections: Vec<Shown>,
    /// Whether the outline is shown in place of the page, in one column.
    menu: Shown,
    /// The search dialog, while it is open.
    search: Option<Found>,
}

/// What the search dialog has found: the query, and the pages that match
/// it with their entries, as [`search::search`] gives them.
#[derive(Default)]
struct Found {
    query: String,
    pages: Vec<(usize, Vec<&'static search::Entry>)>,
}

impl Found {
    fn new(query: &str) -> Self {
        Self {
            query: query.to_owned(),
            pages: search::search(query),
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    /// The first page of the outline, every section open.
    pub fn new() -> Self {
        Self {
            pages: content::pages().map(Loaded::new).collect(),
            current: 0,
            sections: vec![Shown::Open; content::SECTIONS.len()],
            menu: Shown::Closed,
            search: None,
        }
    }

    fn open_search(&mut self) {
        self.search = Some(Found::default());
    }

    /// Whether the search dialog is open.
    pub fn searching(&self) -> bool {
        self.search.is_some()
    }

    /// The page shown.
    pub fn page(&self) -> &'static Page {
        self.pages[self.current].page
    }

    /// The page whose slug is `slug`, by its index in outline order.
    fn index_of(&self, slug: &str) -> Option<usize> {
        self.pages
            .iter()
            .position(|loaded| loaded.page.slug == slug)
    }

    /// Shows the page `index` from the row `block`, and closes the menu.
    fn open(&mut self, nav: &Nav, index: usize, block: usize) {
        self.current = index;
        self.menu = Shown::Closed;
        nav.shell
            .scroll_to_row(nav.lists[index], block, Some(Align::Min));
    }

    /// Follows a link of the page shown: `#anchor`, `page.md`,
    /// `../section/page.md#anchor`. A link to no page or heading the site
    /// has is ignored.
    fn follow(&mut self, nav: &Nav, href: &str) {
        let (path, anchor) = match href.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (href, None),
        };
        let target = if path.is_empty() {
            Some(self.current)
        } else {
            resolve(self.page().slug, path).and_then(|slug| self.index_of(&slug))
        };
        let Some(target) = target else {
            return;
        };
        let block = match anchor {
            Some(anchor) => match self.pages[target].block_of(anchor) {
                Some(block) => block,
                None => return,
            },
            None => 0,
        };
        self.open(nav, target, block);
    }
}

/// The slug a link `path` from the page `from` names: relative to `from`'s
/// directory, `.md` dropped.
fn resolve(from: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    let joined = parts.join("/");
    joined.strip_suffix(".md").map(str::to_owned)
}

/// What a handler needs to scroll a page: the shell, and each page's list.
#[derive(Clone)]
struct Nav {
    shell: Shell,
    lists: Rc<[Id]>,
}

/// The whole site, its columns chosen by the width it is given.
pub fn view<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State) {
    b.region(Part::Site, tw().size_full(), move |b, region| {
        site(b, state, Columns::for_width(region.size.x));
    });
}

const SEARCH: Chord = Chord::new(Modifiers::COMMAND, Key::K).expect("not reserved");
/// A browser's find is what people reach for, and it cannot find the
/// canvas's text.
const FIND: Chord = Chord::new(Modifiers::COMMAND, Key::F).expect("not reserved");

fn commands() -> Commands<State> {
    Commands::new().add(
        Part::Search,
        Command::new("Search documentation...", State::open_search)
            .shortcut(SEARCH)
            .alternate_shortcut(FIND),
    )
}

/// The search dialog's own: its shortcuts close it again, as shadcn's
/// toggle.
fn dialog_commands() -> Commands<State> {
    Commands::new().add(
        Part::SearchDialog,
        Command::new("Close search", |state: &mut State| state.search = None)
            .shortcut(SEARCH)
            .alternate_shortcut(FIND),
    )
}

fn site<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State, columns: Columns) {
    let tokens = common::tokens(b.ctx());
    b.commands(&commands(), state);
    let nav = Nav {
        shell: b.shell(),
        lists: (0..state.pages.len())
            .map(|index| b.id_of(Part::Page(index)))
            .collect(),
    };
    b.div(
        tw().flex().flex_col().size_full().bg(tokens.background),
        |b| {
            bar(b, state, columns);
            b.div(tw().flex().flex_row().grow().min_h_0(), |b| {
                let menu = columns == Columns::One && state.menu == Shown::Open;
                if columns != Columns::One || menu {
                    outline(b, state, &nav, columns);
                }
                if !menu {
                    page(b, state, &nav, columns);
                }
                if columns == Columns::Three {
                    contents(b, state, &nav);
                }
            });
        },
    );
    search_dialog(b, state, &nav);
}

/// In one column the theme switch moves into the menu, as Starlight's does.
///
/// ```html
/// <header class="flex items-center gap-4 h-16 px-6 border-b">
///   [Menu] <span class="font-semibold">eggshell</span> <div class="grow"></div> [Search] [System|Light|Dark]
/// </header>
/// ```
fn bar(b: &mut Builder<'_, '_, State>, state: &State, columns: Columns) {
    let tokens = common::tokens(b.ctx());
    let look = tw()
        .flex()
        .flex_row()
        .items_center()
        .gap(4.0)
        .h_px(BAR_HEIGHT)
        .shrink_0()
        .px(columns.page_padding())
        .border_b(1.0)
        .border_color(tokens.border);
    b.div_id(Part::Bar, look, |b| {
        if columns == Columns::One {
            let label = match state.menu {
                Shown::Open => "Close",
                Shown::Closed => "Menu",
            };
            b.button(Part::Menu, label)
                .variant(variant::OUTLINE)
                .on_click(|state: &mut State| {
                    state.menu = match state.menu {
                        Shown::Open => Shown::Closed,
                        Shown::Closed => Shown::Open,
                    };
                });
        }
        b.span(
            Part::Title,
            tw().text_size(18.0, 28.0).font_semibold(),
            "eggshell",
        );
        b.div(tw().grow(), |_| {});
        search_button(b, columns);
        if columns != Columns::One {
            common::theme_toggle(b, Part::Theme);
        }
    });
}

/// shadcn's docs search trigger, which says "Search documentation..."
/// from its `xl` width and "Search..." below; in one column, where
/// shadcn's has no room, a search icon.
///
/// ```html
/// <button class="h-8 w-40 xl:w-64 justify-start rounded-lg border-none bg-muted pl-3 shadow-none hover:bg-muted/50">Search...</button>
/// ```
fn search_button(b: &mut Builder<'_, '_, State>, columns: Columns) {
    let tokens = common::tokens(b.ctx());
    let (label, width) = match columns {
        Columns::One => {
            b.button(
                Part::Search,
                (Icon::new(icons::SEARCH), "Search documentation"),
            )
            .size(size::ICON)
            .variant(variant::GHOST)
            .on_click(State::open_search);
            return;
        }
        Columns::Two => ("Search...", 40.0),
        Columns::Three => ("Search documentation...", 64.0),
    };
    let look = tw()
        .h(8.0)
        .w(width)
        .shrink()
        .min_w_0()
        .justify_start()
        .rounded_px(tokens.radius.lg())
        .border(0.0)
        .bg(tokens.muted)
        .pl(3.0)
        .text(tokens.foreground)
        .font_normal()
        .shadow(Shadow::NONE)
        .hover(|p| p.bg(tokens.muted.gamma_multiply(0.5)));
    b.button(Part::Search, label)
        .variant(variant::OUTLINE)
        .classes(look)
        .on_click(State::open_search);
}

/// shadcn's docs search, a command dialog: with no query, the pages by
/// section; with one, the pages that match, each with its matching title,
/// headings and text.
///
/// ```html
/// <CommandDialog>
///   <CommandInput placeholder="Search documentation..." />
///   <CommandList>
///     <CommandEmpty>No results found.</CommandEmpty>
///     <CommandGroup heading="Page title"><CommandItem>Heading or text</CommandItem> …</CommandGroup> …
///   </CommandList>
///   <footer><kbd><CornerDownLeftIcon /></kbd> Go to Page</footer>
/// </CommandDialog>
/// ```
fn search_dialog<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State, nav: &Nav) {
    let tokens = common::tokens(b.ctx());
    let muted = tokens.muted_foreground;
    let nav = nav.clone();
    b.command_dialog(
        Part::SearchDialog,
        Open::from(state.searching()),
        |state: &mut State| state.search = None,
    )
    .placeholder("Search documentation...")
    .named("Search documentation...")
    .commands(dialog_commands(), state)
    .filtering(Filtering::App(Pending::Settled))
    .on_query(|state: &mut State, query| state.search = Some(Found::new(query)))
    .footer(move |s| {
        let look = tw()
            .flex()
            .flex_row()
            .items_center()
            .gap(2.0)
            .h(10.0)
            .px(4.0)
            .border_t(1.0)
            .border_color(tokens.border)
            .bg(tokens.muted)
            .text_size(12.0, 16.0)
            .font_medium()
            .text(tokens.muted_foreground);
        s.div(look, |s| {
            s.kbd_with(|b| b.glyph(tw().size(3.0), Icon::new(icons::CORNER_DOWN_LEFT)));
            s.text(tw(), "Go to Page");
        });
    })
    .items(|items| match &state.search {
        Some(found) if !found.query.trim().is_empty() => results(items, &nav, found),
        _ => pages(items, &nav, muted),
    });
}

/// Every page, under its section's heading.
fn pages(items: &mut Items<State>, nav: &Nav, muted: Color32) {
    let mut index = 0;
    for section in content::SECTIONS {
        items.group(section.title, |items| {
            for page in section.pages {
                let at = index;
                index += 1;
                let nav = nav.clone();
                items
                    .item(at, page.title)
                    .content(page_row(page.title, muted))
                    .on_pick(move |state: &mut State| state.open(&nav, at, 0));
            }
        });
    }
}

/// The pages `found`, each under its title.
fn results(items: &mut Items<State>, nav: &Nav, found: &Found) {
    for (page, entries) in &found.pages {
        let page = *page;
        let title = content::pages().nth(page).map_or("", |page| page.title);
        items.group(title, |items| {
            for entry in entries {
                let nav = nav.clone();
                let block = entry.block;
                let text = shown(entry, &found.query);
                items
                    .item((entry.kind, block, entry.anchor), entry.text)
                    .content(one_line(&text))
                    .on_pick(move |state: &mut State| state.open(&nav, page, block));
            }
        });
    }
}

/// What a result's row shows of `entry`: a text's words from a little
/// before the match.
fn shown(entry: &search::Entry, query: &str) -> String {
    match entry.kind {
        Kind::Text => search::snippet(entry.text, query).into_owned(),
        Kind::Page | Kind::Heading => entry.text.to_owned(),
    }
}

/// A page's row: an arrow, and its title.
fn page_row(title: &str, muted: Color32) -> impl Fn(&mut Scope<'_, '_, State>) + 'static {
    let text = one_line(title);
    move |s| {
        s.glyph(
            tw().size(4.0).shrink_0().text(muted),
            Icon::new(icons::ARROW_RIGHT),
        );
        text(s);
    }
}

/// A row's text, cut to one line: shadcn's `line-clamp-1`.
fn one_line(text: &str) -> impl Fn(&mut Scope<'_, '_, State>) + 'static {
    let text = text.to_owned();
    move |s| {
        s.div(tw().grow().min_w_0(), |s| {
            s.text(tw().line_clamp(1), text.clone());
        });
    }
}

/// ```html
/// <nav class="w-[300px] shrink-0 overflow-y-auto border-r p-4">
///   <section>Section title ▾ <div class="pb-0"><a aria-current="page">Page</a> <a>Page</a></div></section> …
/// </nav>
/// ```
fn outline<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State, nav: &Nav, columns: Columns) {
    let tokens = common::tokens(b.ctx());
    let width = match columns {
        Columns::One => tw().grow(),
        Columns::Two | Columns::Three => tw()
            .w_px(SIDEBAR_WIDTH)
            .shrink_0()
            .border_r(1.0)
            .border_color(tokens.border),
    };
    b.scroll(Part::Outline, width.h_full().p(4.0))
        .children(|s| {
            s.div(tw().flex().flex_col().gap(2.0), |b| {
                if columns == Columns::One {
                    common::theme_toggle(b, Part::Theme);
                }
                let mut index = 0;
                for (at, section) in content::SECTIONS.iter().enumerate() {
                    let first = index;
                    index += section.pages.len();
                    b.section(Part::Section(at), section.title, state.sections[at])
                        .on_change(move |state: &mut State, shown| state.sections[at] = shown)
                        .content(tw().pb(0.0))
                        .children(|b| {
                            b.div(tw().flex().flex_col().gap(0.5), |b| {
                                for (offset, page) in section.pages.iter().enumerate() {
                                    entry(b, state, nav, first + offset, page.title);
                                }
                            });
                        });
                }
            });
        });
}

/// A page's entry in the outline; the page shown is filled.
fn entry(b: &mut Builder<'_, '_, State>, state: &State, nav: &Nav, index: usize, title: &str) {
    let tokens = common::tokens(b.ctx());
    let look = tw()
        .px(2.0)
        .py(1.0)
        .rounded()
        .text_size(14.0, 20.0)
        .sense_click();
    let look = if state.current == index {
        look.bg(tokens.primary)
            .text(tokens.primary_foreground)
            .font_medium()
    } else {
        look.text(tokens.muted_foreground)
            .hover(|p| p.bg(tokens.accent).text(tokens.foreground))
    };
    let nav = nav.clone();
    b.span(Part::Entry(index), look, title.to_owned())
        .on_click(move |state: &mut State| state.open(&nav, index, 0));
}

/// ```html
/// <main class="grow overflow-y-auto">
///   <div class="flex justify-center px-6"><article class="w-full max-w-[720px]">block</article></div> …
/// </main>
/// ```
fn page<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State, nav: &Nav, columns: Columns) {
    let loaded = &state.pages[state.current];
    let last = loaded.rows.len().saturating_sub(1);
    let padding = columns.page_padding();
    let nav = nav.clone();
    b.virtual_list(
        Part::Page(state.current),
        tw().grow().h_full().min_w_0(),
        &loaded.rows,
    )
    .estimate_px(48.0)
    .items(move |s, block| {
        let mut row = tw().flex().flex_row().justify_center().w_full().px(padding);
        if block == 0 {
            row = row.pt(8.0);
        }
        if block == last {
            row = row.pb(16.0);
        }
        let nav = nav.clone();
        s.div(row, |b| {
            b.div(column(), |b| {
                b.markdown(Part::Doc, loaded.page.source)
                    .on_link(move |state: &mut State, href: &str| state.follow(&nav, href))
                    .highlights(&content::HIGHLIGHTS)
                    .block(block);
            });
        });
    });
}

fn column() -> Tw {
    tw().w_full().max_w_px(CONTENT_WIDTH).min_w_0()
}

/// ```html
/// <aside class="w-[300px] shrink-0 overflow-y-auto px-4 py-8">
///   <h2>On this page</h2> <a aria-current="true">Overview</a> <a>Heading</a> <a class="pl-4">Subheading</a> …
/// </aside>
/// ```
fn contents<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State, nav: &Nav) {
    let tokens = common::tokens(b.ctx());
    let loaded = &state.pages[state.current];
    let list = nav.lists[state.current];
    let current = loaded.current_entry(nav.shell.first_visible_row(list));
    b.scroll(
        Part::Contents,
        tw().w_px(SIDEBAR_WIDTH).shrink_0().h_full().px(4.0).py(8.0),
    )
    .children(|s| {
        s.div(tw().flex().flex_col().gap(2.0), |b| {
            b.span(
                Part::ContentsTitle,
                tw().text_size(14.0, 20.0).font_semibold(),
                "On this page",
            );
            for (at, heading) in loaded.contents.iter().enumerate() {
                let mut look = tw().text_size(14.0, 20.0).sense_click();
                if heading.level == Level::H3 {
                    look = look.pl(4.0);
                }
                look = if at == current {
                    look.text(tokens.primary).font_medium()
                } else {
                    look.text(tokens.muted_foreground)
                        .hover(|p| p.text(tokens.foreground))
                };
                let shell = nav.shell.clone();
                let block = heading.block;
                b.span(Part::Heading(at), look, heading.text.clone())
                    .on_click(move |_: &mut State| {
                        shell.scroll_to_row(list, block, Some(Align::Min));
                    });
            }
        });
    });
}

#[cfg(test)]
impl State {
    pub(crate) fn current_index(&self) -> usize {
        self.current
    }

    pub(crate) fn contents_len(&self) -> usize {
        self.pages[self.current].contents.len()
    }

    pub(crate) fn contents_block(&self, entry: usize) -> usize {
        self.pages[self.current].contents[entry].block
    }

    pub(crate) fn current_entry(&self, first: Option<usize>) -> usize {
        self.pages[self.current].current_entry(first)
    }

    pub(crate) fn block_of(&self, anchor: &str) -> usize {
        self.pages[self.current]
            .block_of(anchor)
            .expect("a heading of the page")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_resolve_against_the_pages_directory() {
        let from = "guide/start";
        assert_eq!(resolve(from, "next.md").as_deref(), Some("guide/next"));
        assert_eq!(resolve(from, "./next.md").as_deref(), Some("guide/next"));
        assert_eq!(
            resolve(from, "../api/scroll.md").as_deref(),
            Some("api/scroll")
        );
        assert_eq!(resolve(from, "../../up.md"), None);
        assert_eq!(resolve(from, "image.png"), None);
    }

    #[test]
    fn the_columns_follow_starlights_breakpoints() {
        assert_eq!(Columns::for_width(799.0), Columns::One);
        assert_eq!(Columns::for_width(800.0), Columns::Two);
        assert_eq!(Columns::for_width(1151.0), Columns::Two);
        assert_eq!(Columns::for_width(1152.0), Columns::Three);
    }

    #[test]
    fn every_outline_page_is_loaded_with_its_rows_and_contents() {
        let state = State::new();
        assert!(!state.pages.is_empty(), "precondition: the site has pages");
        for loaded in &state.pages {
            assert!(!loaded.rows.is_empty(), "{} has blocks", loaded.page.slug);
            assert_eq!(loaded.contents[0].block, 0, "Overview is the top");
            assert!(
                loaded
                    .contents
                    .windows(2)
                    .all(|pair| pair[0].block <= pair[1].block),
                "{}: contents in page order",
                loaded.page.slug
            );
        }
    }

    #[test]
    fn the_current_section_is_the_last_heading_at_or_above_the_first_row() {
        let loaded = Loaded {
            page: content::pages().next().expect("a page"),
            rows: (0..10).collect(),
            anchors: Vec::new(),
            contents: [0, 2, 5]
                .into_iter()
                .map(|block| Entry {
                    text: String::new(),
                    level: Level::H2,
                    block,
                })
                .collect(),
        };
        let current: Vec<usize> = [None, Some(0), Some(1), Some(2), Some(4), Some(5), Some(9)]
            .into_iter()
            .map(|first| loaded.current_entry(first))
            .collect();
        assert_eq!(current, [0, 0, 0, 1, 1, 2, 2]);
    }
}
