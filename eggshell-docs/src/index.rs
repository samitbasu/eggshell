//! The search index, built by the build script: each page's title, its
//! headings with their anchors, and the text of its other blocks, each with
//! the row of the page it is on. The site looks up a query in the table
//! the script writes, and parses no page to search it.

use std::fmt::Write as _;

use eggshell_ui::owned::markdown::{block_texts, headings_by_block};

/// What an entry of the index is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A page's title in the outline.
    Page,
    Heading,
    /// The text of a block that is not a heading.
    Text,
}

/// An entry of the index, as the build script finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub kind: Kind,
    /// The heading's anchor; for text, the anchor of the heading it is
    /// under. Empty above the first heading.
    pub anchor: String,
    /// The top-level block it is in: its row in the page's list.
    pub block: usize,
    pub text: String,
}

/// The entries of the page titled `title` whose Markdown is `source`, in
/// page order, the title first. A heading that repeats the title, as a
/// page's `#` heading does, is the title's entry.
pub fn entries(title: &str, source: &str) -> Vec<Found> {
    let texts = block_texts(source);
    let headings = headings_by_block(source);
    let mut found = vec![Found {
        kind: Kind::Page,
        anchor: String::new(),
        block: 0,
        text: title.to_owned(),
    }];
    let mut anchor = String::new();
    let mut next = headings.iter().peekable();
    for (block, text) in texts.into_iter().enumerate() {
        let mut whole_block_is_a_heading = false;
        while let Some(heading) = next.next_if(|heading| heading.block == block) {
            let words = heading.heading.text();
            whole_block_is_a_heading |= words.trim() == text;
            anchor.clone_from(&heading.heading.anchor);
            if words == title {
                continue;
            }
            found.push(Found {
                kind: Kind::Heading,
                anchor: anchor.clone(),
                block,
                text: words,
            });
        }
        if !whole_block_is_a_heading && !text.is_empty() {
            found.push(Found {
                kind: Kind::Text,
                anchor: anchor.clone(),
                block,
                text,
            });
        }
    }
    found
}

/// The Rust of the index of `pages`, each a title and its Markdown, in
/// outline order: an array of `Entry`, its `page` the page's index.
pub fn generate<'a>(pages: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let mut out = String::from("&[\n");
    for (page, (title, source)) in pages.into_iter().enumerate() {
        for found in entries(title, source) {
            writeln!(
                out,
                "    Entry {{ page: {page}, kind: Kind::{:?}, anchor: {:?}, block: {}, text: {:?} }},",
                found.kind, found.anchor, found.block, found.text,
            )
            .expect("writing to a String");
        }
    }
    out.push(']');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(kind: Kind, anchor: &str, block: usize, text: &str) -> Found {
        Found {
            kind,
            anchor: anchor.to_owned(),
            block,
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_page_is_indexed_by_title_headings_and_text_under_their_anchors() {
        let source = "Before any heading.\n\n# A page\n\n# Start\n\nIntro *text*.\n\n## Install\n\n\
                      ```sh\ncargo add x\n```\n\n> ## Quoted\n>\n> quoted words\n\n---\n\n## Start\n";
        assert_eq!(
            entries("A page", source),
            [
                found(Kind::Page, "", 0, "A page"),
                found(Kind::Text, "", 0, "Before any heading."),
                found(Kind::Heading, "start", 2, "Start"),
                found(Kind::Text, "start", 3, "Intro text."),
                found(Kind::Heading, "install", 4, "Install"),
                found(Kind::Text, "install", 5, "cargo add x"),
                found(Kind::Heading, "quoted", 6, "Quoted"),
                found(Kind::Text, "quoted", 6, "Quoted quoted words"),
                found(Kind::Heading, "start-1", 8, "Start"),
            ]
        );
    }

    #[test]
    fn the_generated_table_numbers_pages_in_order_and_escapes_text() {
        let table = generate([("One", "Say \"hi\"."), ("Two", "## Next")]);
        assert_eq!(
            table,
            "&[\n\
             \x20   Entry { page: 0, kind: Kind::Page, anchor: \"\", block: 0, text: \"One\" },\n\
             \x20   Entry { page: 0, kind: Kind::Text, anchor: \"\", block: 0, text: \"Say \\\"hi\\\".\" },\n\
             \x20   Entry { page: 1, kind: Kind::Page, anchor: \"\", block: 0, text: \"Two\" },\n\
             \x20   Entry { page: 1, kind: Kind::Heading, anchor: \"next\", block: 0, text: \"Next\" },\n\
             ]"
        );
    }

    #[test]
    fn every_page_of_the_site_is_indexed_as_the_site_shows_it() {
        for page in crate::content::pages() {
            let found = entries(page.title, page.source);
            let headings = headings_by_block(page.source);
            let indexed: Vec<(&str, usize)> = found
                .iter()
                .filter(|found| found.kind == Kind::Heading)
                .map(|found| (found.anchor.as_str(), found.block))
                .collect();
            let shown: Vec<(&str, usize)> = headings
                .iter()
                .filter(|found| found.heading.text() != page.title)
                .map(|found| (found.heading.anchor.as_str(), found.block))
                .collect();
            assert_eq!(indexed, shown, "{}", page.slug);
            assert!(
                found.iter().any(|found| found.kind == Kind::Text),
                "{} has text",
                page.slug
            );
        }
    }
}
