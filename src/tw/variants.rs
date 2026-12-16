//! Interaction classes: what a node senses, groups, and the paint-only state
//! variants (`hover:`, `active:`, `focus:`, `focus-within:`, `group-hover:`)
//! with their transition.

use core::time::Duration;
use std::sync::Arc;

use egui::{Color32, Sense, Shadow, Vec2};

use super::{BoxPaint, Easing, Opacity, Progress, RingPlacement, Sides, Tw};
use crate::text::TextDecoration;

/// What a node senses. Egui's own [`Sense`] cannot say "nothing declared":
/// its hover-only sense is the empty set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Sensing {
    #[default]
    None,
    Hover,
    Click,
    Drag,
    ClickDrag,
}

impl Sensing {
    pub(crate) fn clicks(self) -> bool {
        matches!(self, Self::Click | Self::ClickDrag)
    }

    pub(crate) fn drags(self) -> bool {
        matches!(self, Self::Drag | Self::ClickDrag)
    }

    /// Whether the node takes presses: clicks or drags, not only hover.
    pub(crate) fn presses(self) -> bool {
        self.clicks() || self.drags()
    }

    pub(crate) fn or(self, other: Self) -> Self {
        match (
            self.clicks() || other.clicks(),
            self.drags() || other.drags(),
        ) {
            (true, true) => Self::ClickDrag,
            (true, false) => Self::Click,
            (false, true) => Self::Drag,
            (false, false) if self == Self::Hover || other == Self::Hover => Self::Hover,
            (false, false) => Self::None,
        }
    }

    /// Enough to be pressed: a node that only hovers, or senses nothing,
    /// becomes clickable.
    fn pressable(self) -> Self {
        match self {
            Self::None | Self::Hover => Self::Click,
            other => other,
        }
    }

    pub(crate) fn is_none(self) -> bool {
        self == Self::None
    }

    /// What a look's sheet may make a node sense: what its looks need to
    /// show (the pointer over it), never clicks or drags, which would make
    /// it a Tab stop. Whether a node is pressed or focused is the widget's.
    pub(crate) fn looks_only(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Hover | Self::Click | Self::Drag | Self::ClickDrag => Self::Hover,
        }
    }
}

impl From<Sensing> for Sense {
    fn from(sensing: Sensing) -> Sense {
        match sensing {
            Sensing::None | Sensing::Hover => Sense::hover(),
            Sensing::Click => Sense::click(),
            Sensing::Drag => Sense::drag(),
            Sensing::ClickDrag => Sense::click_and_drag(),
        }
    }
}

/// Whether the pointer can reach a node painted with a background or border,
/// or goes through it to what lies beneath, as CSS `pointer-events` does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PointerEvents {
    #[default]
    Auto,
    None,
}

impl PointerEvents {
    pub(crate) fn merge(self, other: Self) -> Self {
        if self == Self::None || other == Self::None {
            Self::None
        } else {
            Self::Auto
        }
    }
}

/// Whether a node's subtree is shown, as CSS `visibility` says. It is
/// inherited: a node without a class of its own takes its parent's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Visibility {
    #[default]
    Visible,
    Hidden,
}

/// Whether a scroll container shows its bars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Scrollbar {
    #[default]
    Shown,
    None,
}

impl Scrollbar {
    pub(crate) fn merge(self, other: Self) -> Self {
        if self == Self::None || other == Self::None {
            Self::None
        } else {
            Self::Shown
        }
    }
}

/// Whether a sensing node takes part in keyboard navigation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Focusability {
    #[default]
    Tab,
    Skip,
}

impl Focusability {
    pub(crate) fn merge(self, other: Self) -> Self {
        if self == Self::Skip || other == Self::Skip {
            Self::Skip
        } else {
            Self::Tab
        }
    }

    /// The egui sense for `sensing`, focusable unless the node opts out.
    pub(crate) fn sense(self, sensing: Sensing) -> Sense {
        let sense = Sense::from(sensing);
        match self {
            Self::Tab => sense,
            Self::Skip => sense - Sense::FOCUSABLE,
        }
    }
}

/// Whether a node is the `group` that its descendants' `group_hover` follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Grouping {
    #[default]
    Ungrouped,
    Group,
}

impl Grouping {
    pub(crate) fn merge(self, other: Self) -> Self {
        if self == Self::Group || other == Self::Group {
            Self::Group
        } else {
            Self::Ungrouped
        }
    }
}

/// TODO(prose): the paint a [`has`](Tw::has) rule's hover changes: the box's
/// fill, border and ring, and nothing its children inherit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxState(Paint);

/// The `has` hover paint setters, on [`BoxState`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! box_state_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        methods {
    /// `bg-<color>`.
    #[must_use]
    pub fn bg(self, color: impl Into<Color32>) -> Self as Bg(Color) {
        Self(self.0.bg(color))
    }

    /// `border-<color>`.
    #[must_use]
    pub fn border_color(self, color: impl Into<Color32>) -> Self as BorderColor(Color) {
        Self(self.0.border_color(color))
    }

    /// `ring-<width>`.
    #[must_use]
    pub fn ring(self, width: f32) -> Self as Ring(Len) {
        Self(self.0.ring(width))
    }

    /// `ring-<color>`.
    #[must_use]
    pub fn ring_color(self, color: impl Into<Color32>) -> Self as RingColor(Color) {
        Self(self.0.ring_color(color))
    }
        }
    } };
}

pub(crate) use box_state_table;

impl BoxState {
    box_state_table!(super::table::tw_setters);
}

impl super::BoxTw {
    /// TODO(prose): `hover:` inside a [`has`](Tw::has) rule: Tailwind's
    /// `has-*:hover:*`. It paints the hover of a node that senses it and
    /// makes none sense it.
    ///
    /// ```
    /// use eggshell_ui::{Match, tw};
    /// use egui::Color32;
    /// let card = tw()
    ///     .sense_click()
    ///     .has_child(Match::slot("field"), |b| b.hover(|p| p.bg(Color32::GRAY)));
    /// ```
    #[must_use]
    pub fn hover(self, paint: impl FnOnce(BoxState) -> BoxState) -> Self {
        Self(
            self.0
                .variant(|variants| &mut variants.hover, |p| paint(BoxState(p)).0),
        )
    }
}

/// The paint a state variant changes: colours, opacity, underline, ring,
/// shadow and translation. It has no layout or font-size methods on purpose,
/// so a state change never needs another layout pass.
///
/// Fields a variant leaves unset keep the base paint.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Paint {
    background: Option<Color32>,
    text: Option<Color32>,
    border: Sides<Option<Color32>>,
    ring_width: Option<f32>,
    ring_color: Option<Color32>,
    ring_placement: Option<RingPlacement>,
    shadow: Option<Shadow>,
    opacity: Option<Opacity>,
    decoration: Option<TextDecoration>,
    translate: Option<Vec2>,
}

/// The state paint setters, on [`Paint`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! state_paint_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        methods {
    /// `bg-<color>`.
    pub fn bg(mut self, color: impl Into<Color32>) -> Self as Bg(Color) {
        self.background = Some(color.into());
        self
    }

    /// `text-<color>`. Descendants that inherit their text colour follow it.
    pub fn text_color(mut self, color: impl Into<Color32>) -> Self as TextColor(Color) {
        self.text = Some(color.into());
        self
    }

    /// `border-<color>`: every side.
    pub fn border_color(mut self, color: impl Into<Color32>) -> Self as BorderColor(Color) {
        self.border = Sides::all(Some(color.into()));
        self
    }

    /// `border-x-<color>`: left and right.
    pub fn border_x_color(mut self, color: impl Into<Color32>) -> Self as BorderXColor(Color) {
        let color = Some(color.into());
        (self.border.left, self.border.right) = (color, color);
        self
    }

    /// `border-y-<color>`: top and bottom.
    pub fn border_y_color(mut self, color: impl Into<Color32>) -> Self as BorderYColor(Color) {
        let color = Some(color.into());
        (self.border.top, self.border.bottom) = (color, color);
        self
    }

    /// `border-t-<color>`.
    pub fn border_t_color(mut self, color: impl Into<Color32>) -> Self as BorderTColor(Color) {
        self.border.top = Some(color.into());
        self
    }

    /// `border-r-<color>`.
    pub fn border_r_color(mut self, color: impl Into<Color32>) -> Self as BorderRColor(Color) {
        self.border.right = Some(color.into());
        self
    }

    /// `border-b-<color>`.
    pub fn border_b_color(mut self, color: impl Into<Color32>) -> Self as BorderBColor(Color) {
        self.border.bottom = Some(color.into());
        self
    }

    /// `border-l-<color>`.
    pub fn border_l_color(mut self, color: impl Into<Color32>) -> Self as BorderLColor(Color) {
        self.border.left = Some(color.into());
        self
    }

    /// `ring-<width>`.
    pub fn ring(mut self, width: f32) -> Self as Ring(Len) {
        self.ring_width = Some(width);
        self
    }

    /// `ring-<color>`.
    pub fn ring_color(mut self, color: impl Into<Color32>) -> Self as RingColor(Color) {
        self.ring_color = Some(color.into());
        self
    }

    /// `ring-inset`: the ring is drawn inside the border box.
    pub fn ring_inset(mut self) -> Self as RingInset() {
        self.ring_placement = Some(RingPlacement::Inside);
        self
    }

    /// `shadow-*`.
    pub fn shadow(mut self, shadow: Shadow) -> Self as Shadow(Shadow) {
        self.shadow = Some(shadow);
        self
    }

    /// `opacity-*`.
    pub fn opacity(mut self, opacity: Opacity) -> Self as Opacity([Opacity]) {
        self.opacity = Some(opacity);
        self
    }

    /// `underline`.
    pub fn underline(mut self) -> Self as Underline() {
        self.decoration = Some(TextDecoration::Underline);
        self
    }

    /// `no-underline`.
    pub fn no_underline(mut self) -> Self as NoUnderline() {
        self.decoration = Some(TextDecoration::None);
        self
    }

    /// `translate-x-* translate-y-*`: moves the painting of the node and its
    /// subtree by `dx` and `dy` points. As with CSS transforms, layout and
    /// hit rects stay where they are, and the move eases with `transition`.
    pub fn translate(mut self, dx: f32, dy: f32) -> Self as Translate(Len, Len) {
        self.translate = Some(Vec2::new(dx, dy));
        self
    }

    /// `translate-y-*`: [`translate`](Self::translate) down by `dy` points.
    pub fn translate_y(self, dy: f32) -> Self as TranslateY(Len) {
        self.translate(0.0, dy)
    }
        }
    } };
}

pub(crate) use state_paint_table;

impl Paint {
    state_paint_table!(super::table::tw_setters);
}

impl Paint {
    pub(crate) fn sets_text_color(&self) -> bool {
        self.text.is_some()
    }

    fn is_finite(&self) -> bool {
        let ring = self.ring_width.is_none_or(f32::is_finite);
        ring && self.translate.is_none_or(Vec2::is_finite)
    }

    /// This paint with the properties `other` sets on top.
    fn merge(self, other: Self) -> Self {
        Self {
            background: other.background.or(self.background),
            text: other.text.or(self.text),
            border: Sides {
                top: other.border.top.or(self.border.top),
                right: other.border.right.or(self.border.right),
                bottom: other.border.bottom.or(self.border.bottom),
                left: other.border.left.or(self.border.left),
            },
            ring_width: other.ring_width.or(self.ring_width),
            ring_color: other.ring_color.or(self.ring_color),
            ring_placement: other.ring_placement.or(self.ring_placement),
            shadow: other.shadow.or(self.shadow),
            opacity: other.opacity.or(self.opacity),
            decoration: other.decoration.or(self.decoration),
            translate: other.translate.or(self.translate),
        }
    }

    /// `look` moved `progress` of the way to this paint. Colours and opacity
    /// blend; ring, shadow and underline switch at the halfway point.
    fn towards(&self, look: NodeLook, progress: Progress) -> NodeLook {
        if progress == Progress::START {
            return look;
        }
        let switched = progress >= Progress::new(0.5);
        let blend = |from: Option<Color32>, to: Option<Color32>| match (from, to) {
            (Some(from), Some(to)) => Some(from.lerp_to_gamma(to, progress.into())),
            (None, Some(to)) => Some(to.gamma_multiply(progress.into())),
            (from, None) => from,
        };
        let sides = look.paint.border_colors;
        let paint = BoxPaint {
            background: blend(look.paint.background, self.background),
            border_colors: Sides {
                top: blend(sides.top, self.border.top),
                right: blend(sides.right, self.border.right),
                bottom: blend(sides.bottom, self.border.bottom),
                left: blend(sides.left, self.border.left),
            },
            ring_width: self
                .ring_width
                .filter(|_| switched)
                .or(look.paint.ring_width),
            ring_color: self
                .ring_color
                .filter(|_| switched)
                .or(look.paint.ring_color),
            ring_placement: self
                .ring_placement
                .filter(|_| switched)
                .unwrap_or(look.paint.ring_placement),
            shadow: self.shadow.filter(|_| switched).or(look.paint.shadow),
            opacity: self.opacity.map_or(look.paint.opacity, |to| {
                Opacity::new(progress.lerp(look.paint.opacity.into(), to.into()))
            }),
            ..look.paint
        };
        NodeLook {
            paint,
            translate: self.translate.map_or(look.translate, |to| {
                look.translate + (to - look.translate) * f32::from(progress)
            }),
            text: blend(Some(look.text), self.text).unwrap_or(look.text),
            decoration: self
                .decoration
                .filter(|_| switched)
                .unwrap_or(look.decoration),
        }
    }
}

/// The states a node can have variants for, in the order they override one
/// another (the order Tailwind emits them in).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum State {
    GroupHover,
    Hover,
    FocusWithin,
    Focus,
    Highlighted,
    Active,
    DragAccepts,
    DragOver,
    DragLifted,
}

impl State {
    pub(crate) const ALL: [Self; 9] = [
        Self::GroupHover,
        Self::Hover,
        Self::FocusWithin,
        Self::Focus,
        Self::Highlighted,
        Self::Active,
        Self::DragAccepts,
        Self::DragOver,
        Self::DragLifted,
    ];
}

/// How far each state has taken hold.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Presence {
    pub group_hover: Progress,
    pub hover: Progress,
    pub focus_within: Progress,
    pub focus: Progress,
    pub highlighted: Progress,
    pub active: Progress,
    pub drag_accepts: Progress,
    pub drag_over: Progress,
    pub drag_lifted: Progress,
}

impl Presence {
    /// No state has taken hold.
    #[cfg(test)]
    pub(crate) const AT_REST: Self = Self {
        group_hover: Progress::START,
        hover: Progress::START,
        focus_within: Progress::START,
        focus: Progress::START,
        highlighted: Progress::START,
        active: Progress::START,
        drag_accepts: Progress::START,
        drag_over: Progress::START,
        drag_lifted: Progress::START,
    };

    fn of(self, state: State) -> Progress {
        match state {
            State::GroupHover => self.group_hover,
            State::Hover => self.hover,
            State::FocusWithin => self.focus_within,
            State::Focus => self.focus,
            State::Highlighted => self.highlighted,
            State::Active => self.active,
            State::DragAccepts => self.drag_accepts,
            State::DragOver => self.drag_over,
            State::DragLifted => self.drag_lifted,
        }
    }
}

/// What a node is painted with, besides its geometry.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NodeLook {
    pub paint: BoxPaint,
    /// How far the node and its subtree are painted from their layout.
    pub translate: Vec2,
    pub text: Color32,
    pub decoration: TextDecoration,
}

/// A node's state variants and how they transition: most nodes have none,
/// so the data is behind a shared pointer and a [`Tw`] stays small.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Variants(Option<Arc<VariantData>>);

impl Variants {
    /// Whether a `focus:` look is set.
    pub(crate) fn has_focus(&self) -> bool {
        self.data().is_some_and(VariantData::has_focus)
    }

    /// These variants with `paint` as the `focus:` look.
    pub(crate) fn with_focus(mut self, paint: Paint) -> Self {
        self.edit(|data| data.focus = Some(paint));
        self
    }

    /// These variants with `other`'s on top, state by state.
    pub(crate) fn merge(self, other: Self) -> Self {
        Self(match (self.0, other.0) {
            (Some(ours), Some(theirs)) => Some(Arc::new(ours.merge(*theirs))),
            (ours, theirs) => theirs.or(ours),
        })
    }

    pub(crate) fn get(&self, state: State) -> Option<&Paint> {
        self.data()?.get(state)
    }

    /// Whether any variant changes the text colour.
    pub(crate) fn sets_text_color(&self) -> bool {
        self.data().is_some_and(VariantData::sets_text_color)
    }

    /// `base` with every variant applied at its [`Presence`].
    pub(crate) fn resolve(&self, base: NodeLook, presence: Presence) -> NodeLook {
        self.data()
            .map_or(base, |data| data.resolve(base, presence))
    }

    pub(crate) fn transition(&self) -> Option<Duration> {
        self.data().and_then(|data| data.transition)
    }

    pub(crate) fn animate_layout(&self) -> Option<Duration> {
        self.data().and_then(|data| data.animate_layout)
    }

    #[cfg(feature = "disclosure")]
    pub(crate) fn transition_transform(&self) -> Option<Duration> {
        self.data().and_then(|data| data.transition_transform)
    }

    pub(crate) fn easing(&self) -> Easing {
        self.data().map_or(Easing::Default, |data| data.easing)
    }

    /// Only the `group-hover:` look of these variants.
    fn only_group_hover(&self) -> Self {
        match self.data().and_then(|data| data.group_hover) {
            None => Self::default(),
            group_hover => Self(Some(Arc::new(VariantData {
                group_hover,
                ..VariantData::default()
            }))),
        }
    }

    fn data(&self) -> Option<&VariantData> {
        self.0.as_deref()
    }

    fn edit(&mut self, set: impl FnOnce(&mut VariantData)) {
        set(Arc::make_mut(self.0.get_or_insert_with(Arc::default)));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct VariantData {
    hover: Option<Paint>,
    active: Option<Paint>,
    group_hover: Option<Paint>,
    focus: Option<Paint>,
    focus_within: Option<Paint>,
    highlighted: Option<Paint>,
    drag_accepts: Option<Paint>,
    drag_over: Option<Paint>,
    drag_lifted: Option<Paint>,
    transition: Option<Duration>,
    animate_layout: Option<Duration>,
    transition_transform: Option<Duration>,
    easing: Easing,
}

impl VariantData {
    /// Whether a `focus:` look is set.
    pub(crate) fn has_focus(&self) -> bool {
        self.focus.is_some()
    }

    /// These variants with `other`'s on top, state by state.
    pub(crate) fn merge(self, other: Self) -> Self {
        let both = |ours: Option<Paint>, theirs: Option<Paint>| match (ours, theirs) {
            (Some(ours), Some(theirs)) => Some(ours.merge(theirs)),
            (ours, theirs) => theirs.or(ours),
        };
        Self {
            hover: both(self.hover, other.hover),
            active: both(self.active, other.active),
            group_hover: both(self.group_hover, other.group_hover),
            focus: both(self.focus, other.focus),
            focus_within: both(self.focus_within, other.focus_within),
            highlighted: both(self.highlighted, other.highlighted),
            drag_accepts: both(self.drag_accepts, other.drag_accepts),
            drag_over: both(self.drag_over, other.drag_over),
            drag_lifted: both(self.drag_lifted, other.drag_lifted),
            transition: other.transition.or(self.transition),
            animate_layout: other.animate_layout.or(self.animate_layout),
            transition_transform: other.transition_transform.or(self.transition_transform),
            easing: if other.easing == Easing::Default {
                self.easing
            } else {
                other.easing
            },
        }
    }

    pub(crate) fn get(&self, state: State) -> Option<&Paint> {
        match state {
            State::GroupHover => self.group_hover.as_ref(),
            State::Hover => self.hover.as_ref(),
            State::FocusWithin => self.focus_within.as_ref(),
            State::Focus => self.focus.as_ref(),
            State::Highlighted => self.highlighted.as_ref(),
            State::Active => self.active.as_ref(),
            State::DragAccepts => self.drag_accepts.as_ref(),
            State::DragOver => self.drag_over.as_ref(),
            State::DragLifted => self.drag_lifted.as_ref(),
        }
    }

    /// Whether any variant changes the text colour.
    pub(crate) fn sets_text_color(&self) -> bool {
        State::ALL
            .iter()
            .any(|&state| self.get(state).is_some_and(Paint::sets_text_color))
    }

    /// `base` with every variant applied at its [`Presence`].
    pub(crate) fn resolve(&self, base: NodeLook, presence: Presence) -> NodeLook {
        State::ALL.iter().fold(base, |look, &state| {
            self.get(state)
                .map_or(look, |paint| paint.towards(look, presence.of(state)))
        })
    }
}

impl Tw {
    /// How an icon these classes turn moves between its angles: over what
    /// time and along what curve, or at once.
    #[cfg(feature = "disclosure")]
    pub(crate) fn turn_motion(&self) -> Option<(Duration, Easing)> {
        let sheet = self.sheet_layer().map(|sheet| &sheet.variants);
        let duration = self
            .variants
            .transition_transform()
            .or_else(|| sheet?.transition_transform())?;
        let easing = match self.variants.easing() {
            Easing::Default => sheet.map_or(Easing::Default, Variants::easing),
            own => own,
        };
        Some((duration, easing))
    }

    /// The border colour of each side the `state` variant gives, where it
    /// does.
    pub(crate) fn variant_border(&self, state: State) -> Sides<Option<Color32>> {
        self.variants
            .get(state)
            .map_or_else(Sides::default, |paint| paint.border)
    }

    /// The ring width and colour the `state` variant gives, each if it does.
    pub(crate) fn variant_ring(&self, state: State) -> (Option<f32>, Option<Color32>) {
        self.variants
            .get(state)
            .map_or((None, None), |paint| (paint.ring_width, paint.ring_color))
    }

    /// Sets the variant `slot` selects to `paint` applied to it, unless that
    /// gives it a length that is not finite.
    #[cfg_attr(feature = "inspect", track_caller)]
    fn variant(
        mut self,
        slot: fn(&mut VariantData) -> &mut Option<Paint>,
        paint: impl FnOnce(Paint) -> Paint,
    ) -> Self {
        let lengths = &mut self.lengths;
        self.variants.edit(|data| {
            let before = slot(data).unwrap_or_default();
            *slot(data) = Some(lengths.keep(before, paint(before), Paint::is_finite));
        });
        self
    }

    /// `hover:`. The pointer is over the node's border box with no sensing
    /// node above it, or over a sensing descendant, as `:hover` is in CSS.
    /// Implies [`sense_hover`](Self::sense_hover).
    /// `paint` receives the paint set so far, so calls accumulate.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn hover(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        let mut tw = self.variant(|variants| &mut variants.hover, paint);
        tw.sensing = tw.sensing.or(Sensing::Hover);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantHover);
        tw
    }

    /// `active:`. The primary button is held on the node. Implies at least
    /// [`sense_click`](Self::sense_click).
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn active(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        let mut tw = self.variant(|variants| &mut variants.active, paint);
        tw.sensing = tw.sensing.pressable();
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantActive);
        tw
    }

    /// `group-hover:`. The nearest ancestor marked [`group`](Self::group) is
    /// hovered.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn group_hover(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
        let mut tw = self.variant(|variants| &mut variants.group_hover, paint);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantGroupHover);
        tw
    }

    /// `focus-visible:`. The node has keyboard focus. Implies at least
    /// [`sense_click`](Self::sense_click), which makes the node a Tab stop
    /// (see [`focusable_none`](Self::focusable_none)). egui does not give
    /// focus to a node on a click, so this is `focus-visible`, not `focus`.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn focus(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        let mut tw = self.variant(|variants| &mut variants.focus, paint);
        tw.sensing = tw.sensing.pressable();
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantFocus);
        tw
    }

    /// TODO(prose): `data-highlighted:`. The node is the current item of
    /// a menu or listbox, whether the keyboard or the pointer made it
    /// current; never true of a node that is not an item. Implies
    /// [`sense_hover`](Self::sense_hover).
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn highlighted(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        let mut tw = self.variant(|variants| &mut variants.highlighted, paint);
        tw.sensing = tw.sensing.or(Sensing::Hover);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantHighlighted);
        tw
    }

    /// `focus-within:`. The node, or a widget its draw closure or a
    /// descendant's registered, has keyboard focus. Needs an identified node
    /// but no sense. Widgets that appear this frame count from the next one.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn focus_within(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
        let mut tw = self.variant(|variants| &mut variants.focus_within, paint);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantFocusWithin);
        tw
    }

    /// A drag that the node's [`drop_target`](crate::NodeHandle::drop_target)s
    /// would take is in progress, anywhere in the window: the drop zones of
    /// a drag light up. Known for in-app drags and, for files dragged in from
    /// outside, from the moment they hover over the window. Needs an
    /// identified node.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn drag_accepts(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
        let mut tw = self.variant(|variants| &mut variants.drag_accepts, paint);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantDragAccepts);
        tw
    }

    /// [`drag_accepts`](Self::drag_accepts), and the drag is over this
    /// target, so a release here drops here. It applies on top of
    /// `drag_accepts`. It stays off for files dragged in from outside while
    /// the platform gives no pointer position (winit 0.30): nothing is shown
    /// as targeted on a guess. Of nested targets, only the innermost one that
    /// takes the drag is over.
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn drag_over(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
        let mut tw = self.variant(|variants| &mut variants.drag_over, paint);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantDragOver);
        tw
    }

    /// The node is the source of the drag in progress. With
    /// [`DragImage::Live`](crate::DragImage::Live) the node is the image that
    /// follows the pointer, and this is its look; with a [`drag_preview`](crate::NodeHandle::drag_preview) or no image it
    /// is the look of the node in its slot. The slot of a live image is not
    /// painted by the node, since the node has left it: give a node around
    /// it from [`Builder::dragging`](crate::Builder::dragging).
    #[cfg_attr(feature = "inspect", track_caller)]
    pub fn drag_lifted(self, paint: impl FnOnce(Paint) -> Paint) -> Self {
        #[cfg_attr(not(feature = "inspect"), allow(unused_mut))]
        let mut tw = self.variant(|variants| &mut variants.drag_lifted, paint);
        #[cfg(feature = "inspect")]
        tw.note(super::Property::VariantDragLifted);
        tw
    }

    /// Sets the scroll padding as `set` says, to `units` of space; a length that is not finite is ignored and noted, as the layout
    /// classes' are.
    fn scroll_padding_by(mut self, units: f32, set: impl FnOnce(&mut Sides<f32>, f32)) -> Self {
        let before = self.scroll_padding;
        let mut after = before;
        set(&mut after, units.max(0.0));
        let finite = |sides: &Sides<f32>| {
            [sides.top, sides.right, sides.bottom, sides.left]
                .iter()
                .all(|side| side.is_finite())
        };
        self.scroll_padding = self.lengths.keep(before, after, finite);
        self
    }

    fn easing(mut self, easing: Easing) -> Self {
        self.variants.edit(|variants| variants.easing = easing);
        self
    }

    /// Whether the classes declare a sense, a group, a `hover` or `active`
    /// variant a transition or an animated layout, which only an identified node can carry.
    /// `group_hover` alone reads its group's state and needs no identity of
    /// its own, so an anonymous child can follow its parent's hover.
    pub(crate) fn needs_identity(&self) -> bool {
        !self.sensing.is_none()
            || self.grouping == Grouping::Group
            || self.variants.get(State::Hover).is_some()
            || self.variants.get(State::Active).is_some()
            || self.variants.get(State::Focus).is_some()
            || self.variants.get(State::FocusWithin).is_some()
            || self.variants.get(State::Highlighted).is_some()
            || self.variants.get(State::DragAccepts).is_some()
            || self.variants.get(State::DragOver).is_some()
            || self.variants.get(State::DragLifted).is_some()
            || self.variants.transition().is_some()
            || self.variants.animate_layout().is_some()
    }

    /// The classes without what [`needs_identity`](Self::needs_identity)
    /// lists: what an anonymous node keeps of them.
    pub(crate) fn without_identity(self) -> Self {
        Self {
            sensing: Sensing::None,
            grouping: Grouping::Ungrouped,
            variants: self.variants.only_group_hover(),
            ..self
        }
    }
}

/// The behavior setters, on [`Tw`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! behavior_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        methods {
    /// The node reports clicks.
    pub fn sense_click(mut self) -> Self as SenseClick() {
        self.sensing = self.sensing.or(Sensing::Click);
        self
    }

    /// Tailwind's `cursor-pointer`: the pointing hand while the pointer is
    /// over the node, as over a link. It adds no sense: the node still
    /// needs one, such as [`sense_click`](Self::sense_click).
    ///
    /// ```
    /// use eggshell_ui::tw;
    ///
    /// let link = tw().sense_click().cursor_pointer();
    /// ```
    pub fn cursor_pointer(mut self) -> Self as CursorPointer() {
        self.cursor = Some(egui::CursorIcon::PointingHand);
        self
    }

    /// The node reports drags.
    pub fn sense_drag(mut self) -> Self as SenseDrag() {
        self.sensing = self.sensing.or(Sensing::Drag);
        self
    }

    /// The node reports clicks and drags.
    pub fn sense_click_drag(mut self) -> Self as SenseClickDrag() {
        self.sensing = self.sensing.or(Sensing::ClickDrag);
        self
    }

    /// The node reports hover only.
    pub fn sense_hover(mut self) -> Self as SenseHover() {
        self.sensing = self.sensing.or(Sensing::Hover);
        self
    }

    /// `group`: marks the node whose hover its descendants' `group_hover`
    /// variants follow. The node must sense something; it is hovered as
    /// [`hover`](Self::hover) defines.
    pub fn group(mut self) -> Self as Group() {
        self.grouping = Grouping::Group;
        self
    }

    /// Leaves a sensing node out of keyboard navigation, like a splitter
    /// that only a pointer drags. It still senses clicks and drags, and
    /// `focus` variants never apply to it.
    pub fn focusable_none(mut self) -> Self as FocusableNone() {
        self.focusability = Focusability::Skip;
        self
    }

    /// Tailwind's `scroll-p-*`, in spacing units: scrolling a node into view
    /// keeps this much between it and the edges of this scroll container. The
    /// wheel, touch and drag are unaffected.
    ///
    /// TODO(prose)
    ///
    /// ```
    /// use eggshell_ui::tw;
    ///
    /// let list = tw().max_h_px(288.0).scroll_py(1.0);
    /// ```
    pub fn scroll_p(self, units: f32) -> Self as ScrollP(Len) {
        self.scroll_padding_by(units, |sides, points| *sides = Sides::all(points))
    }

    /// `scroll-px-*`: [`scroll_p`](Self::scroll_p) on the left and the right.
    pub fn scroll_px(self, units: f32) -> Self as ScrollPx(Len) {
        self.scroll_padding_by(units, |sides, points| {
            sides.left = points;
            sides.right = points;
        })
    }

    /// `scroll-py-*`: [`scroll_p`](Self::scroll_p) at the top and the bottom.
    pub fn scroll_py(self, units: f32) -> Self as ScrollPy(Len) {
        self.scroll_padding_by(units, |sides, points| {
            sides.top = points;
            sides.bottom = points;
        })
    }

    /// `scroll-pt-*`: [`scroll_p`](Self::scroll_p) at the top.
    pub fn scroll_pt(self, units: f32) -> Self as ScrollPt(Len) {
        self.scroll_padding_by(units, |sides, points| sides.top = points)
    }

    /// `scroll-pr-*`: [`scroll_p`](Self::scroll_p) on the right.
    pub fn scroll_pr(self, units: f32) -> Self as ScrollPr(Len) {
        self.scroll_padding_by(units, |sides, points| sides.right = points)
    }

    /// `scroll-pb-*`: [`scroll_p`](Self::scroll_p) at the bottom.
    pub fn scroll_pb(self, units: f32) -> Self as ScrollPb(Len) {
        self.scroll_padding_by(units, |sides, points| sides.bottom = points)
    }

    /// `scroll-pl-*`: [`scroll_p`](Self::scroll_p) on the left.
    pub fn scroll_pl(self, units: f32) -> Self as ScrollPl(Len) {
        self.scroll_padding_by(units, |sides, points| sides.left = points)
    }

    /// Tailwind's `no-scrollbar`: a scroll container shows no bar, and
    /// still scrolls by the wheel, touch, the keys and
    /// scrolling into view.
    ///
    /// TODO(prose)
    ///
    /// ```
    /// use eggshell_ui::testing::Headless;
    /// use eggshell_ui::{Builder, tw};
    /// use egui::vec2;
    ///
    /// let placed = Headless::new(vec2(240.0, 100.0)).layout(&(), |b, _| {
    ///     b.scroll("list", tw().w_px(200.0).h_px(100.0).scrollbar_none())
    ///         .children(|s| {
    ///             s.div_with_key("row", tw().w_full().h_px(300.0), |_| {});
    ///         });
    /// });
    /// assert_eq!(placed.at("list").at("row").rect().width(), 200.0);
    /// ```
    pub fn scrollbar_none(mut self) -> Self as ScrollbarNone() {
        self.scrollbar = Scrollbar::None;
        self
    }

    /// `transition duration-*`: animates the node's variant changes over
    /// `duration` instead of switching, along Tailwind's default curve
    /// `cubic-bezier(0.4, 0, 0.2, 1)` unless an `ease_*` class picks another.
    ///
    /// ```html
    /// <button class="bg-primary hover:bg-primary/90 transition duration-150"></button>
    /// ```
    ///
    /// Under `egui_kittest` motion is off unless a test turns it on, and a
    /// motion takes several frames to settle: see [the testing
    /// guide](crate::testing#a-harness) on `max_steps`.
    pub fn transition(mut self, duration: Duration) -> Self as Transition({Duration}) {
        self.variants
            .edit(|variants| variants.transition = Some(duration));
        self
    }

    /// Animates the node to its new place when layout moves it, over
    /// `duration`, along the `ease_*` curve (Tailwind's default unless one is
    /// picked). Layout and hit rects are final at once; only the painting of
    /// the node and its subtree catches up, from where it was last frame.
    ///
    /// A node's place is its position within its parent, so a child that
    /// opts in too does not animate again when only its parent moved. A node
    /// seen for the first time, and every node on a frame where the window
    /// was resized, is placed at once, unlike CSS view transitions. Moves
    /// only: a change of size is not animated. Needs an identified node.
    ///
    /// Under `egui_kittest` motion is off unless a test turns it on, and a
    /// motion takes several frames to settle: see [the testing
    /// guide](crate::testing#a-harness) on `max_steps`.
    pub fn animate_layout(mut self, duration: Duration) -> Self as AnimateLayout({Duration}) {
        self.variants
            .edit(|variants| variants.animate_layout = Some(duration));
        self
    }

    /// `transition-transform duration-*`: turns the node's icon between
    /// its closed and open angles over `duration`, along the `ease_*` curve
    /// (Tailwind's default unless one is picked), where a part turns one: a
    /// tree folder's chevron. Nothing else of the node transitions.
    pub fn transition_transform(mut self, duration: Duration) -> Self as TransitionTransform({Duration}) {
        self.variants
            .edit(|variants| variants.transition_transform = Some(duration));
        self
    }

    /// `ease-linear`: the transition's timing function is `linear`.
    ///
    /// ```html
    /// <div class="transition duration-150 ease-linear"></div>
    /// ```
    pub fn ease_linear(self) -> Self as EaseLinear() {
        self.easing(Easing::Linear)
    }

    /// `ease-in`: the transition's timing function is
    /// `cubic-bezier(0.4, 0, 1, 1)`.
    ///
    /// ```html
    /// <div class="transition duration-150 ease-in"></div>
    /// ```
    pub fn ease_in(self) -> Self as EaseIn() {
        self.easing(Easing::In)
    }

    /// `ease-out`: the transition's timing function is
    /// `cubic-bezier(0, 0, 0.2, 1)`.
    ///
    /// ```html
    /// <div class="transition duration-150 ease-out"></div>
    /// ```
    pub fn ease_out(self) -> Self as EaseOut() {
        self.easing(Easing::Out)
    }

    /// `ease-in-out`: the transition's timing function is
    /// `cubic-bezier(0.4, 0, 0.2, 1)`.
    ///
    /// ```html
    /// <div class="transition duration-150 ease-in-out"></div>
    /// ```
    pub fn ease_in_out(self) -> Self as EaseInOut() {
        self.easing(Easing::InOut)
    }
        }
    } };
}

pub(crate) use behavior_table;

impl Tw {
    behavior_table!(super::table::tw_setters);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variants_ring_inset_merges_over_its_ring_and_switches_with_it() {
        let ring = Paint::default().ring(2.0).ring_color(Color32::RED);
        let merged = ring.merge(Paint::default().ring_inset());
        assert_eq!(
            (merged.ring_width, merged.ring_color),
            (ring.ring_width, ring.ring_color),
            "the ring stays"
        );
        assert_eq!(merged.ring_placement, Some(RingPlacement::Inside));
        let look = NodeLook {
            paint: BoxPaint::default(),
            translate: Vec2::ZERO,
            text: Color32::BLACK,
            decoration: TextDecoration::None,
        };
        let shown = merged.towards(look, Progress::END);
        assert_eq!(shown.paint.ring_placement, RingPlacement::Inside);
        let hidden = merged.towards(look, Progress::START);
        assert_eq!(hidden.paint.ring_placement, RingPlacement::Outside);
    }

    #[test]
    fn a_variants_ring_width_or_colour_alone_keeps_the_other_from_the_rest_paint() {
        let look = NodeLook {
            paint: BoxPaint {
                ring_width: Some(1.0),
                ring_color: Some(Color32::RED),
                ..BoxPaint::default()
            },
            translate: Vec2::ZERO,
            text: Color32::BLACK,
            decoration: TextDecoration::None,
        };
        let wider = Paint::default().ring(4.0).towards(look, Progress::END);
        assert_eq!(
            wider.paint.ring(Color32::BLACK),
            Some(super::super::Ring {
                width: 4.0,
                color: Color32::RED
            })
        );
        let recoloured = Paint::default()
            .ring_color(Color32::BLUE)
            .towards(look, Progress::END);
        assert_eq!(
            recoloured.paint.ring(Color32::BLACK),
            Some(super::super::Ring {
                width: 1.0,
                color: Color32::BLUE
            })
        );
    }
    use crate::tw::tw;

    fn look() -> NodeLook {
        NodeLook {
            paint: BoxPaint {
                background: Some(Color32::from_rgb(0, 0, 0)),
                ..BoxPaint::default()
            },
            translate: Vec2::ZERO,
            text: Color32::BLACK,
            decoration: TextDecoration::None,
        }
    }

    #[test]
    fn senses_combine() {
        assert_eq!(Sensing::Click.or(Sensing::Drag), Sensing::ClickDrag);
        assert_eq!(Sensing::Hover.or(Sensing::Click), Sensing::Click);
        assert_eq!(Sensing::None.or(Sensing::Hover), Sensing::Hover);
        assert_eq!(Sensing::None.or(Sensing::None), Sensing::None);
        assert_eq!(Sensing::Drag.pressable(), Sensing::Drag);
    }

    #[test]
    fn variants_imply_senses_and_leave_layout_alone() {
        assert_eq!(tw().sensing, Sensing::None);
        assert_eq!(tw().hover(|p| p.bg(Color32::RED)).sensing, Sensing::Hover);
        assert_eq!(tw().active(|p| p.bg(Color32::RED)).sensing, Sensing::Click);
        assert_eq!(
            tw().sense_drag().active(|p| p.underline()).sensing,
            Sensing::Drag
        );
        assert_eq!(
            tw().group_hover(|p| p.bg(Color32::RED)).sensing,
            Sensing::None
        );
        assert_eq!(
            *tw()
                .hover(|p| p.bg(Color32::RED))
                .transition(Duration::from_millis(100))
                .taffy_style(),
            *tw().taffy_style()
        );
    }

    #[test]
    fn focus_implies_a_focusable_sense_and_focus_within_none() {
        assert_eq!(tw().focus(|p| p.underline()).sensing, Sensing::Click);
        assert_eq!(tw().focus_within(|p| p.underline()).sensing, Sensing::None);
        assert!(tw().focus(|p| p.underline()).needs_identity());
        assert!(tw().focus_within(|p| p.underline()).needs_identity());
        assert_eq!(
            *tw().focus(|p| p.underline()).taffy_style(),
            *tw().taffy_style(),
            "focus never touches layout"
        );
    }

    #[test]
    fn opting_out_removes_only_the_focusable_flag() {
        let focusable = Focusability::Tab.sense(Sensing::Click);
        let skipped = Focusability::Skip.sense(Sensing::Click);
        assert!(focusable.is_focusable() && focusable.senses_click());
        assert!(!skipped.is_focusable() && skipped.senses_click());
        assert!(!Focusability::Tab.sense(Sensing::Hover).is_focusable());
        assert!(Focusability::Skip.sense(Sensing::Drag).senses_drag());
    }

    #[test]
    fn focus_overrides_hover_and_active_overrides_focus() {
        let variants = tw()
            .hover(|p| p.bg(Color32::RED))
            .focus(|p| p.bg(Color32::GREEN))
            .active(|p| p.bg(Color32::BLUE))
            .variants;
        let presence = |hover, focus, active| Presence {
            hover,
            focus,
            active,
            ..Presence::AT_REST
        };
        let background = |presence| variants.resolve(look(), presence).paint.background;
        let (on, off) = (Progress::END, Progress::START);
        assert_eq!(background(presence(on, on, off)), Some(Color32::GREEN));
        assert_eq!(background(presence(on, on, on)), Some(Color32::BLUE));
        assert_eq!(background(presence(on, off, off)), Some(Color32::RED));
    }

    #[test]
    fn hover_calls_accumulate() {
        let classes = tw()
            .hover(|p| p.bg(Color32::RED))
            .hover(|p| p.text_color(Color32::WHITE));
        assert_eq!(
            classes.variants.get(State::Hover),
            Some(&Paint::default().bg(Color32::RED).text_color(Color32::WHITE))
        );
    }

    #[test]
    fn drag_states_need_an_identity_and_leave_layout_alone() {
        let red = |p: Paint| p.bg(Color32::RED);
        for classes in [
            tw().drag_accepts(red),
            tw().drag_over(red),
            tw().drag_lifted(red),
        ] {
            assert!(classes.needs_identity());
            assert_eq!(*classes.taffy_style(), *tw().taffy_style());
            assert_eq!(classes.sensing, Sensing::None, "they sense nothing");
        }
    }

    #[test]
    fn drag_over_overrides_drag_accepts() {
        let variants = tw()
            .drag_accepts(|p| p.bg(Color32::RED))
            .drag_over(|p| p.bg(Color32::GREEN))
            .variants;
        let background = |presence| variants.resolve(look(), presence).paint.background;
        let accepting = Presence {
            drag_accepts: Progress::END,
            ..Presence::AT_REST
        };
        assert_eq!(background(accepting), Some(Color32::RED));
        let over = Presence {
            drag_over: Progress::END,
            ..accepting
        };
        assert_eq!(background(over), Some(Color32::GREEN));
    }

    #[test]
    fn plain_classes_are_not_interactive() {
        assert!(!tw().bg(Color32::RED).needs_identity());
        assert!(tw().sense_hover().needs_identity());
        assert!(tw().group().needs_identity());
        assert!(tw().transition(Duration::from_millis(1)).needs_identity());
        assert!(tw().hover(|p| p.bg(Color32::RED)).needs_identity());
        assert!(tw().active(|p| p.bg(Color32::RED)).needs_identity());
    }

    #[test]
    fn group_hover_alone_needs_no_identity() {
        assert!(!tw().group_hover(|p| p.bg(Color32::RED)).needs_identity());
    }

    #[test]
    fn paint_blends_towards_the_variant() {
        let to = Paint::default().bg(Color32::from_rgb(200, 100, 0));
        let at = |t| to.towards(look(), Progress::new(t)).paint.background;
        assert_eq!(at(0.0), look().paint.background);
        assert_eq!(at(1.0), Some(Color32::from_rgb(200, 100, 0)));
        let Some(mid) = at(0.5) else {
            panic!("blended background")
        };
        assert!(mid.r() > 0 && mid.r() < 200, "{mid:?}");
    }

    #[test]
    fn translate_moves_paint_in_proportion_and_leaves_layout_alone() {
        let to = Paint::default().translate(4.0, 2.0);
        let at = |t| to.towards(look(), Progress::new(t)).translate;
        assert_eq!(at(0.0), Vec2::ZERO);
        assert_eq!(at(0.5), Vec2::new(2.0, 1.0));
        assert_eq!(at(1.0), Vec2::new(4.0, 2.0));
        assert_eq!(
            Paint::default().translate_y(1.0),
            Paint::default().translate(0.0, 1.0)
        );
        let classes = tw().active(|p| p.translate_y(1.0));
        assert_eq!(*classes.taffy_style(), *tw().taffy_style());
        assert_eq!(classes.sensing, Sensing::Click);
    }

    #[test]
    fn a_background_the_base_lacks_fades_in() {
        let bare = NodeLook {
            paint: BoxPaint::default(),
            ..look()
        };
        let to = Paint::default().bg(Color32::from_rgb(200, 100, 0));
        let half = to.towards(bare, Progress::new(0.5)).paint.background;
        assert!(half.is_some_and(|c| c.a() > 0 && c.a() < 255), "{half:?}");
    }

    #[test]
    fn later_states_override_earlier_ones() {
        let variants = tw()
            .group_hover(|p| p.bg(Color32::RED))
            .hover(|p| p.bg(Color32::GREEN))
            .variants;
        let on = Presence {
            group_hover: Progress::END,
            hover: Progress::END,
            ..Presence::AT_REST
        };
        assert_eq!(
            variants.resolve(look(), on).paint.background,
            Some(Color32::GREEN)
        );
        let group_only = Presence {
            hover: Progress::START,
            ..on
        };
        assert_eq!(
            variants.resolve(look(), group_only).paint.background,
            Some(Color32::RED)
        );
    }
}
