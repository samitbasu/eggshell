//! Where the reader is, as a URL hash, and where they have been.
//!
//! A [`Route`] is a page and maybe a heading on it, written
//! `#/section/page#anchor`: the page's file under `content/` without `.md`,
//! and the heading's GitHub-style anchor. The site shows it in the
//! browser's address bar; a [`History`] of [`Visit`]s keeps the row each
//! visit was scrolled to, so that back and forward put the reader where
//! they were.

use std::fmt;

use crate::content;

/// A page, by its index in outline order, and a heading on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub page: usize,
    /// As the URL gives it: one the page lacks shows the page's top.
    pub anchor: Option<String>,
}

impl Route {
    /// The top of the page `page`.
    pub fn page(page: usize) -> Self {
        Self { page, anchor: None }
    }

    /// The heading `anchor` of the page `page`.
    pub fn heading(page: usize, anchor: &str) -> Self {
        Self {
            page,
            anchor: Some(anchor.to_owned()),
        }
    }

    /// The route of a location hash, `#/section/page` or
    /// `#/section/page#anchor`, percent-encoded or not; `None` for one that
    /// names no page of the site.
    pub fn parse(hash: &str) -> Option<Self> {
        let path = hash.strip_prefix('#').unwrap_or(hash).strip_prefix('/')?;
        let (slug, anchor) = match path.split_once('#') {
            Some((slug, anchor)) => (slug, Some(anchor)),
            None => (path, None),
        };
        let slug = decode(slug.trim_end_matches('/'));
        let page = content::pages().position(|page| page.slug == slug)?;
        Some(Self {
            page,
            anchor: anchor.filter(|anchor| !anchor.is_empty()).map(decode),
        })
    }

    /// The route of `hash`, or the first page for one the site has no page
    /// for, as the shadcn build does.
    pub fn parse_or_first(hash: &str) -> Self {
        Self::parse(hash).unwrap_or(Self::page(0))
    }

    /// The location hash that opens this route: `#/section/page#anchor`.
    pub fn href(&self) -> String {
        self.to_string()
    }

    /// The page's slug, `section/page`.
    pub fn slug(&self) -> &'static str {
        content::pages().nth(self.page).map_or("", |page| page.slug)
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#/{}", self.slug())?;
        match &self.anchor {
            Some(anchor) => write!(f, "#{anchor}"),
            None => Ok(()),
        }
    }
}

/// `text` with its `%XX` escapes decoded; an escape that is not one, or
/// bytes that are not UTF-8, are kept as they are.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

/// A stay on a route: the route, and the row of the page's list the reader
/// is scrolled to, which is where a return puts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub route: Route,
    pub row: usize,
}

/// A move through the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Back,
    Forward,
}

/// The visits, in order, as a browser keeps its session history: a new
/// visit drops those after the current one.
///
/// On the web the browser moves through the history and says which entry
/// it is at; after a reload, or at an entry the site did not make, the
/// history does not know which of its visits that is, and is at none.
#[derive(Debug)]
pub struct History {
    visits: Vec<Visit>,
    at: Option<usize>,
}

impl History {
    pub fn new(first: Visit) -> Self {
        Self {
            visits: vec![first],
            at: Some(0),
        }
    }

    /// The index of the current visit, if the history knows it.
    pub fn at(&self) -> Option<usize> {
        self.at
    }

    pub fn current(&self) -> Option<&Visit> {
        self.at.map(|at| &self.visits[at])
    }

    /// Notes that the reader is at `row` on the current visit.
    pub fn note(&mut self, row: usize) {
        if let Some(at) = self.at {
            self.visits[at].row = row;
        }
    }

    /// Adds `visit` after the current one and makes it current; returns its
    /// index.
    pub fn push(&mut self, visit: Visit) -> usize {
        if let Some(at) = self.at {
            self.visits.truncate(at + 1);
        }
        self.visits.push(visit);
        let at = self.visits.len() - 1;
        self.at = Some(at);
        at
    }

    /// The visit before or after the current one, made current; `None` at
    /// either end, and when the history does not know where it is.
    pub fn step(&mut self, step: Step) -> Option<&Visit> {
        let at = self.at?;
        let to = match step {
            Step::Back => at.checked_sub(1)?,
            Step::Forward => at + 1,
        };
        let visit = self.visits.get(to)?;
        self.at = Some(to);
        Some(visit)
    }

    /// Makes current the visit `index` that the browser has gone to, if it
    /// is one of `route`; otherwise the history no longer knows where it is.
    pub fn arrive(&mut self, index: usize, route: &Route) -> Option<&Visit> {
        let known = self
            .visits
            .get(index)
            .is_some_and(|visit| visit.route == *route);
        self.at = known.then_some(index);
        self.current()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index_of(slug: &str) -> usize {
        content::pages()
            .position(|page| page.slug == slug)
            .expect("a page of the site")
    }

    #[test]
    fn a_hash_names_a_page_and_a_heading() {
        let long = index_of("placeholder-b/long");
        assert_eq!(
            Route::parse("#/placeholder-b/long"),
            Some(Route::page(long))
        );
        assert_eq!(
            Route::parse("#/placeholder-b/long#placeholder-section-6"),
            Some(Route::heading(long, "placeholder-section-6"))
        );
        assert_eq!(
            Route::parse("#/placeholder-b/long#"),
            Some(Route::page(long))
        );
        assert_eq!(
            Route::parse("#/placeholder-b/long/"),
            Some(Route::page(long))
        );
        assert_eq!(
            Route::parse("/placeholder-b/long"),
            Some(Route::page(long)),
            "without the #, as a link's path"
        );
    }

    #[test]
    fn escapes_are_decoded() {
        let long = index_of("placeholder-b/long");
        assert_eq!(
            Route::parse("#/placeholder-b/l%6Fng#caf%C3%A9"),
            Some(Route::heading(long, "café"))
        );
        assert_eq!(decode("100%"), "100%");
        assert_eq!(decode("%zz%4"), "%zz%4");
        assert_eq!(decode("%ff"), "%ff", "not UTF-8: kept");
    }

    #[test]
    fn a_hash_for_no_page_is_none_and_opens_the_first_page() {
        for hash in [
            "",
            "#",
            "#/",
            "#/nowhere",
            "#placeholder-section-6",
            "#/placeholder-b",
        ] {
            assert_eq!(Route::parse(hash), None, "{hash:?}");
            assert_eq!(Route::parse_or_first(hash), Route::page(0), "{hash:?}");
        }
    }

    #[test]
    fn every_route_formats_to_a_hash_that_parses_back() {
        let mut routes = 0;
        for (page, loaded) in content::pages().enumerate() {
            let mut anchors: Vec<_> =
                eggshell_ui::owned::markdown::headings_by_block(loaded.source)
                    .into_iter()
                    .map(|found| Route::heading(page, &found.heading.anchor))
                    .collect();
            anchors.push(Route::page(page));
            for route in anchors {
                assert_eq!(Route::parse(&route.href()).as_ref(), Some(&route));
                routes += 1;
            }
        }
        assert!(routes > 20, "precondition: pages with headings");
        assert_eq!(
            Route::heading(index_of("placeholder-b/long"), "placeholder-section-6").href(),
            "#/placeholder-b/long#placeholder-section-6",
            "the shadcn build's form"
        );
    }

    fn visit(page: usize, row: usize) -> Visit {
        Visit {
            route: Route::page(page),
            row,
        }
    }

    #[test]
    fn back_and_forward_return_to_the_rows_noted() {
        let mut history = History::new(visit(0, 0));
        history.note(5);
        assert_eq!(history.push(visit(1, 0)), 1);
        history.note(9);
        assert_eq!(history.step(Step::Back), Some(&visit(0, 5)));
        assert_eq!(history.step(Step::Back), None, "at the start");
        assert_eq!(history.at(), Some(0));
        assert_eq!(history.step(Step::Forward), Some(&visit(1, 9)));
        assert_eq!(history.step(Step::Forward), None, "at the end");
    }

    #[test]
    fn a_new_visit_drops_the_ones_ahead() {
        let mut history = History::new(visit(0, 0));
        history.push(visit(1, 0));
        history.push(visit(2, 0));
        history.step(Step::Back);
        history.step(Step::Back);
        assert_eq!(history.push(visit(3, 0)), 1);
        assert_eq!(history.step(Step::Forward), None);
        assert_eq!(history.step(Step::Back), Some(&visit(0, 0)));
    }

    #[test]
    fn arriving_at_an_entry_it_does_not_know_leaves_it_nowhere() {
        let mut history = History::new(visit(0, 0));
        history.push(visit(1, 4));
        assert_eq!(history.arrive(0, &Route::page(0)), Some(&visit(0, 0)));
        assert_eq!(history.arrive(1, &Route::page(1)), Some(&visit(1, 4)));
        assert_eq!(history.arrive(1, &Route::page(2)), None, "another route");
        assert_eq!(history.at(), None);
        history.note(7);
        assert_eq!(history.step(Step::Back), None);
        assert_eq!(history.arrive(7, &Route::page(1)), None, "past the end");
        assert_eq!(history.push(visit(2, 0)), 2, "a new visit goes at the end");
        assert_eq!(
            history.step(Step::Back),
            Some(&visit(1, 4)),
            "the note was dropped"
        );
    }
}
