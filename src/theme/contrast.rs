use std::fmt;

use egui::{Color32, Context, Theme};

use crate::Tone;

use super::{BaseColor, Palette, ThemeColor, Tokens};

/// TODO(prose): a pair of tokens the components draw text on: the text
/// colour, then the surface under it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastPair {
    /// `foreground` on `background`.
    ForegroundOnBackground,
    /// `foreground` on `card`.
    ForegroundOnCard,
    /// `primary-foreground` on `primary`.
    PrimaryForegroundOnPrimary,
    /// `secondary-foreground` on `secondary`.
    SecondaryForegroundOnSecondary,
    /// `accent-foreground` on `accent`.
    AccentForegroundOnAccent,
    /// `muted-foreground` on `muted`.
    MutedForegroundOnMuted,
    /// `muted-foreground` on `background`.
    MutedForegroundOnBackground,
    /// `primary`, the colour of links, on `background`.
    LinkOnBackground,
    /// The text on `destructive` on `destructive`.
    DestructiveForegroundOnDestructive,
    /// `popover-foreground` on `popover`.
    PopoverForegroundOnPopover,
    /// TODO(prose): a tone's colour as text on `background`.
    ToneOnBackground(Tone),
    /// TODO(prose): a tone's colour as text on `card`.
    ToneOnCard(Tone),
    /// TODO(prose): a tone's foreground on a solid fill of the tone.
    ToneForegroundOnTone(Tone),
}

impl ContrastPair {
    /// Every pair.
    pub const ALL: [Self; 19] = [
        Self::ForegroundOnBackground,
        Self::ForegroundOnCard,
        Self::PrimaryForegroundOnPrimary,
        Self::SecondaryForegroundOnSecondary,
        Self::AccentForegroundOnAccent,
        Self::MutedForegroundOnMuted,
        Self::MutedForegroundOnBackground,
        Self::LinkOnBackground,
        Self::DestructiveForegroundOnDestructive,
        Self::PopoverForegroundOnPopover,
        Self::ToneOnBackground(Tone::Info),
        Self::ToneOnCard(Tone::Info),
        Self::ToneForegroundOnTone(Tone::Info),
        Self::ToneOnBackground(Tone::Success),
        Self::ToneOnCard(Tone::Success),
        Self::ToneForegroundOnTone(Tone::Success),
        Self::ToneOnBackground(Tone::Warning),
        Self::ToneOnCard(Tone::Warning),
        Self::ToneForegroundOnTone(Tone::Warning),
    ];

    /// The pair by shadcn's names, as `text on surface`.
    pub fn name(self) -> &'static str {
        match self {
            Self::ForegroundOnBackground => "foreground on background",
            Self::ForegroundOnCard => "foreground on card",
            Self::PrimaryForegroundOnPrimary => "primary-foreground on primary",
            Self::SecondaryForegroundOnSecondary => "secondary-foreground on secondary",
            Self::AccentForegroundOnAccent => "accent-foreground on accent",
            Self::MutedForegroundOnMuted => "muted-foreground on muted",
            Self::MutedForegroundOnBackground => "muted-foreground on background",
            Self::LinkOnBackground => "primary (links) on background",
            Self::DestructiveForegroundOnDestructive => "destructive-foreground on destructive",
            Self::PopoverForegroundOnPopover => "popover-foreground on popover",
            Self::ToneOnBackground(Tone::Info) => "info on background",
            Self::ToneOnCard(Tone::Info) => "info on card",
            Self::ToneForegroundOnTone(Tone::Info) => "info-foreground on info",
            Self::ToneOnBackground(Tone::Success) => "success on background",
            Self::ToneOnCard(Tone::Success) => "success on card",
            Self::ToneForegroundOnTone(Tone::Success) => "success-foreground on success",
            Self::ToneOnBackground(Tone::Warning) => "warning on background",
            Self::ToneOnCard(Tone::Warning) => "warning on card",
            Self::ToneForegroundOnTone(Tone::Warning) => "warning-foreground on warning",
        }
    }

    /// The text colour and the surface colour of the pair in `tokens`.
    pub fn colors(self, t: &Tokens) -> (Color32, Color32) {
        match self {
            Self::ForegroundOnBackground => (t.foreground, t.background),
            Self::ForegroundOnCard => (t.foreground, t.card),
            Self::PrimaryForegroundOnPrimary => (t.primary_foreground, t.primary),
            Self::SecondaryForegroundOnSecondary => (t.secondary_foreground, t.secondary),
            Self::AccentForegroundOnAccent => (t.accent_foreground, t.accent),
            Self::MutedForegroundOnMuted => (t.muted_foreground, t.muted),
            Self::MutedForegroundOnBackground => (t.muted_foreground, t.background),
            Self::LinkOnBackground => (t.primary, t.background),
            Self::DestructiveForegroundOnDestructive => (t.destructive_foreground, t.destructive),
            Self::PopoverForegroundOnPopover => (t.popover_foreground, t.popover),
            Self::ToneOnBackground(tone) => (t.tones().get(tone).tone, t.background),
            Self::ToneOnCard(tone) => (t.tones().get(tone).tone, t.card),
            Self::ToneForegroundOnTone(tone) => {
                let colors = t.tones().get(tone);
                (colors.foreground, colors.tone)
            }
        }
    }

    /// The pair's contrast in `tokens`, a translucent surface laid on
    /// `background` and translucent text on the surface.
    pub fn ratio(self, tokens: &Tokens) -> ContrastRatio {
        let (text, surface) = self.colors(tokens);
        let surface = tokens.background.blend(surface);
        ContrastRatio::between(surface.blend(text), surface)
    }
}

/// TODO(prose): a WCAG 2 contrast ratio, from 1:1 to 21:1.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct ContrastRatio(f32);

impl ContrastRatio {
    /// WCAG 2's AA level for body text.
    pub const AA_TEXT: Self = Self(4.5);

    /// The ratio of two colours, whose alpha is ignored.
    pub fn between(a: Color32, b: Color32) -> Self {
        let (a, b) = (luminance(a), luminance(b));
        Self((a.max(b) + 0.05) / (a.min(b) + 0.05))
    }
}

impl From<ContrastRatio> for f32 {
    fn from(ratio: ContrastRatio) -> Self {
        ratio.0
    }
}

impl fmt::Display for ContrastRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}:1", self.0)
    }
}

fn luminance(c: Color32) -> f32 {
    let linear = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}

/// A pair under AA in shadcn's registry colours under the preset's rules,
/// which the preset keeps as the registry has them and does not warn about.
/// `None` is every base colour or every theme colour; `ratio` is the measured
/// ratio, to 0.01.
pub(crate) struct RegistryMiss {
    theme: Theme,
    base: Option<BaseColor>,
    color: Option<ThemeColor>,
    pair: ContrastPair,
    #[cfg_attr(not(test), expect(dead_code, reason = "the registry test checks it"))]
    ratio: f32,
}

const fn miss(
    theme: Theme,
    base: Option<BaseColor>,
    color: Option<ThemeColor>,
    pair: ContrastPair,
    ratio: f32,
) -> RegistryMiss {
    RegistryMiss {
        theme,
        base,
        color,
        pair,
        ratio,
    }
}

pub(crate) const REGISTRY_MISSES: [RegistryMiss; 115] = {
    use BaseColor::{Mauve, Mist, Neutral, Olive, Stone, Taupe, Zinc};
    use ContrastPair::{
        DestructiveForegroundOnDestructive, LinkOnBackground, MutedForegroundOnBackground,
        MutedForegroundOnMuted,
    };
    use Theme::{Dark, Light};
    use ThemeColor::{
        Amber, Blue, Cyan, Emerald, Fuchsia, Green, Indigo, Lime, Orange, Pink, Purple, Red, Rose,
        Sky, Teal, Violet, Yellow,
    };
    [
        // White on dark `destructive`; the solid destructive button fills
        // `destructive/60` over the page in dark, not this.
        miss(Dark, None, None, DestructiveForegroundOnDestructive, 2.89),
        miss(Light, Some(Neutral), None, MutedForegroundOnMuted, 4.35),
        miss(Light, Some(Stone), None, MutedForegroundOnMuted, 4.39),
        miss(Light, Some(Zinc), None, MutedForegroundOnMuted, 4.39),
        miss(Light, Some(Olive), None, MutedForegroundOnMuted, 3.86),
        miss(Light, Some(Mist), None, MutedForegroundOnMuted, 4.14),
        miss(Light, Some(Taupe), None, MutedForegroundOnMuted, 4.40),
        miss(Light, Some(Olive), None, MutedForegroundOnBackground, 4.25),
        // The registry's light lime and yellow `primary` are 400 shades, made
        // for dark text on them.
        miss(Light, None, Some(Lime), LinkOnBackground, 1.53),
        miss(Light, None, Some(Yellow), LinkOnBackground, 1.57),
        // The registry's dark `primary` is a 700 or 800 shade, made for light
        // text on it: as a link on the dark page it is dim.
        miss(Dark, Some(Neutral), Some(Amber), LinkOnBackground, 2.79),
        miss(Dark, Some(Neutral), Some(Blue), LinkOnBackground, 2.24),
        miss(Dark, Some(Neutral), Some(Cyan), LinkOnBackground, 2.74),
        miss(Dark, Some(Neutral), Some(Emerald), LinkOnBackground, 2.60),
        miss(Dark, Some(Neutral), Some(Fuchsia), LinkOnBackground, 2.37),
        miss(Dark, Some(Neutral), Some(Green), LinkOnBackground, 2.78),
        miss(Dark, Some(Neutral), Some(Indigo), LinkOnBackground, 1.97),
        miss(Dark, Some(Neutral), Some(Orange), LinkOnBackground, 2.69),
        miss(Dark, Some(Neutral), Some(Pink), LinkOnBackground, 2.51),
        miss(Dark, Some(Neutral), Some(Purple), LinkOnBackground, 2.23),
        miss(Dark, Some(Neutral), Some(Red), LinkOnBackground, 2.37),
        miss(Dark, Some(Neutral), Some(Rose), LinkOnBackground, 2.50),
        miss(Dark, Some(Neutral), Some(Sky), LinkOnBackground, 2.64),
        miss(Dark, Some(Neutral), Some(Teal), LinkOnBackground, 2.63),
        miss(Dark, Some(Neutral), Some(Violet), LinkOnBackground, 2.16),
        miss(Dark, Some(Stone), Some(Amber), LinkOnBackground, 2.79),
        miss(Dark, Some(Stone), Some(Blue), LinkOnBackground, 2.24),
        miss(Dark, Some(Stone), Some(Cyan), LinkOnBackground, 2.74),
        miss(Dark, Some(Stone), Some(Emerald), LinkOnBackground, 2.60),
        miss(Dark, Some(Stone), Some(Fuchsia), LinkOnBackground, 2.36),
        miss(Dark, Some(Stone), Some(Green), LinkOnBackground, 2.77),
        miss(Dark, Some(Stone), Some(Indigo), LinkOnBackground, 1.97),
        miss(Dark, Some(Stone), Some(Orange), LinkOnBackground, 2.68),
        miss(Dark, Some(Stone), Some(Pink), LinkOnBackground, 2.50),
        miss(Dark, Some(Stone), Some(Purple), LinkOnBackground, 2.23),
        miss(Dark, Some(Stone), Some(Red), LinkOnBackground, 2.36),
        miss(Dark, Some(Stone), Some(Rose), LinkOnBackground, 2.50),
        miss(Dark, Some(Stone), Some(Sky), LinkOnBackground, 2.63),
        miss(Dark, Some(Stone), Some(Teal), LinkOnBackground, 2.62),
        miss(Dark, Some(Stone), Some(Violet), LinkOnBackground, 2.15),
        miss(Dark, Some(Zinc), Some(Amber), LinkOnBackground, 2.81),
        miss(Dark, Some(Zinc), Some(Blue), LinkOnBackground, 2.25),
        miss(Dark, Some(Zinc), Some(Cyan), LinkOnBackground, 2.76),
        miss(Dark, Some(Zinc), Some(Emerald), LinkOnBackground, 2.61),
        miss(Dark, Some(Zinc), Some(Fuchsia), LinkOnBackground, 2.38),
        miss(Dark, Some(Zinc), Some(Green), LinkOnBackground, 2.79),
        miss(Dark, Some(Zinc), Some(Indigo), LinkOnBackground, 1.98),
        miss(Dark, Some(Zinc), Some(Orange), LinkOnBackground, 2.70),
        miss(Dark, Some(Zinc), Some(Pink), LinkOnBackground, 2.52),
        miss(Dark, Some(Zinc), Some(Purple), LinkOnBackground, 2.25),
        miss(Dark, Some(Zinc), Some(Red), LinkOnBackground, 2.38),
        miss(Dark, Some(Zinc), Some(Rose), LinkOnBackground, 2.51),
        miss(Dark, Some(Zinc), Some(Sky), LinkOnBackground, 2.65),
        miss(Dark, Some(Zinc), Some(Teal), LinkOnBackground, 2.64),
        miss(Dark, Some(Zinc), Some(Violet), LinkOnBackground, 2.17),
        miss(Dark, Some(Mauve), Some(Amber), LinkOnBackground, 2.79),
        miss(Dark, Some(Mauve), Some(Blue), LinkOnBackground, 2.25),
        miss(Dark, Some(Mauve), Some(Cyan), LinkOnBackground, 2.74),
        miss(Dark, Some(Mauve), Some(Emerald), LinkOnBackground, 2.60),
        miss(Dark, Some(Mauve), Some(Fuchsia), LinkOnBackground, 2.37),
        miss(Dark, Some(Mauve), Some(Green), LinkOnBackground, 2.78),
        miss(Dark, Some(Mauve), Some(Indigo), LinkOnBackground, 1.97),
        miss(Dark, Some(Mauve), Some(Orange), LinkOnBackground, 2.69),
        miss(Dark, Some(Mauve), Some(Pink), LinkOnBackground, 2.51),
        miss(Dark, Some(Mauve), Some(Purple), LinkOnBackground, 2.24),
        miss(Dark, Some(Mauve), Some(Red), LinkOnBackground, 2.37),
        miss(Dark, Some(Mauve), Some(Rose), LinkOnBackground, 2.50),
        miss(Dark, Some(Mauve), Some(Sky), LinkOnBackground, 2.64),
        miss(Dark, Some(Mauve), Some(Teal), LinkOnBackground, 2.63),
        miss(Dark, Some(Mauve), Some(Violet), LinkOnBackground, 2.16),
        miss(Dark, Some(Olive), Some(Amber), LinkOnBackground, 2.76),
        miss(Dark, Some(Olive), Some(Blue), LinkOnBackground, 2.22),
        miss(Dark, Some(Olive), Some(Cyan), LinkOnBackground, 2.71),
        miss(Dark, Some(Olive), Some(Emerald), LinkOnBackground, 2.57),
        miss(Dark, Some(Olive), Some(Fuchsia), LinkOnBackground, 2.34),
        miss(Dark, Some(Olive), Some(Green), LinkOnBackground, 2.75),
        miss(Dark, Some(Olive), Some(Indigo), LinkOnBackground, 1.95),
        miss(Dark, Some(Olive), Some(Orange), LinkOnBackground, 2.66),
        miss(Dark, Some(Olive), Some(Pink), LinkOnBackground, 2.48),
        miss(Dark, Some(Olive), Some(Purple), LinkOnBackground, 2.21),
        miss(Dark, Some(Olive), Some(Red), LinkOnBackground, 2.34),
        miss(Dark, Some(Olive), Some(Rose), LinkOnBackground, 2.47),
        miss(Dark, Some(Olive), Some(Sky), LinkOnBackground, 2.61),
        miss(Dark, Some(Olive), Some(Teal), LinkOnBackground, 2.60),
        miss(Dark, Some(Olive), Some(Violet), LinkOnBackground, 2.14),
        miss(Dark, Some(Mist), Some(Amber), LinkOnBackground, 2.78),
        miss(Dark, Some(Mist), Some(Blue), LinkOnBackground, 2.24),
        miss(Dark, Some(Mist), Some(Cyan), LinkOnBackground, 2.73),
        miss(Dark, Some(Mist), Some(Emerald), LinkOnBackground, 2.59),
        miss(Dark, Some(Mist), Some(Fuchsia), LinkOnBackground, 2.36),
        miss(Dark, Some(Mist), Some(Green), LinkOnBackground, 2.77),
        miss(Dark, Some(Mist), Some(Indigo), LinkOnBackground, 1.96),
        miss(Dark, Some(Mist), Some(Orange), LinkOnBackground, 2.68),
        miss(Dark, Some(Mist), Some(Pink), LinkOnBackground, 2.50),
        miss(Dark, Some(Mist), Some(Purple), LinkOnBackground, 2.23),
        miss(Dark, Some(Mist), Some(Red), LinkOnBackground, 2.36),
        miss(Dark, Some(Mist), Some(Rose), LinkOnBackground, 2.49),
        miss(Dark, Some(Mist), Some(Sky), LinkOnBackground, 2.63),
        miss(Dark, Some(Mist), Some(Teal), LinkOnBackground, 2.62),
        miss(Dark, Some(Mist), Some(Violet), LinkOnBackground, 2.15),
        miss(Dark, Some(Taupe), Some(Amber), LinkOnBackground, 2.79),
        miss(Dark, Some(Taupe), Some(Blue), LinkOnBackground, 2.24),
        miss(Dark, Some(Taupe), Some(Cyan), LinkOnBackground, 2.74),
        miss(Dark, Some(Taupe), Some(Emerald), LinkOnBackground, 2.60),
        miss(Dark, Some(Taupe), Some(Fuchsia), LinkOnBackground, 2.36),
        miss(Dark, Some(Taupe), Some(Green), LinkOnBackground, 2.77),
        miss(Dark, Some(Taupe), Some(Indigo), LinkOnBackground, 1.97),
        miss(Dark, Some(Taupe), Some(Orange), LinkOnBackground, 2.68),
        miss(Dark, Some(Taupe), Some(Pink), LinkOnBackground, 2.50),
        miss(Dark, Some(Taupe), Some(Purple), LinkOnBackground, 2.23),
        miss(Dark, Some(Taupe), Some(Red), LinkOnBackground, 2.36),
        miss(Dark, Some(Taupe), Some(Rose), LinkOnBackground, 2.50),
        miss(Dark, Some(Taupe), Some(Sky), LinkOnBackground, 2.63),
        miss(Dark, Some(Taupe), Some(Teal), LinkOnBackground, 2.62),
        miss(Dark, Some(Taupe), Some(Violet), LinkOnBackground, 2.15),
    ]
};

impl RegistryMiss {
    /// Whether `pair` in `tokens` has this miss's registry colours.
    fn is(&self, theme: Theme, pair: ContrastPair, tokens: &Tokens) -> bool {
        if self.theme != theme || self.pair != pair {
            return false;
        }
        let palette = Palette::new()
            .base(self.base.unwrap_or_default())
            .theme_color(self.color.unwrap_or_default());
        let registry = Tokens::for_theme(theme, tokens.shadcn_style).with_palette(palette);
        pair.colors(&registry) == pair.colors(tokens)
    }
}

/// Reports, in a debug build, each pair of `tokens` under AA that is neither
/// accepted nor a registry miss, once per pair and theme. The colours are not
/// changed.
pub(crate) fn warn_low_contrast(ctx: &Context, tokens: &Tokens) {
    let theme = tokens.theme;
    if !cfg!(debug_assertions) {
        return;
    }
    for pair in ContrastPair::ALL {
        let ratio = pair.ratio(tokens);
        if ratio >= ContrastRatio::AA_TEXT
            || tokens.accepted_contrast.contains(&pair)
            || REGISTRY_MISSES.iter().any(|m| m.is(theme, pair, tokens))
        {
            continue;
        }
        let subject = egui::Id::NULL.with(("eggshell-ui-theme-contrast", theme, pair));
        crate::report(ctx, crate::Problem::LowContrast, Some(subject), || {
            format!(
                "{} is {ratio} in {theme:?} (AA text needs {})",
                pair.name(),
                ContrastRatio::AA_TEXT
            )
        });
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;
    use crate::theme::{Palette, Shadcn, ShadcnStyle};

    fn tokens(theme: Theme, base: BaseColor, color: ThemeColor) -> Tokens {
        Shadcn::new(ShadcnStyle::ALL[0])
            .palette(Palette::new().base(base).theme_color(color))
            .tokens(theme)
    }

    fn every_combination() -> impl Iterator<Item = (Theme, BaseColor, ThemeColor)> {
        [Theme::Light, Theme::Dark].into_iter().flat_map(|theme| {
            BaseColor::ALL.into_iter().flat_map(move |base| {
                ThemeColor::ALL
                    .into_iter()
                    .map(move |color| (theme, base, color))
            })
        })
    }

    #[test]
    fn text_pairs_reach_4_5_to_1_or_are_listed_misses() {
        let mut used = [false; REGISTRY_MISSES.len()];
        let mut unlisted = Vec::new();
        let mut worst: Vec<(ContrastPair, f32, String)> = ContrastPair::ALL
            .iter()
            .map(|pair| (*pair, f32::INFINITY, String::new()))
            .collect();
        for (theme, base, color) in every_combination() {
            let t = tokens(theme, base, color);
            for (pair, lowest, at) in &mut worst {
                let (_, surface) = pair.colors(&t);
                assert_eq!(
                    surface.a(),
                    255,
                    "{pair:?}: precondition: an opaque surface"
                );
                let ratio = f32::from(pair.ratio(&t));
                if ratio < *lowest {
                    *lowest = ratio;
                    *at = format!("{theme:?} {base:?} {color:?}");
                }
                if pair.ratio(&t) >= ContrastRatio::AA_TEXT {
                    continue;
                }
                let listed = REGISTRY_MISSES.iter().position(|m| {
                    m.theme == theme
                        && m.pair == *pair
                        && m.base.is_none_or(|b| b == base)
                        && m.color.is_none_or(|c| c == color)
                });
                match listed {
                    Some(i) => {
                        used[i] = true;
                        assert!(
                            (REGISTRY_MISSES[i].ratio - ratio).abs() < 0.006,
                            "{theme:?} {base:?} {color:?} {pair:?}: {ratio:.3}, listed {}",
                            REGISTRY_MISSES[i].ratio
                        );
                    }
                    None => {
                        unlisted.push(format!("{theme:?} {base:?} {color:?} {pair:?}: {ratio:.2}"))
                    }
                }
            }
        }
        println!("worst ratio per pair:");
        for (pair, lowest, at) in &worst {
            println!("  {}: {lowest:.2}:1 ({at})", pair.name());
        }
        assert!(
            unlisted.is_empty(),
            "under 4.5:1 and not listed: {unlisted:#?}"
        );
        let stale: Vec<usize> = (0..REGISTRY_MISSES.len()).filter(|i| !used[*i]).collect();
        assert!(
            stale.is_empty(),
            "listed misses that no longer occur: {stale:?}"
        );
    }
}
