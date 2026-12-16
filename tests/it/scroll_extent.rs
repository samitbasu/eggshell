//! A scroll container's content is laid out as CSS lays it out: its root at
//! the viewport's size, and what overflows the root along the axes that
//! scroll is what the container scrolls over.

use eggshell_ui::scroll::Axis;
use eggshell_ui::{Builder, LayoutState, Tw, tw};
use egui::{Context, Rect, Vec2, pos2, vec2};

/// The viewport's side: the containers here have no bar and no border.
const VIEW: f32 = 100.0;
const SLIDES: usize = 5;

/// One layout of a `VIEW`-square bar-less container "s" on `axis`, of
/// `classes`, holding what `content` builds.
struct Laid {
    /// Every node's readable path and rect, relative to the viewport.
    rects: Vec<(String, Rect)>,
    /// The published content: its origin and extent, relative to the viewport.
    content: Rect,
}

impl Laid {
    fn new(axis: Axis, classes: Tw, content: impl Fn(&mut Builder<'_, '_, ()>)) -> Self {
        let ctx = Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .drop_without_applying_deltas();
        let mut layout = LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn()));
        let mut laid = None;
        ctx.run_ui(egui::RawInput::default(), |_| {
            let placed = layout
                .build(&ctx, |b: &mut Builder<'_, '_, ()>| {
                    b.scroll("s", classes.clone().w_px(VIEW).h_px(VIEW).scrollbar_none())
                        .axis(axis)
                        .children(|s| content(s));
                })
                .layout(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 400.0)));
            let s = placed.at("s");
            let origin = s.rect().min.to_vec2();
            let rects = placed
                .nodes()
                .map(|node| (node.path().to_owned(), node.rect().translate(-origin)))
                .collect();
            laid = Some((rects, s.id().expect("identified"), origin));
        })
        .drop_without_applying_deltas();
        let (rects, id, origin) = laid.expect("laid out");
        let viewport = layout.shell(&ctx).viewport(id).expect("published");
        assert_eq!(
            viewport.rect.size(),
            Vec2::splat(VIEW),
            "precondition: no bar takes room"
        );
        Self {
            rects,
            content: viewport.content.translate(-origin),
        }
    }

    fn extent(&self) -> Vec2 {
        self.content.size()
    }

    /// The rect of the node whose readable path ends in `suffix`.
    fn rect(&self, suffix: &str) -> Rect {
        self.rects
            .iter()
            .find(|(path, _)| path.ends_with(suffix))
            .unwrap_or_else(|| panic!("no node ending in {suffix}: {:?}", self.rects))
            .1
    }

    fn slide(&self, i: usize) -> Rect {
        self.rect(&format!("(\"slide\", {i})"))
    }
}

fn slides(slide: Tw) -> impl Fn(&mut Builder<'_, '_, ()>) {
    move |s| {
        for i in 0..SLIDES {
            s.div_with_key(("slide", i), slide.clone(), |_| {});
        }
    }
}

#[test]
fn slides_of_basis_full_are_each_a_viewport_wide_and_the_extent_holds_them_all() {
    let laid = Laid::new(Axis::X, tw().flex(), slides(tw().basis_full().shrink_0()));
    for i in 0..SLIDES {
        assert_eq!(laid.slide(i).width(), VIEW, "slide {i}");
        assert_eq!(laid.slide(i).min.x, VIEW * i as f32, "slide {i}");
    }
    assert_eq!(laid.extent(), vec2(SLIDES as f32 * VIEW, VIEW));
}

#[test]
fn slides_of_a_third_show_three_at_a_time() {
    let laid = Laid::new(
        Axis::X,
        tw().flex(),
        slides(tw().basis_frac(1.0, 3.0).shrink_0()),
    );
    let third = VIEW / 3.0;
    assert!((laid.slide(0).width() - third).abs() < 1e-3);
    assert!((laid.extent().x - SLIDES as f32 * third).abs() < 1e-3);
}

#[test]
fn a_vertical_container_resolves_a_basis_against_its_viewports_height() {
    let laid = Laid::new(
        Axis::Y,
        tw().flex().flex_col(),
        slides(tw().basis_full().shrink_0()),
    );
    assert_eq!(laid.slide(1).height(), VIEW);
    assert_eq!(laid.extent(), vec2(VIEW, SLIDES as f32 * VIEW));
}

#[test]
fn a_container_that_scrolls_both_ways_takes_the_overflow_on_both() {
    let laid = Laid::new(
        Axis::Both,
        tw().flex(),
        slides(tw().basis_full().shrink_0().h_px(150.0)),
    );
    assert_eq!(laid.extent(), vec2(SLIDES as f32 * VIEW, 150.0));
}

/// shadcn's carousel: a track pulled out by `-ml-4`, its slides padded back
/// by `pl-4`, so the gap sits between them.
#[test]
fn a_track_with_a_negative_margin_snaps_each_slides_content_to_the_viewport() {
    const GAP: f32 = 16.0;
    let padded = slides(tw().basis_full().shrink_0().pl(4.0).h_full());
    let laid = Laid::new(Axis::X, tw(), |s| {
        s.div_with_key("track", tw().flex().ml(-4.0).h_full(), |t| padded(t));
    });
    assert_eq!(
        laid.rect("\"track\"").min.x,
        -GAP,
        "precondition: the track starts before the viewport"
    );
    let pitch = VIEW + GAP;
    for i in 0..SLIDES {
        let slide = laid.slide(i);
        assert_eq!(slide.width(), pitch, "slide {i}");
        assert_eq!(slide.min.x + GAP, pitch * i as f32, "slide {i}'s content");
    }
    assert_eq!(
        laid.extent().x - VIEW,
        pitch * (SLIDES - 1) as f32,
        "the last slide's content can be scrolled to the viewport"
    );
}

#[test]
fn items_without_shrink_0_shrink_into_the_viewport() {
    let laid = Laid::new(Axis::X, tw().flex(), slides(tw().w_px(60.0)));
    assert!(
        60.0 * SLIDES as f32 > VIEW,
        "precondition: the items' widths overflow"
    );
    assert_eq!(laid.slide(0).width(), VIEW / SLIDES as f32);
    assert_eq!(laid.extent(), Vec2::splat(VIEW), "nothing to scroll");
}

#[test]
fn the_roots_end_padding_is_part_of_the_extent() {
    let laid = Laid::new(
        Axis::X,
        tw().flex().p(2.0),
        slides(tw().basis_full().shrink_0()),
    );
    let inner = VIEW - 16.0;
    assert_eq!(laid.slide(0).width(), inner, "a basis of the content box");
    assert_eq!(laid.extent().x, 8.0 + SLIDES as f32 * inner + 8.0);
}

#[test]
fn the_childrens_end_margins_are_part_of_the_extent() {
    let row = Laid::new(
        Axis::X,
        tw().flex(),
        slides(tw().w_px(60.0).shrink_0().mr(2.0)),
    );
    assert_eq!(row.extent().x, SLIDES as f32 * 68.0, "a flex row");
    let column = Laid::new(Axis::Y, tw(), slides(tw().h_px(60.0).mb(2.0)));
    assert_eq!(
        column.slide(SLIDES - 1).max.y,
        SLIDES as f32 * 68.0 - 8.0,
        "precondition: block margins between siblings do not collapse away"
    );
    assert_eq!(column.extent().y, SLIDES as f32 * 68.0, "a block column");
}

#[test]
fn the_root_fills_the_viewport_so_a_child_can_fill_it_on_the_scrolled_axis() {
    let laid = Laid::new(Axis::X, tw(), |s| {
        s.div_with_key("fill", tw().w_full().h_full(), |_| {});
    });
    assert_eq!(laid.rect("\"fill\"").size(), Vec2::splat(VIEW));
    assert_eq!(laid.extent(), Vec2::splat(VIEW));
}

#[test]
fn a_child_with_no_area_adds_no_extent() {
    let laid = Laid::new(
        Axis::X,
        tw().flex().items_start(),
        slides(tw().w_px(60.0).shrink_0()),
    );
    assert_eq!(
        laid.slide(SLIDES - 1).max.x,
        60.0 * SLIDES as f32,
        "precondition: the slides reach past the viewport"
    );
    assert_eq!(laid.slide(0).height(), 0.0, "precondition: with no height");
    assert_eq!(laid.extent(), Vec2::splat(VIEW));
}

#[test]
fn text_in_a_horizontal_container_wraps_at_the_viewport() {
    let words = "word ".repeat(20);
    let laid = Laid::new(Axis::X, tw(), move |s| {
        s.div_with_key("para", tw(), |s| s.text(tw(), words.clone()));
    });
    assert_eq!(laid.rect("\"para\"").width(), VIEW);
    assert!(laid.rect("\"para\"").height() > 20.0, "it wrapped");
    assert_eq!(laid.extent().x, VIEW);
}
