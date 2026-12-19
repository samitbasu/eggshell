use crate::contract::{
    Extent, Focus, Padding, Points, Radius, RadiusScale, RadiusStep, Spacing, TextScale, TextSize,
    TextStep, Units,
};
use crate::{TextSpec, Weight};
use egui::epaint::FontColorTransferFunction;
use egui::{Color32, Shadow, Theme, Vec2};

use super::palette::{Palette, Scheme};
use super::styles::{ControlRadius, Elevation, PartCorners, ShadcnStyle};
use super::{ContrastPair, FontSet};

/// A colour from `0xRRGGBB`.
pub(crate) const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Every value one half of a shadcn preset is made of. All fields are
/// public: start from [`Shadcn::tokens`](crate::theme::Shadcn::tokens),
/// override what the application does differently, and build the half with
/// [`Shadcn::look`](crate::theme::Shadcn::look).
///
/// Colour names are shadcn's CSS variables.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Tokens {
    /// `--background`.
    pub background: Color32,
    /// `--foreground`.
    pub foreground: Color32,
    /// `--card`.
    pub card: Color32,
    /// `--card-foreground`.
    pub card_foreground: Color32,
    /// `--popover`.
    pub popover: Color32,
    /// `--popover-foreground`.
    pub popover_foreground: Color32,
    /// `--primary`.
    pub primary: Color32,
    /// `--primary-foreground`.
    pub primary_foreground: Color32,
    /// `--secondary`.
    pub secondary: Color32,
    /// `--secondary-foreground`.
    pub secondary_foreground: Color32,
    /// `--muted`.
    pub muted: Color32,
    /// `--muted-foreground`.
    pub muted_foreground: Color32,
    /// `--accent`.
    pub accent: Color32,
    /// `--accent-foreground`.
    pub accent_foreground: Color32,
    /// `--destructive`.
    pub destructive: Color32,
    /// The text on `destructive` (`text-white`).
    pub destructive_foreground: Color32,
    /// A positive outcome. Not a shadcn variable: the Tailwind green
    /// that `destructive` is the red of.
    pub success: Color32,
    /// The text on `success`.
    pub success_foreground: Color32,
    /// A caution: the Tailwind amber.
    pub warning: Color32,
    /// The text on `warning`.
    pub warning_foreground: Color32,
    /// Neutral news: the Tailwind sky.
    pub info: Color32,
    /// The text on `info`.
    pub info_foreground: Color32,
    /// `--border`.
    pub border: Color32,
    /// `--input`.
    pub input: Color32,
    /// `--ring`.
    pub ring: Color32,
    /// `--sidebar`.
    pub sidebar: Color32,
    /// `--sidebar-foreground`.
    pub sidebar_foreground: Color32,
    /// `--sidebar-primary`.
    pub sidebar_primary: Color32,
    /// `--sidebar-primary-foreground`.
    pub sidebar_primary_foreground: Color32,
    /// `--sidebar-accent`.
    pub sidebar_accent: Color32,
    /// `--sidebar-accent-foreground`.
    pub sidebar_accent_foreground: Color32,
    /// `--sidebar-border`.
    pub sidebar_border: Color32,
    /// `--sidebar-ring`.
    pub sidebar_ring: Color32,
    /// `--chart-1`.
    pub chart_1: Color32,
    /// `--chart-2`.
    pub chart_2: Color32,
    /// `--chart-3`.
    pub chart_3: Color32,
    /// `--chart-4`.
    pub chart_4: Color32,
    /// `--chart-5`.
    pub chart_5: Color32,
    /// The shadcn style these sizes belong to.
    pub shadcn_style: ShadcnStyle,
    /// TODO(prose): `--spacing`, the points of one spacing unit.
    pub spacing: Spacing,
    /// `--radius` and the steps derived from it: `rounded-lg` is the base,
    /// `rounded-md` 0.8 times it and `rounded-sm` 0.6 times.
    pub radius: RadiusScale,
    /// TODO(prose): Tailwind's text sizes, `text-xs` to `text-lg`.
    pub text: TextScale,
    /// TODO(prose): the step of `text` every control's text is: `text-sm`, or `text-xs`.
    pub control_text: TextStep,
    /// TODO(prose): the height of buttons, inputs and selects in spacing units (`h-9`).
    pub control_units: Units,
    /// TODO(prose): a button's padding in spacing units (`px-4 py-2`).
    pub button_padding: Padding<Units>,
    /// TODO(prose): an input's and a select's padding in spacing units (`px-2.5 py-1`).
    pub input_padding: Padding<Units>,
    /// TODO(prose): the inline padding of eggshell's own smaller fields, which
    /// shadcn does not name, in spacing units: a `sm` field's and a number field's
    /// value's, and one unit more than an `xs` field's.
    pub own_input_padding_x: Units,
    /// TODO(prose): the gap between a control's children in spacing units (`gap-2`).
    pub control_gap: Units,
    /// TODO(prose): the side of an icon in a button or a segmented cell in spacing units (`size-4`).
    pub icon_size: Units,
    /// TODO(prose): the left and right padding of a toggle in spacing units.
    pub toggle_padding_x: Units,
    /// The width of the focus ring (`ring-[3px]`).
    pub ring_width: Points,
    /// The corner radius of a checkbox.
    pub checkbox_radius: Radius,
    /// TODO(prose): the thickness of the slider's track in spacing units (`h-1.5`).
    pub slider_track: Units,
    /// The corner radius of the slider's track and thumb.
    pub slider_radius: Radius,
    /// The width of the ring around the slider thumb under the pointer and
    /// with focus (`hover:ring-4`).
    pub slider_halo: Points,
    /// TODO(prose): the padding of a tab list cell in spacing units.
    pub cell_padding: Padding<Units>,
    /// TODO(prose): the padding between a popup and its items in spacing units (`p-1`).
    pub popup_padding: Units,
    /// TODO(prose): the padding of an item in a popup in spacing units (`px-2 py-1.5`).
    pub item_padding: Padding<Units>,
    /// Whether controls are shadowed.
    pub elevation: Elevation,
    /// The step of [`radius`](Self::radius) controls of the default size
    /// are rounded at.
    pub control_radius: ControlRadius,
    /// Whether the style's own parts are rounded at [`radius`](Self::radius)'s
    /// steps or square.
    pub part_corners: PartCorners,
    /// A switch's track (`h-[1.15rem] w-8`).
    pub switch_track: Extent,
    /// TODO(prose): a switch's thumb diameter at the default track in spacing units (`size-4`).
    pub switch_thumb: Units,
    /// TODO(prose): the slider thumb's height in spacing units: shadcn's `size-4`. Its
    /// width keeps the sheet's ratio, so Luma's `h-4 w-6` thumb is a pill.
    pub slider_thumb: Units,
    /// The track of a checked switch.
    pub switch_track_on: Color32,
    /// The track of an unchecked switch.
    pub switch_track_off: Color32,
    /// The thumb of a checked switch.
    pub switch_thumb_on: Color32,
    /// The thumb of an unchecked switch.
    pub switch_thumb_off: Color32,
    /// The padding of a tab list or toggle group around its cells (`p-[3px]`).
    pub list_padding: Points,
    /// `shadow-xs`.
    pub shadow_xs: Shadow,
    /// `shadow-sm`.
    pub shadow_sm: Shadow,
    /// `shadow-md`, without its negative spread.
    pub shadow_md: Shadow,
    /// `shadow-lg`, without its negative spread.
    pub shadow_lg: Shadow,
    /// `shadow-xl`, without its negative spread.
    pub shadow_xl: Shadow,
    /// `shadow-2xl`, without its negative spread.
    pub shadow_2xl: Shadow,
    /// TODO(prose): `--font-sans`: the font a [`LayoutState`](crate::LayoutState) given these tokens
    /// registers, or `None` to leave egui's fonts alone.
    pub font: Option<FontSet>,
    /// The weight of buttons, toggles, tabs and key chips (`font-medium`).
    pub control_weight: Weight,
    /// TODO(prose): the pairs under AA contrast the application accepts:
    /// a [`LayoutState`](crate::LayoutState) given these tokens warns about the others in a
    /// debug build.
    pub accepted_contrast: Vec<ContrastPair>,
    /// The weight of a label (`.cn-label`): beside a checkbox, radio button
    /// or switch, and over a group of menu items.
    pub label_weight: Weight,
    /// eggshell's refinements of the shadcn look that a style of these
    /// tokens draws: none unless set.
    pub refinements: crate::refine::Refinements,
    /// How glyph coverage becomes the text colour's alpha (egui's
    /// `TextOptions::color_transfer_function`): `coverage^0.85` in light and
    /// `coverage^0.7` in dark, which match how heavy Chrome draws text; egui's
    /// own defaults (linear in light, `2c - c²` in dark) draw it lighter in
    /// light and heavier in dark.
    pub text_coverage: FontColorTransferFunction,
    /// TODO(prose): the egui theme these colours are for: light or dark.
    pub theme: Theme,
}

impl Tokens {
    /// The neutral light palette, in `style`.
    pub(crate) fn light(style: ShadcnStyle) -> Self {
        Self {
            destructive: rgb(0xe7000b),
            destructive_foreground: Color32::WHITE,
            success: rgb(0x008236),
            success_foreground: rgb(0xfafafa),
            warning: rgb(0xbb4d00),
            warning_foreground: rgb(0xfafafa),
            info: rgb(0x0069a8),
            info_foreground: rgb(0xfafafa),
            theme: Theme::Light,
            ..Self::sizes(style)
        }
        .with_palette(Palette::new())
    }

    /// The neutral dark palette, in `style`.
    pub(crate) fn dark(style: ShadcnStyle) -> Self {
        Self {
            destructive: rgb(0xff6467),
            destructive_foreground: Color32::WHITE,
            success: rgb(0x05df72),
            success_foreground: rgb(0x032e15),
            warning: rgb(0xffb900),
            warning_foreground: rgb(0x461901),
            info: rgb(0x00bcff),
            info_foreground: rgb(0x052f4a),
            text_coverage: FontColorTransferFunction::Gamma(0.7),
            theme: Theme::Dark,
            ..Self::sizes(style)
        }
        .with_palette(Palette::new())
    }

    /// The tokens for `theme`, in `style`.
    pub(crate) fn for_theme(theme: Theme, style: ShadcnStyle) -> Self {
        match theme {
            Theme::Light => Self::light(style),
            Theme::Dark => Self::dark(style),
        }
    }

    /// The values the two themes share, in `style`; its colours are
    /// placeholders.
    fn sizes(style: ShadcnStyle) -> Self {
        let none = Color32::TRANSPARENT;
        let mut tokens = Self {
            background: none,
            foreground: none,
            card: none,
            card_foreground: none,
            popover: none,
            popover_foreground: none,
            primary: none,
            primary_foreground: none,
            secondary: none,
            secondary_foreground: none,
            muted: none,
            muted_foreground: none,
            accent: none,
            accent_foreground: none,
            destructive: none,
            destructive_foreground: none,
            success: none,
            success_foreground: none,
            warning: none,
            warning_foreground: none,
            info: none,
            info_foreground: none,
            border: none,
            input: none,
            ring: none,
            sidebar: none,
            sidebar_foreground: none,
            sidebar_primary: none,
            sidebar_primary_foreground: none,
            sidebar_accent: none,
            sidebar_accent_foreground: none,
            sidebar_border: none,
            sidebar_ring: none,
            chart_1: none,
            chart_2: none,
            chart_3: none,
            chart_4: none,
            chart_5: none,
            shadcn_style: style,
            spacing: Spacing::DEFAULT,
            radius: RadiusScale::new(0.0),
            text: TextScale::default(),
            control_text: TextStep::Sm,
            control_units: Units::default(),
            button_padding: Padding::default(),
            input_padding: Padding::default(),
            own_input_padding_x: Units::default(),
            control_gap: Units::default(),
            icon_size: Units::default(),
            toggle_padding_x: Units::default(),
            ring_width: Points::default(),
            checkbox_radius: Radius::Points(0),
            slider_track: Units::default(),
            slider_radius: Radius::Points(0),
            slider_halo: Points::default(),
            cell_padding: Padding::default(),
            popup_padding: Units::default(),
            item_padding: Padding::default(),
            elevation: Elevation::Raised,
            control_radius: ControlRadius::Md,
            part_corners: PartCorners::Scaled,
            switch_track: Extent::new(Points::new(32.0), Points::new(18.4)),
            switch_thumb: Units::new(4.0),
            slider_thumb: Units::default(),
            switch_track_on: none,
            switch_track_off: none,
            switch_thumb_on: none,
            switch_thumb_off: none,
            list_padding: Points::default(),
            shadow_xs: Shadow {
                offset: [0, 1],
                blur: 2,
                spread: 0,
                color: Color32::from_black_alpha(13),
            },
            shadow_sm: Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: Color32::from_black_alpha(26),
            },
            shadow_md: Shadow {
                offset: [0, 4],
                blur: 6,
                spread: 0,
                color: Color32::from_black_alpha(26),
            },
            shadow_lg: Shadow {
                offset: [0, 10],
                blur: 15,
                spread: 0,
                color: Color32::from_black_alpha(26),
            },
            shadow_xl: Shadow {
                offset: [0, 20],
                blur: 25,
                spread: 0,
                color: Color32::from_black_alpha(26),
            },
            shadow_2xl: Shadow {
                offset: [0, 25],
                blur: 50,
                spread: 0,
                color: Color32::from_black_alpha(64),
            },
            font: FontSet::bundled(),
            control_weight: Weight::Normal,
            label_weight: Weight::Normal,
            accepted_contrast: Vec::new(),
            refinements: crate::refine::Refinements::NONE,
            text_coverage: FontColorTransferFunction::Gamma(0.85),
            theme: Theme::Light,
        };
        style.shape(&mut tokens);
        tokens
    }

    /// TODO(prose): the height of buttons, inputs and selects in points at the tokens' spacing.
    pub fn control_height(&self) -> f32 {
        self.points(self.control_units)
    }

    /// TODO(prose): `units` spacing units in points at the tokens' spacing.
    pub fn points(&self, units: Units) -> f32 {
        self.spacing.points(units.into())
    }

    /// TODO(prose): [`points`](Self::points) of both sides of `padding`.
    pub fn points_vec(&self, padding: Padding<Units>) -> Vec2 {
        Vec2::new(self.points(padding.x), self.points(padding.y))
    }

    /// TODO(prose): the keyboard focus ring every control draws unless its
    /// look names its own: `ring-[3px] ring-ring/50` at the style's ring width.
    pub fn focus(&self) -> Focus {
        Focus {
            width: self.ring_width,
            color: self.ring.gamma_multiply(0.5),
        }
    }

    /// The points of `step` on one of the style's own parts: the step of
    /// [`radius`](Self::radius), or zero where the style's parts are square.
    pub fn part_radius(&self, step: RadiusStep) -> f32 {
        match self.part_corners {
            PartCorners::Scaled => self.radius.step(step),
            PartCorners::Square => 0.0,
        }
    }

    /// `rounded-md` on one of the style's own parts.
    pub fn radius_md(&self) -> Radius {
        Radius::of(self.part_radius(RadiusStep::Md))
    }

    /// The radius of buttons, toggles, inputs and selects of the default
    /// size: [`control_radius`](Self::control_radius)'s step.
    pub fn radius_control(&self) -> Radius {
        match self.control_radius {
            ControlRadius::Md => self.radius_md(),
            ControlRadius::Lg => self.radius_lg(),
            ControlRadius::Xl2 => Radius::of(self.part_radius(RadiusStep::Xl2)),
            ControlRadius::Xl4 => Radius::of(self.part_radius(RadiusStep::Xl4)),
        }
    }

    /// The radius of buttons and toggles smaller than the default.
    pub fn radius_control_small(&self) -> Radius {
        match self.control_radius {
            ControlRadius::Md | ControlRadius::Lg => self.radius_md(),
            ControlRadius::Xl2 | ControlRadius::Xl4 => self.radius_control(),
        }
    }

    /// `rounded-sm` on one of the style's own parts.
    pub fn radius_sm(&self) -> Radius {
        Radius::of(self.part_radius(RadiusStep::Sm))
    }

    /// `rounded-lg`, the base radius, on one of the style's own parts.
    pub fn radius_lg(&self) -> Radius {
        Radius::of(self.part_radius(RadiusStep::Lg))
    }

    /// `accent/50`: the hover fill of a row on the page background, a step
    /// under [`accent`](Self::accent), which marks the selected row.
    pub fn accent_50(&self) -> Color32 {
        self.accent.gamma_multiply(0.5)
    }

    /// `muted/50`: the hover fill of a table row; selected is `muted`.
    pub fn muted_50(&self) -> Color32 {
        self.muted.gamma_multiply(0.5)
    }

    /// `secondary/80`: a secondary button under the pointer.
    pub fn secondary_80(&self) -> Color32 {
        self.secondary.gamma_multiply(0.8)
    }

    /// `primary/90`: a primary button under the pointer.
    pub fn primary_90(&self) -> Color32 {
        self.primary.gamma_multiply(0.9)
    }

    /// `destructive/90`: a destructive button under the pointer.
    pub fn destructive_90(&self) -> Color32 {
        self.destructive.gamma_multiply(0.9)
    }

    /// `destructive/60`: a destructive button at rest in the dark theme.
    pub fn destructive_60(&self) -> Color32 {
        self.destructive.gamma_multiply(0.6)
    }

    /// `background/20`: a key chip on a tooltip in the light theme.
    pub fn background_20(&self) -> Color32 {
        self.background.gamma_multiply(0.2)
    }

    /// `background/10`: a key chip on a tooltip in the dark theme.
    pub fn background_10(&self) -> Color32 {
        self.background.gamma_multiply(0.1)
    }

    /// `input/30`: the fill of inputs, outline buttons and unchecked boxes in
    /// the dark theme.
    pub fn input_30(&self) -> Color32 {
        self.input.gamma_multiply(0.3)
    }

    /// TODO(prose): the colours of each tone: the status tokens.
    pub fn tones(&self) -> crate::contract::Tones {
        let on = |tone, foreground| crate::contract::ToneColors { tone, foreground };
        crate::contract::Tones {
            info: on(self.info, self.info_foreground),
            success: on(self.success, self.success_foreground),
            warning: on(self.warning, self.warning_foreground),
        }
    }

    /// `input/50`: an outline button under the pointer in the dark theme.
    pub fn input_50(&self) -> Color32 {
        self.input.gamma_multiply(0.5)
    }

    /// TODO(prose): these tokens with `palette`'s colours for their
    /// [`theme`](Self::theme): every colour shadcn's base and
    /// theme colours set, and the switch's, which follow them. The semantic
    /// colours (`destructive`, `success`, `warning`, `info`) are kept.
    #[must_use]
    pub(crate) fn with_palette(self, palette: Palette) -> Self {
        let theme = self.theme;
        let Scheme {
            background,
            foreground,
            card,
            card_foreground,
            popover,
            popover_foreground,
            primary,
            primary_foreground,
            secondary,
            secondary_foreground,
            muted,
            muted_foreground,
            accent,
            accent_foreground,
            border,
            input,
            ring,
            sidebar,
            sidebar_foreground,
            sidebar_primary,
            sidebar_primary_foreground,
            sidebar_accent,
            sidebar_accent_foreground,
            sidebar_border,
            sidebar_ring,
            charts: [chart_1, chart_2, chart_3, chart_4, chart_5],
        } = palette.scheme(theme);
        let (switch_track_off, switch_thumb_on, switch_thumb_off) = match theme {
            Theme::Light => (input, background, background),
            Theme::Dark => (input.gamma_multiply(0.8), primary_foreground, foreground),
        };
        Self {
            background,
            foreground,
            card,
            card_foreground,
            popover,
            popover_foreground,
            primary,
            primary_foreground,
            secondary,
            secondary_foreground,
            muted,
            muted_foreground,
            accent,
            accent_foreground,
            border,
            input,
            ring,
            sidebar,
            sidebar_foreground,
            sidebar_primary,
            sidebar_primary_foreground,
            sidebar_accent,
            sidebar_accent_foreground,
            sidebar_border,
            sidebar_ring,
            chart_1,
            chart_2,
            chart_3,
            chart_4,
            chart_5,
            switch_track_on: primary,
            switch_track_off,
            switch_thumb_on,
            switch_thumb_off,
            ..self
        }
    }

    /// `shadow-xs` on a control, or none in a flat style.
    pub fn control_shadow(&self) -> Shadow {
        self.elevation
            .shadow(self.shadow_xs)
            .unwrap_or(Shadow::NONE)
    }

    /// The text role of controls: the token's size on its line height, at
    /// `weight`.
    pub fn text_role_at(&self, weight: Weight) -> TextSpec {
        TextSpec {
            weight,
            ..self.text_role()
        }
    }

    /// TODO(prose): the size and line height of every control's text.
    pub fn control_text_size(&self) -> TextSize {
        self.text.step(self.control_text)
    }

    /// The text role of controls: the token's size on its line height.
    pub fn text_role(&self) -> TextSpec {
        let TextSize { size, line_height } = self.control_text_size();
        TextSpec {
            size: size.into(),
            line_height: line_height.into(),
            family: egui::FontFamily::Proportional,
            weight: Weight::Normal,
        }
    }

    /// The thumb of a switch whose track is `track`: the default thumb's
    /// proportion of the track's height.
    pub fn switch_thumb_for(&self, track: Vec2) -> f32 {
        track.y * self.points(self.switch_thumb) / f32::from(self.switch_track.height)
    }
}
