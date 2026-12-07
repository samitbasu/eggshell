//! The colours of highlighted code, by [`Class`], in the light and dark
//! themes.

use egui::{Color32, Theme};

use crate::theme::Tokens;

use super::Class;

/// TODO(prose): the colours of highlighted code. Each is a palette of a
/// colour for every [`Class`] in the light theme and one in the dark.
///
/// TODO(user): the candidates, until the user picks one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Syntax {
    /// TODO(prose): the theme's own colours: `muted-foreground` comments,
    /// and the status colours (`destructive`, `success`, `info`, `warning`)
    /// for keywords, strings, constants and types. It follows the palette.
    Tokens,
    /// TODO(prose): GitHub's (Primer's `github-light-default` and
    /// `github-dark-default`), as shadcn's code block uses.
    #[default]
    GitHub,
    /// TODO(prose): Night Owl Light and Night Owl, as Starlight uses.
    NightOwl,
    /// TODO(prose): shadcn's own docs: `github-light-default` and Vesper.
    Vesper,
}

/// One colour per [`Class`]; `None` is the text's own.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SyntaxColors([Option<Color32>; Class::ALL.len()]);

impl SyntaxColors {
    pub(super) fn color(&self, class: Class) -> Option<Color32> {
        self.0.get(class as usize).copied().flatten()
    }
}

const fn rgb(hex: u32) -> Option<Color32> {
    let [_, r, g, b] = hex.to_be_bytes();
    Some(Color32::from_rgb(r, g, b))
}

/// A palette in the order of [`Class::ALL`]: plain, comment, keyword,
/// operator, string, constant, function, type, attribute, property,
/// punctuation.
type Palette = [Option<Color32>; Class::ALL.len()];

const GITHUB_LIGHT: Palette = [
    None,
    rgb(0x6e7781),
    rgb(0xcf222e),
    rgb(0xcf222e),
    rgb(0x0a3069),
    rgb(0x0550ae),
    rgb(0x8250df),
    rgb(0x0550ae),
    rgb(0x0550ae),
    rgb(0x0550ae),
    None,
];

const GITHUB_DARK: Palette = [
    None,
    rgb(0x8b949e),
    rgb(0xff7b72),
    rgb(0xff7b72),
    rgb(0xa5d6ff),
    rgb(0x79c0ff),
    rgb(0xd2a8ff),
    rgb(0x79c0ff),
    rgb(0x79c0ff),
    rgb(0x79c0ff),
    None,
];

const NIGHT_OWL_LIGHT: Palette = [
    None,
    rgb(0x989fb1),
    rgb(0x994cc3),
    rgb(0x0c969b),
    rgb(0xc96765),
    rgb(0xaa0982),
    rgb(0x4876d6),
    rgb(0x111111),
    rgb(0x4876d6),
    rgb(0x0c969b),
    None,
];

const NIGHT_OWL_DARK: Palette = [
    None,
    rgb(0x637777),
    rgb(0xc792ea),
    rgb(0x7fdbca),
    rgb(0xecc48d),
    rgb(0xf78c6c),
    rgb(0x82aaff),
    rgb(0xffcb8b),
    rgb(0xc5e478),
    rgb(0x80cbc4),
    None,
];

const VESPER: Palette = [
    None,
    rgb(0x8b8b8b),
    rgb(0xa0a0a0),
    rgb(0xa0a0a0),
    rgb(0x99ffe4),
    rgb(0xffc799),
    rgb(0xffc799),
    rgb(0xffc799),
    rgb(0xffc799),
    None,
    None,
];

impl Syntax {
    /// TODO(prose): the colour of `class` in `tokens`' theme; `None` is the
    /// text's own.
    pub fn color(self, class: Class, tokens: &Tokens) -> Option<Color32> {
        self.colors(tokens).color(class)
    }

    pub(super) fn colors(self, t: &Tokens) -> SyntaxColors {
        let dark = t.theme == Theme::Dark;
        SyntaxColors(match (self, dark) {
            (Self::Tokens, _) => [
                None,
                Some(t.muted_foreground),
                Some(t.destructive),
                None,
                Some(t.success),
                Some(t.info),
                None,
                Some(t.warning),
                Some(t.muted_foreground),
                Some(t.info),
                None,
            ],
            (Self::GitHub, false) | (Self::Vesper, false) => GITHUB_LIGHT,
            (Self::GitHub, true) => GITHUB_DARK,
            (Self::NightOwl, false) => NIGHT_OWL_LIGHT,
            (Self::NightOwl, true) => NIGHT_OWL_DARK,
            (Self::Vesper, true) => VESPER,
        })
    }
}
