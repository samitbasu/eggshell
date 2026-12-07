//! The colours of highlighted code, by [`Class`]: GitHub's (Primer's
//! `github-light-default` and `github-dark-default`), as shadcn's code
//! block uses, in the theme of the tokens.

use egui::{Color32, Theme};

use crate::theme::Tokens;

use super::Class;

/// One colour per [`Class`]; `None` is the text's own.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SyntaxColors([Option<Color32>; Class::ALL.len()]);

impl SyntaxColors {
    /// The colours of highlighted code in `t`'s theme.
    pub(super) fn of(t: &Tokens) -> Self {
        Self(match t.theme {
            Theme::Light => LIGHT,
            Theme::Dark => DARK,
        })
    }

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

const LIGHT: Palette = [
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

const DARK: Palette = [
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ShadcnStyle;

    #[test]
    fn each_theme_has_its_own_colours_and_plain_text_keeps_its_own() {
        let light = SyntaxColors::of(&Tokens::light(ShadcnStyle::first_enabled()));
        let dark = SyntaxColors::of(&Tokens::dark(ShadcnStyle::first_enabled()));
        assert_eq!(light.color(Class::Keyword), rgb(0xcf222e));
        assert_eq!(dark.color(Class::Keyword), rgb(0xff7b72));
        for class in [Class::Plain, Class::Punctuation] {
            assert_eq!((light.color(class), dark.color(class)), (None, None));
        }
    }
}
