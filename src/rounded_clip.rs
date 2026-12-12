//! The rounded corners of the nearest clipping ancestor, which fills that
//! reach them take on: egui clips to rects only, so a fill rounds itself
//! where CSS would clip it to the rounded padding box.

use egui::{CornerRadius, Painter, Pos2, Rect, vec2};

use crate::shadow_corners::Corner;

#[derive(Clone, Copy)]
struct ClipCorner {
    apex: Pos2,
    radius: u8,
}

impl ClipCorner {
    /// The arc's centre.
    fn centre(self, corner: Corner) -> Pos2 {
        let (_, sx, sy) = corner.apex(Rect::NOTHING);
        let r = f32::from(self.radius);
        self.apex + vec2(sx * r, sy * r)
    }

    /// The square between the apex and the arc's centre, where the arc cuts
    /// fills.
    fn reach(self, corner: Corner) -> Rect {
        Rect::from_two_pos(self.apex, self.centre(corner))
    }

    /// The square, as wide as the arc, that a rect drawn from the apex
    /// covers before egui, which caps a radius at half the rect's side,
    /// rounds it with the full radius.
    fn square(self, corner: Corner) -> Rect {
        let (_, sx, sy) = corner.apex(Rect::NOTHING);
        let side = 2.0 * f32::from(self.radius);
        Rect::from_two_pos(self.apex, self.apex + vec2(sx * side, sy * side))
    }

    /// How far into the box the arc reaches along the diagonal.
    fn depth(self, corner: Corner) -> f32 {
        let (_, sx, sy) = corner.apex(Rect::NOTHING);
        let mid = self.centre(corner)
            - vec2(sx, sy) * f32::from(self.radius) * std::f32::consts::FRAC_1_SQRT_2;
        sx * mid.x + sy * mid.y
    }
}

/// In [`Corner::ALL`]'s order.
#[derive(Clone, Copy, Default)]
pub(crate) struct ClipCorners([Option<ClipCorner>; 4]);

impl ClipCorners {
    /// The corners a clipping box passes down: its own inner corners (the
    /// outer radius less the border width, as in CSS, rounded to a whole
    /// circular radius), or these ones where its padding box reaches them and
    /// their arc reaches further in.
    pub(crate) fn clipped_by(self, border: Rect, padding: Rect, radius: CornerRadius) -> Self {
        let max_radius = border.width().min(border.height()) / 2.0;
        Self(std::array::from_fn(|i| {
            let corner = Corner::ALL.get(i).copied()?;
            let (apex, _, _) = corner.apex(padding);
            let (outer, _, _) = corner.apex(border);
            let border_width = (apex - outer).abs();
            let inner = f32::from(corner.radius(radius)).min(max_radius)
                - border_width.x.max(border_width.y);
            let own = (inner >= 0.5).then(|| ClipCorner {
                apex,
                radius: inner.round().min(255.0) as u8,
            });
            let outer = self
                .0
                .get(i)
                .copied()
                .flatten()
                .filter(|outer| padding.contains(outer.apex));
            match (own, outer) {
                (Some(own), Some(outer)) if outer.depth(corner) > own.depth(corner) => Some(outer),
                (own, outer) => own.or(outer),
            }
        }))
    }

    /// How to paint the fill `rect`, which has its own `radius`, so that it
    /// takes on the corners it reaches. A fill short of a corner's apex
    /// that still reaches under its arc is cut by the arc only when it is
    /// square: one painted rounded rect cannot keep its own rounding as
    /// well.
    pub(crate) fn round(self, rect: Rect, own: CornerRadius) -> RoundedFill {
        let mut cut = rect;
        let mut radius = own;
        let mut squares = Rect::NOTHING;
        for (corner, clip) in Corner::ALL.into_iter().zip(self.0) {
            let Some(clip) = clip.filter(|clip| {
                rect.intersect(clip.reach(corner)).is_positive()
                    && (rect.contains(clip.apex) || own == CornerRadius::ZERO)
            }) else {
                continue;
            };
            let (_, sx, sy) = corner.apex(rect);
            if sx > 0.0 {
                cut.min.x = cut.min.x.max(clip.apex.x);
            } else {
                cut.max.x = cut.max.x.min(clip.apex.x);
            }
            if sy > 0.0 {
                cut.min.y = cut.min.y.max(clip.apex.y);
            } else {
                cut.max.y = cut.max.y.min(clip.apex.y);
            }
            let at = match corner {
                Corner::NorthWest => &mut radius.nw,
                Corner::NorthEast => &mut radius.ne,
                Corner::SouthWest => &mut radius.sw,
                Corner::SouthEast => &mut radius.se,
            };
            *at = (*at).max(clip.radius);
            squares = squares.union(clip.square(corner));
        }
        let rect = cut.union(squares);
        RoundedFill {
            rect,
            radius,
            clip: (rect != cut).then_some(cut),
        }
    }
}

/// A fill as the corners of its clipping ancestors round it: cut to the
/// padding boxes whose corners it reaches, with their radii there. A fill
/// that does not span a whole arc is drawn from the apex, large enough for
/// egui to take the radius whole, and clipped back to its own cut rect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoundedFill {
    pub(crate) rect: Rect,
    pub(crate) radius: CornerRadius,
    pub(crate) clip: Option<Rect>,
}

impl RoundedFill {
    /// `painter`, clipped to this fill's cut rect where it needs it.
    pub(crate) fn painter(&self, painter: &Painter) -> Painter {
        self.clip
            .map_or_else(|| painter.clone(), |clip| painter.with_clip_rect(clip))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn frame() -> ClipCorners {
        let border = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 100.0));
        ClipCorners::default().clipped_by(border, border.shrink(1.0), CornerRadius::same(8))
    }

    const TOP: CornerRadius = CornerRadius {
        nw: 7,
        ne: 7,
        sw: 0,
        se: 0,
    };

    #[test]
    fn a_band_across_the_top_rounds_its_top_corners() {
        let band = Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 41.0));
        assert_eq!(
            frame().round(band, CornerRadius::ZERO),
            RoundedFill {
                rect: band,
                radius: TOP,
                clip: None,
            }
        );
    }

    #[test]
    fn a_fill_past_the_padding_box_is_cut_to_it() {
        let wide = Rect::from_min_max(pos2(-10.0, 60.0), pos2(210.0, 110.0));
        assert_eq!(
            frame().round(wide, CornerRadius::ZERO),
            RoundedFill {
                rect: Rect::from_min_max(pos2(1.0, 60.0), pos2(199.0, 99.0)),
                radius: CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 7,
                    se: 7
                },
                clip: None,
            }
        );
    }

    #[test]
    fn a_band_thinner_than_the_arc_is_drawn_whole_and_clipped_back() {
        for bottom in [5.0, 10.0] {
            let thin = Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, bottom));
            assert!(
                thin.height() < 14.0,
                "precondition: egui would cap a 7-point radius on the band"
            );
            assert_eq!(
                frame().round(thin, CornerRadius::ZERO),
                RoundedFill {
                    rect: Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 15.0)),
                    radius: TOP,
                    clip: Some(thin),
                }
            );
        }
    }

    #[test]
    fn a_row_scrolled_to_a_sliver_under_the_bottom_is_cut_and_clipped() {
        let row = Rect::from_min_max(pos2(-10.0, 96.0), pos2(210.0, 130.0));
        let cut = Rect::from_min_max(pos2(1.0, 96.0), pos2(199.0, 99.0));
        assert_eq!(
            frame().round(row, CornerRadius::ZERO),
            RoundedFill {
                rect: Rect::from_min_max(pos2(1.0, 85.0), pos2(199.0, 99.0)),
                radius: CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 7,
                    se: 7
                },
                clip: Some(cut),
            }
        );
    }

    #[test]
    fn a_square_fill_short_of_the_apex_is_cut_by_the_arc() {
        let divider = Rect::from_min_max(pos2(1.0, 3.0), pos2(199.0, 4.0));
        assert!(
            !divider.contains(pos2(1.0, 1.0)),
            "precondition: the fill misses the apex"
        );
        assert_eq!(
            frame().round(divider, CornerRadius::ZERO),
            RoundedFill {
                rect: Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 15.0)),
                radius: TOP,
                clip: Some(divider),
            }
        );
    }

    #[test]
    fn a_rounded_fill_short_of_the_apex_keeps_its_own_corners() {
        let inset = Rect::from_min_max(pos2(3.0, 3.0), pos2(40.0, 20.0));
        let own = CornerRadius::same(4);
        assert_eq!(
            frame().round(inset, own),
            RoundedFill {
                rect: inset,
                radius: own,
                clip: None,
            }
        );
    }

    #[test]
    fn a_fill_clear_of_the_arcs_is_left_alone() {
        let middle = Rect::from_min_max(pos2(1.0, 20.0), pos2(199.0, 60.0));
        assert_eq!(
            frame().round(middle, CornerRadius::ZERO),
            RoundedFill {
                rect: middle,
                radius: CornerRadius::ZERO,
                clip: None,
            }
        );
    }

    #[test]
    fn a_square_clip_inside_keeps_the_outer_corners_it_covers() {
        let outer = frame();
        let inner = Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 99.0));
        let passed = outer.clipped_by(inner, inner, CornerRadius::ZERO);
        assert_eq!(
            passed.round(inner, CornerRadius::ZERO).radius,
            CornerRadius::same(7)
        );
        let inset = inner.shrink(10.0);
        let passed = outer.clipped_by(inset, inset, CornerRadius::ZERO);
        assert_eq!(
            passed.round(inset, CornerRadius::ZERO).radius,
            CornerRadius::ZERO
        );
    }
}
