//! [`Look`]: everything the owned widgets draw with.
//!
//! Core defines what its widgets need and a preset (such as the `eggshell-ui-shadcn` crate) fills it, so a design
//! system is data: an app gives a layout its [`Look`] with
//! [`LayoutState::new`](crate::LayoutState::new) and the widgets
//! follow, with no code change.
//!
//! Every field is exact: the owned widgets draw exactly these values. Only the
//! text input, which stays a wrapped egui `TextEdit`, is approximated (egui
//! paints it from fixed widget slots): see [`InputLook`].

use crate::overlay::Distance;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::Arc;
use std::time::Duration;

use egui::{Color32, Context, FontFamily, Id, Shadow, Theme, Vec2};

pub use crate::presence::{Entry, KindMotion, MotionLook};
use crate::theme::Tokens;
use crate::{Faces, Opacity, Progress, TextSpec, Weight};

/// A widget's variant, named by the look that defines it. Each widget with
/// variants names its own: [`button::variant`](crate::owned::button::variant),
/// `badge::variant` and the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Variant(pub &'static str);

impl Variant {
    /// The variant of a widget that names none: shadcn's `default`, in every
    /// widget that has variants.
    pub const DEFAULT: Self = Self("default");
}

impl std::fmt::Display for Variant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// A control size, named by the look that defines it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Size(pub &'static str);

impl Size {
    /// The name of a look's default size.
    pub const DEFAULT: Self = Self("default");
}

impl std::fmt::Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Entries by key with one that stands in for any key the look lacks. A
/// widget drawn with a key the look lacks uses the default entry and is
/// reported as [`Problem::MissingLookEntry`](crate::Problem::MissingLookEntry).
#[derive(Clone, Debug, PartialEq)]
pub struct Keyed<K, T> {
    default_key: K,
    default: T,
    others: BTreeMap<K, T>,
}

impl<K: Ord + Copy + Debug, T> Keyed<K, T> {
    /// A set whose default entry is `default` under `key`.
    pub fn new(key: K, default: T) -> Self {
        Self {
            default_key: key,
            default,
            others: BTreeMap::new(),
        }
    }

    /// Adds or replaces the entry under `key`.
    #[must_use]
    pub fn with(mut self, key: K, entry: T) -> Self {
        self.insert(key, entry);
        self
    }

    /// Adds or replaces the entry under `key`.
    pub fn insert(&mut self, key: K, entry: T) {
        if key == self.default_key {
            self.default = entry;
        } else {
            self.others.insert(key, entry);
        }
    }

    /// The key of the entry unknown keys fall back to.
    pub fn default_key(&self) -> K {
        self.default_key
    }

    /// `key` if the look defines it, else the key of the default entry.
    pub fn key_for(&self, key: K) -> K {
        if key == self.default_key || self.others.contains_key(&key) {
            key
        } else {
            self.default_key
        }
    }

    /// The entry under `key`, or the default entry if there is none.
    pub fn get(&self, key: K) -> &T {
        if key == self.default_key {
            return &self.default;
        }
        self.others.get(&key).unwrap_or(&self.default)
    }

    /// [`Self::get`], reporting a key the look does not define.
    #[track_caller]
    pub(crate) fn lookup(&self, ctx: &Context, key: K) -> &T {
        if key != self.default_key && !self.others.contains_key(&key) {
            crate::report::report(
                ctx,
                crate::Problem::MissingLookEntry,
                Some(Id::NULL.with(("style-entry", format!("{key:?}")))),
                || format!("the look defines no {key:?}; drawing its default entry"),
            );
        }
        self.get(key)
    }

    /// The entry under `key`, if the look defines it.
    pub fn get_mut(&mut self, key: K) -> Option<&mut T> {
        if key == self.default_key {
            Some(&mut self.default)
        } else {
            self.others.get_mut(&key)
        }
    }

    /// TODO(prose): the default entry, to change.
    pub fn default_entry_mut(&mut self) -> &mut T {
        &mut self.default
    }

    /// The keys the look defines.
    pub fn keys(&self) -> impl Iterator<Item = K> + '_ {
        std::iter::once(self.default_key).chain(self.others.keys().copied())
    }
}

/// What a box draws in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: a fill, a border and a text colour.
pub struct Colors {
    /// Background.
    pub fill: Color32,
    /// Border.
    pub border: Color32,
    /// Text and glyphs.
    pub text: Color32,
}

impl Colors {
    /// These colours as CSS `opacity` shows them on an opaque `surface`: each
    /// channel is composited over `surface` and blended `opacity` of the way
    /// from it, so the result is opaque. A transparent channel stays
    /// transparent. Unlike a per-shape alpha, the result hides what lies
    /// beneath it.
    #[must_use]
    pub fn faded_over(self, opacity: Opacity, surface: Color32) -> Self {
        let fade = |color| fade_over(color, f32::from(opacity), surface);
        Self {
            fill: fade(self.fill),
            border: fade(self.border),
            text: fade(self.text),
        }
    }
}

/// `color` at `opacity` over the opaque `surface`, as an opaque colour: see
/// [`Colors::faded_over`].
pub(crate) fn fade_over(color: Color32, opacity: f32, surface: Color32) -> Color32 {
    if color.a() == 0 {
        return Color32::TRANSPARENT;
    }
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let a = f32::from(a) / 255.0;
    let over = |c: u8, s: u8| f32::from(c) * a + f32::from(s) * (1.0 - a);
    let [sr, sg, sb, _] = surface.to_array();
    let covered = Color32::from_rgb(
        over(r, sr).round() as u8,
        over(g, sg).round() as u8,
        over(b, sb).round() as u8,
    );
    Color32::from_rgb(surface.r(), surface.g(), surface.b()).lerp_to_gamma(covered, opacity)
}

impl Colors {
    /// These colours `progress` of the way to `other`.
    #[must_use]
    pub fn towards(self, other: Self, progress: Progress) -> Self {
        let t = progress.into();
        Self {
            fill: self.fill.lerp_to_gamma(other.fill, t),
            border: self.border.lerp_to_gamma(other.border, t),
            text: self.text.lerp_to_gamma(other.text, t),
        }
    }
}

/// A control's colours in each state.
///
/// `focused` only differs from `rest` in the channels the keyboard focus
/// changes: a channel equal to `rest` is left to the other states, so a
/// focused, hovered control keeps its hover fill.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct States {
    /// At rest.
    pub rest: Colors,
    /// Under the pointer.
    pub hover: Colors,
    /// Held down.
    pub pressed: Colors,
    /// Holding keyboard focus.
    pub focused: Colors,
    /// Not taking input.
    pub disabled: Colors,
}

impl States {
    /// `rest` and `hover`, with the other states derived: pressed is hover,
    /// focused is rest, disabled is rest at half opacity over `surface`, the
    /// opaque colour the control sits on.
    pub fn new(rest: Colors, hover: Colors, surface: Color32) -> Self {
        Self {
            rest,
            hover,
            pressed: hover,
            focused: rest,
            disabled: rest.faded_over(Opacity::new(0.5), surface),
        }
    }

    /// The same colours in every state but disabled.
    pub fn still(rest: Colors, surface: Color32) -> Self {
        Self::new(rest, rest, surface)
    }
}

impl States {
    /// These colours, state by state, `progress` of the way to `other`.
    #[must_use]
    pub fn towards(self, other: Self, progress: Progress) -> Self {
        Self {
            rest: self.rest.towards(other.rest, progress),
            hover: self.hover.towards(other.hover, progress),
            pressed: self.pressed.towards(other.pressed, progress),
            focused: self.focused.towards(other.focused, progress),
            disabled: self.disabled.towards(other.disabled, progress),
        }
    }
}

/// The keyboard focus indicator: a ring outside the border box.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: a ring's width and colour.
pub struct Focus {
    /// Ring width.
    pub width: Points,
    /// Ring colour.
    pub color: Color32,
}

impl Focus {
    /// TODO(prose): the inset that keeps this ring a ring's width clear of the box's edge.
    pub fn clearance(&self) -> f32 {
        2.0 * f32::from(self.width)
    }
}

/// How a box is painted: colours per state, shadow and focus ring. Nothing in
/// it changes the box's size, so the two [`Paint`]s of an on/off widget can
/// differ freely without moving anything.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Paint {
    /// Colours per state.
    pub states: States,
    /// Drop shadow at rest.
    pub shadow: Option<Shadow>,
    /// This paint's own focus ring, where it is not [`Tokens::focus`].
    pub focus: Option<Focus>,
    /// A ring while the pointer is over the box or presses it, as the focus
    /// ring is drawn: shadcn's slider thumb halo.
    pub hover_ring: Option<Focus>,
}

impl Paint {
    /// A shadowless paint with the look's focus ring.
    pub fn new(states: States) -> Self {
        Self {
            states,
            shadow: None,
            focus: None,
            hover_ring: None,
        }
    }

    /// This paint with a border `width` wide, making it a [`BoxLook`].
    #[must_use]
    pub fn bordered(self, width: Points) -> BoxLook {
        BoxLook {
            paint: self,
            border_width: width,
        }
    }

    /// This paint's colours `progress` of the way to those of `other`, which
    /// supplies everything else.
    #[must_use]
    pub fn towards(self, other: Self, progress: Progress) -> Self {
        Self {
            states: self.states.towards(other.states, progress),
            ..other
        }
    }

    /// This paint with `ring` as its focus ring and as its ring under the
    /// pointer.
    #[must_use]
    pub fn haloed(self, ring: Focus) -> Self {
        Self {
            focus: Some(ring),
            hover_ring: Some(ring),
            ..self
        }
    }

    /// This paint with a drop shadow.
    #[must_use]
    pub fn shadowed(self, shadow: Shadow) -> Self {
        Self {
            shadow: Some(shadow),
            ..self
        }
    }
}

/// Everything that makes one kind of box look the way it does: its [`Paint`]
/// and the border width, which takes up room. A widget whose two states swap
/// paints holds one border width and two [`Paint`]s, so that switching states
/// cannot move anything.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct BoxLook {
    /// How the box is painted.
    pub paint: Paint,
    /// Border width.
    pub border_width: Points,
}

impl BoxLook {
    /// A borderless, shadowless look with the look's focus ring.
    pub fn new(states: States) -> Self {
        Paint::new(states).bordered(Points::ZERO)
    }

    /// This look with a border `width` wide.
    #[must_use]
    pub fn bordered(self, width: Points) -> Self {
        Self {
            border_width: width,
            ..self
        }
    }

    /// This look with a drop shadow.
    #[must_use]
    pub fn shadowed(self, shadow: Shadow) -> Self {
        Self {
            paint: self.paint.shadowed(shadow),
            ..self
        }
    }
}

/// A text size and line height, laid over a section's text role at one
/// control size.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: a size and a line height.
pub struct TextSize {
    /// Font size.
    pub size: Points,
    /// Height of one line.
    pub line_height: Points,
}

impl TextSize {
    /// `size` on lines `line_height` tall.
    pub const fn new(size: Points, line_height: Points) -> Self {
        Self { size, line_height }
    }
}

/// TODO(prose): the points one spacing unit is, Tailwind's `--spacing`: `p-4` is four of them.
///
/// Construction clamps to zero and above; NaN becomes [`Spacing::DEFAULT`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing(f32);

impl Spacing {
    /// TODO(prose): Tailwind's, 4 points.
    pub const DEFAULT: Self = Self(4.0);

    /// TODO(prose): `points` to a unit, clamped to zero and above; NaN is [`Spacing::DEFAULT`].
    pub fn new(points: f32) -> Self {
        if points.is_nan() {
            Self::DEFAULT
        } else {
            Self(crate::finite::clamp(points, 0.0, f32::MAX))
        }
    }

    /// TODO(prose): `units` of spacing, in points.
    pub fn points(self, units: f32) -> f32 {
        units * self.0
    }
}

impl Default for Spacing {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<Spacing> for f32 {
    fn from(spacing: Spacing) -> f32 {
        spacing.0
    }
}

/// A length in spacing units, Tailwind's `p-4` counting four: converted to
/// points through the theme's [`Spacing`].
///
/// Construction clamps to zero and above; NaN becomes zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Units(f32);

impl Units {
    /// `units` spacing units, at least zero.
    pub const fn new(units: f32) -> Self {
        Self(units.max(0.0))
    }
}

impl From<Units> for f32 {
    fn from(units: Units) -> f32 {
        units.0
    }
}

/// A distance in points.
///
/// Construction clamps to zero and above; NaN becomes zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Points(f32);

impl Points {
    /// No distance.
    pub const ZERO: Self = Self(0.0);

    /// `value` points, at least zero.
    pub const fn new(value: f32) -> Self {
        Self(value.max(0.0))
    }

    /// The shorter of the two.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }

    /// The longer of the two.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
}

impl std::ops::Add for Points {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.0 + other.0)
    }
}

/// Saturates at zero.
impl std::ops::Sub for Points {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.0 - other.0)
    }
}

impl From<Points> for f32 {
    fn from(points: Points) -> f32 {
        points.0
    }
}

/// Inline and block padding, `px-4 py-2`, in [`Units`] or [`Points`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
// Exhaustive: horizontal and vertical padding.
pub struct Padding<L> {
    /// The left and right padding (`px-*`).
    pub x: L,
    /// The top and bottom padding (`py-*`).
    pub y: L,
}

impl<L> Padding<L> {
    /// `x` left and right and `y` top and bottom.
    pub fn new(x: L, y: L) -> Self {
        Self { x, y }
    }
}

impl From<Padding<Points>> for Vec2 {
    fn from(padding: Padding<Points>) -> Vec2 {
        Vec2::new(padding.x.into(), padding.y.into())
    }
}

/// A width and height in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
// Exhaustive: a width and a height.
pub struct Extent {
    /// The width.
    pub width: Points,
    /// The height.
    pub height: Points,
}

impl Extent {
    /// `width` by `height`.
    pub fn new(width: Points, height: Points) -> Self {
        Self { width, height }
    }
}

impl From<Extent> for Vec2 {
    fn from(extent: Extent) -> Vec2 {
        Vec2::new(extent.width.into(), extent.height.into())
    }
}

/// A corner radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// Exhaustive: a length or full.
pub enum Radius {
    /// This many points.
    Points(u8),
    /// Fully round (`rounded-full`).
    Full,
}

impl Radius {
    /// `points`, rounded to a whole point and capped at 255.
    pub fn of(points: f32) -> Self {
        Self::Points(corner(points))
    }

    /// The radius as one of egui's corner radii, which round a corner
    /// fully at 255.
    pub fn corner(self) -> u8 {
        match self {
            Self::Points(points) => points,
            Self::Full => u8::MAX,
        }
    }
}

impl From<Radius> for egui::CornerRadius {
    fn from(radius: Radius) -> Self {
        Self::same(radius.corner())
    }
}

/// A theme's corner radii: shadcn's `--radius` and the steps its
/// `globals.css` derives from it, each a multiple of the base.
///
/// Construction clamps to zero and above; NaN becomes [`RadiusScale::DEFAULT`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadiusScale(f32);

/// A step of the radius scale: the `md` of `rounded-md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RadiusStep {
    /// `--radius-sm`: 0.6 times the base.
    Sm,
    /// `--radius-md`: 0.8 times the base.
    Md,
    /// `--radius-lg`: the base.
    Lg,
    /// `--radius-xl`: 1.4 times the base.
    Xl,
    /// `--radius-2xl`: 1.8 times the base.
    Xl2,
    /// `--radius-3xl`: 2.2 times the base.
    Xl3,
    /// `--radius-4xl`: 2.6 times the base.
    Xl4,
}

impl RadiusStep {
    fn factor(self) -> f32 {
        match self {
            Self::Sm => 0.6,
            Self::Md => 0.8,
            Self::Lg => 1.0,
            Self::Xl => 1.4,
            Self::Xl2 => 1.8,
            Self::Xl3 => 2.2,
            Self::Xl4 => 2.6,
        }
    }
}

impl RadiusScale {
    /// shadcn's, `0.625rem`.
    pub const DEFAULT: Self = Self(10.0);

    /// A scale whose `--radius` is `base` points.
    pub fn new(base: f32) -> Self {
        if base.is_nan() {
            Self::DEFAULT
        } else {
            Self(crate::finite::clamp(base, 0.0, f32::MAX))
        }
    }

    /// The points of `step`.
    pub fn step(self, step: RadiusStep) -> f32 {
        self.0 * step.factor()
    }

    /// `--radius-sm`.
    pub fn sm(self) -> f32 {
        self.step(RadiusStep::Sm)
    }

    /// `--radius-md`.
    pub fn md(self) -> f32 {
        self.step(RadiusStep::Md)
    }

    /// `--radius-lg`, the base.
    pub fn lg(self) -> f32 {
        self.step(RadiusStep::Lg)
    }

    /// `--radius-xl`.
    pub fn xl(self) -> f32 {
        self.step(RadiusStep::Xl)
    }

    /// `--radius-2xl`.
    pub fn xl2(self) -> f32 {
        self.step(RadiusStep::Xl2)
    }

    /// `--radius-3xl`.
    pub fn xl3(self) -> f32 {
        self.step(RadiusStep::Xl3)
    }

    /// `--radius-4xl`.
    pub fn xl4(self) -> f32 {
        self.step(RadiusStep::Xl4)
    }
}

/// TODO(prose): `points` as one of egui's corner radii: whole points, at most 255.
pub fn corner(points: f32) -> u8 {
    crate::finite::clamp(points.round(), 0.0, 255.0) as u8
}

impl Default for RadiusScale {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// TODO(prose): Tailwind's text sizes, each with the line height that goes with it.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: one size per `TextStep`.
pub struct TextScale {
    /// TODO(prose): `text-xs`.
    pub xs: TextSize,
    /// TODO(prose): `text-sm`.
    pub sm: TextSize,
    /// TODO(prose): `text-base`.
    pub base: TextSize,
    /// TODO(prose): `text-lg`.
    pub lg: TextSize,
}

/// TODO(prose): a step of the text scale, as a class names it: `text-sm` is [`TextStep::Sm`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: the four control text steps a style chooses between, as `TextScale` holds them.
pub enum TextStep {
    /// `text-xs`.
    Xs,
    /// `text-sm`.
    Sm,
    /// `text-base`.
    Base,
    /// `text-lg`.
    Lg,
}

impl TextScale {
    /// TODO(prose): the size and line height of `step`.
    pub fn step(&self, step: TextStep) -> TextSize {
        match step {
            TextStep::Xs => self.xs,
            TextStep::Sm => self.sm,
            TextStep::Base => self.base,
            TextStep::Lg => self.lg,
        }
    }
}

impl Default for TextScale {
    fn default() -> Self {
        let at = |size, line_height| TextSize::new(Points::new(size), Points::new(line_height));
        Self {
            xs: at(12.0, 16.0),
            sm: at(14.0, 20.0),
            base: at(16.0, 24.0),
            lg: at(18.0, 28.0),
        }
    }
}

/// Sizes of a button.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Metrics {
    /// Height.
    pub height: Points,
    /// Left and right padding.
    pub padding_x: Points,
    /// Gap between children.
    pub gap: Points,
    /// Corner radius.
    pub radius: Radius,
    /// The text size of the control's label at this size, or `None` for the
    /// text role's own.
    pub text: Option<TextSize>,
}

/// A checkbox's box at one size.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckboxMetrics {
    /// Gap between the box and its label, or `None` for the field's.
    pub gap: Option<Points>,
    /// The label's text size, or `None` for the text role's own.
    pub text: Option<TextSize>,
}

/// Checkboxes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckboxLook {
    /// The box and its label's gap and text per size.
    pub sizes: Keyed<Size, CheckboxMetrics>,
    /// The text role of the label, or `None` for [`Look::text`].
    pub text: Option<TextSpec>,
}

/// A radio button's circle at one size.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct RadioMetrics {
    /// Gap between the circle and its label, or `None` for the field's.
    pub gap: Option<Points>,
    /// The label's text size, or `None` for the text role's own.
    pub text: Option<TextSize>,
}

/// Radio buttons.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RadioLook {
    /// The circle and its label's gap and text per size.
    pub sizes: Keyed<Size, RadioMetrics>,
    /// The text role of the label, or `None` for [`Look::text`].
    pub text: Option<TextSpec>,
}

/// A switch's track and thumb at one size.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SwitchMetrics {
    /// The label's text size, or `None` for the text role's own.
    pub text: Option<TextSize>,
}

/// Switches. The thumb takes the `text` colour of the track's look.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SwitchLook {
    /// Track and thumb per size.
    pub sizes: Keyed<Size, SwitchMetrics>,
    /// Gap between the track and its label, or `None` for the field's.
    pub gap: Option<Points>,
    /// The text role of the label, or `None` for [`Look::text`].
    pub text: Option<TextSpec>,
    /// How long the thumb takes to slide.
    pub slide: Duration,
}

/// A slider's dimensions at one size.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderMetrics {
    /// Thickness of the track.
    pub track_height: Points,
    /// Diameter of the thumb, which is also the slider's height.
    pub thumb_size: Points,
    /// Corner radius of the track, its range and the thumb.
    pub radius: Radius,
    /// The text of the label and the readout above the track, over the
    /// role the subtree inherits.
    pub text: Option<TextSize>,
    /// The space between the label row and the track.
    pub header_gap: Points,
}

/// Sliders. A track holds a range that ends under a thumb.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderLook {
    /// Track and thumb dimensions per size.
    pub sizes: Keyed<Size, SliderMetrics>,
    /// The label above the track; only `text` of `rest` and `disabled` applies.
    pub label: States,
    /// The readout above the track; only `text` of `rest` and `disabled` applies.
    pub readout: States,
}

/// Determinate progress bars: a track filled up to a fraction.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressLook {
    /// Corner radius of the track and its range.
    pub radius: Radius,
    /// The range's colours; only `fill` applies.
    pub range: Colors,
}

/// TODO(prose): Select triggers: each size's metrics and the chevron. The trigger's look is the sheet's [`select::Part::Trigger`](crate::owned::select::Part::Trigger); the list it opens is drawn from [`MenuLook`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SelectLook {
    // #497 stage 5: height, gap, radius and text feed only write_select_exceptions; padding_x is read only by the command list.
    /// Size of the trigger per size: height, padding, gap between value and
    /// chevron, and corner radius.
    pub sizes: Keyed<Size, Metrics>,
    // #497 stage 5: under the generated look neither chevron takes this size (their triggers size the svg); read by extras' disclosure and command list.
    /// Side of the chevron glyph.
    pub chevron: Points,
    /// How much of the trigger's text colour the chevron keeps.
    pub chevron_opacity: Opacity,
}

/// TODO(prose): Menus: the metrics of a dropdown's, a context menu's and a submenu's box, items and shortcuts, and of the list a select opens. Their look is the sheet's [`menu::Part`](crate::owned::menu::Part)s and [`select::Part`](crate::owned::select::Part)s.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MenuLook {
    /// The gap between a trigger and its dropdown menu or select list.
    pub gap: Distance,
    // #497 stage 5: read only by the command list.
    /// Left-right and top-bottom padding of an item.
    pub item_padding: Padding<Points>,
    // #497 stage 5: read only by the command list.
    /// The text role of items and headings, or `None` for [`Look::text`].
    pub text: Option<TextSpec>,
    // #497 stage 5: read only by the command list.
    /// The text role of a shortcut.
    pub shortcut_text: TextSpec,
}

/// A tooltip's arrow: a square turned 45 degrees, filled like the box, half
/// of it outside the box and pointing at the trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: an arrow's size.
pub struct Arrow {
    /// Side of the square. The gap between the trigger and the box grows
    /// by it, as Radix's does.
    pub size: Points,
}

/// TODO(prose): Tooltips: the optional arrow, where the box sits and the timing. The box's look is the sheet's [`tooltip::Part::Content`](crate::owned::tooltip::Part::Content); how one enters and leaves is [`MotionLook::tooltip`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TooltipLook {
    /// The arrow, if there is one.
    pub arrow: Option<Arrow>,
    /// The space between the trigger and the box (or its arrow).
    pub gap: Distance,
    /// How long the pointer rests on a trigger before its tooltip opens.
    pub delay: Duration,
    /// How long after a tooltip closes the next one opens at once.
    pub grace: Duration,
}

/// Key chips (`kbd`): a key or a chord, shown as a small box.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct KbdLook {
    /// A chip on the page.
    pub page: Colors,
    /// A chip inside a tooltip, which is drawn on the tooltip's box.
    pub tooltip: Colors,
    /// Border width; zero for none.
    pub border_width: Points,
    /// Corner radius.
    pub radius: Radius,
    /// Left-right padding.
    pub padding_x: Points,
    /// Height, and the least width, so one key is a square.
    pub height: Points,
    /// The text role, or `None` for the text around the chip.
    pub text: Option<TextSpec>,
}

/// TODO(prose): how a mount with a caption is framed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MountLook {
    /// TODO(prose)
    pub caption: Color32,
    /// TODO(prose)
    pub caption_text: Option<TextSpec>,
    /// TODO(prose)
    pub gap: Points,
    /// TODO(prose)
    pub border: Color32,
    /// TODO(prose)
    pub border_width: Points,
    /// TODO(prose)
    pub radius: Radius,
    /// TODO(prose)
    pub padding: Points,
    /// TODO(prose): the inset of an uncaptioned mount, which keeps its controls' focus rings clear of the selected ring.
    pub bare_padding: Points,
    /// TODO(prose): the ring around the selected mount, drawn as the focus ring is.
    pub selected_ring: Color32,
}

/// TODO(prose)
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RichTextLook {
    /// Link text and underline.
    pub link: Color32,
    /// TODO(prose): a link's underline, in place of `link`.
    pub link_underline: Option<Color32>,
    /// The least weight of link text.
    pub link_weight: Weight,
    /// The ring around a link with keyboard focus.
    pub link_focus: LinkFocus,
    /// Inline code.
    pub code: InlineCode,
}

/// A link's keyboard focus ring, as a CSS `outline` around each of its
/// line fragments.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LinkFocus {
    /// The ring's width and colour.
    pub ring: Focus,
    /// The gap between the text's font box and the ring; negative draws
    /// the ring inside the box, as CSS `outline-offset` does.
    pub offset: Distance,
    /// The corner radius of the ring's inner edge.
    pub radius: Em,
}

/// TODO(prose)
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InlineCode {
    /// The tint behind the code.
    pub fill: Color32,
    /// Corner radius of the tint.
    pub radius: Radius,
    /// Left-right padding of the tint, taken as layout space.
    pub padding_x: Points,
    /// Top-bottom padding of the tint around the font's box; not layout space.
    pub padding_y: Points,
    /// The monospace size, relative to the text around it.
    pub size: Em,
}

/// A size relative to the surrounding text's, as CSS `em`: positive and
/// finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Em(f32);

impl Em {
    /// The surrounding text's size.
    pub const ONE: Self = Self(1.0);

    /// `em` times the surrounding size; one where `em` is not positive and
    /// finite.
    pub fn new(em: f32) -> Self {
        if em.is_finite() && em > 0.0 {
            Self(em)
        } else {
            Self::ONE
        }
    }
}

impl From<Em> for f32 {
    fn from(em: Em) -> f32 {
        em.0
    }
}

/// A text field's dimensions at one size.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct InputMetrics {
    /// The text's size, or `None` for the text role's own.
    pub text: Option<TextSize>,
}

/// TODO(prose): Text fields, which are egui's `TextEdit` wrapped: egui paints them from
/// fixed widget slots, so [`Look::map_input`] approximates the sheet's
/// [`input::Part::Root`](crate::owned::input::Part::Root) and this section on
/// the field's own `Ui`, and the library's size estimate reads the same
/// values.
///
/// | From | On the `TextEdit` |
/// |---|---|
/// | the part's fill | exact: the field's background in every state |
/// | the part's border colour, at rest and hovered, and its width | exact; the focus border is at least 1 pt wide so that focus always shows |
/// | the part's text colour | exact: the colour of typed text in every state |
/// | the part's other states and variants | not drawn: egui has one fill and one text colour |
/// | the part's focused border | approximated: egui draws the focus border in the colour of selected text, which in a field is the field's own text colour |
/// | the part's shadow and focus ring | not drawn: egui's frame has no shadow and its ring is the 1 pt border |
/// | the part's radius, padding and height | exact |
/// | `placeholder` | exact when set; otherwise egui's own grey-out of the text colour |
/// | [`Look::selection`] fill | exact |
///
/// The text cursor keeps the colour of the `Ui`'s visuals.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InputLook {
    /// TODO(prose): the text and icons per size; the sheet gives the radius, padding and height.
    pub sizes: Keyed<Size, InputMetrics>,
    /// The colour of placeholder text, or `None` for egui's grey-out of the text.
    pub placeholder: Option<Color32>,
}

/// Selected text, as a browser draws it: one look while the window has the
/// focus and another while it does not.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Selection {
    /// Selected text while the window has the focus.
    pub focused: Highlight,
    /// Selected text while another window has the focus.
    pub unfocused: Highlight,
}

impl Selection {
    /// One look whether or not the window has the focus.
    pub fn new(highlight: Highlight) -> Self {
        Self {
            focused: highlight,
            unfocused: highlight,
        }
    }

    /// The highlight of a browser on macOS, Chrome's and Safari's alike, on a
    /// page that sets no `color-scheme`, as shadcn's do: light blue while the
    /// window has the focus, light grey while it does not, each blended over
    /// the page as the browsers do, and the text in its own colours.
    pub fn browser() -> Self {
        Self {
            focused: Highlight::new(Color32::from_rgba_unmultiplied(128, 188, 255, 153), None),
            unfocused: Highlight::new(Color32::from_rgba_unmultiplied(196, 196, 196, 153), None),
        }
    }

    /// The look of selected text while the window's focus is `focus`.
    pub fn get(&self, focus: WindowFocus) -> Highlight {
        match focus {
            WindowFocus::Focused => self.focused,
            WindowFocus::Blurred => self.unfocused,
        }
    }
}

/// The look of selected text.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Highlight {
    /// The highlight behind selected text. Translucent, as a browser's, it
    /// tints what lies behind the text.
    pub fill: Color32,
    /// The colour of selected text, or `None` to keep each glyph's own.
    pub text: Option<Color32>,
}

impl Highlight {
    /// A highlight of `fill` behind text in the colour `text`, or in its own.
    pub fn new(fill: Color32, text: Option<Color32>) -> Self {
        Self { fill, text }
    }
}

/// Whether the window has the platform's focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: a window is focused or not.
pub enum WindowFocus {
    /// The window is the one the user is in.
    Focused,
    /// The user went to another window.
    Blurred,
}

impl WindowFocus {
    /// The focus of the window `ctx` draws in, as egui reports it. On the web
    /// eframe reports only the canvas losing the page's focus, so the page
    /// losing the window's is read from the browser too.
    pub fn of(ctx: &Context) -> Self {
        let window = ctx.input(|i| i.focused);
        #[cfg(target_arch = "wasm32")]
        let window = window && crate::web::PageFocus::now() == crate::web::PageFocus::Focused;
        if window { Self::Focused } else { Self::Blurred }
    }
}

/// The scroll bars of scroll containers.
///
/// A bar overlays the edge of the container's viewport, on an axis where the
/// content overflows, and takes no space from the content. When it shows is
/// [`reveal`](Self::reveal). The bar is egui's: it handles the drag, and is
/// painted with these colours.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ScrollLook {
    /// The bar's width: the width of the vertical bar and the height of the
    /// horizontal one.
    pub width: Points,
    /// When the bars show.
    pub reveal: BarReveal,
    /// The thumb at rest.
    pub thumb: Color32,
    /// The thumb under the pointer.
    pub thumb_hover: Color32,
    /// The thumb while it is dragged.
    pub thumb_active: Color32,
    /// The track behind the thumb.
    pub track: Color32,
    /// The corner radius of the thumb and the track.
    pub radius: Radius,
    /// The shortest the thumb gets.
    pub min_thumb_length: Points,
    /// Fades the content into the container's background at an edge it can
    /// still scroll past. [`EdgeFade::OFF`] unless a container opts in with
    /// [`ScrollChain::fade_edges`](crate::scroll::ScrollChain::fade_edges).
    pub fade: EdgeFade,
}

/// The gradient egui paints over the edges of a scroll container that has
/// more content beyond them.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: a strength and a size.
pub struct EdgeFade {
    /// The opacity of the background colour at the very edge.
    /// [`Opacity::TRANSPARENT`] draws no fade.
    pub strength: Opacity,
    /// How far the fade reaches into the container.
    pub size: Points,
}

impl EdgeFade {
    /// No fade.
    pub const OFF: Self = Self {
        strength: Opacity::TRANSPARENT,
        size: Points::ZERO,
    };

    /// A fade `size` deep that reaches `strength` at the edge.
    pub const fn new(strength: Opacity, size: Points) -> Self {
        Self { strength, size }
    }
}

impl Default for EdgeFade {
    fn default() -> Self {
        Self::OFF
    }
}

impl ScrollLook {
    pub(crate) fn bar_width(&self) -> f32 {
        self.width.into()
    }
}

/// When a scroll container's bars show, as the `type` of Radix's
/// `ScrollArea`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BarReveal {
    /// While the pointer is over the container, while it scrolls (by the
    /// wheel, a drag, the keys or a request) and while its bar is held; then
    /// `hide_delay` after the last of those the bars fade out over `fade`.
    /// Radix's `type="hover"`, whose `scrollHideDelay` is 600 ms.
    Hover {
        /// How long the bars stay after what showed them stops.
        hide_delay: Duration,
        /// How long they take to fade out. None under reduced motion.
        fade: Duration,
    },
    /// Whenever the content overflows. Radix's `type="always"`.
    Always,
}

impl BarReveal {
    /// shadcn's: Radix's `type="hover"` and its 600 ms `scrollHideDelay`.
    pub const HOVER: Self = Self::Hover {
        hide_delay: Duration::from_millis(600),
        fade: Duration::from_millis(150),
    };
}

/// TODO(prose): what a table shows where a group ends and rows in no group
/// follow.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum GroupEnd {
    /// TODO(prose): an empty band this tall.
    Gap(Points),
    /// TODO(prose): a rule `width` wide in `color`.
    Rule {
        /// TODO(prose)
        width: Points,
        /// TODO(prose)
        color: Color32,
    },
}

/// TODO(prose): Tables: a group's title and end. The rest of a table's look is the sheet's [`table::Part`](crate::owned::table::Part)s.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TableLook {
    /// TODO(prose): the size of a group row's title; `None` keeps the
    /// table's.
    pub group_text_size: Option<TextSize>,
    /// TODO(prose): the weight of a group row's title.
    pub group_weight: Weight,
    /// TODO(prose): what shows where a group ends before rows in no group.
    pub group_end: GroupEnd,
}

/// TODO(prose): the severity of a status a control shows: a badge, an
/// alert, a notification. Its colours come from
/// [`Tokens::tones`](crate::theme::Tokens::tones).
///
/// ```
/// use eggshell_ui::Tone;
///
/// let tokens = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
///     .tokens(egui::Theme::Light);
/// for tone in Tone::ALL {
///     let colours = tokens.tones().get(tone);
///     assert_ne!(colours.tone, colours.foreground);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tone {
    /// TODO(prose): neutral news.
    Info,
    /// TODO(prose): a good outcome.
    Success,
    /// TODO(prose): a caution.
    Warning,
}

impl Tone {
    /// Every tone, least severe first.
    pub const ALL: [Self; 3] = [Self::Info, Self::Success, Self::Warning];
}

/// TODO(prose): the colours of one tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: a tone and the text on it.
pub struct ToneColors {
    /// TODO(prose): the tone itself: its text or icon on the page, a solid
    /// fill, or the base of a tint.
    pub tone: Color32,
    /// TODO(prose): text on a solid fill of `tone`.
    pub foreground: Color32,
}

/// TODO(prose): the colours of every tone, one entry each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Tones {
    /// TODO(prose)
    pub info: ToneColors,
    /// TODO(prose)
    pub success: ToneColors,
    /// TODO(prose)
    pub warning: ToneColors,
}

impl Tones {
    /// TODO(prose): the colours of `tone`.
    pub fn get(&self, tone: Tone) -> ToneColors {
        *self.slot(tone)
    }

    /// TODO(prose): sets the colours of `tone`.
    pub fn set(&mut self, tone: Tone, colors: ToneColors) {
        *self.slot_mut(tone) = colors;
    }

    fn slot(&self, tone: Tone) -> &ToneColors {
        match tone {
            Tone::Info => &self.info,
            Tone::Success => &self.success,
            Tone::Warning => &self.warning,
        }
    }

    fn slot_mut(&mut self, tone: Tone) -> &mut ToneColors {
        match tone {
            Tone::Info => &mut self.info,
            Tone::Success => &mut self.success,
            Tone::Warning => &mut self.warning,
        }
    }
}

/// TODO(prose): one value for each egui theme, such as a layout's style in light and dark.
///
/// ```
/// use eggshell_ui::contract::Themed;
///
/// let gaps = Themed { light: 4.0, dark: 6.0 };
/// assert_eq!(*gaps.get(egui::Theme::Dark), 6.0);
/// assert_eq!(gaps.map(|gap| gap * 2.0).light, 8.0);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// Exhaustive: a light and a dark value.
pub struct Themed<T> {
    /// TODO(prose): the value while the theme is light.
    pub light: T,
    /// TODO(prose): the value while the theme is dark.
    pub dark: T,
}

impl<T: Clone> Themed<T> {
    /// TODO(prose): `value` in both themes.
    ///
    /// ```
    /// use eggshell_ui::contract::Themed;
    ///
    /// assert_eq!(Themed::both(4.0), Themed { light: 4.0, dark: 4.0 });
    /// ```
    pub fn both(value: T) -> Self {
        Self {
            light: value.clone(),
            dark: value,
        }
    }
}

impl<T> Themed<T> {
    /// TODO(prose): the value for `theme`.
    pub fn get(&self, theme: Theme) -> &T {
        match theme {
            Theme::Light => &self.light,
            Theme::Dark => &self.dark,
        }
    }

    /// TODO(prose): both values through `f`.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Themed<U> {
        Themed {
            light: f(self.light),
            dark: f(self.dark),
        }
    }
}

/// What an opt-in widget's look is built from: the tokens and the core
/// sections it follows.
#[cfg(any(
    feature = "badge",
    feature = "hover-card",
    feature = "notify",
    feature = "spinner"
))]
pub(crate) struct Base<'a> {
    pub tokens: &'a Tokens,
    #[cfg(feature = "notify")]
    pub text: &'a TextSpec,
    #[cfg(any(feature = "hover-card", feature = "notify"))]
    pub menu: &'a MenuLook,
    #[cfg(feature = "hover-card")]
    pub motion: &'a MotionLook,
}

/// The look of every widget eggshell draws.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Look {
    /// The text role of controls.
    pub text: TextSpec,
    /// The registered family that draws each weight of a family.
    pub faces: Faces,
    /// Checkboxes.
    pub checkbox: CheckboxLook,
    /// Radio buttons.
    pub radio: RadioLook,
    /// Switches.
    pub switch: SwitchLook,
    /// Sliders.
    pub slider: SliderLook,
    /// Progress bars.
    pub progress: ProgressLook,
    /// Select triggers.
    pub select: SelectLook,
    /// Menus, and the lists selects open.
    pub menu: MenuLook,
    /// Tooltips.
    pub tooltip: TooltipLook,
    /// Key chips.
    pub kbd: KbdLook,
    /// TODO(prose)
    pub mount: MountLook,
    /// Rich text: links and inline code.
    pub rich: RichTextLook,
    /// Text fields.
    pub input: InputLook,
    /// Selected text.
    pub selection: Selection,
    /// Scroll containers.
    pub scroll: ScrollLook,
    /// Tables.
    pub table: TableLook,
    /// What a modal overlay paints over the screen behind its box. Usually
    /// translucent.
    pub scrim: Color32,
    /// How overlays that declare when they are shown enter and leave.
    pub motion: MotionLook,
    /// TODO(prose): the design system's named values, from which egui's own look is set.
    pub tokens: Tokens,
    /// TODO(prose): the classes of every widget's parts, by layer.
    pub sheet: crate::sheet::Sheet,
    /// TODO(prose): the fonts the style is drawn in, added to egui as a
    /// layout first builds with the style.
    pub fonts: Vec<egui::FontInsert>,
    /// TODO(prose): badges and chips.
    #[cfg(feature = "badge")]
    pub badge: crate::owned::badge::Look,
    /// TODO(prose): disclosures and accordions.
    #[cfg(feature = "disclosure")]
    pub disclosure: crate::owned::disclosure::Look,
    /// TODO(prose): hover cards.
    #[cfg(feature = "hover-card")]
    pub hover_card: crate::owned::hover_card::Look,
    /// TODO(prose): the typeset Markdown documents are spaced by; its
    /// parts' rules are in the sheet, which [`Typeset::apply`] writes with it.
    ///
    /// [`Typeset::apply`]: crate::owned::markdown::Typeset::apply
    #[cfg(feature = "markdown")]
    pub markdown: crate::owned::markdown::Typeset,
    /// TODO(prose): navigation menus' delays and panels.
    #[cfg(feature = "navigation-menu")]
    pub navigation_menu: crate::owned::navigation_menu::Look,
    /// TODO(prose): notifications.
    #[cfg(feature = "notify")]
    pub notify: crate::owned::notify::Look,
    /// TODO(prose): skeletons.
    #[cfg(feature = "skeleton")]
    pub skeleton: crate::owned::skeleton::Look,
    /// TODO(prose): spinners.
    #[cfg(feature = "spinner")]
    pub spinner: crate::owned::spinner::Look,
}

impl Look {
    /// [`role`](Self::role) with a control size's text size laid over it.
    pub fn role_sized(&self, section: &Option<TextSpec>, size: Option<TextSize>) -> TextSpec {
        let role = self.role(section).clone();
        match size {
            Some(TextSize { size, line_height }) => TextSpec {
                size: size.into(),
                line_height: line_height.into(),
                ..role
            },
            None => role,
        }
    }

    /// The text role of a widget section: its own, or [`Look::text`].
    pub fn role<'a>(&'a self, section: &'a Option<TextSpec>) -> &'a TextSpec {
        section.as_ref().unwrap_or(&self.text)
    }

    /// The light look of the first enabled shadcn style, built once: the
    /// look of a `Ui` that is no node's.
    pub(crate) fn shared_default() -> Arc<Self> {
        static DEFAULT: std::sync::LazyLock<Arc<Look>> = std::sync::LazyLock::new(|| {
            Arc::new(Look::new(&Tokens::light(
                crate::theme::ShadcnStyle::first_enabled(),
            )))
        });
        DEFAULT.clone()
    }

    /// TODO(prose): every section filled from `tokens` the way shadcn draws
    /// it, in the tokens' theme, and the widgets' look in the sheet: the
    /// generated sheets of the tokens' style and the recorded exceptions.
    pub fn new(tokens: &Tokens) -> Self {
        use crate::theme::size;
        let t = tokens;
        let dark = t.theme == Theme::Dark;
        let clear = Color32::TRANSPARENT;
        let flat = |fill, text| Colors {
            fill,
            border: clear,
            text,
        };

        let pts = |units: f32| Points::new(t.points(Units::new(units)));
        let control = Metrics {
            height: Points::new(t.control_height()),
            padding_x: Points::new(t.points(t.button_padding.x)),
            gap: Points::new(t.points(t.control_gap)),
            radius: t.radius_control(),
            text: None,
        };
        let xs_text = Some(t.text.xs);
        let u = |units: f32| t.points(Units::new(units));
        let small = |m: Metrics| Metrics {
            height: m.height - pts(1.0),
            padding_x: m.padding_x - pts(1.0),
            gap: m.gap.min(pts(1.5)),
            radius: t.radius_control_small(),
            ..m
        };
        let tiny = |m: Metrics| Metrics {
            height: m.height - pts(3.0),
            padding_x: m.padding_x - pts(2.0),
            gap: m.gap.min(pts(1.0)),
            radius: t.radius_control_small(),
            text: xs_text,
        };

        // Sera's label beside a checkbox, radio button or switch is
        // `peer-data-[slot=checkbox]:text-sm` (`style-sera.css` 781), a step
        // over its controls' `text-xs`.
        let label_text = t.text_role_at(t.label_weight);
        #[cfg(feature = "style-sera")]
        let label_text = if t.shadcn_style == crate::theme::ShadcnStyle::Sera {
            TextSpec {
                size: t.text.sm.size.into(),
                line_height: t.text.sm.line_height.into(),
                ..label_text
            }
        } else {
            label_text
        };
        let checkbox = {
            let box_at = |gap: Option<Points>, text| CheckboxMetrics { gap, text };
            CheckboxLook {
                sizes: Keyed::new(Size::DEFAULT, box_at(None, None))
                    .with(size::SM, box_at(Some(pts(1.5)), None))
                    .with(size::XS, box_at(Some(pts(1.5)), xs_text)),
                text: Some(label_text.clone()),
            }
        };
        let radio = {
            let circle = |gap: Option<Points>, text| RadioMetrics { gap, text };
            RadioLook {
                sizes: Keyed::new(Size::DEFAULT, circle(None, None))
                    .with(size::SM, circle(Some(pts(1.5)), None))
                    .with(size::XS, circle(Some(pts(1.5)), xs_text)),
                text: Some(label_text.clone()),
            }
        };
        let switch = {
            let switch_at = |text| SwitchMetrics { text };
            SwitchLook {
                sizes: Keyed::new(Size::DEFAULT, switch_at(None))
                    .with(size::SM, switch_at(None))
                    .with(size::XS, switch_at(xs_text)),
                gap: None,
                text: Some(label_text),
                slide: Duration::from_millis(150),
            }
        };
        let slider = {
            let slider_at = |track_height: f32,
                             thumb_size: f32,
                             text: Option<TextSize>,
                             header_gap: f32| SliderMetrics {
                track_height: Points::new(track_height),
                thumb_size: Points::new(thumb_size),
                radius: t.slider_radius,
                text,
                header_gap: Points::new(header_gap),
            };
            SliderLook {
                sizes: Keyed::new(
                    Size::DEFAULT,
                    slider_at(
                        t.points(t.slider_track),
                        t.points(t.slider_thumb),
                        None,
                        8.0,
                    ),
                )
                .with(
                    size::SM,
                    slider_at(
                        t.points(t.slider_track).min(u(1.0)),
                        t.points(t.slider_thumb) - u(0.5),
                        None,
                        u(1.5),
                    ),
                )
                .with(
                    size::XS,
                    slider_at(
                        t.points(t.slider_track).min(u(0.75)),
                        t.points(t.slider_thumb) - u(1.0),
                        xs_text,
                        u(1.0),
                    ),
                ),
                label: States::still(flat(clear, t.foreground), t.background),
                readout: States::still(flat(clear, t.muted_foreground), t.background),
            }
        };
        let input = {
            let field_at = |text| InputMetrics { text };
            InputLook {
                sizes: Keyed::new(Size::DEFAULT, field_at(None))
                    .with(size::SM, field_at(None))
                    .with(size::XS, field_at(xs_text)),
                // input.tsx: `placeholder:text-muted-foreground`.
                placeholder: Some(t.muted_foreground),
            }
        };
        // shadcn's `animate-in` (150 ms) for popovers, dropdown menus and
        // selects: `zoom-in-95 slide-in-from-*-2`. dialog::Content:
        // `zoom-in-95 duration-200`. SheetContent:
        // `slide-in-from-*`, `ease-in-out`, 500 ms open and 300 ms close.
        let animate = KindMotion {
            entry: Entry::Pop,
            enter: Duration::from_millis(150),
            exit: Duration::from_millis(150),
            easing: crate::Easing::Default,
        };
        let motion = MotionLook {
            popover: animate,
            menu: animate,
            tooltip: KindMotion {
                entry: Entry::Zoom,
                ..animate
            },
            dialog: KindMotion {
                entry: Entry::Zoom,
                enter: Duration::from_millis(200),
                exit: Duration::from_millis(200),
                easing: crate::Easing::Default,
            },
            sheet: KindMotion {
                entry: Entry::Slide,
                enter: Duration::from_millis(500),
                exit: Duration::from_millis(300),
                easing: crate::Easing::InOut,
            },
        };
        let text = t.text_role();
        let select = SelectLook {
            sizes: Keyed::new(Size::DEFAULT, control)
                .with(size::SM, small(control))
                .with(size::XS, tiny(control)),
            chevron: Points::new(16.0),
            chevron_opacity: Opacity::new(0.5),
        };
        // shadcn's DropdownMenu: items `px-2 py-1.5` and a `text-xs`
        // shortcut. The look is the generated sheet's.
        let menu = MenuLook {
            item_padding: Padding::new(
                Points::new(t.points(t.item_padding.x)),
                Points::new(t.points(t.item_padding.y)),
            ),
            gap: Distance::new(4.0),
            text: None,
            shortcut_text: TextSpec {
                size: 12.0,
                line_height: 16.0,
                family: FontFamily::Proportional,
                weight: Weight::Normal,
            },
        };
        // shadcn's typography: a link is `font-medium text-primary underline`,
        // inline code `rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm`.
        let rich = RichTextLook {
            link: t.primary,
            link_underline: None,
            link_weight: Weight::Medium,
            link_focus: LinkFocus {
                ring: t.focus(),
                offset: Distance::ZERO,
                radius: Em::new(0.125),
            },
            code: InlineCode {
                fill: t.muted,
                radius: t.radius_sm(),
                padding_x: Points::new(4.8),
                padding_y: Points::new(3.2),
                size: Em::new(0.875),
            },
        };
        #[cfg(any(
            feature = "badge",
            feature = "hover-card",
            feature = "notify",
            feature = "spinner"
        ))]
        let base = Base {
            tokens: t,
            #[cfg(feature = "notify")]
            text: &text,
            #[cfg(any(feature = "hover-card", feature = "notify"))]
            menu: &menu,
            #[cfg(feature = "hover-card")]
            motion: &motion,
        };
        let fonts = t
            .font
            .as_ref()
            .map(crate::theme::FontSet::inserts)
            .unwrap_or_default();
        #[cfg(feature = "badge")]
        let badge = crate::theme::Shadcn::badge(t, &base);
        #[cfg(feature = "disclosure")]
        let disclosure = crate::owned::disclosure::Look::shadcn();
        #[cfg(feature = "hover-card")]
        let hover_card = crate::theme::Shadcn::hover_card(&base);
        #[cfg(feature = "markdown")]
        let markdown = crate::owned::markdown::Typeset::default();
        #[cfg(feature = "navigation-menu")]
        let navigation_menu = crate::owned::navigation_menu::Look::default();
        #[cfg(feature = "notify")]
        let notify = crate::theme::Shadcn::notify(t, &base);
        #[cfg(feature = "skeleton")]
        let skeleton = crate::owned::skeleton::Look::shadcn();
        #[cfg(feature = "spinner")]
        let spinner = crate::owned::spinner::Look::from_base(&base);
        let mut look = Self {
            text,
            faces: t
                .font
                .as_ref()
                .map_or_else(Faces::egui_regular, crate::theme::FontSet::declared),
            checkbox,
            radio,
            switch,
            slider,
            progress: ProgressLook {
                radius: Radius::Full,
                range: flat(t.primary, t.primary_foreground),
            },
            select,
            menu,
            // shadcn's TooltipContent: a 10 pt arrow, flush with the trigger.
            // The delay is deliberately not shadcn's 0 ms, which assumes
            // tooltips are rare (desktop apps use them densely); the grace is
            // Radix's `skipDelayDuration`.
            tooltip: TooltipLook {
                arrow: Some(Arrow {
                    size: Points::new(10.0),
                }),
                gap: Distance::new(0.0),
                delay: Duration::from_millis(300),
                grace: Duration::from_millis(300),
            },
            // shadcn's Kbd: `bg-muted text-muted-foreground h-5 min-w-5 rounded-sm
            // px-1 text-xs font-medium`, and inside a tooltip
            // `bg-background/20 text-background` (`/10` in the dark theme).
            kbd: KbdLook {
                page: flat(t.muted, t.muted_foreground),
                tooltip: flat(
                    if dark {
                        t.background_10()
                    } else {
                        t.background_20()
                    },
                    t.background,
                ),
                border_width: Points::ZERO,
                radius: t.radius_sm(),
                padding_x: Points::new(4.0),
                height: Points::new(20.0),
                text: Some(TextSpec {
                    size: 12.0,
                    line_height: 16.0,
                    family: FontFamily::Proportional,
                    weight: t.control_weight,
                }),
            },
            // A captioned mount: `text-muted-foreground` above `border rounded-md
            // p-4`, as the docs page's examples were rendered for the pick.
            mount: MountLook {
                caption: t.muted_foreground,
                caption_text: None,
                gap: Points::new(6.0),
                border: t.border,
                border_width: Points::new(1.0),
                radius: t.radius_md(),
                padding: Points::new(16.0),
                bare_padding: Points::new(8.0),
                selected_ring: t.primary,
            },
            rich,
            input,
            selection: Selection::browser(),
            // shadcn's ScrollArea: `w-2.5` bar, `bg-border` `rounded-full` thumb;
            // Radix's keeps its thumb at least 18 px long.
            scroll: ScrollLook {
                width: Points::new(10.0),
                reveal: BarReveal::HOVER,
                thumb: t.border,
                thumb_hover: t.border,
                thumb_active: t.border,
                track: clear,
                radius: Radius::Full,
                min_thumb_length: Points::new(18.0),
                fade: EdgeFade::OFF,
            },
            // shadcn's Table: `border-b` rows, none under the last; the stripes
            // and groups are eggshell's own.
            table: TableLook {
                group_text_size: Some(TextSize::new(Points::new(12.0), Points::new(16.0))),
                group_weight: Weight::Medium,
                group_end: GroupEnd::Gap(Points::new(12.0)),
            },
            // shadcn's overlays are `bg-black/50`; with no backdrop blur (#40) the
            // scrim alone separates a dialog from the page, so it is darker.
            scrim: Color32::from_black_alpha(204),
            motion,
            tokens: t.clone(),
            sheet: crate::sheet::Sheet::new(),
            fonts,
            #[cfg(feature = "badge")]
            badge,
            #[cfg(feature = "disclosure")]
            disclosure,
            #[cfg(feature = "hover-card")]
            hover_card,
            #[cfg(feature = "markdown")]
            markdown,
            #[cfg(feature = "navigation-menu")]
            navigation_menu,
            #[cfg(feature = "notify")]
            notify,
            #[cfg(feature = "skeleton")]
            skeleton,
            #[cfg(feature = "spinner")]
            spinner,
        };
        look.write_look();
        look
    }

    /// What an opt-in widget's look is built from, from this look.
    /// Writes the widgets' look: the generated sheets of the tokens' style
    /// and theme, eggshell's own rules around them, the recorded exceptions
    /// over them, and the tokens' refinements over all of those.
    fn write_look(&mut self) {
        crate::owned::table::write_group_band(&mut self.sheet);
        crate::sheets::write(&mut self.sheet, self.tokens.shadcn_style, self.tokens.theme);
        crate::owned::input::write_field_sizes(&mut self.sheet);
        self.write_exceptions();
        #[cfg(feature = "disclosure")]
        {
            crate::owned::disclosure::write_exceptions(&mut self.sheet);
            crate::owned::disclosure::write_collapsible_exceptions(&mut self.sheet);
            crate::owned::disclosure::write_tree_exceptions(&mut self.sheet);
        }
        #[cfg(feature = "command")]
        crate::owned::command::write_exceptions(self);
        #[cfg(feature = "notify")]
        crate::owned::notify::write_exceptions(&self.notify, &mut self.sheet);
        #[cfg(feature = "alert")]
        crate::owned::alert::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        #[cfg(feature = "menubar")]
        crate::owned::menubar::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        #[cfg(feature = "navigation-menu")]
        crate::owned::navigation_menu::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        #[cfg(feature = "badge")]
        crate::owned::badge::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        #[cfg(feature = "form")]
        crate::owned::form::write_exceptions(&mut self.sheet);
        #[cfg(feature = "markdown")]
        crate::owned::markdown::Typeset::default().write_rules(&mut self.sheet);
        self.tokens.refinements.write(&mut self.sheet);
    }

    /// Writes the [`InputLook`] and the selection colours for a window whose
    /// focus is `focus` into `egui`, the style of the `Ui` a text field is
    /// drawn in, so that egui's `TextEdit` draws as the look says, at `size`.
    /// See [`InputLook`] for what is approximated.
    pub fn map_input(&self, egui: &mut egui::Style, size: Size, focus: WindowFocus) {
        self.map_input_as(egui, (size, focus), None);
    }

    /// [`map_input`](Self::map_input) for a field in the ARIA state `aria`,
    /// such as an invalid one.
    pub(crate) fn map_input_as(
        &self,
        egui: &mut egui::Style,
        (size, focus): (Size, WindowFocus),
        aria: Option<crate::Aria>,
    ) {
        let input = &self.input;
        let frame = self.input_frame_as(size, aria);
        let v = &mut egui.visuals;
        v.text_edit_bg_color = frame.fill;
        v.weak_text_color = input.placeholder;
        let radius = egui::CornerRadius::same(frame.radius);
        let clear = Color32::TRANSPARENT;
        let width = frame.border_width;
        let stroke = |sides: crate::Sides<Option<Color32>>| match frame.sided() {
            true => clear,
            false => sides.top.unwrap_or(clear),
        };
        for (widget, border) in [
            (&mut v.widgets.inactive, frame.rest),
            (&mut v.widgets.hovered, frame.hover),
            (&mut v.widgets.active, frame.focused),
        ] {
            widget.bg_stroke = egui::Stroke::new(width, stroke(border));
            if let Some(text) = frame.text {
                widget.fg_stroke.color = text;
            }
            widget.corner_radius = radius;
            widget.expansion = 0.0;
        }
        v.selection.bg_fill = self.selection.get(focus).fill;
        // egui paints selected text in this colour; the field's own is the
        // one its `TextEdit` takes.
        let text = v
            .override_text_color
            .unwrap_or(v.widgets.inactive.fg_stroke.color);
        v.selection.stroke = egui::Stroke::new(width, text);
        egui.spacing.interact_size.y = frame.height;
        egui.spacing.button_padding = frame.padding;
    }

    /// The frame of a text field of `size` in the ARIA state `aria`.
    pub(crate) fn input_frame_as(
        &self,
        size: Size,
        aria: Option<crate::Aria>,
    ) -> crate::owned::input::Frame {
        use crate::owned::input::{self, Frame, keys as input_keys};
        let size = self.input.sizes.key_for(size);
        let mut keys = input_keys(size, crate::owned::Enablement::Enabled);
        keys.extend(aria.map(crate::sheet::Key::Aria));
        let classes = self.sheet.resolve(input::Part::Root, &keys, &self.tokens);
        Frame::of(&classes, &self.tokens)
    }

    /// TODO(prose): writes the recorded exceptions over the rules at the sheet's current layer. The input's: the sizes other than the default keep their metrics. The select's: a size the trigger's rules leave out keeps its metrics. The tabs': the trigger's 1 px trim comes out of its padding, the sizes other than the default keep their metrics, and wrapping lists keep their rows. The menu's: an item of the default variant keeps the generated look. The table's: its bands' borders, the last row's, a selected row's fill under the pointer, stripes and the first column's inset. The splitter's: its hit area, and the band and line it lights while hot (#53). The choice controls': a radio's dot is centred in its circle, and a size their rules leave out keeps its metrics. A preset calls this after its generated look.
    fn write_exceptions(&mut self) {
        #[cfg(feature = "style-nova")]
        crate::owned::button::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        crate::owned::toggle::write_exceptions(&mut self.sheet);
        crate::owned::input::write_exceptions(
            &mut self.sheet,
            &self.input,
            self.tokens.shadcn_style,
        );
        crate::owned::select::write_select_exceptions(&mut self.sheet, &self.select);
        crate::owned::tabs::write_exceptions(&mut self.sheet);
        crate::owned::menu::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        crate::owned::slider::write_exceptions(&mut self.sheet, self.tokens.shadcn_style);
        crate::owned::table::write_exceptions(&mut self.sheet);
        crate::owned::splitter::write_exceptions(&mut self.sheet);
        crate::owned::field::write_exceptions(
            &mut self.sheet,
            (&self.checkbox, &self.radio, &self.switch),
        );
    }
}

#[cfg(test)]
mod metric_tokens {
    use super::{RadiusScale, Spacing, TextScale};

    #[test]
    fn spacing_clamps_to_zero_and_takes_nan_as_the_default() {
        assert_eq!(Spacing::new(-1.0).points(4.0), 0.0);
        assert_eq!(Spacing::new(f32::NAN), Spacing::DEFAULT);
        assert_eq!(Spacing::new(3.5).points(9.0), 31.5);
    }

    #[test]
    fn the_radius_steps_are_shadcns_multiples_of_the_base() {
        let r = RadiusScale::new(10.0);
        let steps = [r.sm(), r.md(), r.lg(), r.xl(), r.xl2(), r.xl3(), r.xl4()];
        assert_eq!(steps, [6.0, 8.0, 10.0, 14.0, 18.0, 22.0, 26.0]);
        assert_eq!(
            (RadiusScale::new(5.0).sm(), RadiusScale::new(5.0).xl4()),
            (3.0, 13.0)
        );
        assert_eq!(RadiusScale::new(0.0).xl4(), 0.0);
        assert_eq!(RadiusScale::new(f32::NAN), RadiusScale::DEFAULT);
        assert_eq!(RadiusScale::new(-5.0).lg(), 0.0);
    }

    #[test]
    fn the_text_scale_is_tailwinds() {
        let t = TextScale::default();
        let pairs =
            [t.xs, t.sm, t.base, t.lg].map(|s| (f32::from(s.size), f32::from(s.line_height)));
        assert_eq!(
            pairs,
            [(12.0, 16.0), (14.0, 20.0), (16.0, 24.0), (18.0, 28.0)]
        );
    }
}
