//! Fills inside a rounded `overflow_hidden` box take on its rounded padding
//! box where they cover a corner, as CSS clips them; the rest keep the
//! rect clip.

use eggshell_ui::tw;
use egui::epaint::{ClippedShape, CornerRadiusF32, RectShape, RoundedRect, Shape};
use egui::load::SizedTexture;
use egui::{Color32, CornerRadius, ImageSource, Pos2, Rect, TextureId, Vec2, pos2, vec2};

use super::draw::shapes;
use super::support::{self, Seen};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/rounded_clip.rs"]
mod rounded_clip_example;

const FILL: Color32 = Color32::RED;

fn one_fill(shapes: &[ClippedShape]) -> &RectShape {
    one_clipped_fill(shapes).0
}

fn one_clipped_fill(shapes: &[ClippedShape]) -> (&RectShape, Rect) {
    let fills: Vec<(&RectShape, Rect)> = shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == FILL && rect.brush.is_none() => {
                Some((rect, clipped.clip_rect))
            }
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 1, "one fill: {fills:?}");
    fills[0]
}

const TOP: CornerRadius = CornerRadius {
    nw: 9,
    ne: 9,
    sw: 0,
    se: 0,
};

/// ```html
/// <div class="w-[100px] h-[80px] rounded-lg border overflow-hidden">
///   <div class="w-full h-[30px] bg-[red]"></div>
/// </div>
/// ```
#[test]
fn a_band_across_the_top_takes_the_inner_radius() {
    let shapes = shapes(&mut (), 1.0, |b| {
        b.div(
            tw().w_px(100.0)
                .h_px(80.0)
                .rounded_lg()
                .border(1.0)
                .border_color(Color32::BLUE)
                .overflow_hidden(),
            |b| b.div(tw().w_full().h_px(30.0).bg(FILL), |_| {}),
        );
    });
    let band = Rect::from_min_max(pos2(1.0, 1.0), pos2(99.0, 31.0));
    assert!(
        band.contains(pos2(1.0, 1.0)) && band.contains(pos2(10.0, 10.0)),
        "precondition: the band covers the top corners and their arcs' centres"
    );
    let fill = one_fill(&shapes);
    assert_eq!(fill.rect, band);
    assert_eq!(
        fill.corner_radius, TOP,
        "rounded-lg's 10 less the 1-point border"
    );
}

/// Asserts that `fill`, cut to `clip`, paints only inside `padding`
/// rounded by `radius`, and paints something within a radius of a corner.
fn assert_within_the_arcs(fill: &RectShape, clip: Rect, padding: Rect, radius: f32) {
    assert!(
        paints_within_the_arcs(fill, clip, padding, radius) > 0,
        "precondition: the fill paints under a corner: {fill:?} clipped to {clip:?}"
    );
}

/// Asserts that `fill`, cut to `clip`, paints only inside `padding`
/// rounded by `radius`, and counts the points it paints within a radius of
/// a corner.
fn paints_within_the_arcs(fill: &RectShape, clip: Rect, padding: Rect, radius: f32) -> usize {
    let shape = RoundedRect::new(fill.rect, fill.corner_radius);
    let frame = RoundedRect::new(padding, CornerRadiusF32::same(radius));
    let painted = fill.rect.intersect(clip);
    let step = 0.25;
    let mut near_a_corner = 0;
    if !painted.is_positive() {
        return 0;
    }
    for i in 0..=(painted.width() / step) as usize {
        for j in 0..=(painted.height() / step) as usize {
            let p = painted.min + vec2(i as f32, j as f32) * step;
            if shape.clamp_pos(p).distance(p) > 1e-3 {
                continue;
            }
            assert!(
                frame.clamp_pos(p).distance(p) < 0.05,
                "{p:?} is painted outside the frame's arc: {fill:?} clipped to {clip:?}"
            );
            let corner_x = (p.x - padding.min.x).min(padding.max.x - p.x);
            let corner_y = (p.y - padding.min.y).min(padding.max.y - p.y);
            if corner_x < radius && corner_y < radius {
                near_a_corner += 1;
            }
        }
    }
    near_a_corner
}

/// ```html
/// <div class="w-[100px] h-[80px] rounded-lg border overflow-hidden">
///   <div class="w-full h-[4px] bg-[red]"></div>
/// </div>
/// ```
///
/// A band thinner than the radius is clipped to the rounded padding box as
/// CSS clips it: drawn deep enough for egui to round it whole, and clipped
/// back to its own rect.
#[test]
fn a_band_thinner_than_the_radius_is_rounded() {
    let shapes = shapes(&mut (), 1.0, |b| {
        b.div(
            tw().w_px(100.0)
                .h_px(80.0)
                .rounded_lg()
                .border(1.0)
                .overflow_hidden(),
            |b| b.div(tw().w_full().h_px(4.0).bg(FILL), |_| {}),
        );
    });
    let (fill, clip) = one_clipped_fill(&shapes);
    let band = Rect::from_min_max(pos2(1.0, 1.0), pos2(99.0, 5.0));
    assert!(
        band.height() < 9.0,
        "precondition: the band is thinner than the radius"
    );
    assert_eq!(clip, band);
    assert_eq!(fill.corner_radius, TOP);
    assert_within_the_arcs(
        fill,
        clip,
        Rect::from_min_max(pos2(1.0, 1.0), pos2(99.0, 79.0)),
        9.0,
    );
}

/// ```html
/// <div class="w-[100px] h-[80px] p-[2px] rounded-lg border overflow-hidden">
///   <div class="w-full h-[30px] bg-[red]"></div>
/// </div>
/// ```
///
/// A square fill inset less than the arc reaches under it, and is cut by it.
#[test]
fn a_square_fill_short_of_the_corner_is_cut_by_the_arc() {
    let shapes = shapes(&mut (), 1.0, |b| {
        b.div(
            tw().w_px(100.0)
                .h_px(80.0)
                .p_px(2.0)
                .rounded_lg()
                .border(1.0)
                .overflow_hidden(),
            |b| b.div(tw().w_full().h_px(30.0).bg(FILL), |_| {}),
        );
    });
    let (fill, clip) = one_clipped_fill(&shapes);
    let laid_out = Rect::from_min_max(pos2(3.0, 3.0), pos2(97.0, 33.0));
    assert!(
        laid_out.min.distance(pos2(10.0, 10.0)) > 9.0,
        "precondition: the fill's corner lies outside the arc"
    );
    assert_eq!(clip, laid_out);
    assert_within_the_arcs(
        fill,
        clip,
        Rect::from_min_max(pos2(1.0, 1.0), pos2(99.0, 79.0)),
        9.0,
    );
}

/// A fill clear of the arcs, and a rounded one inset from the corner, keep
/// their own corners.
#[test]
fn a_fill_that_does_not_reach_under_an_arc_is_left_alone() {
    for (inset, own) in [(10.0, CornerRadius::ZERO), (4.0, CornerRadius::same(4))] {
        let shapes = shapes(&mut (), 1.0, |b| {
            b.div(
                tw().w_px(100.0)
                    .h_px(80.0)
                    .p_px(inset)
                    .rounded_lg()
                    .border(1.0)
                    .overflow_hidden(),
                |b| {
                    b.div(
                        tw().w_full()
                            .h_px(30.0)
                            .bg(FILL)
                            .rounded_px(f32::from(own.nw)),
                        |_| {},
                    )
                },
            );
        });
        let (fill, clip) = one_clipped_fill(&shapes);
        let laid_out = Rect::from_min_max(
            pos2(1.0 + inset, 1.0 + inset),
            pos2(99.0 - inset, 31.0 + inset),
        );
        assert!(
            !laid_out.contains(pos2(1.0, 1.0)),
            "precondition: the fill misses the corner"
        );
        assert_eq!(
            (fill.rect, fill.corner_radius, clip),
            (
                laid_out,
                own,
                Rect::from_min_max(pos2(1.0, 1.0), pos2(99.0, 79.0))
            ),
            "inset {inset}"
        );
    }
}

/// ```html
/// <div class="w-[100px] h-[80px] rounded-lg border overflow-hidden">
///   <img class="w-full h-[40px]">
/// </div>
/// ```
#[test]
fn an_image_across_the_top_is_rounded() {
    let texture = TextureId::User(427);
    let shapes = shapes(&mut (), 1.0, |b| {
        b.div(
            tw().w_px(100.0)
                .h_px(80.0)
                .rounded_lg()
                .border(1.0)
                .overflow_hidden(),
            |b| {
                b.image(
                    tw().w_full().h_px(40.0),
                    ImageSource::Texture(SizedTexture::new(texture, vec2(10.0, 10.0))),
                );
            },
        );
    });
    let images: Vec<&RectShape> = shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect)
                if rect
                    .brush
                    .as_ref()
                    .is_some_and(|b| b.fill_texture_id == texture) =>
            {
                Some(rect)
            }
            _ => None,
        })
        .collect();
    assert_eq!(images.len(), 1, "one image");
    let image = images[0];
    assert!(
        image.rect.contains(pos2(1.0, 1.0)) && image.rect.contains(pos2(10.0, 10.0)),
        "precondition: the image covers the top corners: {:?}",
        image.rect
    );
    assert_eq!(image.corner_radius, TOP);
}

/// A square clipping box filling a rounded one passes the rounded corners
/// on; a rounded one passes on whichever arc reaches further in; one inset
/// from the outer corners passes on only its own.
#[test]
fn nested_clips_round_by_the_arc_that_reaches_furthest_in() {
    for (inner, padding, expected) in [
        (tw(), 0.0, 13),
        (tw().rounded_sm(), 0.0, 13),
        (tw().rounded_lg(), 0.0, 13),
        (tw().rounded_md(), 6.0, 8),
        (tw(), 6.0, 0),
    ] {
        let shapes = shapes(&mut (), 1.0, |b| {
            b.div(
                tw().w_px(120.0)
                    .h_px(100.0)
                    .p_px(padding)
                    .rounded_xl()
                    .border(1.0)
                    .overflow_hidden(),
                |b| {
                    b.div(inner.size_full().overflow_hidden(), |b| {
                        b.div(tw().w_full().h_px(40.0).bg(FILL), |_| {});
                    });
                },
            );
        });
        let fill = one_fill(&shapes);
        assert!(
            fill.rect.height() >= 14.0,
            "precondition: the fill is deeper than any radius"
        );
        assert_eq!(
            (fill.corner_radius.nw, fill.corner_radius.ne),
            (expected, expected),
            "padding {padding}"
        );
        assert_eq!((fill.corner_radius.sw, fill.corner_radius.se), (0, 0));
    }
}

/// The example's table, scrolled so the selected row sits under the
/// scroller's top corners: the row's fill is cut to the padding box and
/// rounded there.
#[test]
fn a_scrolled_row_under_the_top_corners_is_rounded() {
    let mut harness = support::harness(
        Vec2::new(900.0, 900.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        rounded_clip_example::State {
            header: false,
            footer: false,
            selected: Some(5),
            ..Default::default()
        },
        rounded_clip_example::view,
    );
    harness.run_steps(3);
    let selected = eggshell_examples::common::tokens(&harness.ctx).muted;
    let scroller = harness
        .placed()
        .into_iter()
        .find(|(path, _, _)| path.ends_with("/Scroller"))
        .expect("the table's scroller");
    let padding = scroller.1.shrink(1.0);
    let row = |harness: &egui_kittest::Harness<'_, support::Rig<rounded_clip_example::State>>| {
        let painted: Vec<RectShape> = support::shapes(harness)
            .into_iter()
            .filter_map(|shape| match shape {
                Shape::Rect(rect) if rect.fill == selected && padding.intersects(rect.rect) => {
                    Some(rect.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(painted.len(), 1, "one selected row in the scroller");
        painted[0].clone()
    };
    let before = row(&harness);
    assert_eq!(
        before.corner_radius,
        CornerRadius::ZERO,
        "away from the corners"
    );
    let above = 4.0;
    let by = before.rect.min.y - padding.min.y + above;
    let id = support::id_of(&harness, &scroller.0);
    support::shell(&harness).scroll_by(id, vec2(0.0, by));
    harness.run_steps(6);
    let after = row(&harness);
    let laid_out = after.rect.with_min_y(padding.min.y - above);
    let arc_centre = padding.min + vec2(7.0, 7.0);
    assert!(
        laid_out.contains(padding.min) && laid_out.contains(arc_centre),
        "precondition: the row covers the top-left corner and its arc's centre"
    );
    assert_eq!(after.rect.min, Pos2::new(padding.min.x, padding.min.y));
    assert_eq!(
        (after.corner_radius.nw, after.corner_radius.ne),
        (7, 7),
        "rounded-md's 8 less the 1-point border"
    );
}

type Example<'a> = egui_kittest::Harness<'a, support::Rig<rounded_clip_example::State>>;

/// The example with `selected` picked, Header and Footer off, Stripes on and
/// rounded-xl, and its table's scroller: its padding box and id.
fn example_with(selected: usize) -> (Example<'static>, Rect, egui::Id) {
    let mut harness = support::harness(
        Vec2::new(900.0, 900.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        rounded_clip_example::State {
            header: false,
            footer: false,
            stripes: true,
            radius: rounded_clip_example::Radius::Xl,
            selected: Some(selected),
            ..Default::default()
        },
        rounded_clip_example::view,
    );
    harness.run_steps(3);
    let scroller = harness
        .placed()
        .into_iter()
        .find(|(path, _, _)| path.ends_with("/Scroller"))
        .expect("the table's scroller");
    let id = support::id_of(&harness, &scroller.0);
    (harness, scroller.1.shrink(1.0), id)
}

/// The selected row's fill in the scroller, and the rect it is clipped to.
fn selected_row(harness: &Example<'_>, padding: Rect) -> (RectShape, Rect) {
    let selected = eggshell_examples::common::tokens(&harness.ctx).muted;
    let mut painted = Vec::new();
    for clipped in &harness.last_output().shapes {
        let mut all = Vec::new();
        support::flatten(&clipped.shape, &mut all);
        painted.extend(all.into_iter().filter_map(|shape| match shape {
            Shape::Rect(rect)
                if rect.fill == selected
                    && padding.intersects(rect.rect.intersect(clipped.clip_rect)) =>
            {
                Some((rect.clone(), clipped.clip_rect))
            }
            _ => None,
        }));
    }
    assert_eq!(painted.len(), 1, "one selected row in the scroller");
    painted.remove(0)
}

const XL_INNER: u8 = 13;

/// Scrolls the example's table so `visible` points of the selected row show
/// at the edge `at` of the scroller, and checks that the row is rounded by
/// the scroller's corners there and paints nothing outside their arcs.
fn a_sliver_of_the_selected_row(selected: usize, at: Edge) {
    let visible = 3.0;
    let (mut harness, padding, id) = example_with(selected);
    support::shell(&harness).scroll_by(id, vec2(0.0, 250.0));
    harness.run_steps(6);
    let (before, _) = selected_row(&harness, padding);
    assert!(
        padding.contains_rect(before.rect),
        "precondition: the row is in view before the scroll: {:?}",
        before.rect
    );
    let by = match at {
        Edge::Top => before.rect.max.y - padding.min.y - visible,
        Edge::Bottom => before.rect.min.y - (padding.max.y - visible),
    };
    support::shell(&harness).scroll_by(id, vec2(0.0, by));
    harness.run_steps(6);
    let laid_out = before.rect.translate(vec2(0.0, -by));
    let corners = match at {
        Edge::Top => [padding.left_top(), padding.right_top()],
        Edge::Bottom => [padding.left_bottom(), padding.right_bottom()],
    };
    let shown = laid_out.intersect(padding);
    assert!(
        corners.iter().all(|&corner| laid_out.contains(corner))
            && shown.height() < f32::from(XL_INNER),
        "precondition: the row reaches both corners at the {at:?} and shows less than the radius: {laid_out:?}"
    );
    let (fill, clip) = selected_row(&harness, padding);
    assert!(
        (clip.height() - visible).abs() < 0.5,
        "the row is clipped to what shows of it: {clip:?}"
    );
    let radius = match at {
        Edge::Top => (fill.corner_radius.nw, fill.corner_radius.ne),
        Edge::Bottom => (fill.corner_radius.sw, fill.corner_radius.se),
    };
    assert_eq!(
        radius,
        (XL_INNER, XL_INNER),
        "rounded-xl's 14 less the 1-point border"
    );
    assert_within_the_arcs(&fill, clip, padding, f32::from(XL_INNER));
    for (rect, clip) in row_rects(&harness, padding) {
        paints_within_the_arcs(&rect, clip, padding, f32::from(XL_INNER));
    }
}

/// The plain rects as wide as rows painted in the scroller: rows' fills and
/// their dividers.
fn row_rects(harness: &Example<'_>, padding: Rect) -> Vec<(RectShape, Rect)> {
    let mut rows = Vec::new();
    for clipped in &harness.last_output().shapes {
        let mut all = Vec::new();
        support::flatten(&clipped.shape, &mut all);
        rows.extend(all.into_iter().filter_map(|shape| match shape {
            Shape::Rect(rect)
                if rect.brush.is_none()
                    && rect.fill.a() > 0
                    && rect.stroke.is_empty()
                    && rect.rect.width() > padding.width() / 2.0
                    && padding.contains_rect(rect.rect.intersect(clipped.clip_rect)) =>
            {
                Some((rect.clone(), clipped.clip_rect))
            }
            _ => None,
        }));
    }
    assert!(rows.len() > 2, "precondition: rows are painted: {rows:?}");
    rows
}

#[derive(Clone, Copy, Debug)]
enum Edge {
    Top,
    Bottom,
}

/// The example's table scrolled so only a sliver of the selected row shows
/// under the scroller's top corners: the row is clipped by their arcs.
#[test]
fn a_sliver_of_a_row_under_the_top_corners_is_clipped_by_their_arcs() {
    a_sliver_of_the_selected_row(12, Edge::Top);
}

#[test]
fn a_sliver_of_a_row_over_the_bottom_corners_is_clipped_by_their_arcs() {
    a_sliver_of_the_selected_row(12, Edge::Bottom);
}
