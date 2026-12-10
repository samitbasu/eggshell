//! The rounded corners of the nearest clipping ancestor, which fills that
//! cover them take on: egui clips to rects only, so a fill rounds itself
//! where CSS would clip it to the rounded padding box.

use egui::{CornerRadius, Pos2, Rect, vec2};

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

    fn covered_by(self, corner: Corner, rect: Rect) -> bool {
        rect.contains(self.apex) && rect.contains(self.centre(corner))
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
    /// circular radius), or these ones where its padding box covers them and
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
                .filter(|outer| outer.covered_by(corner, padding));
            match (own, outer) {
                (Some(own), Some(outer)) if outer.depth(corner) > own.depth(corner) => Some(outer),
                (own, outer) => own.or(outer),
            }
        }))
    }

    /// `rect` cut to the corners it covers, and its radius there raised to
    /// theirs.
    pub(crate) fn round(self, mut rect: Rect, mut radius: CornerRadius) -> (Rect, CornerRadius) {
        for (corner, clip) in Corner::ALL.into_iter().zip(self.0) {
            let Some(clip) = clip.filter(|clip| clip.covered_by(corner, rect)) else {
                continue;
            };
            let (_, sx, sy) = corner.apex(rect);
            if sx > 0.0 {
                rect.min.x = rect.min.x.max(clip.apex.x);
            } else {
                rect.max.x = rect.max.x.min(clip.apex.x);
            }
            if sy > 0.0 {
                rect.min.y = rect.min.y.max(clip.apex.y);
            } else {
                rect.max.y = rect.max.y.min(clip.apex.y);
            }
            let at = match corner {
                Corner::NorthWest => &mut radius.nw,
                Corner::NorthEast => &mut radius.ne,
                Corner::SouthWest => &mut radius.sw,
                Corner::SouthEast => &mut radius.se,
            };
            *at = (*at).max(clip.radius);
        }
        (rect, radius)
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

    #[test]
    fn a_band_across_the_top_rounds_its_top_corners() {
        let band = Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 41.0));
        assert!(
            band.contains(pos2(8.0, 8.0)),
            "the band covers the arcs' centres"
        );
        let (rect, radius) = frame().round(band, CornerRadius::ZERO);
        assert_eq!(rect, band);
        assert_eq!(
            radius,
            CornerRadius {
                nw: 7,
                ne: 7,
                sw: 0,
                se: 0
            }
        );
    }

    #[test]
    fn a_fill_past_the_padding_box_is_cut_to_it() {
        let wide = Rect::from_min_max(pos2(-10.0, 60.0), pos2(210.0, 110.0));
        let (rect, radius) = frame().round(wide, CornerRadius::ZERO);
        assert_eq!(rect, Rect::from_min_max(pos2(1.0, 60.0), pos2(199.0, 99.0)));
        assert_eq!(
            radius,
            CornerRadius {
                nw: 0,
                ne: 0,
                sw: 7,
                se: 7
            }
        );
    }

    #[test]
    fn a_band_thinner_than_the_radius_is_left_alone() {
        let thin = Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 5.0));
        assert!(
            !thin.contains(pos2(8.0, 8.0)),
            "the band misses the arcs' centres"
        );
        assert_eq!(
            frame().round(thin, CornerRadius::ZERO),
            (thin, CornerRadius::ZERO)
        );
    }

    #[test]
    fn a_square_clip_inside_keeps_the_outer_corners_it_covers() {
        let outer = frame();
        let inner = Rect::from_min_max(pos2(1.0, 1.0), pos2(199.0, 99.0));
        let passed = outer.clipped_by(inner, inner, CornerRadius::ZERO);
        let (_, radius) = passed.round(inner, CornerRadius::ZERO);
        assert_eq!(radius, CornerRadius::same(7));
        let inset = inner.shrink(10.0);
        let passed = outer.clipped_by(inset, inset, CornerRadius::ZERO);
        assert_eq!(
            passed.round(inset, CornerRadius::ZERO).1,
            CornerRadius::ZERO
        );
    }
}
