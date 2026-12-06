//! The site's pages, bundled at build time from `content/` in the order
//! `content/outline.md` gives them.

/// A section of the outline.
#[derive(Debug)]
pub struct Section {
    pub title: &'static str,
    pub pages: &'static [Page],
}

/// A page: its Markdown, and where the outline lists it.
#[derive(Debug)]
pub struct Page {
    /// `section/page`: the page's file under `content/`, without `.md`.
    pub slug: &'static str,
    /// The page's title in the outline.
    pub title: &'static str,
    pub source: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/content.rs"));

/// Every page, in outline order.
pub fn pages() -> impl Iterator<Item = &'static Page> {
    SECTIONS.iter().flat_map(|section| section.pages)
}
