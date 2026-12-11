//! Fills inside a rounded `overflow_hidden` box take on its rounded padding
//! box where they cover a corner, as CSS clips them; the rest keep the
//! rect clip.

use eggshell_ui::tw;
use egui::epaint::{ClippedShape, RectShape, Shape};
use egui::load::SizedTexture;
use egui::{Color32, CornerRadius, ImageSource, Pos2, Rect, TextureId, Vec2, pos2, vec2};

use super::draw::shapes;
use super::support::{self, Seen};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/rounded_clip.rs"]
mod rounded_clip_example;

const FILL: Color32 = Color32::RED;

fn filled(shapes: &[ClippedShape], fill: Color32) -> Vec<&RectShape> {
    shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == fill && rect.brush.is_none() => Some(rect),
            _ => None,
        })
        .collect()
}

fn one_fill(shapes: &[ClippedShape]) -> &RectShape {
    let fills = filled(shapes, FILL);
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

/// A fill thinner than the radius, and one inset from the corner, keep
/// their square corners.
#[test]
fn a_fill_that_does_not_cover_a_corner_is_left_alone() {
    for (inset, height) in [(0.0, 4.0), (4.0, 30.0)] {
        let shapes = shapes(&mut (), 1.0, |b| {
            b.div(
                tw().w_px(100.0)
                    .h_px(80.0)
                    .p_px(inset)
                    .rounded_lg()
                    .border(1.0)
                    .overflow_hidden(),
                |b| b.div(tw().w_full().h_px(height).bg(FILL), |_| {}),
            );
        });
        let fill = one_fill(&shapes);
        let corner = pos2(1.0, 1.0);
        let centre = pos2(10.0, 10.0);
        assert!(
            !(fill.rect.contains(corner) && fill.rect.contains(centre)),
            "precondition: the fill misses a corner or its arc's centre: {:?}",
            fill.rect
        );
        assert_eq!(fill.corner_radius, CornerRadius::ZERO, "inset {inset}");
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
