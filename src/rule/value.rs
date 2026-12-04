//! What a recorded setting is given: a literal, a token, or an op over
//! values, resolved against the [`Tokens`] when the rule is applied.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::{Color32, Shadow};

use crate::contract::TextSize;
use crate::theme::Tokens;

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
}

/// What a rule's setter is given: a literal, a token of the style the rule
/// is resolved in, such as [`k::primary`], or an op over values, such as
/// `k::ring.gamma_multiply(0.5)`. A literal converts into one, so a setter
/// takes `2.0` or `Color32::RED` as well.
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
            control_units: ControlUnits => |k| k.control_units,
            own_input_padding_x: OwnInputPaddingX => |k| k.own_input_padding_x,
            control_gap: ControlGap => |k| k.control_gap,
            icon_size: IconSize => |k| k.icon_size,
            toggle_padding_x: TogglePaddingX => |k| k.toggle_padding_x,
            ring_width: RingWidth => |k| k.ring_width,
            checkbox_radius: CheckboxRadius => |k| f32::from(k.checkbox_radius),
            slider_track: SliderTrack => |k| k.slider_track,
            slider_radius: SliderRadius => |k| f32::from(k.slider_radius),
            slider_halo: SliderHalo => |k| k.slider_halo,
            switch_thumb: SwitchThumb => |k| k.switch_thumb,
            slider_thumb: SliderThumb => |k| k.slider_thumb,
            list_padding: ListPadding => |k| k.list_padding,
            popup_padding: PopupPadding => |k| k.popup_padding,
            button_padding_x: ButtonPaddingX => |k| k.button_padding.x,
            button_padding_y: ButtonPaddingY => |k| k.button_padding.y,
            input_padding_x: InputPaddingX => |k| k.input_padding.x,
            input_padding_y: InputPaddingY => |k| k.input_padding.y,
            cell_padding_x: CellPaddingX => |k| k.cell_padding.x,
            cell_padding_y: CellPaddingY => |k| k.cell_padding.y,
            item_padding_x: ItemPaddingX => |k| k.item_padding.x,
            item_padding_y: ItemPaddingY => |k| k.item_padding.y,
            switch_track_x: SwitchTrackX => |k| k.switch_track.x,
            switch_track_y: SwitchTrackY => |k| k.switch_track.y,
            control_height: ControlHeight => |k| k.control_height(),
            radius_control: RadiusControl => |k| f32::from(k.radius_control()),
            radius_control_small: RadiusControlSmall => |k| f32::from(k.radius_control_small()),
        }
    };
    (consts $($name:ident: $camel:ident => |$k:ident| $get:expr,)*) => {
        $(
            #[doc = concat!("`k.", stringify!($name), "`, a length of the style's tokens.")]
            pub const $name: Value<f32> = Value::token(LenToken::$camel);
        )*
    };
    (types $($name:ident: $camel:ident => |$k:ident| $get:expr,)*) => {
        /// A length of [`Tokens`]: a number field, a component of a size, a
        /// step of the radius scale, or one derived from them.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum LenToken {
            RadiusSm,
            RadiusMd,
            RadiusLg,
            RadiusXl,
            RadiusXl2,
            RadiusXl3,
            RadiusXl4,
            $($camel,)*
        }

        impl LenToken {
            fn get(self, k: &Tokens) -> f32 {
                match self {
                    Self::RadiusSm => k.radius.sm(),
                    Self::RadiusMd => k.radius.md(),
                    Self::RadiusLg => k.radius.lg(),
                    Self::RadiusXl => k.radius.xl(),
                    Self::RadiusXl2 => k.radius.xl2(),
                    Self::RadiusXl3 => k.radius.xl3(),
                    Self::RadiusXl4 => k.radius.xl4(),
                    $(Self::$camel => { let $k = k; $get })*
                }
            }
        }
    };
}

/// The colour tokens: every colour of [`Tokens`].
macro_rules! colour_tokens {
    ($($field:ident: $camel:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
        }

        /// The tokens, to write rules with: `k::ring.gamma_multiply(0.3)`,
        /// `k::radius.md()`, `k::text.sm`.
        #[allow(non_upper_case_globals, reason = "named as the fields of `Tokens` are")]
        pub mod k {
            use super::*;

            $(
                #[doc = concat!("`k.", stringify!($field), "`, a colour of the style's tokens.")]
                pub const $field: Value<Color32> = Value::token(ColorToken::$camel);
            )*

            /// `k.radius`'s steps: `k::radius.md()`.
            pub const radius: Radius = Radius;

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

colour_tokens! {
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

/// `k.radius`'s steps, as `k::radius.md()`.
#[derive(Clone, Copy, Debug)]
pub struct Radius;

impl Radius {
    /// `k.radius.sm()`: `rounded-sm`.
    pub const fn sm(self) -> Value<f32> {
        Value::token(LenToken::RadiusSm)
    }

    /// `k.radius.md()`: `rounded-md`.
    pub const fn md(self) -> Value<f32> {
        Value::token(LenToken::RadiusMd)
    }

    /// `k.radius.lg()`: `rounded-lg`.
    pub const fn lg(self) -> Value<f32> {
        Value::token(LenToken::RadiusLg)
    }

    /// `k.radius.xl()`: `rounded-xl`.
    pub const fn xl(self) -> Value<f32> {
        Value::token(LenToken::RadiusXl)
    }

    /// `k.radius.xl2()`: `rounded-2xl`.
    pub const fn xl2(self) -> Value<f32> {
        Value::token(LenToken::RadiusXl2)
    }

    /// `k.radius.xl3()`: `rounded-3xl`.
    pub const fn xl3(self) -> Value<f32> {
        Value::token(LenToken::RadiusXl3)
    }

    /// `k.radius.xl4()`: `rounded-4xl`.
    pub const fn xl4(self) -> Value<f32> {
        Value::token(LenToken::RadiusXl4)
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
pub struct Focus {
    /// `k.focus().width`.
    pub width: Value<f32>,
    /// `k.focus().color`.
    pub color: Value<Color32>,
}

/// The ops that make a colour.
#[derive(Debug, PartialEq, Eq, Hash)]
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
}

impl Value<Color32> {
    /// `color/<n>`, named as [`Color32::gamma_multiply`] is.
    pub fn gamma_multiply(&self, alpha: f32) -> Self {
        Self::op(ColorOp::Alpha(self.clone(), F32(alpha)))
    }

    /// Mixed `t` of the way towards `to`, as [`Color32::lerp_to_gamma`].
    pub fn lerp_to_gamma(&self, to: impl Into<Self>, t: f32) -> Self {
        Self::op(ColorOp::Mix(self.clone(), to.into(), F32(t)))
    }

    /// At `opacity` over the opaque `surface`, as an opaque colour, as
    /// [`Colors::faded_over`](crate::contract::Colors::faded_over) fades each
    /// of its colours.
    pub fn faded_over(&self, opacity: f32, surface: impl Into<Self>) -> Self {
        Self::op(ColorOp::FadeOver(
            self.clone(),
            surface.into(),
            F32(opacity),
        ))
    }
}

/// The ops that make a length.
#[derive(Debug, PartialEq, Eq, Hash)]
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
            LenOp::TextSize(text) => text.get(k).size,
            LenOp::LineHeight(text) => text.get(k).line_height,
        }
    }

    fn same(&self, other: &Self) -> bool {
        F32(*self) == F32(*other)
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        F32(*self).hash(state);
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
pub enum TextToken {
    Xs,
    Sm,
    Base,
    Lg,
    /// The step every control's text is: [`Tokens::control_text_size`].
    Control,
}

/// The ops that make a text step.
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum TextOp {
    /// `text-<size>/relaxed`: the size on a line 1.625 times it.
    Relaxed(Value<TextSize>),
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

    /// `text-<size>/relaxed`: the size on `leading-relaxed`'s line, 1.625
    /// times the size.
    pub fn relaxed(&self) -> Self {
        Self::op(TextOp::Relaxed(self.clone()))
    }
}

impl Kind for TextSize {
    type Token = TextToken;
    type Op = TextOp;

    fn token(token: TextToken, k: &Tokens) -> Self {
        match token {
            TextToken::Xs => k.text.xs,
            TextToken::Sm => k.text.sm,
            TextToken::Base => k.text.base,
            TextToken::Lg => k.text.lg,
            TextToken::Control => k.control_text_size(),
        }
    }

    fn op(op: &TextOp, k: &Tokens) -> Self {
        match op {
            TextOp::Relaxed(text) => text.get(k).relaxed(),
        }
    }

    fn same(&self, other: &Self) -> bool {
        F32(self.size) == F32(other.size) && F32(self.line_height) == F32(other.line_height)
    }

    fn key<H: Hasher>(&self, state: &mut H) {
        (F32(self.size), F32(self.line_height)).hash(state);
    }
}

/// A shadow of [`Tokens`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
}
