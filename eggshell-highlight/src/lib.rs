//! Code highlighting for eggshell's Markdown, done when an app is built
//! rather than when it runs.
//!
//! A build script runs the highlighter (the `build` module, behind the
//! `build` feature) over the app's Markdown and writes the result: for every fenced
//! code block in a language it knows, the runs of the block's text and the
//! [`Class`] of each, keyed by the fence's language and text. The app
//! includes that file as a [`Highlights`] and hands it to its Markdown,
//! which colours each class from the theme. The app's own dependency on
//! this crate leaves the feature off, so no highlighter is in the app, and
//! a native build and a web build show the same colours.
//!
//! ```toml
//! [dependencies]
//! eggshell-ui = { version = "0.1", features = ["markdown"] }
//!
//! [build-dependencies]
//! eggshell-highlight = { version = "0.1", features = ["build"] }
//! ```
//!
//! ```no_run
//! # #[cfg(feature = "build")]
//! # fn main() {
//! // build.rs
//! let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
//! let page = std::fs::read_to_string("guide.md").unwrap();
//! println!("cargo::rerun-if-changed=guide.md");
//! std::fs::write(out.join("highlights.rs"), eggshell_highlight::build::generate([page.as_str()]))
//!     .unwrap();
//! # }
//! # #[cfg(not(feature = "build"))]
//! # fn main() {}
//! ```
//!
//! ```ignore
//! // The app.
//! use eggshell_ui::owned::markdown::Highlights;
//!
//! static HIGHLIGHTS: Highlights = include!(concat!(env!("OUT_DIR"), "/highlights.rs"));
//!
//! b.markdown("guide", GUIDE).highlights(&HIGHLIGHTS).add();
//! ```
//!
//! A fence with no runs (a language the highlighter does not know, or
//! Markdown written while the app runs) is shown in the code font without
//! colours.

#[cfg(feature = "build")]
pub mod build;

use std::ops::Range;

/// What a run of code is, as the theme colours it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Class {
    /// Everything else, in the text's colour: names, and spaces.
    Plain,
    /// A comment.
    Comment,
    /// A keyword, and a name the language gives meaning, such as `self`.
    Keyword,
    /// An operator.
    Operator,
    /// A string or a character, and an escape inside it.
    String,
    /// A number, a boolean or a named constant.
    Constant,
    /// A function or a macro, called or defined, and a shell command.
    Function,
    /// A type, and a constructor.
    Type,
    /// An attribute, and a label or lifetime.
    Attribute,
    /// A field, a key, or a shell variable.
    Property,
    /// Brackets and delimiters.
    Punctuation,
}

impl Class {
    /// Every class, in the order of their numbers.
    pub const ALL: [Self; 11] = [
        Self::Plain,
        Self::Comment,
        Self::Keyword,
        Self::Operator,
        Self::String,
        Self::Constant,
        Self::Function,
        Self::Type,
        Self::Attribute,
        Self::Property,
        Self::Punctuation,
    ];

    /// The class numbered `number`, or plain for a number no class has.
    fn from_number(number: u32) -> Self {
        usize::try_from(number)
            .ok()
            .and_then(|index| Self::ALL.get(index))
            .copied()
            .unwrap_or(Self::Plain)
    }
}

/// The language of a fence: the first word of its info string.
pub fn language(info: &str) -> &str {
    info.split_whitespace().next().unwrap_or("")
}

/// The key of a fence's runs: FNV-1a over its language and its text, the
/// same on every target.
pub fn key(language: &str, text: &str) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    // 0xff is in no UTF-8 text, so the language and the text cannot run
    // together into another pair's bytes.
    language
        .bytes()
        .chain([0xff])
        .chain(text.bytes())
        .fold(OFFSET, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(PRIME)
        })
}

/// A run's class takes the low byte of its packed form, and its length in
/// bytes the rest.
const CLASS_BITS: u32 = 8;

/// The longest run one packed number holds, in bytes.
pub const LONGEST_RUN: usize = (u32::MAX >> CLASS_BITS) as usize;

/// A run packed into one number, as [`Highlights`] holds it. `len` is at
/// most [`LONGEST_RUN`].
pub const fn pack(len: usize, class: Class) -> u32 {
    ((len as u32) << CLASS_BITS) | class as u32
}

/// The highlighted fences of an app's Markdown, as its build script wrote
/// them (`build::generate`): each fence's runs, by [`key`].
#[derive(Clone, Copy, Debug)]
pub struct Highlights {
    /// Sorted by key.
    fences: &'static [(u64, &'static [u32])],
}

impl Highlights {
    /// No fences: every block is shown without colours.
    pub const EMPTY: Self = Self { fences: &[] };

    /// The fences a build script wrote, sorted by key.
    pub const fn new(fences: &'static [(u64, &'static [u32])]) -> Self {
        Self { fences }
    }

    /// The runs of the fence with `info` and `text`, as the Markdown parser
    /// gives them, or `None` if it was not highlighted.
    pub fn runs(&self, info: &str, text: &str) -> Option<Runs> {
        let key = key(language(info), text);
        let at = self
            .fences
            .binary_search_by_key(&key, |&(key, _)| key)
            .ok()?;
        Some(Runs {
            packed: self.fences[at].1,
            start: 0,
        })
    }

    /// How many fences are highlighted.
    pub fn len(&self) -> usize {
        self.fences.len()
    }

    /// Whether no fence is highlighted.
    pub fn is_empty(&self) -> bool {
        self.fences.is_empty()
    }
}

/// A fence's runs in order, each a byte range of its text and the range's
/// class. Together they cover the text.
#[derive(Clone, Debug)]
pub struct Runs {
    packed: &'static [u32],
    start: usize,
}

impl Iterator for Runs {
    type Item = (Range<usize>, Class);

    fn next(&mut self) -> Option<Self::Item> {
        let (&run, rest) = self.packed.split_first()?;
        self.packed = rest;
        let len = (run >> CLASS_BITS) as usize;
        let range = self.start..self.start + len;
        self.start = range.end;
        Some((range, Class::from_number(run & ((1 << CLASS_BITS) - 1))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_fixed_and_sees_both_language_and_text() {
        assert_eq!(key("rust", "fn main() {}\n"), 0x0c11_1c77_0e76_9cd8);
        assert_ne!(key("rust", "x"), key("toml", "x"));
        assert_ne!(key("ab", "c"), key("a", "bc"));
    }

    #[test]
    fn the_language_is_the_first_word_of_the_info() {
        assert_eq!(language("rust ignore"), "rust");
        assert_eq!(language("  toml"), "toml");
        assert_eq!(language(""), "");
    }

    #[test]
    fn runs_unpack_in_order_from_the_fence_found_by_key() {
        static RUNS: [u32; 3] = [
            pack(2, Class::Keyword),
            pack(1, Class::Plain),
            pack(4, Class::Function),
        ];
        let text = "fn main\n";
        let mut fences = [
            (key("rust", text), &RUNS[..]),
            (key("rust", "other"), &[][..]),
        ];
        fences.sort_by_key(|&(key, _)| key);
        let fences: &'static [(u64, &'static [u32])] = Box::leak(Box::new(fences));
        let highlights = Highlights::new(fences);
        let runs: Vec<_> = highlights
            .runs("rust no_run", text)
            .expect("found")
            .collect();
        assert_eq!(
            runs,
            [
                (0..2, Class::Keyword),
                (2..3, Class::Plain),
                (3..7, Class::Function)
            ]
        );
        assert!(highlights.runs("toml", text).is_none());
        assert!(highlights.runs("rust", "fn main").is_none());
    }

    #[test]
    fn every_class_survives_packing() {
        for class in Class::ALL {
            let runs: &'static [u32] = Box::leak(Box::new([pack(LONGEST_RUN, class)]));
            let fences: &'static [(u64, &'static [u32])] =
                Box::leak(Box::new([(key("x", "y"), runs)]));
            let packed = Highlights::new(fences);
            let (range, unpacked) = packed.runs("x", "y").expect("found").next().expect("a run");
            assert_eq!((range, unpacked), (0..LONGEST_RUN, class));
        }
    }
}
