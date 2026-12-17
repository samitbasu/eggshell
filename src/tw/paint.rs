//! Box paint classes. Stored on the node; drawn by the library.

use egui::{Color32, CornerRadius, Shadow};

use crate::contract::{RadiusScale, RadiusStep};

#[cfg(feature = "inspect")]
use super::Property;
use super::merge::Shape;
use super::{BoxTw, Opacity, Tw};

/// A value for each side of a box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// Exhaustive: a box's four sides.
pub struct Sides<T> {
    /// The top side.
    pub top: T,
    /// The right side.
    pub right: T,
    /// The bottom side.
    pub bottom: T,
    /// The left side.
    pub left: T,
}

impl<T: Copy> Sides<T> {
    /// `value` on every side.
    pub fn all(value: T) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }
}

/// A ring as it is drawn outside the border box; it does not affect layout.
#[derive(Clone, Copy, Debug, PartialEq)]
// Exhaustive: a width and a colour.
pub struct Ring {
    /// Width in points.
    pub width: f32,
    /// Colour.
    pub color: Color32,
}

/// Which side of the border box a ring is drawn on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// Exhaustive: a ring is outside the border or inside it.
pub enum RingPlacement {
    /// Outside the border box, as Tailwind's `ring`.
    #[default]
    Outside,
    /// Inside the border box, as `ring-inset`.
    Inside,
}

impl RingPlacement {
    pub(crate) fn merge(self, other: Self) -> Self {
        match other {
            Self::Inside => Self::Inside,
            Self::Outside => self,
        }
    }
}

/// Everything painted for a node's box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct BoxPaint {
    /// Background fill.
    pub background: Option<Color32>,
    /// Border colour of each side.
    pub border_colors: Sides<Option<Color32>>,
    /// Corner radii.
    pub radius: CornerRadius,
    /// Width of the ring outside the border box, in points.
    pub ring_width: Option<f32>,
    /// Colour of the ring; the text's colour when unset, as CSS's
    /// `currentColor`.
    pub ring_color: Option<Color32>,
    /// Which side of the border box the ring is on.
    pub ring_placement: RingPlacement,
    /// Drop shadow.
    pub shadow: Option<Shadow>,
    /// Opacity of the node and its subtree.
    pub opacity: Opacity,
    /// Width of the dividers between children laid out in a row, in points.
    pub divide_x: Option<f32>,
    /// Width of the dividers between children laid out in a column, in points.
    pub divide_y: Option<f32>,
    /// Colour of the dividers; the text's colour when unset, as CSS's
    /// `currentColor`.
    pub divide_color: Option<Color32>,
}

impl BoxPaint {
    fn is_finite(&self) -> bool {
        [self.ring_width, self.divide_x, self.divide_y]
            .into_iter()
            .flatten()
            .all(f32::is_finite)
    }

    /// The ring as it is drawn, in `current`, the text's colour, if no
    /// colour is set: none if no width is.
    pub fn ring(&self, current: Color32) -> Option<Ring> {
        self.ring_width.map(|width| Ring {
            width,
            color: self.ring_color.unwrap_or(current),
        })
    }
}

/// The properties `after` paints differently from `before`.
#[cfg(feature = "inspect")]
fn changed_paint(before: &BoxPaint, after: &BoxPaint) -> impl Iterator<Item = Property> {
    [
        (before.background != after.background, Property::Background),
        (
            before.border_colors.top != after.border_colors.top,
            Property::BorderColorTop,
        ),
        (
            before.border_colors.right != after.border_colors.right,
            Property::BorderColorRight,
        ),
        (
            before.border_colors.bottom != after.border_colors.bottom,
            Property::BorderColorBottom,
        ),
        (
            before.border_colors.left != after.border_colors.left,
            Property::BorderColorLeft,
        ),
        (
            before.ring_width != after.ring_width
                || before.ring_color != after.ring_color
                || before.ring_placement != after.ring_placement,
            Property::Ring,
        ),
        (before.shadow != after.shadow, Property::Shadow),
        (before.divide_x != after.divide_x, Property::DivideX),
        (before.divide_y != after.divide_y, Property::DivideY),
        (
            before.divide_color != after.divide_color,
            Property::DivideColor,
        ),
    ]
    .into_iter()
    .filter_map(|(changed, property)| changed.then_some(property))
}

fn radius(points: u8) -> CornerRadius {
    CornerRadius::same(points)
}

/// What a `rounded-*` keyword rounds every corner to.
#[derive(Clone, Copy, Debug)]
pub(super) enum Rounding {
    Points(u8),
    /// A step of the theme's scale, known in points once the node is built.
    Step(RadiusStep),
}

/// The corners rounded at a step of the theme's radius scale; the others
/// hold points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RadiusSteps {
    pub(super) nw: Option<RadiusStep>,
    pub(super) ne: Option<RadiusStep>,
    pub(super) sw: Option<RadiusStep>,
    pub(super) se: Option<RadiusStep>,
}

impl RadiusSteps {
    pub(super) fn every(step: RadiusStep) -> Self {
        let step = Some(step);
        Self {
            nw: step,
            ne: step,
            sw: step,
            se: step,
        }
    }
}

/// The box paint setters, on [`Tw`] and on [`BoxTw`]: a table for
/// [`tw_setters`](super::table::tw_setters) and the rules' recorder.
macro_rules! paint_table {
    ($($emit:ident)::+ $(, $mode:tt)*) => { $($emit)::+! { ($($mode),*)
        rounded {
                rounded_none, "`rounded-none`.", RoundedNone, Rounding::Points(0);
                rounded_sm, "`rounded-sm`: the theme's `--radius-sm`, 6 points at shadcn's radius.", RoundedSm, Rounding::Step(RadiusStep::Sm);
                rounded, "`rounded`: 4 points, whatever the theme's radius.", Rounded, Rounding::Points(4);
                rounded_md, "`rounded-md`: the theme's `--radius-md`, 8 points at shadcn's radius.", RoundedMd, Rounding::Step(RadiusStep::Md);
                rounded_lg, "`rounded-lg`: the theme's `--radius`, 10 points at shadcn's.", RoundedLg, Rounding::Step(RadiusStep::Lg);
                rounded_xl, "`rounded-xl`: the theme's `--radius-xl`, 14 points at shadcn's radius.", RoundedXl, Rounding::Step(RadiusStep::Xl);
                rounded_2xl, "`rounded-2xl`: the theme's `--radius-2xl`, 18 points at shadcn's radius.", Rounded2xl, Rounding::Step(RadiusStep::Xl2);
                rounded_3xl, "`rounded-3xl`: the theme's `--radius-3xl`, 22 points at shadcn's radius.", Rounded3xl, Rounding::Step(RadiusStep::Xl3);
                rounded_4xl, "`rounded-4xl`: the theme's `--radius-4xl`, 26 points at shadcn's radius.", Rounded4xl, Rounding::Step(RadiusStep::Xl4);
                rounded_full, "`rounded-full`: as round as the box allows.", RoundedFull, Rounding::Points(u8::MAX);
        }
        side_colors {
                border_color, "`border-<color>`: every side.", BorderColor, |p, c| p.border_colors = Sides { top: c, right: c, bottom: c, left: c };
                border_x_color, "`border-x-<color>`: left and right.", BorderXColor, |p, c| { p.border_colors.left = c; p.border_colors.right = c };
                border_y_color, "`border-y-<color>`: top and bottom.", BorderYColor, |p, c| { p.border_colors.top = c; p.border_colors.bottom = c };
                border_t_color, "`border-t-<color>`.", BorderTColor, |p, c| p.border_colors.top = c;
                border_r_color, "`border-r-<color>`.", BorderRColor, |p, c| p.border_colors.right = c;
                border_b_color, "`border-b-<color>`.", BorderBColor, |p, c| p.border_colors.bottom = c;
                border_l_color, "`border-l-<color>`.", BorderLColor, |p, c| p.border_colors.left = c;
        }
        methods {
            /// `bg-<color>`.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn bg(self, color: impl Into<Color32>) -> Self as Bg(Color) {
                self.painted(|p| p.background = Some(color.into()))
            }


            /// `divide-x-<width>`: hairlines between children laid out in a row.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn divide_x(self, width: f32) -> Self as DivideX(Len) {
                self.painted(|p| p.divide_x = Some(width))
            }

            /// `divide-y-<width>`: hairlines between children laid out in a column.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn divide_y(self, width: f32) -> Self as DivideY(Len) {
                self.painted(|p| p.divide_y = Some(width))
            }

            /// `divide-<color>`: the colour of the dividers.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn divide_color(self, color: impl Into<Color32>) -> Self as DivideColor(Color) {
                self.painted(|p| p.divide_color = Some(color.into()))
            }


            /// `rounded-[<r>px]`: corner radius in points, rounded to whole points.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn rounded_px(self, points: f32) -> Self as RoundedPx(Len) {
                self.shaped(|p| p.set_radius(radius(crate::contract::corner(points))))
            }

            /// `rounded-tr-[<r>px]`: top-right corner radius in points, rounded to
            /// whole points; the other corners keep theirs.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn rounded_tr_px(self, points: f32) -> Self as RoundedTrPx(Len) {
                self.shaped(|p| *p.radius_ne() = crate::contract::corner(points))
            }

            /// `rounded-br-[<r>px]`: bottom-right corner radius in points, rounded to
            /// whole points; the other corners keep theirs.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn rounded_br_px(self, points: f32) -> Self as RoundedBrPx(Len) {
                self.shaped(|p| *p.radius_se() = crate::contract::corner(points))
            }

            /// `rounded-tl-[<r>px]`: top-left corner radius in points, rounded to
            /// whole points; the other corners keep theirs.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn rounded_tl_px(self, points: f32) -> Self as RoundedTlPx(Len) {
                self.shaped(|p| *p.radius_nw() = crate::contract::corner(points))
            }

            /// `rounded-bl-[<r>px]`: bottom-left corner radius in points, rounded to
            /// whole points; the other corners keep theirs.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn rounded_bl_px(self, points: f32) -> Self as RoundedBlPx(Len) {
                self.shaped(|p| *p.radius_sw() = crate::contract::corner(points))
            }

            /// `ring-<width>`: a ring outside the border box. It takes no space, like
            /// CSS's `outline`, so a container that clips (a scroll container,
            /// `overflow_hidden`) cuts off the ring of a child flush with its edge:
            /// leave at least the ring's width as padding inside one.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn ring(self, width: f32) -> Self as Ring(Len) {
                self.painted(|p| p.ring_width = Some(width))
            }

            /// `ring-<color>`: the colour of the ring.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn ring_color(self, color: impl Into<Color32>) -> Self as RingColor(Color) {
                self.painted(|p| p.ring_color = Some(color.into()))
            }

            /// `ring-inset`: the ring is drawn inside the border box, over the
            /// border and the node's own edge, instead of outside it. It changes no
            /// layout, and applies to the ring of any state.
            ///
            /// ```html
            /// <div class="ring-2 ring-inset ring-blue-500"></div>
            /// ```
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn ring_inset(self) -> Self as RingInset() {
                self.painted(|p| p.ring_placement = RingPlacement::Inside)
            }

            /// `shadow-*`.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn shadow(self, shadow: Shadow) -> Self as Shadow(Shadow) {
                self.painted(|p| p.shadow = Some(shadow))
            }

            /// `opacity-*`.
            #[cfg_attr(feature = "inspect", track_caller)]
            pub fn opacity(self, opacity: Opacity) -> Self as Opacity([Opacity]) {
                self.shaped(|p| p.set_opacity(opacity))
            }
        }
    } };
}

pub(crate) use paint_table;

impl Tw {
    /// The box paint at the theme's `radius`: [`paint_classes`](Self::paint_classes)
    /// with the corners rounded at a step of the scale, as by `rounded-md`,
    /// in its points.
    pub fn paint_at(&self, radius: RadiusScale) -> BoxPaint {
        let steps = self.radius_steps;
        let at = |step: Option<RadiusStep>, points: u8| {
            step.map_or(points, |step| crate::contract::corner(radius.step(step)))
        };
        let corners = self.paint.radius;
        BoxPaint {
            radius: CornerRadius {
                nw: at(steps.nw, corners.nw),
                ne: at(steps.ne, corners.ne),
                sw: at(steps.sw, corners.sw),
                se: at(steps.se, corners.se),
            },
            ..self.paint
        }
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    fn painted(mut self, set: impl FnOnce(&mut BoxPaint)) -> Self {
        let mut after = self.paint;
        set(&mut after);
        #[cfg(feature = "inspect")]
        let before = self.paint;
        self.paint = self.lengths.keep(self.paint, after, BoxPaint::is_finite);
        #[cfg(feature = "inspect")]
        {
            let changed: Vec<Property> = changed_paint(&before, &self.paint).collect();
            self.note_all(changed);
        }
        self
    }

    /// [`painted`](Self::painted) for the properties that merging tracks:
    /// the corner radii and the opacity.
    #[cfg_attr(feature = "inspect", track_caller)]
    fn shaped(mut self, set: impl FnOnce(&mut Shape<'_>)) -> Self {
        self.write_shape(set);
        self
    }

    paint_table!(super::table::tw_setters);
}

impl BoxTw {
    #[cfg_attr(feature = "inspect", track_caller)]
    fn painted(self, set: impl FnOnce(&mut BoxPaint)) -> Self {
        Self(self.0.painted(set))
    }

    #[cfg_attr(feature = "inspect", track_caller)]
    fn shaped(self, set: impl FnOnce(&mut Shape<'_>)) -> Self {
        Self(self.0.shaped(set))
    }

    paint_table!(super::table::tw_setters);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::tw;

    fn paint(tw: Tw) -> BoxPaint {
        tw.paint
    }

    #[test]
    fn paint_classes_leave_layout_alone() {
        let classes = tw()
            .bg(Color32::RED)
            .border_color(Color32::BLUE)
            .rounded_lg()
            .ring(2.0)
            .ring_color(Color32::GREEN)
            .opacity(Opacity::new(0.5));
        assert_eq!(*classes.taffy_style(), *tw().taffy_style());
    }

    #[test]
    fn background_and_borders() {
        let blue = Some(Color32::BLUE);
        assert_eq!(paint(tw().bg(Color32::RED)).background, Some(Color32::RED));
        assert_eq!(
            paint(tw().border_color(Color32::BLUE)).border_colors,
            Sides {
                top: blue,
                right: blue,
                bottom: blue,
                left: blue
            }
        );
        assert_eq!(
            paint(tw().border_t_color(Color32::BLUE)).border_colors,
            Sides {
                top: blue,
                ..Default::default()
            }
        );
        assert_eq!(
            paint(tw().border_x_color(Color32::BLUE)).border_colors,
            Sides {
                left: blue,
                right: blue,
                ..Default::default()
            }
        );
        assert_eq!(
            paint(tw().border_y_color(Color32::BLUE)).border_colors,
            Sides {
                top: blue,
                bottom: blue,
                ..Default::default()
            }
        );
        assert_eq!(
            paint(tw().border_r_color(Color32::BLUE))
                .border_colors
                .right,
            blue
        );
        assert_eq!(
            paint(tw().border_b_color(Color32::BLUE))
                .border_colors
                .bottom,
            blue
        );
        assert_eq!(
            paint(tw().border_l_color(Color32::BLUE)).border_colors.left,
            blue
        );
    }

    #[test]
    fn radii() {
        assert_eq!(paint(tw().rounded_none()).radius, radius(0));
        assert_eq!(paint(tw().rounded()).radius, radius(4));
        assert_eq!(paint(tw().rounded_full()).radius, radius(255));
        assert_eq!(paint(tw().rounded_px(12.4)).radius, radius(12));
        assert_eq!(paint(tw().rounded_px(1e6)).radius, radius(255));
        let corners = paint(tw().rounded_tr_px(5.0).rounded_br_px(3.4)).radius;
        assert_eq!(
            (corners.ne, corners.se, corners.nw, corners.sw),
            (5, 3, 0, 0)
        );
    }

    #[test]
    fn the_radius_steps_follow_the_themes_radius() {
        let steps = |r: RadiusScale| {
            [
                tw().rounded_sm(),
                tw().rounded_md(),
                tw().rounded_lg(),
                tw().rounded_xl(),
                tw().rounded_2xl(),
                tw().rounded_3xl(),
                tw().rounded_4xl(),
            ]
            .map(|classes| classes.paint_at(r).radius.nw)
        };
        assert_eq!(steps(RadiusScale::DEFAULT), [6, 8, 10, 14, 18, 22, 26]);
        assert_eq!(steps(RadiusScale::new(5.0)), [3, 4, 5, 7, 9, 11, 13]);
        assert_eq!(steps(RadiusScale::new(0.0)), [0; 7]);
        assert_eq!(paint(tw().rounded_md()).radius, radius(8));
        assert_eq!(
            tw().rounded().paint_at(RadiusScale::new(0.0)).radius,
            radius(4)
        );
    }

    #[test]
    fn a_corner_set_in_points_leaves_the_scale() {
        let corners = tw()
            .rounded_lg()
            .rounded_tl_px(0.0)
            .rounded_bl_px(2.6)
            .paint_at(RadiusScale::new(20.0))
            .radius;
        assert_eq!(
            (corners.ne, corners.se, corners.nw, corners.sw),
            (20, 20, 0, 3)
        );
        let merged = tw()
            .rounded_px(3.0)
            .merge(tw().rounded_tr_px(1.0))
            .merge(tw().rounded_xl().merge(tw().rounded_tl_px(2.0)));
        let corners = merged.paint_at(RadiusScale::new(5.0)).radius;
        assert_eq!(
            (corners.ne, corners.se, corners.nw, corners.sw),
            (7, 7, 2, 7)
        );
        let kept = tw().rounded_md().merge(tw().bg(Color32::RED));
        assert_eq!(kept.paint_at(RadiusScale::new(5.0)).radius, radius(4));
    }

    #[test]
    fn ring_inset_sets_the_placement_and_nothing_else() {
        let plain = paint(tw().ring(2.0).ring_color(Color32::RED));
        let inset = paint(tw().ring(2.0).ring_color(Color32::RED).ring_inset());
        assert_eq!(plain.ring_placement, RingPlacement::Outside);
        assert_eq!(inset.ring_placement, RingPlacement::Inside);
        assert_eq!(inset.ring(Color32::BLACK), plain.ring(Color32::BLACK));
        assert_eq!(
            paint(tw().ring_inset().ring(2.0)).ring_placement,
            RingPlacement::Inside,
            "in either order"
        );
    }

    #[test]
    fn ring_inset_changes_no_layout() {
        assert_eq!(
            format!("{:?}", tw().w_px(10.0).ring(2.0).taffy_style()),
            format!("{:?}", tw().w_px(10.0).ring(2.0).ring_inset().taffy_style()),
        );
    }

    #[test]
    fn ring_shadow_opacity_dividers() {
        let ring = |width, color| Some(Ring { width, color });
        assert_eq!(
            paint(tw().ring(2.0).ring_color(Color32::RED)).ring(Color32::BLACK),
            ring(2.0, Color32::RED)
        );
        assert_eq!(
            paint(tw().ring(2.0)).ring(Color32::BLACK),
            ring(2.0, Color32::BLACK),
            "a ring with no colour is the text's"
        );
        assert_eq!(
            paint(tw().ring_color(Color32::RED)).ring(Color32::BLACK),
            None,
            "a colour alone draws no ring"
        );
        let shadow = Shadow {
            offset: [0, 2],
            blur: 4,
            spread: 0,
            color: Color32::BLACK,
        };
        assert_eq!(paint(tw().shadow(shadow)).shadow, Some(shadow));
        assert_eq!(
            paint(tw().opacity(Opacity::new(0.5))).opacity,
            Opacity::new(0.5)
        );
        assert_eq!(paint(tw()).opacity, Opacity::OPAQUE);
        let divided = paint(tw().divide_x(1.0).divide_y(2.0).divide_color(Color32::GRAY));
        assert_eq!(
            (divided.divide_x, divided.divide_y, divided.divide_color),
            (Some(1.0), Some(2.0), Some(Color32::GRAY))
        );
    }
}
