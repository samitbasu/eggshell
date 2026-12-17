//! The site's layout: the bar, the outline, the page and "On this page".
//!
//! The page is a virtual list of the page's top-level Markdown blocks, so
//! a heading is a row: "On this page" scrolls to a heading's row, and the
//! current section is the last heading at or above the list's first
//! visible row.

use std::rc::Rc;

use eggshell_examples::common;
use eggshell_ui::Align;
use eggshell_ui::overlay::Shown;
use eggshell_ui::owned::button::variant;
use eggshell_ui::owned::command::{Filtering, Items, Pending};
use eggshell_ui::owned::markdown::{self, Level};
use eggshell_ui::prelude::*;
use eggshell_ui::theme::size;
use eggshell_ui::vlist::RowHeight;
use eggshell_ui::{
    Builder, Chord, Command, Commands, Current, Icon, NodeHandle, NodeUi as _, Shell, Tw, icons, tw,
};
use egui::{Color32, Id, Key, Modifiers, PointerButton, Shadow};

use crate::address::{Address, Entry as Recorded, Inbox, Request, Stepping, Window};
use crate::content::{self, Page};
use crate::route::{History, Route, Step, Visit};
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
    /// The box round an "On this page" entry that draws the outer band of
    /// its focus ring.
    HeadingFocus(usize),
    Back,
    Forward,
}

/// An entry of "On this page".
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    text: String,
    level: Level,
    /// The heading's anchor; `None` for the top of the page.
    anchor: Option<String>,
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
            anchor: None,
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
                        anchor: Some(found.heading.anchor.clone()),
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

/// The site's state: the pages, the route shown and the history, and the
/// outline's folds.
pub struct State {
    pages: Vec<Loaded>,
    route: Route,
    history: History,
    address: Box<dyn Address>,
    inbox: Inbox,
    sections: Vec<Shown>,
    /// Whether the outline is shown in place of the page, in one column.
    menu: Shown,
    /// The search dialog, while it is open.
    search: Option<Found>,
    /// The page whose list takes the focus when it is next drawn.
    focus: Option<usize>,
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
    /// The first page of the outline in a native window, every section
    /// open.
    pub fn new() -> Self {
        Self::opened("", Box::new(Window), Inbox::default())
    }

    /// The route of the location hash `hash` (the first page for one the
    /// site has not), scrolled to its heading once it is drawn, shown in
    /// `address`, which sends its requests to `inbox`.
    pub fn opened(hash: &str, address: Box<dyn Address>, inbox: Inbox) -> Self {
        let pages: Vec<Loaded> = content::pages().map(Loaded::new).collect();
        let route = Route::parse_or_first(hash);
        let visit = Visit {
            row: row_of(&pages, &route),
            route: route.clone(),
        };
        address.record(0, &route, Recorded::Current);
        address.title(pages[route.page].page.title);
        inbox.borrow_mut().push(Request::Show(visit.clone()));
        Self {
            pages,
            route,
            history: History::new(visit),
            address,
            inbox,
            sections: vec![Shown::Open; content::SECTIONS.len()],
            menu: Shown::Closed,
            search: None,
            focus: None,
        }
    }

    /// The route shown.
    pub fn route(&self) -> &Route {
        &self.route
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
        self.pages[self.route.page].page
    }

    /// The page whose slug is `slug`, by its index in outline order.
    fn index_of(&self, slug: &str) -> Option<usize> {
        self.pages
            .iter()
            .position(|loaded| loaded.page.slug == slug)
    }

    /// Goes to `route`, its heading at the top.
    pub(crate) fn navigate(&mut self, nav: &Nav, route: Route) {
        let row = row_of(&self.pages, &route);
        self.go(nav, route, row);
    }

    /// Goes to `route` with the row `row` at the top: a new entry of the
    /// history, unless it is the route shown.
    fn go(&mut self, nav: &Nav, route: Route, row: usize) {
        self.note(nav);
        let visit = Visit { route, row };
        if visit.route == self.route {
            self.history.note(row);
        } else {
            let index = self.history.push(visit.clone());
            self.address.record(index, &visit.route, Recorded::New);
        }
        self.show(nav, &visit);
    }

    /// Notes the row the reader is at, for a return to it.
    fn note(&mut self, nav: &Nav) {
        if let Some(row) = nav.shell.first_visible_row(nav.lists[self.route.page]) {
            self.history.note(row);
        }
    }

    /// Shows `visit`, and closes the menu. The focus moves to a new page
    /// from the page it leaves, whose controls are gone.
    fn show(&mut self, nav: &Nav, visit: &Visit) {
        let page = visit.route.page;
        if page != self.route.page && nav.shell.focus_within(nav.lists[self.route.page]) {
            self.focus = Some(page);
        }
        self.route = visit.route.clone();
        self.menu = Shown::Closed;
        self.address.title(self.pages[page].page.title);
        nav.shell
            .scroll_to_row(nav.lists[page], visit.row, Some(Align::Start));
    }

    fn step(&mut self, nav: &Nav, step: Step) {
        if self.address.step(step) == Stepping::Here {
            self.note(nav);
            if let Some(visit) = self.history.step(step).cloned() {
                self.show(nav, &visit);
            }
        }
    }

    /// The browser has gone to its entry `index` at `hash`.
    fn popped(&mut self, nav: &Nav, index: Option<usize>, hash: &str) {
        let route = Route::parse_or_first(hash);
        self.note(nav);
        let known = index.and_then(|index| self.history.arrive(index, &route).cloned());
        let visit = known.unwrap_or_else(|| Visit {
            row: row_of(&self.pages, &route),
            route,
        });
        if index.is_none() {
            let index = self.history.push(visit.clone());
            self.address.record(index, &visit.route, Recorded::Current);
        }
        self.show(nav, &visit);
    }

    /// Acts on the requests made since the last frame.
    fn receive(&mut self, nav: &Nav) {
        let requests = std::mem::take(&mut *self.inbox.borrow_mut());
        for request in requests {
            match request {
                Request::Show(visit) => self.show(nav, &visit),
                Request::Step(step) => self.step(nav, step),
                Request::Popped { index, hash } => self.popped(nav, index, &hash),
            }
        }
    }

    fn request(&mut self, shell: &Shell, request: Request) {
        self.inbox.borrow_mut().push(request);
        shell.ctx().request_repaint();
    }

    /// Follows a link of the page shown: `#anchor`, `page.md`,
    /// `../section/page.md#anchor`, or a route, `#/section/page#anchor`. A
    /// link to no page or heading the site has is ignored.
    pub(crate) fn follow(&mut self, nav: &Nav, href: &str) {
        if let Some(route) = self.link(href) {
            self.navigate(nav, route);
        }
    }

    /// The route a link of the page shown goes to.
    pub(crate) fn link(&self, href: &str) -> Option<Route> {
        if href.starts_with("#/") {
            return Route::parse(href);
        }
        let (path, anchor) = match href.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (href, None),
        };
        let page = if path.is_empty() {
            self.route.page
        } else {
            resolve(self.page().slug, path).and_then(|slug| self.index_of(&slug))?
        };
        match anchor {
            Some(anchor) => {
                self.pages[page].block_of(anchor)?;
                Some(Route::heading(page, anchor))
            }
            None => Some(Route::page(page)),
        }
    }
}

/// The row of `route`'s heading, the top for none or one its page lacks.
fn row_of(pages: &[Loaded], route: &Route) -> usize {
    route
        .anchor
        .as_deref()
        .and_then(|anchor| pages[route.page].block_of(anchor))
        .unwrap_or(0)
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
pub(crate) struct Nav {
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

/// Back and forward as browsers take them: Alt+Left and Right on Windows
/// and Linux, Cmd+[ and ] on macOS.
const BACK: Chord = Chord::new(Modifiers::ALT, Key::ArrowLeft).expect("not reserved");
const BACK_MAC: Chord = Chord::new(Modifiers::COMMAND, Key::OpenBracket).expect("not reserved");
const FORWARD: Chord = Chord::new(Modifiers::ALT, Key::ArrowRight).expect("not reserved");
const FORWARD_MAC: Chord = Chord::new(Modifiers::COMMAND, Key::CloseBracket).expect("not reserved");

fn commands() -> Commands<State> {
    Commands::new()
        .add(
            Part::Search,
            Command::new("Search documentation...", State::open_search)
                .shortcut(SEARCH)
                .alternate_shortcut(FIND),
        )
        .add(
            Part::Back,
            Command::with_shell("Back", |state: &mut State, shell| {
                state.request(shell, Request::Step(Step::Back));
            })
            .shortcut(BACK)
            .alternate_shortcut(BACK_MAC),
        )
        .add(
            Part::Forward,
            Command::with_shell("Forward", |state: &mut State, shell| {
                state.request(shell, Request::Step(Step::Forward));
            })
            .shortcut(FORWARD)
            .alternate_shortcut(FORWARD_MAC),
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
            bar(b, state, columns).draw({
                let nav = nav.clone();
                move |state: &mut State, ui| {
                    let (back, forward) = ui.input(|input| {
                        (
                            input.pointer.button_released(PointerButton::Extra1),
                            input.pointer.button_released(PointerButton::Extra2),
                        )
                    });
                    if back {
                        state.step(&nav, Step::Back);
                    }
                    if forward {
                        state.step(&nav, Step::Forward);
                    }
                    state.receive(&nav);
                }
            });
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
/// The mouse's back and forward buttons, and the requests made outside a
/// frame, are taken as the bar draws.
fn bar<'s, 'f>(
    b: &'s mut Builder<'_, 'f, State>,
    state: &State,
    columns: Columns,
) -> NodeHandle<'s, 'f, State> {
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
    b.div_with_key(Part::Bar, look, |b| {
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
        b.text_with_key(Part::Title, tw().text_lg().font_semibold(), "eggshell");
        b.div(tw().grow(), |_| {});
        search_button(b, columns);
        if columns != Columns::One {
            common::theme_toggle(b, Part::Theme);
        }
    })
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
                eggshell_ui::owned::button::Face::icon(
                    Icon::new(icons::SEARCH),
                    "Search documentation",
                ),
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
        .text_color(tokens.foreground)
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
    b.command_dialog(Part::SearchDialog)
        .shown(state.searching())
        .on_dismiss(|state: &mut State| state.search = None)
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
                .text_xs()
                .font_medium()
                .text_color(tokens.muted_foreground);
            s.div(look, |s| {
                s.kbd_with(|b| b.icon(tw().size(3.0), Icon::new(icons::CORNER_DOWN_LEFT)));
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
                    .on_click(move |state: &mut State| state.navigate(&nav, Route::page(at)));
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
                let route = match entry.anchor {
                    "" => Route::page(page),
                    anchor => Route::heading(page, anchor),
                };
                items
                    .item((entry.kind, block, entry.anchor), entry.text)
                    .content(one_line(&text))
                    .on_click(move |state: &mut State| state.go(&nav, route.clone(), block));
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
fn page_row(title: &str, muted: Color32) -> impl Fn(&mut Builder<'_, '_, State>) + 'static {
    let text = one_line(title);
    move |s| {
        s.icon(
            tw().size(4.0).shrink_0().text_color(muted),
            Icon::new(icons::ARROW_RIGHT),
        );
        text(s);
    }
}

/// A row's text, cut to one line: shadcn's `line-clamp-1`.
fn one_line(text: &str) -> impl Fn(&mut Builder<'_, '_, State>) + 'static {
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
                    b.div(group(), |b| {
                        b.section(Part::Section(at), section.title, state.sections[at])
                            .classes(group_label(&tokens))
                            .on_change(move |state: &mut State, shown| {
                                state.sections[at] = shown;
                            })
                            .content(tw().pb(0.0))
                            .region(tw().overflow_visible())
                            .children(|b| {
                                b.div(tw().flex().flex_col().gap(0.5), |b| {
                                    for (offset, page) in section.pages.iter().enumerate() {
                                        entry(b, state, nav, first + offset, page.title);
                                    }
                                });
                            });
                    });
                }
            });
        });
}

/// shadcn's `SidebarGroup`: `relative flex w-full min-w-0 flex-col p-2`.
fn group() -> Tw {
    tw().relative().flex().flex_col().w_full().min_w_0().p(2.0)
}

/// shadcn's `SidebarGroupLabel`, over the section header's accordion
/// trigger: `flex h-8 shrink-0 items-center rounded-md px-2 text-xs
/// font-medium text-sidebar-foreground/70 ring-sidebar-ring
/// focus-visible:ring-2 [&>svg]:size-4`, the chevron `ml-auto` in the
/// label's colour.
fn group_label(tokens: &eggshell_ui::theme::Tokens) -> Tw {
    let color = tokens.foreground.gamma_multiply(0.7);
    tw().h(8.0)
        .shrink_0()
        .items_center()
        .rounded_px(tokens.radius.md())
        .py(0.0)
        .px(2.0)
        .border(0.0)
        .text_xs()
        .font_medium()
        .text_color(color)
        .hover(|p| p.no_underline())
        .focus(|p| p.ring(2.0).ring_color(tokens.ring))
        .descendants(
            eggshell_ui::Match::any().with_slot("accordion-trigger-icon"),
            |t| t.text_color(color),
        )
}

/// A page's entry in the outline; the page shown is filled.
fn entry(b: &mut Builder<'_, '_, State>, state: &State, nav: &Nav, index: usize, title: &str) {
    let tokens = common::tokens(b.ctx());
    let look = tw()
        .px(2.0)
        .py(1.0)
        .rounded()
        .text_sm()
        .sense_click()
        .cursor_pointer()
        .focus(|p| p.ring(2.0).ring_color(tokens.ring));
    let shown = state.route.page == index;
    let look = if shown {
        look.bg(tokens.primary)
            .text_color(tokens.primary_foreground)
            .font_medium()
    } else {
        look.text_color(tokens.muted_foreground)
            .hover(|p| p.bg(tokens.accent).text_color(tokens.foreground))
    };
    let nav = nav.clone();
    let entry = b
        .text_with_key(Part::Entry(index), look, title.to_owned())
        .link(Route::page(index).href())
        .named(title)
        .clickable()
        .on_click(move |state: &mut State| state.navigate(&nav, Route::page(index)));
    if shown {
        entry.current(Current::Page);
    }
}

/// ```html
/// <main class="grow overflow-y-auto">
///   <div class="flex justify-center px-6"><article class="w-full max-w-[720px]">block</article></div> …
/// </main>
/// ```
fn page<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State, nav: &Nav, columns: Columns) {
    let shown = state.route.page;
    let loaded = &state.pages[shown];
    let last = loaded.rows.len().saturating_sub(1);
    let padding = columns.page_padding();
    let nav = nav.clone();
    b.virtual_list(
        Part::Page(shown),
        tw().grow().h_full().min_w_0(),
        &loaded.rows,
    )
    .named(loaded.page.title)
    .row_height(RowHeight::estimate_px(48.0))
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
                    .heading_links(move |anchor| Route::heading(shown, anchor).href())
                    .highlights(&content::HIGHLIGHTS)
                    .block(block);
            });
        });
    })
    .draw(move |state: &mut State, ui| {
        if state.focus == Some(shown) {
            state.focus = None;
            ui.node_response().request_focus();
        }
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
    let page = state.route.page;
    let loaded = &state.pages[page];
    let list = nav.lists[page];
    let current = loaded.current_entry(nav.shell.first_visible_row(list));
    b.scroll(
        Part::Contents,
        tw().w_px(SIDEBAR_WIDTH).shrink_0().h_full().px(4.0).py(8.0),
    )
    .children(|s| {
        s.div(tw().flex().flex_col().gap(2.0), |b| {
            b.text_with_key(
                Part::ContentsTitle,
                tw().text_sm().font_semibold(),
                "On this page",
            );
            for (at, heading) in loaded.contents.iter().enumerate() {
                // shadcn's docs-toc: `text-[0.8rem] text-muted-foreground
                // hover:text-foreground data-[active=true]:font-medium
                // data-[active=true]:text-foreground data-[depth=3]:pl-4`, in
                // a `text-sm` column, so text-sm's leading. No focus classes:
                // Chrome's own focus ring, a 2px ring in `outline-ring/50` on
                // a 2px white one 1px further out, with small corners.
                let mut look = tw()
                    .text_px(12.8)
                    .leading_px(12.8 * 20.0 / 14.0)
                    .rounded_px(1.0)
                    .sense_click()
                    .cursor_pointer()
                    .focus(|p| p.ring(2.0).ring_color(tokens.ring.gamma_multiply(0.5)));
                if heading.level == Level::H3 {
                    look = look.pl(4.0);
                }
                look = if at == current {
                    look.text_color(tokens.foreground).font_medium()
                } else {
                    look.text_color(tokens.muted_foreground)
                        .hover(|p| p.text_color(tokens.foreground))
                };
                let nav = nav.clone();
                let block = heading.block;
                let route = Route {
                    page,
                    anchor: heading.anchor.clone(),
                };
                let halo = tw()
                    .flex()
                    .flex_col()
                    .m_px(-1.0)
                    .p_px(1.0)
                    .rounded_px(2.0)
                    .focus_within(|p| p.ring(2.0).ring_color(Color32::WHITE));
                b.div_with_key(Part::HeadingFocus(at), halo, |b| {
                    let entry = b
                        .text_with_key(Part::Heading(at), look, heading.text.clone())
                        .link(route.href())
                        .named(heading.text.clone())
                        .clickable()
                        .on_click(move |state: &mut State| state.go(&nav, route.clone(), block));
                    if at == current {
                        entry.current(Current::Item);
                    }
                });
            }
        });
    });
}

#[cfg(test)]
impl State {
    pub(crate) fn current_index(&self) -> usize {
        self.route.page
    }

    pub(crate) fn history(&self) -> &History {
        &self.history
    }

    pub(crate) fn contents_len(&self) -> usize {
        self.pages[self.route.page].contents.len()
    }

    pub(crate) fn contents_block(&self, entry: usize) -> usize {
        self.pages[self.route.page].contents[entry].block
    }

    pub(crate) fn current_entry(&self, first: Option<usize>) -> usize {
        self.pages[self.route.page].current_entry(first)
    }

    pub(crate) fn block_of(&self, anchor: &str) -> usize {
        self.pages[self.route.page]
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
                    anchor: None,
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
