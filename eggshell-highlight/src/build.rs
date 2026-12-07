//! The highlighter, for a build script: tree-sitter's grammars for Rust,
//! TOML and shell, run over the fences of Markdown.

use std::fmt::Write as _;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter as Engine};

use crate::{Class, LONGEST_RUN, key, language, pack};

/// The capture names the grammars' queries use, and the class of each. A
/// capture takes the entry most of whose dotted parts it has, so
/// `function.method` is a function and `variable.parameter` is plain.
const CAPTURES: [(&str, Class); 19] = [
    ("attribute", Class::Attribute),
    ("boolean", Class::Constant),
    ("comment", Class::Comment),
    ("constant", Class::Constant),
    ("constructor", Class::Type),
    ("embedded", Class::Plain),
    ("escape", Class::String),
    ("function", Class::Function),
    ("keyword", Class::Keyword),
    ("label", Class::Attribute),
    ("number", Class::Constant),
    ("operator", Class::Operator),
    ("property", Class::Property),
    ("punctuation", Class::Punctuation),
    ("string", Class::String),
    ("type", Class::Type),
    ("variable", Class::Plain),
    ("variable.builtin", Class::Keyword),
    ("variable.parameter", Class::Plain),
];

/// A fenced code block of Markdown: its info string and its text, as the
/// Markdown widget parses them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fence {
    /// The info string: the language, and anything after it.
    pub info: String,
    /// The text, with its last newline.
    pub text: String,
}

/// The fenced code blocks of `markdown`, at any depth, in order.
pub fn fences(markdown: &str) -> Vec<Fence> {
    // The Markdown widget's options, so that both find the same fences.
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_GFM;
    let mut fences = Vec::new();
    let mut open: Option<Fence> = None;
    for event in Parser::new_ext(markdown, options) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                open = Some(Fence {
                    info: info.to_string(),
                    text: String::new(),
                });
            }
            Event::Text(text) => {
                if let Some(fence) = &mut open {
                    fence.text.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => fences.extend(open.take()),
            _ => {}
        }
    }
    fences
}

/// The languages the highlighter knows, each with its grammar.
pub struct Highlighter {
    rust: HighlightConfiguration,
    toml: HighlightConfiguration,
    shell: HighlightConfiguration,
    engine: Engine,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl Highlighter {
    /// The grammars, with their queries compiled.
    pub fn new() -> Self {
        Self {
            rust: grammar(
                tree_sitter_rust::LANGUAGE.into(),
                "rust",
                tree_sitter_rust::HIGHLIGHTS_QUERY,
            ),
            toml: grammar(
                tree_sitter_toml_ng::LANGUAGE.into(),
                "toml",
                tree_sitter_toml_ng::HIGHLIGHTS_QUERY,
            ),
            shell: grammar(
                tree_sitter_bash::LANGUAGE.into(),
                "bash",
                tree_sitter_bash::HIGHLIGHT_QUERY,
            ),
            engine: Engine::new(),
        }
    }

    /// The runs of `text` in `language` (a fence's first info word), each
    /// its length in bytes and its class, covering the text; `None` for a
    /// language the highlighter does not know, or text its grammar cannot
    /// read.
    pub fn highlight(&mut self, language: &str, text: &str) -> Option<Vec<(usize, Class)>> {
        let grammar = match language {
            "rust" | "rs" => &self.rust,
            "toml" => &self.toml,
            "sh" | "shell" | "bash" | "zsh" => &self.shell,
            _ => return None,
        };
        let events = self
            .engine
            .highlight(grammar, text.as_bytes(), None, None, |_| None)
            .ok()?;
        let mut runs = Runs::default();
        let mut open = Vec::new();
        for event in events {
            match event.ok()? {
                HighlightEvent::HighlightStart(highlight) => {
                    open.push(CAPTURES.get(highlight.0).map_or(Class::Plain, |&(_, c)| c));
                }
                HighlightEvent::HighlightEnd => {
                    open.pop();
                }
                HighlightEvent::Source { start, end } => {
                    runs.push(end - start, open.last().copied().unwrap_or(Class::Plain));
                }
            }
        }
        Some(runs.0)
    }
}

fn grammar(language: tree_sitter::Language, name: &str, query: &str) -> HighlightConfiguration {
    let mut grammar = HighlightConfiguration::new(language, name, query, "", "")
        .unwrap_or_else(|error| panic!("the {name} grammar's highlight query: {error}"));
    grammar.configure(&CAPTURES.map(|(name, _)| name));
    grammar
}

/// Runs, each joined to the one before when their classes are the same.
#[derive(Default)]
struct Runs(Vec<(usize, Class)>);

impl Runs {
    fn push(&mut self, len: usize, class: Class) {
        match self.0.last_mut() {
            _ if len == 0 => {}
            Some((last, last_class)) if *last_class == class && *last + len <= LONGEST_RUN => {
                *last += len;
            }
            _ => self.0.push((len, class)),
        }
    }
}

/// The highlighted fences of the Markdown `pages`, as Rust: an expression
/// of type [`Highlights`](crate::Highlights) for the app to `include!`. A
/// fence in a language the highlighter does not know is left out, as is
/// a fence seen before.
pub fn generate<'a>(pages: impl IntoIterator<Item = &'a str>) -> String {
    let mut highlighter = Highlighter::new();
    let mut fences: Vec<(u64, Vec<(usize, Class)>)> = pages
        .into_iter()
        .flat_map(fences)
        .filter_map(|fence| {
            let language = language(&fence.info);
            let runs = highlighter.highlight(language, &fence.text)?;
            Some((key(language, &fence.text), runs))
        })
        .collect();
    fences.sort_by_key(|&(key, _)| key);
    fences.dedup_by_key(|&mut (key, _)| key);
    let mut out = String::from("Highlights::new(&[\n");
    for (key, runs) in fences {
        write!(out, "    ({key:#018x}, &[").expect("writing to a String");
        for (len, class) in runs {
            write!(out, "{:#x},", pack(len, class)).expect("writing to a String");
        }
        out.push_str("]),\n");
    }
    out.push_str("])\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of each run of `text`, and its class.
    fn classes<'t>(language: &str, text: &'t str) -> Vec<(&'t str, Class)> {
        let runs = Highlighter::new()
            .highlight(language, text)
            .expect("highlighted");
        let mut at = 0;
        let pieces = runs
            .into_iter()
            .map(|(len, class)| {
                let piece = &text[at..at + len];
                at += len;
                (piece, class)
            })
            .collect();
        assert_eq!(at, text.len(), "the runs cover the text");
        pieces
    }

    /// The class of the run that is `piece`, give or take spaces.
    fn class_of(pieces: &[(&str, Class)], piece: &str) -> Class {
        pieces
            .iter()
            .find(|(text, _)| text.trim() == piece)
            .unwrap_or_else(|| panic!("no run is {piece:?} in {pieces:?}"))
            .1
    }

    #[test]
    fn rust_is_classed_by_its_grammar() {
        let pieces = classes(
            "rust",
            "// Greets.\nfn main() {\n    let n: u32 = 42;\n    println!(\"hi {n}\");\n}\n",
        );
        assert_eq!(class_of(&pieces, "// Greets."), Class::Comment);
        assert_eq!(class_of(&pieces, "fn"), Class::Keyword);
        assert_eq!(class_of(&pieces, "main"), Class::Function);
        assert_eq!(class_of(&pieces, "u32"), Class::Type);
        assert_eq!(class_of(&pieces, "42"), Class::Constant);
        assert_eq!(class_of(&pieces, "println!"), Class::Function);
        assert_eq!(class_of(&pieces, "\"hi {n}\""), Class::String);
    }

    #[test]
    fn toml_and_shell_are_highlighted_too() {
        let toml = classes(
            "toml",
            "[package]\nname = \"demo\" # mine\nedition = 2024\n",
        );
        assert_eq!(class_of(&toml, "name"), Class::Property);
        assert_eq!(class_of(&toml, "\"demo\""), Class::String);
        assert_eq!(class_of(&toml, "# mine"), Class::Comment);
        assert_eq!(class_of(&toml, "2024"), Class::Constant);
        let shell = classes("sh", "cargo add eggshell-ui # the library\n");
        assert_eq!(class_of(&shell, "cargo"), Class::Function);
        assert_eq!(class_of(&shell, "# the library"), Class::Comment);
    }

    #[test]
    fn an_unknown_language_is_not_highlighted() {
        assert_eq!(Highlighter::new().highlight("python", "print(1)\n"), None);
        assert_eq!(Highlighter::new().highlight("", "x\n"), None);
    }

    #[test]
    fn fences_are_found_at_any_depth_with_their_info_and_text() {
        let markdown = "# T\n\n```rust no_run\nfn a() {}\n```\n\n- item\n\n  ```toml\n  a = 1\n  ```\n\n    indented\n";
        assert_eq!(
            fences(markdown),
            [
                Fence {
                    info: "rust no_run".into(),
                    text: "fn a() {}\n".into()
                },
                Fence {
                    info: "toml".into(),
                    text: "a = 1\n".into()
                },
            ]
        );
    }

    #[test]
    fn the_generated_table_holds_a_known_snippet() {
        let text = "fn main() {}\n";
        let generated = generate([format!("```rust\n{text}```\n\n```python\nx\n```\n").as_str()]);
        let expected = format!(
            "Highlights::new(&[\n    ({:#018x}, &[{}]),\n])\n",
            key("rust", text),
            [
                (2, Class::Keyword),
                (1, Class::Plain),
                (4, Class::Function),
                (2, Class::Punctuation),
                (1, Class::Plain),
                (2, Class::Punctuation),
                (1, Class::Plain),
            ]
            .map(|(len, class)| format!("{:#x},", pack(len, class)))
            .concat()
        );
        assert_eq!(generated, expected);
    }

    #[test]
    fn generated_fences_are_sorted_and_unique() {
        let page =
            "```sh\nls\n```\n\n```toml\na = 1\n```\n\n```rust\nlet x = 1;\n```\n\n```sh\nls\n```\n";
        let generated = generate([page]);
        let keys: Vec<u64> = generated
            .lines()
            .filter_map(|line| line.trim().strip_prefix("(0x"))
            .map(|line| u64::from_str_radix(&line[..16], 16).expect("a key"))
            .collect();
        assert_eq!(keys.len(), 3, "{generated}");
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]), "{keys:x?}");
    }
}
