//! The `Tw` class builder, in Tailwind vocabulary.
//!
//! A [`Tw`] holds fully resolved values: points, [`egui::Color32`] and
//! [`TextSpec`](crate::TextSpec). Theming is the application's concern.
//!
//! Layout classes write a taffy [`Style`](crate::layout::Style). TODO(prose): one spacing unit is
//! the theme's [`Spacing`](crate::contract::Spacing), 4 points by default, so
//! `.p(1.5)` is `p-1.5` is 6 points; the build turns units into points. Methods suffixed `_px` take points
//! directly, `_frac(n, d)` is the fraction `n/d`, `_full` is 100%, and `_auto`
//! is the `auto` keyword, and `w_ch`, `min_w_ch` and `max_w_ch` take widths in
//! `ch`, resolved when the builder knows the node's font. Layout methods take bare floats because the method
//! name carries the unit, exactly as in Tailwind.

mod boxed;
mod ch;
mod easing;
mod grid;
mod layout;
mod merge;
mod origin;
mod paint;
mod rules;
mod table;
mod text;
mod units;
mod variants;

use taffy::{Display, Style};

use crate::contract::Size;
use crate::text::TextClasses;

pub use boxed::BoxTw;
pub use ch::Reserve;
pub(crate) use ch::{MinWidth, TextWidths};
pub use easing::Easing;
pub use grid::Track;
pub(crate) use grid::grid_table;
pub(crate) use grid::template as grid_template;
pub(crate) use layout::layout_table;
#[cfg(feature = "inspect")]
pub use merge::Property;
use merge::{Given, Layout, Touched};
pub use origin::{Origin, Source};
#[cfg(feature = "inspect")]
pub(crate) use origin::{Origins, trace, tracing};
#[cfg(feature = "inspect")]
pub use origin::{Step, Why};
pub(crate) use paint::paint_table;
pub use paint::{BoxPaint, Ring, RingPlacement, Sides};
pub(crate) use rules::facts_table;
pub use rules::{Aria, Match};
pub(crate) use rules::{Link, Observed, Placed, Ruled, Rules};
pub(crate) use text::text_table;
pub use units::{Angle, Mirror, Opacity, Progress};
pub use variants::{BoxState, Paint};
pub(crate) use variants::{
    Focusability, Grouping, NodeLook, PointerEvents, Presence, Scrollbar, Sensing, State, Variants,
    Visibility,
};
pub(crate) use variants::{behavior_table, box_state_table, state_paint_table};

/// A node's classes: layout, box paint, inherited text and behaviour.
#[derive(Clone, Debug)]
pub struct Tw {
    pub(crate) layout: Style,
    pub(crate) ch: TextWidths,
    pub(crate) paint: BoxPaint,
    /// The corners of `paint` rounded at a step of the theme's radius scale.
    radius_steps: paint::RadiusSteps,
    pub(crate) text: TextClasses,
    pub(crate) z: Option<i16>,
    pub(crate) inert: bool,
    pub(crate) control_size: Option<Size>,
    pub(crate) pointer_events: PointerEvents,
    /// `None` inherits the parent's.
    pub(crate) visibility: Option<Visibility>,
    pub(crate) sensing: Sensing,
    pub(crate) focusability: Focusability,
    /// The pointer's shape over the node; `None` leaves egui's.
    pub(crate) cursor: Option<egui::CursorIcon>,
    pub(crate) scrollbar: Scrollbar,
    /// How far scrolling a node into view keeps it from the edges, in
    /// spacing units.
    pub(crate) scroll_padding: Sides<f32>,
    pub(crate) grouping: Grouping,
    pub(crate) variants: Variants,
    pub(crate) lengths: Lengths,
    /// What the node says of itself and the rules it declares; `None` for
    /// most nodes, which keeps a `Tw` small.
    pub(crate) rules: Option<Box<Ruled>>,
    touched: Touched,
    /// The layout properties holding spacing units, not points.
    spaced: Touched,
    /// The class that set each property, with `inspect`.
    #[cfg(feature = "inspect")]
    pub(crate) origins: Option<Box<Origins>>,
}

/// Whether a class was ignored because a length it was given is infinite or
/// not a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lengths {
    #[default]
    Finite,
    Rejected,
}

impl Lengths {
    /// `after` if `finite` holds for it, else `before` with the rejection noted.
    fn keep<T>(&mut self, before: T, after: T, finite: impl FnOnce(&T) -> bool) -> T {
        if finite(&after) {
            after
        } else {
            *self = Self::Rejected;
            before
        }
    }

    fn or(self, other: Self) -> Self {
        if self == Self::Rejected { self } else { other }
    }
}

/// A fresh class list. Like CSS, it starts as `display: block`.
pub fn tw() -> Tw {
    Tw {
        layout: Style {
            display: Display::Block,
            ..Style::default()
        },
        ch: TextWidths::default(),
        paint: BoxPaint::default(),
        radius_steps: paint::RadiusSteps::default(),
        text: TextClasses::default(),
        z: None,
        inert: false,
        control_size: None,
        pointer_events: PointerEvents::Auto,
        visibility: None,
        sensing: Sensing::None,
        focusability: Focusability::Tab,
        cursor: None,
        scrollbar: Scrollbar::Shown,
        scroll_padding: Sides::default(),
        grouping: Grouping::Ungrouped,
        variants: Variants::default(),
        lengths: Lengths::Finite,
        rules: None,
        touched: Touched::default(),
        spaced: Touched::default(),
        #[cfg(feature = "inspect")]
        origins: None,
    }
}

impl Tw {
    /// Classes that say nothing.
    pub(crate) fn blank() -> Self {
        tw()
    }

    /// The taffy layout the classes have produced so far, its lengths given
    /// in spacing units still in units: TODO(prose), see [`taffy_style_at`](Self::taffy_style_at).
    /// With the `inspect` feature only.
    #[cfg(feature = "inspect")]
    pub fn taffy_style(&self) -> &Style {
        &self.layout
    }

    /// The box paint the classes have produced so far, the corners rounded at
    /// a step of the radius scale (`rounded-md`) at shadcn's radius: see
    /// [`paint_at`](Self::paint_at).
    pub fn paint_classes(&self) -> &BoxPaint {
        &self.paint
    }

    /// The text classes set so far.
    pub fn text_classes(&self) -> &TextClasses {
        &self.text
    }

    /// TODO(prose): the layout style in points, its lengths given in spacing
    /// units turned into points at `spacing`. [`taffy_style`](Self::taffy_style) keeps
    /// them in units. With the `inspect` feature only.
    #[cfg(feature = "inspect")]
    pub fn taffy_style_at(&self, spacing: crate::contract::Spacing) -> Style {
        self.layout_at(spacing)
    }

    /// The layout style in points, at `spacing`.
    pub(crate) fn layout_at(&self, spacing: crate::contract::Spacing) -> Style {
        let mut style = self.layout.clone();
        merge::in_points(&mut style, self.spaced, spacing.into());
        style
    }

    /// The scroll padding in points at `spacing`.
    pub(crate) fn scroll_padding_points(&self, spacing: crate::contract::Spacing) -> Sides<f32> {
        let Sides {
            top,
            right,
            bottom,
            left,
        } = self.scroll_padding;
        Sides {
            top: spacing.points(top),
            right: spacing.points(right),
            bottom: spacing.points(bottom),
            left: spacing.points(left),
        }
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    fn with_layout(mut self, set: impl FnOnce(&mut Layout<'_>)) -> Self {
        self.write_layout(Given::Points, set);
        self
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    fn spaced(mut self, set: impl FnOnce(&mut Layout<'_>)) -> Self {
        self.write_layout(Given::Units, set);
        self
    }
}

/// The node setters, on [`Tw`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! node_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        methods {
    /// Sibling paint and hit order; never affects layout or Tab order.
    pub fn z(mut self, z: i16) -> Self as Z([i16]) {
        self.z = Some(z);
        self
    }

    /// Makes the subtree non-interactive, like HTML's `inert` attribute: its
    /// widgets are disabled and take no input or focus.
    ///
    /// The owned controls inside it (buttons, checkboxes, sliders, ...) are
    /// drawn in their disabled look, as inside a `<fieldset disabled>`. Other
    /// inert content looks unchanged; to dim it, add opacity, which fades
    /// boxes, text and widgets together (Tailwind's `inert:opacity-50`):
    ///
    /// ```
    /// use eggshell_ui::{Opacity, tw};
    /// let dimmed = tw().inert().opacity(Opacity::new(0.5));
    /// ```
    pub fn inert(mut self) -> Self as Inert() {
        self.inert = true;
        self
    }

    /// TODO(prose): the size the owned controls inside take unless they set their own.
    ///
    /// ```
    /// use eggshell_ui::contract::Size;
    /// use eggshell_ui::tw;
    /// let dense = tw().control_size(Size("sm"));
    /// ```
    pub fn control_size(mut self, size: Size) -> Self as ControlSize([Size]) {
        self.control_size = Some(size);
        self
    }

    /// Lets the pointer through this node and its descendants to what lies
    /// beneath them, like CSS `pointer-events: none`.
    ///
    /// By default a node that paints a background or a border takes the
    /// pointer from the sensing nodes painted before it that it covers (CSS
    /// `pointer-events: auto`): a panel over a canvas keeps the canvas from
    /// hovering, clicking or dragging through it. Use this on a decoration
    /// that must not take the pointer. It only stops boxes from blocking: a
    /// node inside that senses the pointer still does, and there is no way to
    /// turn blocking back on below it.
    pub fn pointer_events_none(mut self) -> Self as PointerEventsNone() {
        self.pointer_events = PointerEvents::None;
        self
    }

    /// TODO(prose): hides the node and its subtree but keeps its box in the
    /// layout, like Tailwind's `invisible` (CSS `visibility: hidden`):
    /// nothing of it is painted, takes the pointer or the keyboard focus,
    /// shows a tooltip or reaches assistive technology, and its neighbours
    /// stay where they are. A descendant with [`visible`](Self::visible) is
    /// shown again. [`hidden`](Self::hidden) removes the box instead.
    ///
    /// ```
    /// use eggshell_ui::{Builder, tw};
    ///
    /// fn view(b: &mut Builder<'_, '_, ()>, saving: bool) {
    ///     let spinner = if saving { tw() } else { tw().invisible() };
    ///     b.div(tw().flex().gap(2.0), |b| {
    ///         b.text_with_key("status", spinner, "Saving…");
    ///         b.button("save", "Save").add();
    ///     });
    /// }
    /// ```
    pub fn invisible(mut self) -> Self as Invisible() {
        self.visibility = Some(Visibility::Hidden);
        self
    }

    /// TODO(prose): shows the node again inside an [`invisible`](Self::invisible)
    /// subtree, like Tailwind's `visible` (CSS `visibility: visible`).
    pub fn visible(mut self) -> Self as Visible() {
        self.visibility = Some(Visibility::Visible);
        self
    }
        }
    } };
}

pub(crate) use node_table;

impl Tw {
    node_table!(self::table::tw_setters);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_as_a_block_with_default_taffy_style() {
        let tw = tw();
        assert_eq!(
            *tw.taffy_style(),
            Style {
                display: Display::Block,
                ..Style::default()
            }
        );
        assert_eq!(
            taffy::Style::<String>::default().display,
            Display::Flex,
            "precondition: taffy defaults to flex, so tw() must set block itself"
        );
    }

    #[test]
    fn a_class_given_a_number_that_is_not_finite_is_ignored_and_noted() {
        use egui::Color32;

        let width = tw().w_px(4.0);
        assert_eq!(width.lengths, Lengths::Finite);
        let rejected = [
            width.clone().w_px(f32::NAN),
            width.clone().p(f32::INFINITY),
            width.clone().gap(f32::NEG_INFINITY),
            width.clone().w_frac(1.0, 0.0),
            width.clone().w_ch(f32::NAN),
            width.clone().grow_by(f32::NAN),
            width.clone().aspect(f32::INFINITY),
            width.clone().grid_cols_tracks(&[Track::px(f32::NAN)]),
        ];
        for classes in rejected {
            assert_eq!(*classes.taffy_style(), *width.taffy_style());
            assert_eq!(classes.ch, width.ch);
            assert_eq!(classes.lengths, Lengths::Rejected);
        }
        let ringed = tw().ring(2.0).ring_color(Color32::RED);
        let unringed = ringed.clone().ring(f32::NAN);
        assert_eq!(unringed.paint, ringed.paint);
        assert_eq!(unringed.lengths, Lengths::Rejected);
        let divided = tw().divide_x(f32::INFINITY);
        assert_eq!(divided.paint, tw().paint);
        let hovered = tw().hover(|p| p.bg(Color32::RED).translate(f32::NAN, 0.0));
        assert_eq!(hovered.variants, tw().hover(|p| p).variants);
        assert_eq!(hovered.lengths, Lengths::Rejected);
        let texted = tw().role(crate::text::TextSpec {
            size: f32::NAN,
            line_height: 20.0,
            family: egui::FontFamily::Proportional,
            weight: crate::text::Weight::Normal,
        });
        assert_eq!(texted.text, tw().text);
        assert_eq!(texted.lengths, Lengths::Rejected);
    }

    #[test]
    fn merging_keeps_the_note_and_a_rejected_class_overrides_nothing() {
        let merged = tw().w_px(4.0).merge(tw().w_px(f32::NAN));
        assert_eq!(*merged.taffy_style(), *tw().w_px(4.0).taffy_style());
        assert_eq!(merged.lengths, Lengths::Rejected);
        let merged = tw().w_px(f32::NAN).merge(tw().p(1.0));
        assert_eq!(merged.lengths, Lengths::Rejected);
    }

    #[test]
    fn z_and_inert_do_not_touch_layout() {
        let classes = tw().z(30).inert();
        assert_eq!(classes.z, Some(30));
        assert!(classes.inert);
        assert_eq!(*classes.taffy_style(), *tw().taffy_style());
    }
}
