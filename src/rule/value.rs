//! What a recorded setting is given: a literal, a token, or an op over
//! values, resolved against the [`Tokens`] when the rule is applied.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::{Color32, Shadow};

use crate::contract::{RadiusStep, TextSize};
use crate::theme::Tokens;
use crate::{Opacity, Progress};

/// An `f32` compared and hashed by its bits.
#[derive(Clone, Copy, Debug)]
pub struct F32(pub(crate) f32);

impl PartialEq for F32 {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

impl Eq for F32 {}

impl Hash for F32 {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

/// Data a recorded value shares: a `'static` table's, or one recorded at run
/// time. Compared and hashed by what it holds.
#[derive(Debug)]
// Exhaustive: static or owned, as `Cow` is.
pub enum Shared<T: ?Sized + 'static> {
    Static(&'static T),
    Owned(Arc<T>),
}

impl<T> Shared<T> {
    pub(crate) fn new(value: T) -> Self {
        Self::Owned(Arc::new(value))
    }
}

impl<T> From<Vec<T>> for Shared<[T]> {
    fn from(values: Vec<T>) -> Self {
        Self::Owned(values.into())
    }
}

impl<T: ?Sized> Clone for Shared<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Static(value) => Self::Static(value),
            Self::Owned(value) => Self::Owned(value.clone()),
        }
    }
}

impl<T: ?Sized> std::ops::Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        match self {
            Self::Static(value) => value,
            Self::Owned(value) => value,
        }
    }
}

impl<T: ?Sized + PartialEq> PartialEq for Shared<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T: ?Sized + Eq> Eq for Shared<T> {}

impl<T: ?Sized + Hash> Hash for Shared<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}

/// A type a [`Value`] can hold: its tokens, its ops, and an exact equality and
/// hash for its literals.
pub trait Kind: Copy + std::fmt::Debug + 'static {
    type Token: Copy + std::fmt::Debug + Eq + Hash;
    type Op: std::fmt::Debug + Eq + Hash + 'static;
    fn token(token: Self::Token, k: &Tokens) -> Self;
    fn op(op: &Self::Op, k: &Tokens) -> Self;
    fn same(&self, other: &Self) -> bool;
    fn key<H: Hasher>(&self, state: &mut H);
    #[cfg(feature = "inspect")]
    fn describe_literal(&self, out: &mut String) {
        out.push_str(&format!("{self:?}"));
    }
    #[cfg(feature = "inspect")]
    fn token_name(token: Self::Token) -> &'static str;
    /// Writes `op`, in brackets if it is an `operand` of an op written
    /// between its operands.
    #[cfg(feature = "inspect")]
    fn describe_op(op: &Self::Op, out: &mut String, operand: bool);
}

/// What a rule's setter is given: a literal, a token of the look the rule
/// is resolved in, such as [`k::primary`], or an op over values, such as
/// `k::ring.gamma_multiply(Opacity::new(0.5))`. A literal converts into one, so
/// a setter takes `2.0` or `Color32::RED` as well.
#[derive(Debug)]
pub struct Value<T: Kind>(pub(crate) Spec<T>);

/// What a [`Value`] holds.
#[derive(Debug)]
pub(crate) enum Spec<T: Kind> {
    Lit(T),
    Token(T::Token),
    Op(Shared<T::Op>),
}

impl<T: Kind> Value<T> {
    /// The value, given the tokens `k`.
    pub(crate) fn get(&self, k: &Tokens) -> T {
        match &self.0 {
            Spec::Lit(value) => *value,
            Spec::Token(token) => T::token(*token, k),
            Spec::Op(op) => T::op(op, k),
        }
    }

    pub(crate) const fn token(token: T::Token) -> Self {
        Self(Spec::Token(token))
    }

    fn op(op: T::Op) -> Self {
        Self(Spec::Op(Shared::new(op)))
    }

    /// Whether this is a literal, which names no token.
    #[cfg(feature = "inspect")]
    pub(crate) fn is_literal(&self) -> bool {
        matches!(self.0, Spec::Lit(_))
    }

    /// The value as a rule wrote it, for the inspector: a token by its name
    /// in [`k`], such as `radius.md`, an op in short, such as `muted / 50%`
    /// or `mix(primary, background, 0.2)`, and a literal as the inspector
    /// writes a resolved value. With the `inspect` feature only.
    #[cfg(feature = "inspect")]
    pub fn describe(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, false);
        out
    }

    #[cfg(feature = "inspect")]
    fn write(&self, out: &mut String, operand: bool) {
        match &self.0 {
            Spec::Lit(value) => value.describe_literal(out),
            Spec::Token(token) => out.push_str(T::token_name(*token)),
            Spec::Op(op) => T::describe_op(op, out, operand),
        }
    }
}

/// `x` to three places, without a trailing `.0`.
#[cfg(feature = "inspect")]
fn number(x: f32) -> String {
    format!("{}", (x * 1000.0).round() / 1000.0)
}

/// Writes `parts` in turn, each a value or `[text]`. An `infix` op is in
/// brackets if it is itself an operand, and brackets an `infix` operand, as
/// a `postfix` op does; a `call` op's arguments need none.
#[cfg(feature = "inspect")]
macro_rules! describe {
    (@infix $out:expr, $operand:expr; $($part:tt)*) => {{
        if $operand {
            $out.push('(');
        }
        describe!(@parts $out, true; $($part)*);
        if $operand {
            $out.push(')');
        }
    }};
    (@postfix $out:expr; $($part:tt)*) => {
        describe!(@parts $out, true; $($part)*)
    };
    (@call $out:expr; $($part:tt)*) => {
        describe!(@parts $out, false; $($part)*)
    };
    (@parts $out:expr, $inner:expr;) => {};
    (@parts $out:expr, $inner:expr; [$text:expr] $($rest:tt)*) => {{
        $out.push_str(&$text);
        describe!(@parts $out, $inner; $($rest)*);
    }};
    (@parts $out:expr, $inner:expr; $value:ident $($rest:tt)*) => {{
        $value.write($out, $inner);
        describe!(@parts $out, $inner; $($rest)*);
    }};
}

impl<T: Kind> Clone for Value<T> {
    fn clone(&self) -> Self {
        Self(match &self.0 {
            Spec::Lit(value) => Spec::Lit(*value),
            Spec::Token(token) => Spec::Token(*token),
            Spec::Op(op) => Spec::Op(op.clone()),
        })
    }
}

impl<T: Kind> PartialEq for Value<T> {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Spec::Lit(a), Spec::Lit(b)) => a.same(b),
            (Spec::Token(a), Spec::Token(b)) => a == b,
            (Spec::Op(a), Spec::Op(b)) => a == b,
            _ => false,
        }
    }
}

impl<T: Kind> Eq for Value<T> {}

impl<T: Kind> Hash for Value<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(&self.0).hash(state);
        match &self.0 {
            Spec::Lit(value) => value.key(state),
            Spec::Token(token) => token.hash(state),
            Spec::Op(op) => op.hash(state),
        }
    }
}

impl<T: Kind> From<T> for Value<T> {
    fn from(value: T) -> Self {
        Self(Spec::Lit(value))
    }
}

impl<T: Kind> From<&Value<T>> for Value<T> {
    fn from(value: &Value<T>) -> Self {
        value.clone()
    }
}

/// No ops: a kind whose values are literals and tokens only.
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum NoOp {}

/// The length tokens: each `name: Camel => how it is read from k`.
macro_rules! length_tokens {
    (@consts) => {
        length_tokens!(@each consts);
    };
    (@each $mode:ident) => {
        length_tokens! { $mode
            spacing: Spacing => |k| k.spacing.points(1.0),
            control_units: ControlUnits => |k| k.control_units.into(),
            own_input_padding_x: OwnInputPaddingX => |k| k.own_input_padding_x.into(),
            control_gap: ControlGap => |k| k.control_gap.into(),
            icon_size: IconSize => |k| k.icon_size.into(),
            toggle_padding_x: TogglePaddingX => |k| k.toggle_padding_x.into(),
            ring_width: RingWidth => |k| k.ring_width.into(),
            checkbox_radius: CheckboxRadius => |k| f32::from(k.checkbox_radius.corner()),
            slider_track: SliderTrack => |k| k.slider_track.into(),
            slider_radius: SliderRadius => |k| f32::from(k.slider_radius.corner()),
            slider_halo: SliderHalo => |k| k.slider_halo.into(),
            switch_thumb: SwitchThumb => |k| k.switch_thumb.into(),
            slider_thumb: SliderThumb => |k| k.slider_thumb.into(),
            list_padding: ListPadding => |k| k.list_padding.into(),
            popup_padding: PopupPadding => |k| k.popup_padding.into(),
            button_padding_x: ButtonPaddingX => |k| k.button_padding.x.into(),
            button_padding_y: ButtonPaddingY => |k| k.button_padding.y.into(),
            input_padding_x: InputPaddingX => |k| k.input_padding.x.into(),
            input_padding_y: InputPaddingY => |k| k.input_padding.y.into(),
            cell_padding_x: CellPaddingX => |k| k.cell_padding.x.into(),
            cell_padding_y: CellPaddingY => |k| k.cell_padding.y.into(),
            item_padding_x: ItemPaddingX => |k| k.item_padding.x.into(),
            item_padding_y: ItemPaddingY => |k| k.item_padding.y.into(),
            switch_track_x: SwitchTrackX => |k| k.switch_track.width.into(),
            switch_track_y: SwitchTrackY => |k| k.switch_track.height.into(),
            control_height: ControlHeight => |k| k.control_height(),
            radius_control: RadiusControl => |k| f32::from(k.radius_control().corner()),
            radius_control_small: RadiusControlSmall => |k| f32::from(k.radius_control_small().corner()),
        }
    };
    (consts $($name:ident: $camel:ident => |$k:ident| $get:expr,)*) => {
        $(
            #[doc = concat!("`k.", stringify!($name), "`, a length of the look's tokens.")]
            pub const $name: Value<f32> = Value::token(LenToken::$camel);
        )*
    };
    (types $($name:ident: $camel:ident => |$k:ident| $get:expr,)*) => {
        /// A length of [`Tokens`]: a number field, a component of a size, a
        /// step of the radius scale, or one derived from them.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum LenToken {
            Radius(RadiusStep),
            PartRadius(RadiusStep),
            $($camel,)*
        }

        impl LenToken {
            fn get(self, k: &Tokens) -> f32 {
                match self {
                    Self::Radius(step) => k.radius.step(step),
                    Self::PartRadius(step) => k.part_radius(step),
                    $(Self::$camel => { let $k = k; $get })*
                }
            }

            #[cfg(feature = "inspect")]
            fn name(self) -> &'static str {
                match self {
                    Self::Radius(step) => step_name(Scale::Theme, step),
                    Self::PartRadius(step) => step_name(Scale::Part, step),
                    $(Self::$camel => stringify!($name),)*
                }
            }
        }
    };
}

/// The colour tokens: every colour of [`Tokens`].
macro_rules! color_tokens {
    ($($field:ident: $camel:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum ColorToken {
            $($camel,)*
            /// The focus ring's colour: [`Tokens::focus`].
            Focus,
        }

        impl ColorToken {
            fn get(self, k: &Tokens) -> Color32 {
                match self {
                    $(Self::$camel => k.$field,)*
                    Self::Focus => k.focus().color,
                }
            }

            #[cfg(feature = "inspect")]
            fn name(self) -> &'static str {
                match self {
                    $(Self::$camel => stringify!($field),)*
                    Self::Focus => "focus.color",
                }
            }
        }

        /// The tokens, to write rules with:
        /// `k::ring.gamma_multiply(Opacity::new(0.3))`, `k::radius.md()`,
        /// `k::text.sm`.
        #[allow(non_upper_case_globals, reason = "named as the fields of `Tokens` are")]
        pub mod k {
            use super::*;

            $(
                #[doc = concat!("`k.", stringify!($field), "`, a color of the look's tokens.")]
                pub const $field: Value<Color32> = Value::token(ColorToken::$camel);
            )*

            /// `k.radius`'s steps: `k::radius.md()`.
            pub const radius: Radius = Radius(Scale::Theme);

            /// The steps on one of the style's own parts, square where the
            /// style's parts are: `k::part_radius.md()`, [`Tokens::part_radius`].
            pub const part_radius: Radius = Radius(Scale::Part);

            /// `k.text`'s steps: `k::text.sm`.
            pub const text: Text = Text {
                xs: text_steps::xs,
                sm: text_steps::sm,
                base: text_steps::base,
                lg: text_steps::lg,
            };

            /// `k.focus()`: the keyboard focus ring's width and colour.
            pub const focus: Focus = Focus {
                width: ring_width,
                color: Value::token(ColorToken::Focus),
            };

            /// `k.points(units)`: `units` spacing units in points.
            pub fn points(units: f32) -> Value<f32> {
                spacing.scale(units)
            }

            /// `k.control_text_size()`.
            pub const control_text_size: Value<TextSize> = Value::token(TextToken::Control);

            /// `k.shadow_xs`.
            pub const shadow_xs: Value<Shadow> = Value::token(ShadowToken::Xs);
            /// `k.shadow_sm`.
            pub const shadow_sm: Value<Shadow> = Value::token(ShadowToken::Sm);
            /// `k.shadow_md`.
            pub const shadow_md: Value<Shadow> = Value::token(ShadowToken::Md);
            /// `k.shadow_lg`.
            pub const shadow_lg: Value<Shadow> = Value::token(ShadowToken::Lg);
            /// `k.shadow_xl`.
            pub const shadow_xl: Value<Shadow> = Value::token(ShadowToken::Xl);
            /// `k.shadow_2xl`.
            pub const shadow_2xl: Value<Shadow> = Value::token(ShadowToken::Xl2);
            /// `k.control_shadow()`: `shadow-xs` on a raised style's controls, none on a flat one's.
            pub const control_shadow: Value<Shadow> = Value::token(ShadowToken::Control);

            length_tokens!(@consts);
        }
    };
}

color_tokens! {
    background: Background,
    foreground: Foreground,
    card: Card,
    card_foreground: CardForeground,
    popover: Popover,
    popover_foreground: PopoverForeground,
    primary: Primary,
    primary_foreground: PrimaryForeground,
    secondary: Secondary,
    secondary_foreground: SecondaryForeground,
    muted: Muted,
    muted_foreground: MutedForeground,
    accent: Accent,
    accent_foreground: AccentForeground,
    destructive: Destructive,
    destructive_foreground: DestructiveForeground,
    success: Success,
    success_foreground: SuccessForeground,
    warning: Warning,
    warning_foreground: WarningForeground,
    info: Info,
    info_foreground: InfoForeground,
    border: Border,
    input: Input,
    ring: Ring,
    sidebar: Sidebar,
    sidebar_foreground: SidebarForeground,
    sidebar_primary: SidebarPrimary,
    sidebar_primary_foreground: SidebarPrimaryForeground,
    sidebar_accent: SidebarAccent,
    sidebar_accent_foreground: SidebarAccentForeground,
    sidebar_border: SidebarBorder,
    sidebar_ring: SidebarRing,
    chart_1: Chart1,
    chart_2: Chart2,
    chart_3: Chart3,
    chart_4: Chart4,
    chart_5: Chart5,
    switch_track_on: SwitchTrackOn,
    switch_track_off: SwitchTrackOff,
    switch_thumb_on: SwitchThumbOn,
    switch_thumb_off: SwitchThumbOff,
}

length_tokens!(@each types);

/// The name of `step` of `scale` in a rule's trace: `radius.md`.
#[cfg(feature = "inspect")]
fn step_name(scale: Scale, step: RadiusStep) -> &'static str {
    macro_rules! names {
        ($($step:ident: $name:literal,)*) => {
            match (scale, step) {
                $((Scale::Theme, RadiusStep::$step) => concat!("radius.", $name),)*
                $((Scale::Part, RadiusStep::$step) => concat!("part_radius.", $name),)*
            }
        };
    }
    names! { Sm: "sm", Md: "md", Lg: "lg", Xl: "xl", Xl2: "xl2", Xl3: "xl3", Xl4: "xl4", }
}

/// The steps of a radius scale, as `k::radius.md()`: `k.radius`'s, or
/// `k::part_radius`'s for one of the style's own parts.
#[derive(Clone, Copy, Debug)]
pub struct Radius(Scale);

/// Which radius scale a [`Radius`] reads.
#[derive(Clone, Copy, Debug)]
enum Scale {
    Theme,
    Part,
}

impl Radius {
    const fn at(self, step: RadiusStep) -> Value<f32> {
        Value::token(match self.0 {
            Scale::Theme => LenToken::Radius(step),
            Scale::Part => LenToken::PartRadius(step),
        })
    }

    /// `rounded-sm`.
    pub const fn sm(self) -> Value<f32> {
        self.at(RadiusStep::Sm)
    }

    /// `rounded-md`.
    pub const fn md(self) -> Value<f32> {
        self.at(RadiusStep::Md)
    }

    /// `rounded-lg`.
    pub const fn lg(self) -> Value<f32> {
        self.at(RadiusStep::Lg)
    }

    /// `rounded-xl`.
    pub const fn xl(self) -> Value<f32> {
        self.at(RadiusStep::Xl)
    }

    /// `rounded-2xl`.
    pub const fn xl2(self) -> Value<f32> {
        self.at(RadiusStep::Xl2)
    }

    /// `rounded-3xl`.
    pub const fn xl3(self) -> Value<f32> {
        self.at(RadiusStep::Xl3)
    }

    /// `rounded-4xl`.
    pub const fn xl4(self) -> Value<f32> {
        self.at(RadiusStep::Xl4)
    }
}

/// `k.text`'s steps, each on its own: what a `static` table names, since it
/// cannot move one out of `k::text`.
#[allow(non_upper_case_globals, reason = "named as the fields of `Text` are")]
pub(crate) mod text_steps {
    use super::{TextSize, TextToken, Value};

    pub(crate) const xs: Value<TextSize> = Value::token(TextToken::Xs);
    pub(crate) const sm: Value<TextSize> = Value::token(TextToken::Sm);
    pub(crate) const base: Value<TextSize> = Value::token(TextToken::Base);
    pub(crate) const lg: Value<TextSize> = Value::token(TextToken::Lg);
}

/// `k.text`'s steps, as `k::text.sm`.
#[derive(Debug)]
// Exhaustive: one size per `TextStep`.
pub struct Text {
    /// `k.text.xs`.
    pub xs: Value<TextSize>,
    /// `k.text.sm`.
    pub sm: Value<TextSize>,
    /// `k.text.base`.
    pub base: Value<TextSize>,
    /// `k.text.lg`.
    pub lg: Value<TextSize>,
}

/// `k.focus()`, as `k::focus.width` and `k::focus.color`.
#[derive(Debug)]
// Exhaustive: a ring's width and colour.
pub struct Focus {
    /// `k.focus().width`.
    pub width: Value<f32>,
    /// `k.focus().color`.
    pub color: Value<Color32>,
}

/// The ops that make a colour.
#[derive(Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ColorOp {
    /// `color/<n>`: [`Color32::gamma_multiply`].
    Alpha(Value<Color32>, F32),
    /// `color-mix(…)`: [`Color32::lerp_to_gamma`] from the first to the second.
    Mix(Value<Color32>, Value<Color32>, F32),
    /// [`crate::contract::fade_over`]: the colour at an opacity over an
    /// opaque surface, as an opaque colour.
    FadeOver(Value<Color32>, Value<Color32>, F32),
}

impl Kind for Color32 {
    type Token = ColorToken;
    type Op = ColorOp;

    fn token(token: ColorToken, k: &Tokens) -> Self {
        token.get(k)
    }

    fn op(op: &ColorOp, k: &Tokens) -> Self {
        match op {
            ColorOp::Alpha(color, alpha) => color.get(k).gamma_multiply(alpha.0),
            ColorOp::Mix(from, to, t) => from.get(k).lerp_to_gamma(to.get(k), t.0),
            ColorOp::FadeOver(color, surface, opacity) => {
                crate::contract::fade_over(color.get(k), opacity.0, surface.get(k))
            }
        }
    }

    fn same(&self, other: &Self) -> bool {
        self == other
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        self.hash(state);
    }

    #[cfg(feature = "inspect")]
    fn token_name(token: ColorToken) -> &'static str {
        token.name()
    }

    #[cfg(feature = "inspect")]
    fn describe_op(op: &ColorOp, out: &mut String, operand: bool) {
        match op {
            ColorOp::Alpha(color, alpha) => {
                describe!(@infix out, operand; color [format!(" / {}%", number(alpha.0 * 100.0))]);
            }
            ColorOp::Mix(from, to, t) => {
                describe!(@call out; ["mix("] from [", "] to [format!(", {})", number(t.0))]);
            }
            ColorOp::FadeOver(color, surface, opacity) => {
                let at = format!(" / {}% over ", number(opacity.0 * 100.0));
                describe!(@infix out, operand; color [at] surface);
            }
        }
    }
}

impl Value<Color32> {
    /// `color/<n>`, named as [`Color32::gamma_multiply`] is.
    pub fn gamma_multiply(&self, alpha: Opacity) -> Self {
        Self::op(ColorOp::Alpha(self.clone(), F32(alpha.into())))
    }

    /// Mixed `progress` of the way towards `to`, as
    /// [`Colors::towards`](crate::contract::Colors::towards) mixes each of its
    /// colours.
    pub fn towards(&self, to: impl Into<Self>, progress: Progress) -> Self {
        Self::op(ColorOp::Mix(self.clone(), to.into(), F32(progress.into())))
    }

    /// At `opacity` over the opaque `surface`, as an opaque colour, as
    /// [`Colors::faded_over`](crate::contract::Colors::faded_over) fades each
    /// of its colours.
    pub fn faded_over(&self, opacity: Opacity, surface: impl Into<Self>) -> Self {
        Self::op(ColorOp::FadeOver(
            self.clone(),
            surface.into(),
            F32(opacity.into()),
        ))
    }
}

/// The ops that make a length.
#[derive(Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LenOp {
    Scale(Value<f32>, F32),
    Offset(Value<f32>, F32),
    Min(Value<f32>, Value<f32>),
    Max(Value<f32>, Value<f32>),
    /// Whole points, at most 255, as a corner radius is: [`crate::contract::corner`].
    Corner(Value<f32>),
    Add(Value<f32>, Value<f32>),
    Sub(Value<f32>, Value<f32>),
    Mul(Value<f32>, Value<f32>),
    Div(Value<f32>, Value<f32>),
    /// A text step's size.
    TextSize(Value<TextSize>),
    /// A text step's line height.
    LineHeight(Value<TextSize>),
}

impl Kind for f32 {
    type Token = LenToken;
    type Op = LenOp;

    fn token(token: LenToken, k: &Tokens) -> Self {
        token.get(k)
    }

    fn op(op: &LenOp, k: &Tokens) -> Self {
        match op {
            LenOp::Scale(value, by) => value.get(k) * by.0,
            LenOp::Offset(value, by) => value.get(k) + by.0,
            LenOp::Min(a, b) => a.get(k).min(b.get(k)),
            LenOp::Max(a, b) => a.get(k).max(b.get(k)),
            LenOp::Corner(value) => f32::from(crate::contract::corner(value.get(k))),
            LenOp::Add(a, b) => a.get(k) + b.get(k),
            LenOp::Sub(a, b) => a.get(k) - b.get(k),
            LenOp::Mul(a, b) => a.get(k) * b.get(k),
            LenOp::Div(a, b) => a.get(k) / b.get(k),
            LenOp::TextSize(text) => text.get(k).size.into(),
            LenOp::LineHeight(text) => text.get(k).line_height.into(),
        }
    }

    fn same(&self, other: &Self) -> bool {
        F32(*self) == F32(*other)
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        F32(*self).hash(state);
    }

    #[cfg(feature = "inspect")]
    fn describe_literal(&self, out: &mut String) {
        out.push_str(&number(*self));
    }

    #[cfg(feature = "inspect")]
    fn token_name(token: LenToken) -> &'static str {
        token.name()
    }

    #[cfg(feature = "inspect")]
    fn describe_op(op: &LenOp, out: &mut String, operand: bool) {
        match op {
            LenOp::Scale(value, by) => {
                describe!(@infix out, operand; value [format!(" * {}", number(by.0))])
            }
            LenOp::Offset(value, by) if by.0 < 0.0 => {
                describe!(@infix out, operand; value [format!(" - {}", number(-by.0))]);
            }
            LenOp::Offset(value, by) => {
                describe!(@infix out, operand; value [format!(" + {}", number(by.0))])
            }
            LenOp::Min(a, b) => describe!(@call out; ["min("] a [", "] b [")"]),
            LenOp::Max(a, b) => describe!(@call out; ["max("] a [", "] b [")"]),
            LenOp::Corner(value) => describe!(@call out; ["corner("] value [")"]),
            LenOp::Add(a, b) => describe!(@infix out, operand; a [" + "] b),
            LenOp::Sub(a, b) => describe!(@infix out, operand; a [" - "] b),
            LenOp::Mul(a, b) => describe!(@infix out, operand; a [" * "] b),
            LenOp::Div(a, b) => describe!(@infix out, operand; a [" / "] b),
            LenOp::TextSize(text) => describe!(@postfix out; text [" size"]),
            LenOp::LineHeight(text) => describe!(@postfix out; text [" line height"]),
        }
    }
}

impl Value<f32> {
    /// Times `by`.
    pub fn scale(&self, by: f32) -> Self {
        Self::op(LenOp::Scale(self.clone(), F32(by)))
    }

    /// Plus `by`.
    pub fn offset(&self, by: f32) -> Self {
        Self::op(LenOp::Offset(self.clone(), F32(by)))
    }

    /// The smaller of this and `other`, as CSS's `min()`.
    pub fn min(&self, other: impl Into<Self>) -> Self {
        Self::op(LenOp::Min(self.clone(), other.into()))
    }

    /// The larger of this and `other`, as CSS's `max()`.
    pub fn max(&self, other: impl Into<Self>) -> Self {
        Self::op(LenOp::Max(self.clone(), other.into()))
    }

    /// Rounded as a corner radius is.
    pub fn corner(&self) -> Self {
        Self::op(LenOp::Corner(self.clone()))
    }

    /// Plus `other`.
    pub fn add(&self, other: impl Into<Self>) -> Self {
        Self::op(LenOp::Add(self.clone(), other.into()))
    }

    /// Less `other`.
    pub fn sub(&self, other: impl Into<Self>) -> Self {
        Self::op(LenOp::Sub(self.clone(), other.into()))
    }

    /// Times `other`.
    pub fn mul(&self, other: impl Into<Self>) -> Self {
        Self::op(LenOp::Mul(self.clone(), other.into()))
    }

    /// Divided by `other`.
    pub fn div(&self, other: impl Into<Self>) -> Self {
        Self::op(LenOp::Div(self.clone(), other.into()))
    }
}

/// A step of [`Tokens`]'s text scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextToken {
    Xs,
    Sm,
    Base,
    Lg,
    /// The step every control's text is: [`Tokens::control_text_size`].
    Control,
}

impl Value<TextSize> {
    /// The step's size.
    pub fn size(&self) -> Value<f32> {
        Value::op(LenOp::TextSize(self.clone()))
    }

    /// The step's line height.
    pub fn line_height(&self) -> Value<f32> {
        Value::op(LenOp::LineHeight(self.clone()))
    }
}

impl Kind for TextSize {
    type Token = TextToken;
    type Op = NoOp;

    fn token(token: TextToken, k: &Tokens) -> Self {
        match token {
            TextToken::Xs => k.text.xs,
            TextToken::Sm => k.text.sm,
            TextToken::Base => k.text.base,
            TextToken::Lg => k.text.lg,
            TextToken::Control => k.control_text_size(),
        }
    }

    fn op(op: &NoOp, _: &Tokens) -> Self {
        match *op {}
    }

    fn same(&self, other: &Self) -> bool {
        F32(self.size.into()) == F32(other.size.into())
            && F32(self.line_height.into()) == F32(other.line_height.into())
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        (F32(self.size.into()), F32(self.line_height.into())).hash(state);
    }

    #[cfg(feature = "inspect")]
    fn token_name(token: TextToken) -> &'static str {
        match token {
            TextToken::Xs => "text.xs",
            TextToken::Sm => "text.sm",
            TextToken::Base => "text.base",
            TextToken::Lg => "text.lg",
            TextToken::Control => "control_text_size",
        }
    }

    #[cfg(feature = "inspect")]
    fn describe_op(op: &NoOp, _: &mut String, _: bool) {
        match *op {}
    }
}

/// A shadow of [`Tokens`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShadowToken {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Xl2,
    /// [`Tokens::control_shadow`].
    Control,
}

impl Kind for Shadow {
    type Token = ShadowToken;
    type Op = NoOp;

    fn token(token: ShadowToken, k: &Tokens) -> Self {
        match token {
            ShadowToken::Xs => k.shadow_xs,
            ShadowToken::Sm => k.shadow_sm,
            ShadowToken::Md => k.shadow_md,
            ShadowToken::Lg => k.shadow_lg,
            ShadowToken::Xl => k.shadow_xl,
            ShadowToken::Xl2 => k.shadow_2xl,
            ShadowToken::Control => k.control_shadow(),
        }
    }

    fn op(op: &NoOp, _: &Tokens) -> Self {
        match *op {}
    }

    fn same(&self, other: &Self) -> bool {
        self == other
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        (self.offset, self.blur, self.spread, self.color).hash(state);
    }

    #[cfg(feature = "inspect")]
    fn token_name(token: ShadowToken) -> &'static str {
        match token {
            ShadowToken::Xs => "shadow_xs",
            ShadowToken::Sm => "shadow_sm",
            ShadowToken::Md => "shadow_md",
            ShadowToken::Lg => "shadow_lg",
            ShadowToken::Xl => "shadow_xl",
            ShadowToken::Xl2 => "shadow_2xl",
            ShadowToken::Control => "control_shadow",
        }
    }

    #[cfg(feature = "inspect")]
    fn describe_op(op: &NoOp, _: &mut String, _: bool) {
        match *op {}
    }
}
