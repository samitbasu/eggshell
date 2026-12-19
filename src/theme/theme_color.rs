use egui::{Color32, Theme};

use super::palette::Scheme;
use super::tokens::rgb;

/// One of shadcn's theme colours, which re-tints `primary` and
/// `primary-foreground`, the sidebar's, and the charts. [`Base`](Self::Base), the base color's own theme, is
/// shadcn's default. `ring` is not tinted:
/// the registry's coloured themes leave it to the base colour, so focus
/// rings are grey in every theme colour.
///
/// The registry's coloured themes also set `secondary` to a near-neutral
/// zinc (`oklch(0.967 0.001 286.375)` in light); the preset keeps the base
/// color's `secondary`, which differs by one to three 8-bit steps. Rose's
/// dark theme also sets `sidebar` to zinc's `oklch(0.21 0.006 285.885)`;
/// the preset keeps the base color's.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeColor {
    /// TODO(prose): the base colour's own theme, the default: near-black in
    /// light, light grey in dark, and grey charts.
    #[default]
    Base,
    /// `amber`.
    Amber,
    /// `blue`.
    Blue,
    /// `cyan`.
    Cyan,
    /// `emerald`.
    Emerald,
    /// `fuchsia`.
    Fuchsia,
    /// `green`.
    Green,
    /// `indigo`.
    Indigo,
    /// `lime`.
    Lime,
    /// `orange`.
    Orange,
    /// `pink`.
    Pink,
    /// `purple`.
    Purple,
    /// `red`.
    Red,
    /// `rose`.
    Rose,
    /// `sky`.
    Sky,
    /// `teal`.
    Teal,
    /// `violet`.
    Violet,
    /// `yellow`.
    Yellow,
}

impl ThemeColor {
    /// Every theme colour, in the registry's order.
    pub const ALL: [Self; 18] = [
        Self::Base,
        Self::Amber,
        Self::Blue,
        Self::Cyan,
        Self::Emerald,
        Self::Fuchsia,
        Self::Green,
        Self::Indigo,
        Self::Lime,
        Self::Orange,
        Self::Pink,
        Self::Purple,
        Self::Red,
        Self::Rose,
        Self::Sky,
        Self::Teal,
        Self::Violet,
        Self::Yellow,
    ];

    /// The theme colour's name, as shadcn's registry titles it.
    /// [`Base`](Self::Base) is titled after the base colour, which this
    /// does not know: it is "Base".
    pub fn name(self) -> &'static str {
        match self {
            Self::Base => "Base",
            Self::Amber => "Amber",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Emerald => "Emerald",
            Self::Fuchsia => "Fuchsia",
            Self::Green => "Green",
            Self::Indigo => "Indigo",
            Self::Lime => "Lime",
            Self::Orange => "Orange",
            Self::Pink => "Pink",
            Self::Purple => "Purple",
            Self::Red => "Red",
            Self::Rose => "Rose",
            Self::Sky => "Sky",
            Self::Teal => "Teal",
            Self::Violet => "Violet",
            Self::Yellow => "Yellow",
        }
    }

    /// shadcn's registry themes (`apps/v4/registry/themes.ts`, converted from
    /// oklch to sRGB); the base colour's own theme takes the base colour's.
    pub(crate) fn primary(self, theme: Theme, base: &Scheme) -> (Color32, Color32) {
        match (self.shades(), theme) {
            (None, _) => (base.primary, base.primary_foreground),
            (Some(shades), Theme::Light) => (rgb(shades.primary), rgb(shades.primary_foreground)),
            (Some(shades), Theme::Dark) => {
                (rgb(shades.dark_primary), rgb(shades.primary_foreground))
            }
        }
    }

    /// `sidebar-primary` and `sidebar-primary-foreground` in `theme`; the
    /// base color's own theme takes the base color's.
    pub(crate) fn sidebar_primary(self, theme: Theme, base: &Scheme) -> (Color32, Color32) {
        let Some(shades) = self.shades() else {
            return (base.sidebar_primary, base.sidebar_primary_foreground);
        };
        let ([light, dark], [light_foreground, dark_foreground]) =
            (shades.sidebar_primary, shades.sidebar_primary_foreground);
        match theme {
            Theme::Light => (rgb(light), rgb(light_foreground)),
            Theme::Dark => (rgb(dark), rgb(dark_foreground)),
        }
    }

    /// `chart-1` to `chart-5`, as the registry has them in both themes.
    pub(crate) fn charts(self, base: &Scheme) -> [Color32; 5] {
        self.shades()
            .map_or(base.charts, |shades| shades.charts.map(rgb))
    }

    /// The registry's light and dark `primary`, its `primary-foreground`
    /// (the same in both) and its charts; `None` for the base colour's own theme.
    fn shades(self) -> Option<Shades> {
        Some(match self {
            Self::Base => return None,
            Self::Amber => Shades {
                primary: 0xbb4d00,
                dark_primary: 0x973c00,
                primary_foreground: 0xfffbeb,
                charts: [0xffd230, 0xfe9a00, 0xe17100, 0xbb4d00, 0x973c00],
                sidebar_primary: [0xe17100, 0xfe9a00],
                sidebar_primary_foreground: [0xfffbeb, 0x461901],
            },
            Self::Blue => Shades {
                primary: 0x1447e6,
                dark_primary: 0x193cb8,
                primary_foreground: 0xeff6ff,
                charts: [0x8ec5ff, 0x2b7fff, 0x155dfc, 0x1447e6, 0x193cb8],
                sidebar_primary: [0x155dfc, 0x2b7fff],
                sidebar_primary_foreground: [0xeff6ff, 0xeff6ff],
            },
            Self::Cyan => Shades {
                primary: 0x007595,
                dark_primary: 0x005f78,
                primary_foreground: 0xecfeff,
                charts: [0x53eafd, 0x00b8db, 0x0092b8, 0x007595, 0x005f78],
                sidebar_primary: [0x0092b8, 0x00b8db],
                sidebar_primary_foreground: [0xecfeff, 0x053345],
            },
            Self::Emerald => Shades {
                primary: 0x007a55,
                dark_primary: 0x006045,
                primary_foreground: 0xecfdf5,
                charts: [0x5ee9b5, 0x00bc7d, 0x009966, 0x007a55, 0x006045],
                sidebar_primary: [0x009966, 0x00bc7d],
                sidebar_primary_foreground: [0xecfdf5, 0x002c22],
            },
            Self::Fuchsia => Shades {
                primary: 0xa800b7,
                dark_primary: 0x8a0194,
                primary_foreground: 0xfdf4ff,
                charts: [0xf4a8ff, 0xe12afb, 0xc800de, 0xa800b7, 0x8a0194],
                sidebar_primary: [0xc800de, 0xe12afb],
                sidebar_primary_foreground: [0xfdf4ff, 0xfdf4ff],
            },
            Self::Green => Shades {
                primary: 0x008236,
                dark_primary: 0x016630,
                primary_foreground: 0xf0fdf4,
                charts: [0x7bf1a8, 0x00c950, 0x00a63e, 0x008236, 0x016630],
                sidebar_primary: [0x00a63e, 0x00c950],
                sidebar_primary_foreground: [0xf0fdf4, 0xf0fdf4],
            },
            Self::Indigo => Shades {
                primary: 0x432dd7,
                dark_primary: 0x372aac,
                primary_foreground: 0xeef2ff,
                charts: [0xa3b3ff, 0x615fff, 0x4f39f6, 0x432dd7, 0x372aac],
                sidebar_primary: [0x4f39f6, 0x615fff],
                sidebar_primary_foreground: [0xeef2ff, 0xeef2ff],
            },
            Self::Lime => Shades {
                primary: 0x9ae600,
                dark_primary: 0x7ccf00,
                primary_foreground: 0x35530e,
                charts: [0xbbf451, 0x7ccf00, 0x5ea500, 0x497d00, 0x3c6300],
                sidebar_primary: [0x5ea500, 0x7ccf00],
                sidebar_primary_foreground: [0xf7fee7, 0x192e03],
            },
            Self::Orange => Shades {
                primary: 0xca3500,
                dark_primary: 0x9f2d00,
                primary_foreground: 0xfff7ed,
                charts: [0xffb86a, 0xff6900, 0xf54900, 0xca3500, 0x9f2d00],
                sidebar_primary: [0xf54900, 0xff6900],
                sidebar_primary_foreground: [0xfff7ed, 0xfff7ed],
            },
            Self::Pink => Shades {
                primary: 0xc6005c,
                dark_primary: 0xa3004c,
                primary_foreground: 0xfdf2f8,
                charts: [0xfda5d5, 0xf6339a, 0xe60076, 0xc6005c, 0xa3004c],
                sidebar_primary: [0xe60076, 0xf6339a],
                sidebar_primary_foreground: [0xfdf2f8, 0xfdf2f8],
            },
            Self::Purple => Shades {
                primary: 0x8200db,
                dark_primary: 0x6e11b0,
                primary_foreground: 0xfaf5ff,
                charts: [0xdab2ff, 0xad46ff, 0x9810fa, 0x8200db, 0x6e11b0],
                sidebar_primary: [0x9810fa, 0xad46ff],
                sidebar_primary_foreground: [0xfaf5ff, 0xfaf5ff],
            },
            Self::Red => Shades {
                primary: 0xc10007,
                dark_primary: 0x9f0712,
                primary_foreground: 0xfef2f2,
                charts: [0xffa2a2, 0xfb2c36, 0xe7000b, 0xc10007, 0x9f0712],
                sidebar_primary: [0xe7000b, 0xfb2c36],
                sidebar_primary_foreground: [0xfef2f2, 0xfef2f2],
            },
            Self::Rose => Shades {
                primary: 0xc70036,
                dark_primary: 0xa50036,
                primary_foreground: 0xfff1f2,
                charts: [0xffa1ad, 0xff2056, 0xec003f, 0xc70036, 0xa50036],
                sidebar_primary: [0xec003f, 0xff2056],
                sidebar_primary_foreground: [0xfff1f2, 0xfff1f2],
            },
            Self::Sky => Shades {
                primary: 0x0069a8,
                dark_primary: 0x00598a,
                primary_foreground: 0xf0f9ff,
                charts: [0x74d4ff, 0x00a6f4, 0x0084d1, 0x0069a8, 0x00598a],
                sidebar_primary: [0x0084d1, 0x00a6f4],
                sidebar_primary_foreground: [0xf0f9ff, 0x052f4a],
            },
            Self::Teal => Shades {
                primary: 0x00786f,
                dark_primary: 0x005f5a,
                primary_foreground: 0xf0fdfa,
                charts: [0x46ecd5, 0x00bba7, 0x009689, 0x00786f, 0x005f5a],
                sidebar_primary: [0x009689, 0x00bba7],
                sidebar_primary_foreground: [0xf0fdfa, 0x022f2e],
            },
            Self::Violet => Shades {
                primary: 0x7008e7,
                dark_primary: 0x5d0ec0,
                primary_foreground: 0xf5f3ff,
                charts: [0xc4b4ff, 0x8e51ff, 0x7f22fe, 0x7008e7, 0x5d0ec0],
                sidebar_primary: [0x7f22fe, 0x8e51ff],
                sidebar_primary_foreground: [0xf5f3ff, 0xf5f3ff],
            },
            Self::Yellow => Shades {
                primary: 0xfdc700,
                dark_primary: 0xf0b100,
                primary_foreground: 0x733e0a,
                charts: [0xffdf20, 0xf0b100, 0xd08700, 0xa65f00, 0x894b00],
                sidebar_primary: [0xd08700, 0xf0b100],
                sidebar_primary_foreground: [0xfefce8, 0xfefce8],
            },
        })
    }
}

struct Shades {
    primary: u32,
    dark_primary: u32,
    primary_foreground: u32,
    charts: [u32; 5],
    /// `sidebar-primary` in light and in dark.
    sidebar_primary: [u32; 2],
    /// `sidebar-primary-foreground` in light and in dark.
    sidebar_primary_foreground: [u32; 2],
}
