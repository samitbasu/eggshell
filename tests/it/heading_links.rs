//! Markdown headings as links to themselves (#621), as shadcn's docs draw
//! them: the hand, an underline and a `#` under the pointer, Tab and Enter,
//! and a `Link` with its URL.

use eggshell_ui::owned::markdown::Ext as _;
use eggshell_ui::testing::Driver;
use eggshell_ui::{Builder, tw};
use egui::accesskit::Role as AccessRole;
use egui::epaint::Shape;
use egui::{Color32, CursorIcon, Rect, Theme, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, press_and_release};

use eggshell_examples::common;

const SOURCE: &str = "Some text first.\n\n## Install the crate\n\nMore text.\n";
const HEADING: &str = "Install the crate";
const HREF: &str = "#/guide#install-the-crate";

#[derive(Default)]
struct App {
    source: &'static str,
    linked: bool,
    followed: Vec<String>,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    let linked = app.linked;
    b.div(tw().p(4.0).w_px(480.0), |b| {
        let doc = b
            .markdown("doc", app.source)
            .on_link(|app: &mut App, href: &str| app.followed.push(href.to_owned()));
        if linked {
            doc.heading_links(|anchor| format!("#/guide#{anchor}"))
                .add();
        } else {
            doc.add();
        }
    });
}

fn driver(linked: bool) -> Driver<App> {
    driver_of(SOURCE, linked)
}

fn driver_of(source: &'static str, linked: bool) -> Driver<App> {
    let mut d = support::driver(
        vec2(520.0, 300.0),
        common::base_text(Theme::Light),
        App {
            source,
            linked,
            ..App::default()
        },
        view,
    )
    .build();
    d.frames(4);
    d
}

fn heading_rect(d: &Driver<App>) -> Rect {
    d.painted()
        .expect(&format!("{HEADING}#"))
        .part_rect(HEADING)
        .expect("the heading is on one row")
}

/// The horizontal lines painted just under `part`.
fn lines_under(d: &Driver<App>, part: Rect) -> Vec<(f32, Color32)> {
    support::shapes(d)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::LineSegment { points, stroke }
                if (points[0].y - points[1].y).abs() < 0.01
                    && points[0].y > part.center().y
                    && points[0].y < part.max.y + 8.0
                    && points[0].x <= part.center().x
                    && points[1].x >= part.center().x =>
            {
                Some((points[0].y, stroke.color))
            }
            _ => None,
        })
        .collect()
}

/// Whether the `#` is painted: the heading's own galley holds it
/// transparent, so a visible one is a text of its own.
fn marker_shown(d: &Driver<App>) -> bool {
    d.painted().shows("#")
}

#[test]
fn without_heading_links_a_heading_is_plain_text() {
    let d = driver(false);
    assert!(d.painted().shows(HEADING), "precondition: drawn");
    assert!(
        d.harness()
            .query_by_role_and_label(AccessRole::Link, HEADING)
            .is_none()
    );
}

#[test]
fn a_linked_heading_is_an_accessible_link_to_its_href() {
    let d = driver(true);
    let node = d.harness().get_by_role_and_label(AccessRole::Link, HEADING);
    assert_eq!(node.accesskit_node().data().url(), Some(HREF));
}

#[test]
fn at_rest_a_linked_heading_shows_no_underline_and_no_marker() {
    let d = driver(true);
    let heading = heading_rect(&d);
    assert!(lines_under(&d, heading).is_empty());
    assert!(!marker_shown(&d));
}

#[test]
fn under_the_pointer_it_shows_the_hand_an_underline_and_the_marker() {
    let mut d = driver(true);
    let heading = heading_rect(&d);
    d.hover(heading.center());
    d.frames(1);
    assert_eq!(
        d.harness().output().platform_output.cursor_icon,
        CursorIcon::PointingHand
    );
    let lines = lines_under(&d, heading);
    assert_eq!(lines.len(), 1, "one underline: {lines:?}");
    assert!(marker_shown(&d), "the # shows");
}

#[test]
fn clicking_a_linked_heading_follows_its_href() {
    let mut d = driver(true);
    let heading = heading_rect(&d);
    press_and_release(&mut d, heading.center());
    d.frames(2);
    assert_eq!(d.app().followed, vec![HREF.to_owned()]);
}

#[test]
fn tab_and_enter_follow_a_linked_heading() {
    let mut d = driver(true);
    for _ in 0..4 {
        d.press(egui::Key::Tab).frames(2);
        let focused = d
            .harness()
            .get_by_role_and_label(AccessRole::Link, HEADING)
            .accesskit_node()
            .is_focused();
        if focused {
            d.press(egui::Key::Enter).frames(2);
            assert_eq!(d.app().followed, vec![HREF.to_owned()]);
            return;
        }
    }
    panic!("Tab never reached the heading");
}

/// The pieces of the underline a hovered heading `TYPOGRAPHY`, written as
/// `markdown`, draws, and the rect of its `y`.
fn hovered_heading_underline(markdown: &'static str) -> (Vec<egui::Rangef>, Rect) {
    let mut d = driver_of(markdown, true);
    let painted = d.painted().expect(&format!("{TYPOGRAPHY}#"));
    let (heading, y) = (
        painted.part_rect(TYPOGRAPHY).expect("one row"),
        painted.part_rect("y").expect("one row"),
    );
    d.hover(heading.center());
    d.frames(1);
    let pieces = support::shapes(&d)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::LineSegment { points, .. }
                if (points[0].y - points[1].y).abs() < 0.01
                    && points[0].y > heading.center().y
                    && points[0].y < heading.max.y + 8.0
                    && points[1].x > heading.min.x
                    && points[0].x < heading.max.x =>
            {
                Some(egui::Rangef::new(points[0].x, points[1].x))
            }
            _ => None,
        })
        .collect();
    (pieces, y)
}

const TYPOGRAPHY: &str = "Typography";

#[test]
fn a_large_hovered_headings_underline_breaks_under_its_descenders() {
    let (pieces, y) = hovered_heading_underline("# Typography\n\nMore text.\n");
    assert!(pieces.len() > 1, "broken: {pieces:?}");
    let gap = (0..=20)
        .map(|step| egui::lerp(y.x_range(), step as f32 / 20.0))
        .find(|&x| !pieces.iter().any(|piece| piece.contains(x)));
    assert!(gap.is_some(), "a gap under the y {y:?}: {pieces:?}");
}

/// shadcn's heading underline sits 4px below the baseline, past a smaller
/// heading's descenders, so Chrome's skip-ink leaves it whole there.
#[test]
fn a_smaller_hovered_headings_underline_passes_below_its_descenders() {
    let (pieces, _) = hovered_heading_underline("## Typography\n\nMore text.\n");
    assert_eq!(pieces.len(), 1, "{pieces:?}");
}

/// The stroked rects painted across `row`'s height: focus rings.
fn rings_on(d: &Driver<App>, row: Rect) -> Vec<Rect> {
    support::shapes(d)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(rect)
                if rect.stroke.width > 0.0 && rect.rect.y_range().contains(row.center().y) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

/// Tabs until the link `label` has the focus.
fn tab_to(d: &mut Driver<App>, label: &str) {
    for _ in 0..8 {
        d.press(egui::Key::Tab).frames(2);
        let focused = d
            .harness()
            .get_by_role_and_label(AccessRole::Link, label)
            .accesskit_node()
            .is_focused();
        if focused {
            return;
        }
    }
    panic!("Tab never reached {label:?}");
}

/// Chrome outlines the heading's `<a>` once, around its text and the
/// hidden `#` after it.
#[test]
fn a_focused_heading_has_one_ring_around_its_text_and_marker() {
    let mut d = driver(true);
    let painted = d.painted().expect(&format!("{HEADING}#"));
    let (heading, marker) = (
        painted.part_rect(HEADING).expect("one row"),
        painted.part_rect("#").expect("one row"),
    );
    assert!(
        rings_on(&d, heading).is_empty(),
        "precondition: no ring yet"
    );
    tab_to(&mut d, HEADING);
    let rings = rings_on(&d, heading);
    assert_eq!(rings.len(), 1, "one ring: {rings:?}");
    assert!(
        rings[0].min.x <= heading.min.x + 0.5 && rings[0].max.x >= marker.max.x - 0.5,
        "the ring {:?} runs from the text {heading:?} to the marker {marker:?}",
        rings[0]
    );
}

/// A link of several styled spans on one row is one ring there too.
#[test]
fn a_focused_link_of_several_spans_has_one_ring_per_row() {
    const LINKED: &str = "a bold link";
    let mut d = driver_of("Read [a **bold** link](#there) now.\n", false);
    let link = d
        .painted()
        .expect(&format!("Read {LINKED} now."))
        .part_rect(LINKED)
        .expect("one row");
    tab_to(&mut d, LINKED);
    let rings = rings_on(&d, link);
    assert_eq!(rings.len(), 1, "one ring: {rings:?}");
    assert!(
        rings[0].min.x <= link.min.x + 0.5 && rings[0].max.x >= link.max.x - 0.5,
        "the ring {:?} is around the link {link:?}",
        rings[0]
    );
}

/// Chrome outlines each line of a wrapped link on its own.
#[test]
fn a_focused_link_that_wraps_has_a_ring_on_each_of_its_rows() {
    const LINKED: &str = "a link long enough to wrap onto the next line of this column";
    let source = "Before [a link long enough to wrap onto the next line of this column](#there).\n";
    let mut d = driver_of(source, false);
    let painted = d.painted().expect(&format!("Before {LINKED}."));
    let first = painted.part_rect("a link long").expect("one row");
    let last = painted.part_rect("column").expect("one row");
    assert!(
        last.min.y > first.max.y - 0.5,
        "precondition: the link wraps"
    );
    tab_to(&mut d, LINKED);
    let (top, bottom) = (rings_on(&d, first), rings_on(&d, last));
    assert_eq!((top.len(), bottom.len()), (1, 1), "{top:?} {bottom:?}");
    assert!(
        top[0].center().y < bottom[0].center().y,
        "{top:?} {bottom:?}"
    );
}
