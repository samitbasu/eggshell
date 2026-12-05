//! The outline file, `content/outline.md`: the site's sections and pages, in
//! the order the left column shows them. The build script reads it and
//! fails the build when it and the page files on disk disagree.
//!
//! ```markdown
//! # Outline
//!
//! - Section title
//!   - [Page title](section/page.md)
//! ```
//!
//! A section is a top-level item of plain text; its pages are the items
//! indented under it, each a link to a file under `content/`, one directory
//! deep. Blank lines and headings are ignored.

use std::fmt;

/// A section of the outline and its pages, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub pages: Vec<Entry>,
}

/// A page of the outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub title: String,
    /// The page's file, relative to `content/`: `section/page.md`.
    pub path: String,
    /// The outline's line naming it, from 1.
    pub line: usize,
}

impl Entry {
    /// The page's name in the site: its path without `.md`.
    pub fn slug(&self) -> &str {
        self.path.strip_suffix(".md").unwrap_or(&self.path)
    }
}

/// What is wrong with the outline, at its line if it is about one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub line: Option<usize>,
    pub message: String,
}

impl Problem {
    fn at(line: usize, message: impl Into<String>) -> Self {
        Self {
            line: Some(line),
            message: message.into(),
        }
    }

    fn file(message: impl Into<String>) -> Self {
        Self {
            line: None,
            message: message.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "content/outline.md:{line}: {}", self.message),
            None => write!(f, "content/outline.md: {}", self.message),
        }
    }
}

/// The sections of the outline `text`, or everything wrong with it.
pub fn parse(text: &str) -> Result<Vec<Section>, Vec<Problem>> {
    let mut sections: Vec<Section> = Vec::new();
    let mut problems = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw.trim_end();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.contains('\t') {
            problems.push(Problem::at(line, "indent with spaces, not tabs"));
            continue;
        }
        let indent = trimmed.len() - trimmed.trim_start().len();
        let Some(item) = trimmed.trim_start().strip_prefix("- ") else {
            problems.push(Problem::at(line, "expected a list item: `- `"));
            continue;
        };
        let item = item.trim();
        if indent == 0 {
            if item.starts_with('[') {
                problems.push(Problem::at(
                    line,
                    "a top-level item is a section title, not a link; indent pages under a section",
                ));
                continue;
            }
            sections.push(Section {
                title: item.to_owned(),
                pages: Vec::new(),
            });
            continue;
        }
        let Some(section) = sections.last_mut() else {
            problems.push(Problem::at(line, "a page comes before any section"));
            continue;
        };
        match page(item, line) {
            Ok(entry) => section.pages.push(entry),
            Err(problem) => problems.push(problem),
        }
    }
    for section in &sections {
        if section.pages.is_empty() {
            problems.push(Problem::file(format!(
                "the section {:?} has no pages",
                section.title
            )));
        }
    }
    if sections.is_empty() && problems.is_empty() {
        problems.push(Problem::file("the outline lists no sections"));
    }
    if problems.is_empty() {
        Ok(sections)
    } else {
        Err(problems)
    }
}

/// `[title](section/page.md)`.
fn page(item: &str, line: usize) -> Result<Entry, Problem> {
    let malformed = || Problem::at(line, "expected a page link: `[Title](section/page.md)`");
    let rest = item.strip_prefix('[').ok_or_else(malformed)?;
    let (title, rest) = rest.split_once("](").ok_or_else(malformed)?;
    let path = rest.strip_suffix(')').ok_or_else(malformed)?;
    let title = title.trim();
    if title.is_empty() {
        return Err(Problem::at(line, "a page needs a title"));
    }
    let parts: Vec<&str> = path.split('/').collect();
    let named = |part: &str| !part.is_empty() && part != "." && part != "..";
    if !path.ends_with(".md") || parts.len() != 2 || !parts.iter().all(|part| named(part)) {
        return Err(Problem::at(
            line,
            format!("{path:?} is not a page file: `section/page.md`, under content/"),
        ));
    }
    Ok(Entry {
        title: title.to_owned(),
        path: path.to_owned(),
        line,
    })
}

/// What differs between the pages the outline lists and `on_disk`, the
/// `.md` files under `content/` (paths relative to it, the outline itself
/// left out).
pub fn check(sections: &[Section], on_disk: &[String]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut listed: Vec<&Entry> = Vec::new();
    for entry in sections.iter().flat_map(|section| &section.pages) {
        if listed.iter().any(|seen| seen.path == entry.path) {
            problems.push(Problem::at(
                entry.line,
                format!("{:?} is listed twice", entry.path),
            ));
        } else {
            listed.push(entry);
        }
    }
    for entry in &listed {
        if !on_disk.contains(&entry.path) {
            problems.push(Problem::at(
                entry.line,
                format!("content/{} does not exist", entry.path),
            ));
        }
    }
    let mut unlisted: Vec<&String> = on_disk
        .iter()
        .filter(|path| !listed.iter().any(|entry| &&entry.path == path))
        .collect();
    unlisted.sort();
    for path in unlisted {
        problems.push(Problem::file(format!(
            "content/{path} is not listed; add it to the outline or remove it"
        )));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUTLINE: &str = "# Outline\n\n- First section\n  - [One](first/one.md)\n  - [Two](first/two.md)\n\n- Second\n    - [Three](second/three.md)\n";

    fn disk(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|path| (*path).to_owned()).collect()
    }

    #[test]
    fn sections_and_pages_keep_the_outline_order() {
        let sections = parse(OUTLINE).expect("well formed");
        let summary: Vec<(&str, Vec<&str>)> = sections
            .iter()
            .map(|section| {
                let slugs = section.pages.iter().map(Entry::slug).collect();
                (section.title.as_str(), slugs)
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                ("First section", vec!["first/one", "first/two"]),
                ("Second", vec!["second/three"]),
            ]
        );
        assert_eq!(sections[0].pages[1].title, "Two");
        assert_eq!(sections[0].pages[1].line, 5);
    }

    #[test]
    fn malformed_lines_are_reported_at_their_line() {
        let problems = parse(
            "- [Link](a/b.md)\n- Section\n  - Not a link\n  - [Deep](a/b/c.md)\n  - [Up](../b.md)\nplain\n",
        )
        .expect_err("malformed");
        let lines: Vec<Option<usize>> = problems.iter().map(|problem| problem.line).collect();
        assert_eq!(
            lines,
            vec![Some(1), Some(3), Some(4), Some(5), Some(6), None],
            "{problems:#?}"
        );
        assert!(problems[5].message.contains("no pages"), "{}", problems[5]);
    }

    #[test]
    fn a_page_before_any_section_is_reported() {
        let problems = parse("  - [One](a/one.md)\n").expect_err("no section");
        assert_eq!(problems[0].line, Some(1));
        assert!(problems[0].message.contains("before any section"));
    }

    #[test]
    fn an_empty_outline_is_reported() {
        assert!(parse("# Outline\n").is_err());
    }

    #[test]
    fn the_outline_and_the_disk_agree() {
        let sections = parse(OUTLINE).expect("well formed");
        let on_disk = disk(&["second/three.md", "first/two.md", "first/one.md"]);
        assert_eq!(check(&sections, &on_disk), vec![]);
    }

    #[test]
    fn missing_unlisted_and_twice_listed_pages_are_reported() {
        let mut sections = parse(OUTLINE).expect("well formed");
        let mut twice = sections[0].pages[0].clone();
        twice.line = 9;
        sections[1].pages.push(twice);
        let on_disk = disk(&["first/one.md", "second/three.md", "second/stray.md"]);
        let problems: Vec<String> = check(&sections, &on_disk)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            problems,
            vec![
                "content/outline.md:9: \"first/one.md\" is listed twice",
                "content/outline.md:5: content/first/two.md does not exist",
                "content/outline.md: content/second/stray.md is not listed; add it to the outline or remove it",
            ]
        );
    }
}
