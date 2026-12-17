use crate::contract;
#[cfg(feature = "badge")]
use crate::contract::{BoxLook, Colors, Focus, Keyed, States};
#[cfg(feature = "notify")]
use crate::{TextSpec, Weight};
#[cfg(any(feature = "badge", feature = "notify"))]
use egui::Color32;
use egui::Theme;
#[cfg(any(feature = "badge", feature = "hover-card"))]
use std::time::Duration;

#[cfg(feature = "badge")]
use crate::owned::badge::variant;
use crate::theme::ShadcnStyle;
use crate::theme::{ContrastPair, FontSet, Palette, Tokens};

/// The shadcn/ui preset: the settings its light and dark halves are both
/// built from, so the two cannot drift apart.
///
/// ```
/// use eggshell_ui::{LayoutState, SharedLook};
/// use eggshell_ui::refine::Refinements;
/// use eggshell_ui::theme::{Palette, Shadcn, ShadcnStyle, ThemeColor};
///
/// let look: SharedLook = Shadcn::new(ShadcnStyle::Vega)
///     .palette(Palette::new().theme_color(ThemeColor::Blue))
///     .refinements(Refinements::eggshell())
///     .into();
/// let _layout = LayoutState::new(&look);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Shadcn {
    style: ShadcnStyle,
    palette: Palette,
    refinements: crate::refine::Refinements,
    font: Option<FontSet>,
    accepted_contrast: Vec<ContrastPair>,
}

impl Shadcn {
    /// The preset in `style`, in the neutral palette, with shadcn's look
    /// unrefined and, with the `fonts` feature, Geist.
    pub fn new(style: ShadcnStyle) -> Self {
        Self {
            style,
            palette: Palette::new(),
            refinements: crate::refine::Refinements::NONE,
            font: FontSet::bundled(),
            accepted_contrast: Vec::new(),
        }
    }

    /// This preset in `palette`'s colours.
    #[must_use]
    pub fn palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    /// This preset drawing `refinements` over the shadcn look.
    #[must_use]
    pub fn refinements(mut self, refinements: crate::refine::Refinements) -> Self {
        self.refinements = refinements;
        self
    }

    /// This preset drawing its text in `font`, or with `None` in egui's
    /// fonts as the application has set them.
    #[must_use]
    pub fn fonts(mut self, font: Option<FontSet>) -> Self {
        self.font = font;
        self
    }

    /// TODO(prose): this preset accepting `pair` under AA contrast, so that
    /// a [`LayoutState`](crate::LayoutState) given it does not warn about it.
    #[must_use]
    pub fn accept_contrast(mut self, pair: ContrastPair) -> Self {
        if !self.accepted_contrast.contains(&pair) {
            self.accepted_contrast.push(pair);
        }
        self
    }

    /// The tokens of the half for `theme`: the values its look is built
    /// from, to change before [`Look::new`](crate::Look::new) where the
    /// settings cannot say it.
    pub fn tokens(&self, theme: Theme) -> Tokens {
        let mut tokens = Tokens::for_theme(theme, self.style).with_palette(self.palette);
        tokens.refinements = self.refinements.clone();
        tokens.font = self.font.clone();
        tokens.accepted_contrast = self.accepted_contrast.clone();
        tokens
    }

    /// The half for `theme` as a [`Look`](crate::Look): for a single-theme
    /// application or a test.
    pub fn build(&self, theme: Theme) -> contract::Look {
        contract::Look::new(&self.tokens(theme))
    }

    /// Both halves, light and dark, as a layout's look.
    pub fn themed(&self) -> contract::Themed<std::sync::Arc<contract::Look>> {
        contract::Themed {
            light: std::sync::Arc::new(self.build(Theme::Light)),
            dark: std::sync::Arc::new(self.build(Theme::Dark)),
        }
    }

    /// A box's colours at rest and under the pointer, with the focused
    /// border, `focus-visible:border-ring`, over the page.
    #[cfg(feature = "badge")]
    fn states(t: &Tokens, rest: Colors, hover: Colors) -> States {
        States {
            focused: Colors {
                border: t.ring,
                ..rest
            },
            ..States::new(rest, hover, t.background)
        }
    }

    /// TODO(prose): the look of a notification, shadcn's Sonner over sonner's
    /// own sizes. From `ref/shadcn` (f50887a) and `ref/sonner` (v2.0.7,
    /// `src/styles.css`):
    /// - the card is `--normal-bg: popover`, `--normal-text:
    ///   popover-foreground` and `--normal-border: border` (`bases/radix/ui/
    ///   sonner.tsx` 69-71), 1 pt border, 16 pt padding, 6 pt between its
    ///   parts, `font-size: 13px` (styles.css 96-106), 356 pt wide and 14 pt
    ///   between cards, 3 shown, 24 pt from the window (`src/index.tsx`
    ///   22-37);
    /// - the shadow is `0 4px 12px rgba(0, 0, 0, 0.1)` (styles.css 101);
    /// - the sentence is the toast's title: `font-weight: 500`,
    ///   `line-height: 1.5` (styles.css 141-144);
    /// - the corners are `cn-toast`'s `rounded-2xl` in Vega, Nova, Maia, Luma
    ///   and Rhea, 1.8 times `--radius`, `rounded-none` in Lyra and Sera and
    ///   `rounded-md` in Mira (`style-vega.css` 1246, `style-nova.css` 1246,
    ///   `style-maia.css` 1247, `style-lyra.css` 1221, `style-mira.css` 1248,
    ///   `style-luma.css` 1269, `style-sera.css` 1237, `style-rhea.css` 1269);
    /// - an action's button is sonner's `[data-button]`: filled with
    ///   `--normal-text` under `--normal-bg`, 24 pt tall, `padding 0 8px`,
    ///   4 pt corners, 12 px at weight 500 (styles.css 181-202);
    /// - the × is sonner's `[data-close-button]`: a 20 pt circle with a 1 pt
    ///   border on the card's top-left corner, moved out by 35 % of itself
    ///   (styles.css 1-12, 219-246), in `gray12` over `gray4` and `gray2` /
    ///   `gray5` under the pointer in the light theme (the gray scale, 3-25),
    ///   and in `--normal-text` over `--normal-border`, with `hsl(0 0% 12%)`
    ///   and `hsl(0 0% 25%)` under the pointer, in the dark (styles.css 520-
    ///   536).
    #[cfg(feature = "notify")]
    pub(crate) fn notify(t: &Tokens, base: &contract::Base<'_>) -> crate::owned::notify::Look {
        let mut notify = crate::owned::notify::Look::from_base(base);
        notify.fill = t.popover;
        notify.border = t.border;
        notify.text = t.popover_foreground;
        notify.border_width = 1.0;
        notify.radius = match t.shadcn_style {
            #[cfg(feature = "style-vega")]
            ShadcnStyle::Vega => contract::corner(t.radius.lg() * 1.8),
            #[cfg(feature = "style-nova")]
            ShadcnStyle::Nova => contract::corner(t.radius.lg() * 1.8),
            #[cfg(feature = "style-maia")]
            ShadcnStyle::Maia => contract::corner(t.radius.lg() * 1.8),
            #[cfg(feature = "style-lyra")]
            ShadcnStyle::Lyra => 0,
            #[cfg(feature = "style-mira")]
            ShadcnStyle::Mira => t.radius_md(),
            #[cfg(feature = "style-luma")]
            ShadcnStyle::Luma => contract::corner(t.radius.lg() * 1.8),
            #[cfg(feature = "style-sera")]
            ShadcnStyle::Sera => 0,
            #[cfg(feature = "style-rhea")]
            ShadcnStyle::Rhea => contract::corner(t.radius.lg() * 1.8),
        };
        notify.shadow = Some(egui::Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(26),
        });
        notify.role = TextSpec {
            size: 13.0,
            line_height: 19.5,
            ..t.text_role_at(Weight::Medium)
        };
        notify
    }

    /// TODO(prose): the skeleton's look: shadcn's `Skeleton`, `bg-muted
    /// rounded-md animate-pulse`: the muted fill, the radius of its style
    /// (square in Lyra) and Tailwind's two-second pulse down to half.
    #[cfg(feature = "skeleton")]
    pub(crate) fn skeleton(t: &Tokens, base: &contract::Base<'_>) -> crate::owned::skeleton::Look {
        let mut skeleton = crate::owned::skeleton::Look::from_base(base);
        skeleton.fill = t.muted;
        skeleton.radius = t.radius_md();
        skeleton
    }

    /// The badge and chip look, after shadcn/ui's Badge in the preset's
    /// style (`cn-badge` in `style-*.css`): `h-5 gap-1 border
    /// border-transparent px-2 py-0.5 text-xs font-medium`, `pl-1.5` beside a
    /// leading icon and `pr-1.5` before a trailing one, `[&>svg]:size-3`,
    /// `rounded-4xl` in Vega, Nova and Maia (`style-nova.css` 96,
    /// `style-maia.css` 96),
    /// `rounded-none` in Lyra and Sera (`style-sera.css` 92), `rounded-full`
    /// in Mira (`style-mira.css` 96), `rounded-3xl` in Luma (`style-luma.css`
    /// 556) and `rounded-2xl` in Rhea
    /// (`style-rhea.css` 556), and the base's
    /// `focus-visible:border-ring focus-visible:ring-[3px] ring-ring/50`. A
    /// chip's hover is the variant's `[a]:hover:` look.
    ///
    /// TODO(prose)
    ///
    /// ```
    /// use eggshell_ui::owned::badge::variant;
    /// use eggshell_ui::theme::Shadcn;
    ///
    /// let shadcn = Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega);
    /// let badge = shadcn
    ///     .build(egui::Theme::Light)
    ///     .badge;
    /// assert_eq!(badge.variants.default_key(), variant::DEFAULT);
    /// ```
    #[cfg(feature = "badge")]
    pub(crate) fn badge(t: &Tokens, base: &contract::Base<'_>) -> crate::owned::badge::Look {
        let dark = t.theme == Theme::Dark;
        let clear = Color32::TRANSPARENT;
        let flat = |fill, text| Colors {
            fill,
            border: clear,
            text,
        };
        let ring = Focus {
            width: 3.0,
            color: t.ring.gamma_multiply(0.5),
        };
        let look = |rest: Colors, hover: Colors, focus: Focus| {
            let mut look = BoxLook::new(Self::states(t, rest, hover)).bordered(1.0);
            look.paint.focus = Some(focus);
            look
        };
        let tint = |light: f32, deep: f32| {
            t.destructive
                .gamma_multiply(if dark { deep } else { light })
        };
        let outline = Colors {
            fill: clear,
            border: t.border,
            text: t.foreground,
        };
        let mut badge = crate::owned::badge::Look::from_base(base);
        badge.variants = Keyed::new(
            variant::DEFAULT,
            look(
                flat(t.primary, t.primary_foreground),
                flat(t.primary.gamma_multiply(0.8), t.primary_foreground),
                ring,
            ),
        )
        .with(
            variant::SECONDARY,
            look(
                flat(t.secondary, t.secondary_foreground),
                flat(t.secondary.gamma_multiply(0.8), t.secondary_foreground),
                ring,
            ),
        )
        .with(
            variant::OUTLINE,
            look(
                outline,
                Colors {
                    fill: t.muted,
                    text: t.muted_foreground,
                    ..outline
                },
                ring,
            ),
        )
        .with(
            variant::DESTRUCTIVE,
            look(
                flat(tint(0.1, 0.2), t.destructive),
                flat(tint(0.2, 0.2), t.destructive),
                Focus {
                    color: tint(0.2, 0.4),
                    ..ring
                },
            ),
        );
        badge.transition = Duration::from_millis(150);
        badge
    }

    /// TODO(prose): the hover card's look: shadcn's `HoverCardContent`
    /// (`w-64 rounded-lg bg-popover p-4 shadow-md duration-100`, 4 pt below,
    /// centred) in this preset's colours, with Radix's 700/300 ms delays.
    #[cfg(feature = "hover-card")]
    pub(crate) fn hover_card(
        t: &Tokens,
        base: &contract::Base<'_>,
    ) -> crate::owned::hover_card::Look {
        let mut card = crate::owned::hover_card::Look::from_base(base);
        card.radius = t.radius_lg();
        card.transition = Duration::from_millis(100);
        card
    }
}

impl From<Shadcn> for contract::Themed<std::sync::Arc<contract::Look>> {
    fn from(shadcn: Shadcn) -> Self {
        shadcn.themed()
    }
}

impl From<Shadcn> for crate::SharedLook {
    fn from(shadcn: Shadcn) -> Self {
        Self::new(shadcn.themed())
    }
}
