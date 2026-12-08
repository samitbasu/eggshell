//! Search over the index the build script wrote: each word of the query
//! must start a word of an entry, as the library's command list matches.

use std::borrow::Cow;

use eggshell_ui::owned::command::{Candidate, Score, word_prefix};

pub use crate::index::Kind;

/// An entry of the index.
#[derive(Debug)]
pub struct Entry {
    /// The page's index in outline order.
    pub page: usize,
    pub kind: Kind,
    /// The heading's anchor, or for text the anchor of the heading it is
    /// under; empty above the first heading.
    pub anchor: &'static str,
    /// The top-level block it is in: its row in the page's list.
    pub block: usize,
    pub text: &'static str,
}

pub static INDEX: &[Entry] = include!(concat!(env!("OUT_DIR"), "/index.rs"));

/// The most results a query shows.
const MOST: usize = 50;

/// The pages that match `query`, each with its matching entries: the page
/// with the best match first, and in a page the best first. Within a
/// rank, pages and entries keep the outline's and the page's order.
pub fn search(query: &str) -> Vec<(usize, Vec<&'static Entry>)> {
    search_in(INDEX, query)
}

fn search_in(index: &'static [Entry], query: &str) -> Vec<(usize, Vec<&'static Entry>)> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<((Kind, Score), &'static Entry)> = index
        .iter()
        .filter_map(|entry| {
            let candidate = Candidate {
                label: entry.text,
                keywords: &[],
            };
            word_prefix(query, candidate).map(|score| ((entry.kind, score), entry))
        })
        .collect();
    hits.sort_by_key(|(rank, _)| *rank);
    hits.truncate(MOST);
    let mut pages: Vec<(usize, Vec<&'static Entry>)> = Vec::new();
    for (_, entry) in hits {
        match pages.iter_mut().find(|(page, _)| *page == entry.page) {
            Some((_, entries)) => entries.push(entry),
            None => pages.push((entry.page, vec![entry])),
        }
    }
    pages
}

/// The words of `text` kept before the first match in a snippet.
const LEAD: usize = 3;

/// `text` from a few words before the first word that a word of `query`
/// starts, after "…" when that cuts off its start.
pub fn snippet<'t>(text: &'t str, query: &str) -> Cow<'t, str> {
    let wanted: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let starts: Vec<usize> = text
        .char_indices()
        .filter(|&(at, c)| {
            c.is_alphanumeric()
                && text[..at]
                    .chars()
                    .next_back()
                    .is_none_or(|before| !before.is_alphanumeric())
        })
        .map(|(at, _)| at)
        .collect();
    let first = starts.iter().position(|&at| {
        let rest = text[at..].to_lowercase();
        wanted.iter().any(|word| rest.starts_with(word.as_str()))
    });
    match first {
        Some(word) if word > LEAD => Cow::Owned(format!("…{}", &text[starts[word - LEAD]..])),
        _ => Cow::Borrowed(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TABLE: &[Entry] = &[
        Entry {
            page: 0,
            kind: Kind::Page,
            anchor: "",
            block: 0,
            text: "Getting started",
        },
        Entry {
            page: 0,
            kind: Kind::Text,
            anchor: "",
            block: 1,
            text: "Install the scroll helper.",
        },
        Entry {
            page: 1,
            kind: Kind::Page,
            anchor: "",
            block: 0,
            text: "Lists",
        },
        Entry {
            page: 1,
            kind: Kind::Heading,
            anchor: "scrolling",
            block: 3,
            text: "Scrolling",
        },
    ];

    fn found(query: &str) -> Vec<(usize, Vec<&'static str>)> {
        search_in(TABLE, query)
            .into_iter()
            .map(|(page, entries)| (page, entries.iter().map(|entry| entry.text).collect()))
            .collect()
    }

    #[test]
    fn headings_rank_above_text_and_pages_follow_their_best_match() {
        assert_eq!(
            found("scroll"),
            [
                (1, vec!["Scrolling"]),
                (0, vec!["Install the scroll helper."])
            ]
        );
    }

    #[test]
    fn every_word_must_start_a_word_of_the_entry() {
        assert_eq!(found("get sta"), [(0, vec!["Getting started"])]);
        assert_eq!(found("roll"), []);
        assert_eq!(found("  "), []);
    }

    #[test]
    fn a_snippet_starts_a_few_words_before_the_match() {
        let text = "One two three four five six seven.";
        assert_eq!(snippet(text, "seven"), "…four five six seven.");
        assert_eq!(snippet(text, "THR"), text, "near the start, all of it");
        assert_eq!(snippet(text, "zzz"), text);
    }

    #[test]
    fn the_sites_index_has_every_page() {
        let pages = crate::content::pages().count();
        for page in 0..pages {
            assert!(
                INDEX
                    .iter()
                    .any(|entry| entry.page == page && entry.kind == Kind::Page),
                "page {page}"
            );
        }
    }
}
