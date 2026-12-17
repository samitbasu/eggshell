//! Scroll containers through build, layout, draw and the pointer: sizes,
//! culling, clipped hit testing, the wheel, nesting, programmatic scrolling,
//! the drag's auto-scroll and the absence of animation.

use core::time::Duration;

use eggshell_ui::Align;
use eggshell_ui::scroll::{self, Axis};
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::testing::{Timeline, record};
use eggshell_ui::{Builder, EdgeBand, EdgeScroll, ScrollSpeed, TextSpec, TextStyle, Weight, tw};
use egui::epaint::Shape;
use egui::{Color32, Event, FontFamily, Id, Modifiers, MouseWheelUnit, Pos2, Rect, Vec2, vec2};

use crate::support::{self, press_and_release};

const ROW: f32 = 30.0;
const HEADER: f32 = 50.0;
const VIEWPORT_HEIGHT: f32 = 100.0;
/// The width of the shadcn preset's scroll bar.
const BAR: f32 = 10.0;
const SIZE: Vec2 = vec2(400.0, 400.0);
/// Frames egui takes to apply a wheel event it smooths.
const SMOOTHING: usize = 30;
/// Seconds between the frames of the harness.
const STEP_DT: f32 = 0.05;

fn base() -> TextStyle {
    TextStyle::new(
        TextSpec {
            size: 14.0,
            line_height: 18.0,
            family: FontFamily::Proportional,
            weight: Weight::Normal,
        },
        Color32::BLACK,
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Default,
    Off,
    Custom(EdgeScroll),
}

/// What the list is made of.
#[derive(Clone, Copy, PartialEq)]
enum Rows {
    Plain,
    Sources,
    Animated,
    /// Rows that only paint: they sense nothing, so a scrolled-out row is
    /// culled whole.
    Painted,
}

struct App {
    rows: u32,
    width: f32,
    axis: Axis,
    present: bool,
    edge: Edge,
    kind: Rows,
    drawn: Vec<u32>,
    clicked: Vec<u32>,
    header_clicks: u32,
    /// A spacer before the rows.
    lead: f32,
    /// A row to scroll into view, asked for in the build that adds it.
    reveal: Option<u32>,
    look: Option<eggshell_ui::contract::ScrollLook>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            rows: 10,
            width: 200.0,
            axis: Axis::Y,
            present: true,
            edge: Edge::Default,
            kind: Rows::Plain,
            drawn: Vec::new(),
            clicked: Vec::new(),
            header_clicks: 0,
            lead: 0.0,
            reveal: None,
            look: None,
        }
    }
}

fn color(i: u32) -> Color32 {
    Color32::from_rgb(10 + 20 * (i % 10) as u8, 100, 200 - 10 * (i % 10) as u8)
}

fn row_path(i: u32) -> String {
    format!("/\"list\"/{i}")
}

const LIST: &str = "/\"list\"";
const CONTENT: &str = "/\"list\"/<scrollcontent>";

/// ```html
/// <div class="flex flex-col">
///   <div class="h-[50px] w-[200px]">header</div>
///   <div class="h-[100px] overflow-y-auto" style="width: …">
///     <div class="flex flex-col"> <div class="h-[30px] bg-…">row</div> … </div>
///   </div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    if app.kind == Rows::Sources {
        b.on_drag_end::<u32>(|_, _, _| {});
    }
    b.div(tw().flex().flex_col(), |b| {
        b.div_with_key(
            "header",
            tw().h_px(HEADER).w_px(200.0).sense_click(),
            |_| {},
        )
        .clickable()
        .on_click(|app: &mut App| app.header_clicks += 1);
        if !app.present {
            return;
        }
        let list = b.scroll("list", tw().w_px(app.width).h_px(VIEWPORT_HEIGHT));
        let (kind, vertical) = (app.kind, app.axis == Axis::Y);
        let list = match app.edge {
            Edge::Default => list,
            Edge::Off => list.no_edge_scroll(),
            Edge::Custom(edge) => list.edge_scroll(edge),
        };
        list.axis(app.axis).children(|s| {
            let strip = if vertical {
                tw().flex().flex_col()
            } else {
                tw().flex().h_full()
            };
            s.div(strip, |s| {
                s.div(tw().h_px(app.lead).shrink_0(), |_| {});
                for i in 0..app.rows {
                    if app.reveal == Some(i) {
                        s.shell().scroll_into_view(s.id_of(i), None);
                    }
                    let size = if vertical {
                        tw().h_px(ROW).w_full()
                    } else {
                        tw().w_px(80.0).h_full().shrink_0()
                    };
                    let mut row = size.bg(color(i));
                    if kind == Rows::Animated {
                        row = row.animate_layout(Duration::from_millis(200));
                    }
                    let node = s
                        .div_with_key(i, row, |_| {})
                        .draw(move |app: &mut App, _| app.drawn.push(i));
                    if kind == Rows::Painted {
                        continue;
                    }
                    let node = node
                        .clickable()
                        .on_click(move |app: &mut App| app.clicked.push(i));
                    if kind == Rows::Sources {
                        node.drag_source(i);
                    }
                }
            });
        });
    });
}

type H = Driver<App>;

fn harness_with(app: App) -> H {
    let mut d = support::driver(SIZE, base(), app, view).build();
    d.frames(1);
    d
}

fn painted(rows: u32) -> H {
    harness_with(App {
        rows,
        kind: Rows::Painted,
        ..App::default()
    })
}

fn harness(rows: u32) -> H {
    harness_with(App {
        rows,
        ..App::default()
    })
}

fn list_id(d: &H) -> Id {
    support::id_of(d, LIST)
}

fn viewport(d: &H) -> scroll::Viewport {
    d.shell()
        .viewport(list_id(d))
        .expect("the list was laid out")
}

fn offset(d: &H) -> Vec2 {
    viewport(d).offset()
}

fn wheel_event(delta: Vec2) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
    }
}

fn wheel(d: &mut H, at: Pos2, delta: Vec2) {
    d.carry_to(at);
    d.event(wheel_event(delta)).frames(SMOOTHING - 1);
}

/// A point inside the list's viewport.
fn inside(d: &H) -> Pos2 {
    viewport(d).rect.center()
}

/// Scrolls the list down by `points` with the wheel.
fn scroll_down(d: &mut H, points: f32) {
    let at = inside(d);
    wheel(d, at, vec2(0.0, -points));
}

fn drawn(d: &mut H) -> Vec<u32> {
    d.app_mut().drawn.clear();
    d.frames(1);
    let mut rows = d.app().drawn.clone();
    rows.sort_unstable();
    rows
}

fn lift_row(d: &mut H, row: u32) {
    let from = d.rect(Target::suffix(&row_path(row))).center();
    d.lift(from, vec2(0.0, 12.0)).frames(1);
    assert!(
        d.shell().drag_pointer().is_some(),
        "precondition: row {row} is lifted"
    );
}

#[test]
fn the_content_is_as_wide_as_the_viewport_and_as_tall_as_it_needs_on_the_first_frame() {
    let mut d = support::driver(
        SIZE,
        base(),
        App {
            rows: 10,
            ..App::default()
        },
        view,
    )
    .build();
    d.frames(1);
    let (content, list) = (support::extent(&d, LIST), d.rect(Target::suffix(LIST)));
    assert_eq!(list.size(), vec2(200.0, VIEWPORT_HEIGHT));
    assert_eq!(
        content.width(),
        list.width(),
        "no room is taken for the bar"
    );
    assert_eq!(content.height(), 10.0 * ROW);
    assert!(
        content.height() > list.height(),
        "precondition: it overflows"
    );
}

#[test]
fn the_content_follows_the_viewports_width_in_the_frame_it_changes() {
    let mut d = harness(10);
    d.app_mut().width = 120.0;
    d.frames(1);
    assert_eq!(d.rect(Target::suffix(LIST)).width(), 120.0);
    assert_eq!(d.rect(Target::suffix(CONTENT)).width(), 120.0);
    assert_eq!(d.rect(Target::suffix(&row_path(3))).width(), 120.0);
}

#[test]
fn the_content_height_follows_the_rows_in_the_frame_they_change() {
    let mut d = harness(10);
    d.app_mut().rows = 25;
    d.frames(1);
    assert_eq!(support::extent(&d, LIST).height(), 25.0 * ROW);
}

#[test]
fn content_shorter_than_the_viewport_is_laid_out_at_its_height() {
    let d = harness(2);
    const { assert!(2.0 * ROW < VIEWPORT_HEIGHT) };
    assert_eq!(
        d.rect(Target::suffix(CONTENT)).height(),
        VIEWPORT_HEIGHT,
        "it fills the viewport"
    );
    assert_eq!(d.rect(Target::suffix(&row_path(1))).height(), ROW);
}

#[test]
fn a_horizontal_container_is_as_tall_as_the_viewport_and_as_wide_as_it_needs() {
    let d = harness_with(App {
        axis: Axis::X,
        rows: 10,
        ..App::default()
    });
    let content = support::extent(&d, LIST);
    assert_eq!(content.height(), VIEWPORT_HEIGHT);
    assert_eq!(content.width(), 10.0 * 80.0);
}

#[test]
fn a_container_that_scrolls_both_ways_is_as_large_as_it_needs_in_both() {
    fn grid(b: &mut Builder<'_, '_, App>, _: &App) {
        b.scroll("list", tw().w_px(200.0).h_px(100.0).focusable_none())
            .axis(Axis::Both)
            .children(|s| {
                s.div(tw().flex().flex_col(), |s| {
                    for r in 0..10u32 {
                        s.div_with_key(r, tw().flex().h_px(ROW), |s| {
                            for c in 0..10u32 {
                                s.div_with_key(c, tw().w_px(80.0).h_px(ROW).shrink_0(), |_| {});
                            }
                        });
                    }
                });
            });
    }
    let mut d = support::driver(SIZE, base(), App::default(), grid).build();
    d.frames(1);
    assert_eq!(support::extent(&d, LIST).size(), vec2(800.0, 300.0));
}

#[test]
fn padding_scrolls_with_the_content_and_the_border_stays_put() {
    fn padded(b: &mut Builder<'_, '_, App>, _: &App) {
        b.scroll(
            "list",
            tw().w_px(200.0)
                .h_px(100.0)
                .p(2.5)
                .border(2.0)
                .border_color(Color32::RED)
                .focusable_none(),
        )
        .children(|s| {
            for i in 0..10u32 {
                s.div_with_key(i, tw().h_px(ROW), |_| {});
            }
        });
    }
    let mut d = support::driver(SIZE, base(), App::default(), padded).build();
    d.frames(1);
    let (list, content, first) = (
        d.rect(Target::suffix(LIST)),
        support::extent(&d, LIST),
        d.rect(Target::suffix(&row_path(0))),
    );
    assert_eq!(content.min, list.min + vec2(2.0, 2.0), "inside the border");
    assert_eq!(
        first.min,
        content.min + vec2(10.0, 10.0),
        "inside the padding"
    );
    assert_eq!(
        content.height(),
        10.0 * ROW + 20.0,
        "the padding is part of the content"
    );
    assert_eq!(content.width(), 196.0, "the viewport is inside the border");
}

#[test]
fn the_bar_appearing_does_not_change_the_content_width() {
    let mut d = harness(10);
    let first = d.rect(Target::suffix(CONTENT)).width();
    let at = inside(&d);
    d.carry_to(at).frames(7);
    assert_eq!(d.rect(Target::suffix(CONTENT)).width(), first);
    assert_eq!(d.rect(Target::suffix(&row_path(0))).width(), first);
}

#[test]
fn nodes_outside_the_viewport_are_not_drawn_and_their_closures_do_not_run() {
    let mut d = painted(10);
    assert!(
        d.rect(Target::suffix(&row_path(8))).min.y > d.rect(Target::suffix(LIST)).max.y,
        "precondition: row 8 is far below the viewport"
    );
    assert_eq!(
        drawn(&mut d),
        vec![0, 1, 2, 3],
        "only the rows that reach it"
    );
    let fills: Vec<Color32> = support::shapes(&d)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(rect) => Some(rect.fill),
            _ => None,
        })
        .collect();
    assert!(fills.contains(&color(0)));
    assert!(
        !fills.contains(&color(8)),
        "and nothing of row 8 is painted"
    );
}

#[test]
fn scrolling_changes_which_nodes_are_drawn() {
    let mut d = painted(10);
    scroll_down(&mut d, 60.0);
    assert_eq!(offset(&d), vec2(0.0, 60.0), "precondition: it scrolled");
    let rows = drawn(&mut d);
    assert!(!rows.contains(&0), "row 0 is gone: {rows:?}");
    assert!(
        rows.starts_with(&[1, 2]) || rows.starts_with(&[2]),
        "{rows:?}"
    );
    for row in 2..=5 {
        assert!(rows.contains(&row), "row {row} is in view: {rows:?}");
    }
    assert!(!rows.contains(&7), "row 7 is not: {rows:?}");
}

#[test]
fn the_node_with_the_keyboard_focus_is_drawn_while_scrolled_out() {
    let mut d = harness(10);
    let id = support::id_of(&d, &row_path(0));
    support::drive_past_bar(&mut d);
    d.press(egui::Key::Tab);
    d.press(egui::Key::Tab).frames(1);
    assert!(
        d.ctx().memory(|memory| memory.has_focus(id)),
        "precondition: row 0 has the focus"
    );
    scroll_down(&mut d, 200.0);
    assert!(
        d.rect(Target::suffix(&row_path(0))).max.y < d.rect(Target::suffix(LIST)).min.y,
        "precondition: row 0 is scrolled out"
    );
    let fills = |d: &H| -> Vec<Color32> {
        support::shapes(d)
            .into_iter()
            .filter_map(|shape| match shape {
                Shape::Rect(rect) => Some(rect.fill),
                _ => None,
            })
            .collect()
    };
    d.frames(2);
    let fills = fills(&d);
    assert!(
        fills.contains(&color(0)),
        "the focused row is still painted"
    );
    assert!(
        !fills.contains(&color(1)),
        "while an unfocused row that is scrolled out is not"
    );
}

#[test]
fn the_offset_is_clamped_to_the_content() {
    let mut d = harness(10);
    scroll_down(&mut d, 5000.0);
    assert_eq!(offset(&d).y, 10.0 * ROW - VIEWPORT_HEIGHT);
    assert_eq!(
        d.rect(Target::suffix(&row_path(9))).max.y,
        d.rect(Target::suffix(LIST)).max.y,
        "the last row ends at the bottom"
    );
}

#[test]
fn the_offset_follows_a_shrinking_content_in_the_same_frame() {
    let mut d = harness(20);
    scroll_down(&mut d, 5000.0);
    assert_eq!(offset(&d).y, 20.0 * ROW - VIEWPORT_HEIGHT, "precondition");
    d.app_mut().rows = 5;
    d.frames(1);
    assert_eq!(offset(&d).y, 5.0 * ROW - VIEWPORT_HEIGHT);
    assert_eq!(
        d.rect(Target::suffix(&row_path(4))).max.y,
        d.rect(Target::suffix(LIST)).max.y
    );
}

#[test]
fn egui_keeps_the_scroll_state_through_rebuilds_and_absence() {
    let mut d = harness(10);
    scroll_down(&mut d, 80.0);
    let scrolled = offset(&d);
    assert_ne!(scrolled, Vec2::ZERO, "precondition");
    d.frames(3);
    assert_eq!(
        offset(&d),
        scrolled,
        "frames rebuild the tree and keep the offset"
    );
    d.app_mut().present = false;
    d.frames(2);
    d.app_mut().present = true;
    d.frames(1);
    assert_eq!(
        offset(&d),
        scrolled,
        "also for a container that was gone for a while"
    );
}

#[test]
fn scrolled_out_nodes_take_no_clicks() {
    let mut d = harness(10);
    scroll_down(&mut d, 60.0);
    let (list, row1, header) = (
        d.rect(Target::suffix(LIST)),
        d.rect(Target::suffix(&row_path(1))),
        d.rect(Target::suffix("/\"header\"")),
    );
    assert!(
        row1.max.y <= list.min.y,
        "precondition: row 1 is above the viewport"
    );
    assert!(
        header.contains(row1.center()),
        "precondition: row 1's layout rect is over the header"
    );
    press_and_release(&mut d, row1.center());
    d.frames(2);
    assert_eq!(d.app().header_clicks, 1, "the header gets the click");
    assert!(d.app().clicked.is_empty(), "the clipped row does not");
}

#[test]
fn a_half_clipped_node_takes_clicks_only_on_its_visible_part() {
    let mut d = harness(10);
    scroll_down(&mut d, 15.0);
    let (list, row0) = (
        d.rect(Target::suffix(LIST)),
        d.rect(Target::suffix(&row_path(0))),
    );
    assert!(
        row0.min.y < list.min.y && row0.max.y > list.min.y,
        "precondition: row 0 is cut by the top of the viewport"
    );
    press_and_release(&mut d, Pos2::new(row0.center().x, list.min.y + 3.0));
    d.frames(2);
    assert_eq!(d.app().clicked, vec![0], "its visible part takes the click");
    press_and_release(&mut d, Pos2::new(row0.center().x, list.min.y - 3.0));
    d.frames(2);
    assert_eq!(d.app().clicked, vec![0], "its clipped part does not");
    assert_eq!(d.app().header_clicks, 1, "the header does");
}

#[test]
fn the_wheel_scrolls_while_another_widget_is_dragged() {
    let mut d = harness_with(App {
        kind: Rows::Sources,
        ..App::default()
    });
    lift_row(&mut d, 1);
    let at = d
        .ctx()
        .input(|i| i.pointer.interact_pos())
        .expect("the pointer is down");
    assert!(
        viewport(&d).rect.contains(at),
        "precondition: the pointer is over the viewport"
    );
    d.event(wheel_event(vec2(0.0, -50.0))).frames(SMOOTHING - 1);
    assert!(offset(&d).y > 20.0, "the wheel scrolled: {:?}", offset(&d));
    assert!(d.shell().drag_pointer().is_some(), "and the drag goes on");
}

#[test]
fn scrolling_alone_starts_no_slide_and_the_timeline_is_continuous() {
    let mut d = harness_with(App {
        kind: Rows::Animated,
        rows: 20,
        ..App::default()
    });
    record(d.ctx());
    d.frames(2);
    let at = inside(&d);
    d.carry_to(at);
    for delta in [-40.0, -40.0, 30.0, -90.0, 25.0] {
        d.event(wheel_event(vec2(0.0, delta))).frames(7);
    }
    d.frames(30);
    assert!(offset(&d).y > 0.0, "precondition: it scrolled");
    Timeline::recorded(d.ctx()).assert_continuous();
    let mut checked = 0;
    for i in 0..20 {
        if let Some(node) = support::last_drawn(d.ctx(), &row_path(i)) {
            checked += 1;
            assert!(
                node.slide.is_none_or(|slide| slide.offset == Vec2::ZERO),
                "row {i} slid"
            );
            assert_eq!(
                node.painted_rect, node.layout_rect,
                "row {i} is painted where it is laid out"
            );
        }
    }
    assert!(checked >= 3, "precondition: rows were checked: {checked}");
}

#[test]
fn rows_that_move_inside_a_scrolled_container_still_slide() {
    let mut d = harness_with(App {
        kind: Rows::Animated,
        rows: 20,
        ..App::default()
    });
    record(d.ctx());
    scroll_down(&mut d, 60.0);
    d.frames(20);
    let row = |d: &H| support::last_drawn(d.ctx(), &row_path(4)).expect("row 4 is in view");
    let rest = row(&d);
    assert_eq!(rest.painted_rect, rest.layout_rect, "precondition: at rest");
    d.app_mut().lead = 30.0;
    d.frames(1);
    let moved = row(&d);
    assert_eq!(
        moved.layout_rect.min.y,
        rest.layout_rect.min.y + 30.0,
        "layout moved at once"
    );
    assert!(
        (moved.painted_rect.min.y - rest.layout_rect.min.y).abs() < 10.0,
        "and the row is still painted near where it was: {:?} vs {:?}",
        moved.painted_rect,
        moved.layout_rect
    );
    d.frames(30);
    let settled = row(&d);
    assert_eq!(settled.painted_rect, settled.layout_rect, "it arrives");
    Timeline::recorded(d.ctx()).assert_continuous();
}

#[test]
fn scroll_by_moves_the_viewport_and_stays_within_the_content() {
    let mut d = harness(10);
    let id = list_id(&d);
    d.shell().scroll_by(id, vec2(0.0, 40.0));
    d.frames(1);
    assert_eq!(offset(&d), vec2(0.0, 40.0));
    d.shell().scroll_by(id, vec2(0.0, -100.0));
    d.frames(1);
    assert_eq!(offset(&d), Vec2::ZERO, "not above the start");
    d.shell().scroll_by(id, vec2(0.0, 1e6));
    d.frames(1);
    assert_eq!(
        offset(&d).y,
        10.0 * ROW - VIEWPORT_HEIGHT,
        "not past the end"
    );
}

#[test]
fn the_content_origin_and_viewport_are_readable() {
    let mut d = harness(10);
    d.shell().scroll_by(list_id(&d), vec2(0.0, 45.0));
    d.frames(1);
    let v = viewport(&d);
    let list = d.rect(Target::suffix(LIST));
    assert_eq!(v.rect, list);
    assert_eq!(v.content.min, d.rect(Target::suffix(CONTENT)).min);
    assert_eq!(
        v.content.size(),
        vec2(200.0, 10.0 * ROW),
        "the content is what the container scrolls over"
    );
    assert_eq!(v.content.min, v.rect.min - vec2(0.0, 45.0));
    let row3 = d.rect(Target::suffix(&row_path(3)));
    assert_eq!(
        v.to_content(row3),
        Rect::from_min_size(Pos2::new(0.0, 3.0 * ROW), vec2(200.0, ROW))
    );
    assert_eq!(v.to_screen(v.to_content(row3)), row3);
}

#[test]
fn scroll_to_rect_aligns_a_rect_in_content_coordinates() {
    let mut d = harness(10);
    let id = list_id(&d);
    let row = Rect::from_min_size(Pos2::new(0.0, 6.0 * ROW), vec2(200.0, ROW));
    d.shell().scroll_to_rect(id, row, Some(Align::Start));
    d.frames(1);
    assert_eq!(
        d.rect(Target::suffix(&row_path(6))).min.y,
        d.rect(Target::suffix(LIST)).min.y,
        "its top at the top"
    );
    d.shell().scroll_to_rect(id, row, Some(Align::End));
    d.frames(1);
    assert_eq!(
        d.rect(Target::suffix(&row_path(6))).max.y,
        d.rect(Target::suffix(LIST)).max.y,
        "its bottom at the bottom"
    );
    d.shell().scroll_to_rect(id, row, Some(Align::Center));
    d.frames(1);
    assert!(
        (d.rect(Target::suffix(&row_path(6))).center().y - d.rect(Target::suffix(LIST)).center().y)
            .abs()
            < 0.5,
        "its centre in the middle"
    );
}

#[test]
fn scroll_to_rect_without_alignment_moves_the_least() {
    let mut d = harness(10);
    let id = list_id(&d);
    let row = |n: u32| Rect::from_min_size(Pos2::new(0.0, n as f32 * ROW), vec2(200.0, ROW));
    d.shell().scroll_to_rect(id, row(2), None);
    d.frames(1);
    assert_eq!(offset(&d), Vec2::ZERO, "a rect in view does not move it");
    d.shell().scroll_to_rect(id, row(6), None);
    d.frames(1);
    assert_eq!(
        d.rect(Target::suffix(&row_path(6))).max.y,
        d.rect(Target::suffix(LIST)).max.y,
        "below: its bottom shows"
    );
    d.shell().scroll_to_rect(id, row(0), None);
    d.frames(1);
    assert_eq!(offset(&d), Vec2::ZERO, "above: its top shows");
}

#[test]
fn scroll_into_view_shows_a_node_the_same_frame_adds() {
    let mut d = harness(10);
    d.app_mut().rows = 30;
    d.app_mut().reveal = Some(29);
    d.frames(1);
    assert_eq!(
        d.rect(Target::suffix(&row_path(29))).max.y,
        d.rect(Target::suffix(LIST)).max.y,
        "row 29 is in view in the frame that built it"
    );
}

#[test]
fn a_drag_near_the_edge_scrolls_the_container_by_itself() {
    let mut d = harness_with(App {
        kind: Rows::Sources,
        rows: 20,
        ..App::default()
    });
    lift_row(&mut d, 1);
    let list = d.rect(Target::suffix(LIST));
    d.carry_to(Pos2::new(list.center().x, list.max.y - 3.0))
        .frames(19);
    assert!(offset(&d).y > 30.0, "scrolled down: {:?}", offset(&d));
    d.carry_to(Pos2::new(list.center().x, list.min.y + 3.0))
        .frames(59);
    assert!(offset(&d).y < 5.0, "and back up: {:?}", offset(&d));
    assert!(d.shell().drag_pointer().is_some(), "the drag is still live");
}

#[test]
fn the_drag_scrolls_at_the_speed_of_the_edge_scroll_and_requests_frames() {
    let mut d = harness_with(App {
        kind: Rows::Sources,
        rows: 40,
        ..App::default()
    });
    lift_row(&mut d, 1);
    let list = d.rect(Target::suffix(LIST));
    d.carry_to(Pos2::new(list.center().x, list.max.y)).frames(1);
    let before = offset(&d).y;
    let steps = 12;
    d.frames(steps);
    let travelled = offset(&d).y - before;
    let expected = 600.0 * steps as f32 * STEP_DT;
    assert!(
        (travelled - expected).abs() < expected * 0.35,
        "about 600 points per second at the edge: {travelled} vs {expected}"
    );
    assert!(
        d.ctx().requested_repaint_last_pass(),
        "a frame is requested while it scrolls"
    );
}

#[test]
fn the_edge_scroll_can_be_changed_or_turned_off() {
    let held_near_the_bottom = |edge: Edge| {
        let mut d = harness_with(App {
            kind: Rows::Sources,
            rows: 400,
            edge,
            ..App::default()
        });
        lift_row(&mut d, 1);
        let list = d.rect(Target::suffix(LIST));
        d.carry_to(Pos2::new(list.center().x, list.max.y - 2.0))
            .frames(29);
        offset(&d).y
    };
    let default = held_near_the_bottom(Edge::Default);
    assert!(
        default > 50.0,
        "precondition: the default scrolls: {default}"
    );
    assert_eq!(held_near_the_bottom(Edge::Off), 0.0, "off does not");
    let faster = held_near_the_bottom(Edge::Custom(EdgeScroll {
        band: EdgeBand::new(48.0),
        speed: ScrollSpeed::new(1800.0),
    }));
    assert!(
        faster > default * 2.0,
        "faster scrolls farther: {faster} vs {default}"
    );
    let narrow = held_near_the_bottom(Edge::Custom(EdgeScroll {
        band: EdgeBand::new(1.0),
        speed: ScrollSpeed::new(600.0),
    }));
    assert_eq!(narrow, 0.0, "a band of a point does not reach the pointer");
}

#[test]
fn without_a_drag_the_edge_does_not_scroll() {
    let mut d = harness(40);
    let list = d.rect(Target::suffix(LIST));
    d.carry_to(Pos2::new(list.center().x, list.max.y - 2.0))
        .frames(29);
    assert_eq!(offset(&d), Vec2::ZERO);
}

mod nested {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Inner {
        Vertical,
        Horizontal,
    }

    struct Page {
        inner: Inner,
        tab_stops: TabStops,
        /// The heights of the outer and the inner container.
        heights: (f32, f32),
    }

    /// Whether the containers are Tab stops.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum TabStops {
        Yes,
        No,
    }

    const OUTER: &str = "/\"outer\"";
    const INNER: &str = "/\"outer\"/\"inner\"";

    /// ```html
    /// <div class="h-[160px] w-[200px] overflow-y-auto">
    ///   <div class="h-[40px]"/>
    ///   <div class="h-[80px] w-[160px] overflow-…"> 20 boxes of 80 by 30 </div>
    ///   <div class="h-[400px]"/>
    /// </div>
    /// ```
    fn page_view(b: &mut Builder<'_, '_, Page>, page: &Page) {
        let inner = page.inner;
        let frame = |tw: eggshell_ui::Tw| match page.tab_stops {
            TabStops::Yes => tw,
            TabStops::No => tw.focusable_none(),
        };
        b.scroll("outer", frame(tw().w_px(200.0).h_px(page.heights.0)))
            .children(|s| {
                s.div(tw().h_px(40.0), |_| {});
                let list = s.scroll("inner", frame(tw().w_px(160.0).h_px(page.heights.1)));
                let list = match inner {
                    Inner::Vertical => list,
                    Inner::Horizontal => list.axis(Axis::X),
                };
                list.children(|s| {
                    let strip = match inner {
                        Inner::Vertical => tw().flex().flex_col(),
                        Inner::Horizontal => tw().flex(),
                    };
                    s.div(strip, |s| {
                        for i in 0..20u32 {
                            s.div_with_key(i, tw().w_px(80.0).h_px(30.0).shrink_0(), |_| {});
                        }
                    });
                });
                s.div(tw().h_px(400.0), |_| {});
            });
    }

    type P = Driver<Page>;

    fn harness(inner: Inner) -> P {
        harness_with(inner, TabStops::No, (160.0, 80.0))
    }

    fn harness_with(inner: Inner, tab_stops: TabStops, heights: (f32, f32)) -> P {
        let page = Page {
            inner,
            tab_stops,
            heights,
        };
        let mut d = support::driver(SIZE, base(), page, page_view).build();
        record(d.ctx());
        d.frames(2);
        d
    }

    fn offset_of(d: &P, path: &str) -> Vec2 {
        let id = support::id_of(d, path);
        d.shell().viewport(id).expect("laid out").offset()
    }

    /// Turns the wheel over the inner container's centre, which may have
    /// scrolled past the window's edge, where the driver's pointer actions do
    /// not go.
    fn wheel_over_inner(d: &mut P, delta: Vec2) {
        let at = d.rect(Target::suffix(INNER)).center();
        d.harness_mut().hover_at(at);
        d.frames(1);
        d.event(wheel_event(delta)).frames(SMOOTHING - 1);
    }

    #[test]
    fn the_inner_container_is_laid_out_inside_the_outer_content() {
        let d = harness(Inner::Vertical);
        let (outer, inner) = (d.rect(Target::suffix(OUTER)), d.rect(Target::suffix(INNER)));
        assert_eq!(inner.min, outer.min + vec2(0.0, 40.0));
        assert_eq!(support::extent(&d, INNER).height(), 20.0 * 30.0);
        assert_eq!(support::extent(&d, OUTER).height(), 40.0 + 80.0 + 400.0);
    }

    #[test]
    fn on_the_same_axis_the_inner_scrolls_first_then_the_outer_takes_over() {
        let mut d = harness(Inner::Vertical);
        wheel_over_inner(&mut d, vec2(0.0, -40.0));
        assert_eq!(offset_of(&d, INNER).y, 40.0, "the inner moved");
        assert_eq!(offset_of(&d, OUTER), Vec2::ZERO, "and the outer did not");
        for _ in 0..8 {
            wheel_over_inner(&mut d, vec2(0.0, -200.0));
        }
        assert_eq!(
            offset_of(&d, INNER).y,
            20.0 * 30.0 - 80.0,
            "the inner reached its end"
        );
        assert!(
            offset_of(&d, OUTER).y > 0.0,
            "and the outer scrolled on from there"
        );
    }

    #[test]
    fn a_horizontal_inner_container_takes_horizontal_gestures_and_leaves_vertical_ones() {
        let mut d = harness(Inner::Horizontal);
        wheel_over_inner(&mut d, vec2(-40.0, 0.0));
        assert_eq!(offset_of(&d, INNER).x, 40.0, "the carousel moved sideways");
        assert_eq!(offset_of(&d, OUTER), Vec2::ZERO, "the page did not");
        wheel_over_inner(&mut d, vec2(0.0, -40.0));
        assert_eq!(
            offset_of(&d, INNER).y,
            0.0,
            "a vertical gesture does not move the carousel"
        );
        assert_eq!(offset_of(&d, OUTER).y, 40.0, "it moves the page");
    }

    #[test]
    fn a_drag_scrolls_the_innermost_container_that_can_move() {
        let mut d = harness(Inner::Vertical);
        let inner = d.rect(Target::suffix(INNER));
        d.harness_mut()
            .hover_at(Pos2::new(inner.center().x, inner.max.y - 2.0));
        d.hover_files(&["a.png".into()]).frames(9);
        assert!(
            offset_of(&d, INNER).y > 20.0,
            "the inner scrolled: {:?}",
            offset_of(&d, INNER)
        );
        assert_eq!(offset_of(&d, OUTER), Vec2::ZERO, "the outer did not");
    }

    #[test]
    fn a_drag_at_the_end_of_the_inner_container_scrolls_the_outer_one() {
        let mut d = harness(Inner::Vertical);
        d.shell()
            .scroll_by(support::id_of(&d, INNER), vec2(0.0, 1e6));
        d.frames(1);
        assert_eq!(
            offset_of(&d, INNER).y,
            20.0 * 30.0 - 80.0,
            "precondition: at its end"
        );
        let inner = d.rect(Target::suffix(INNER));
        d.harness_mut()
            .hover_at(Pos2::new(inner.center().x, inner.max.y - 2.0));
        d.hover_files(&["a.png".into()]).frames(19);
        assert!(offset_of(&d, OUTER).y > 10.0, "the outer took over");
    }

    fn exact_end(inner: Inner, tab_stops: TabStops, request: impl Fn(&mut P)) {
        let mut d = harness_with(inner, tab_stops, (100.0, 60.0));
        let view = d
            .shell()
            .viewport(support::id_of(&d, INNER))
            .expect("laid out");
        let along = |v: Vec2| if inner == Inner::Vertical { v.y } else { v.x };
        let max = along(view.content.size() - view.rect.size());
        assert!(max > 0.0, "precondition: the inner container scrolls");
        request(&mut d);
        for frame in 0..11 {
            let view = d
                .shell()
                .viewport(support::id_of(&d, INNER))
                .expect("laid out");
            assert_eq!(
                along(view.offset()),
                max,
                "{inner:?} {tab_stops:?}: frame {frame} after the request"
            );
            let last = d.rect(Target::suffix(&format!("{INNER}/19")));
            match inner {
                Inner::Vertical => assert_eq!(last.max.y, view.rect.max.y, "frame {frame}"),
                Inner::Horizontal => assert_eq!(last.max.x, view.rect.max.x, "frame {frame}"),
            }
            d.frames(1);
        }
        Timeline::recorded(d.ctx()).assert_continuous();
    }

    #[test]
    fn scroll_by_reaches_the_end_of_a_nested_container_exactly_and_stays() {
        for inner in [Inner::Vertical, Inner::Horizontal] {
            for tab_stops in [TabStops::No, TabStops::Yes] {
                exact_end(inner, tab_stops, |d| {
                    d.shell()
                        .scroll_by(support::id_of(d, INNER), vec2(5000.0, 5000.0));
                    d.frames(1);
                });
            }
        }
    }

    fn short_top_level(b: &mut Builder<'_, '_, Page>, _: &Page) {
        b.scroll("outer", tw().w_px(200.0).h_px(50.0).focusable_none())
            .children(|s| {
                for i in 0..20u32 {
                    s.div_with_key(i, tw().h_px(30.0).shrink_0(), |_| {});
                }
            });
    }

    #[test]
    fn a_top_level_container_shorter_than_a_minimum_scrolled_height_also_ends_exactly() {
        let page = Page {
            inner: Inner::Vertical,
            tab_stops: TabStops::No,
            heights: (50.0, 0.0),
        };
        let mut d = support::driver(SIZE, base(), page, short_top_level).build();
        d.frames(2);
        let outer = support::id_of(&d, OUTER);
        d.shell().scroll_by(outer, vec2(0.0, 1000.0));
        for frame in 0..11 {
            d.frames(1);
            let view = d.shell().viewport(outer).expect("laid out");
            assert_eq!(view.offset().y, 600.0 - 50.0, "frame {frame}");
        }
    }

    #[test]
    fn the_end_key_reaches_the_end_of_a_nested_container_exactly_and_stays() {
        for inner in [Inner::Vertical, Inner::Horizontal] {
            for tab_stops in [TabStops::No, TabStops::Yes] {
                exact_end(inner, tab_stops, |d| {
                    let at = d.rect(Target::suffix(INNER)).center();
                    press_and_release(d, at);
                    d.frames(2);
                    d.press(egui::Key::End);
                });
            }
        }
    }

    #[test]
    fn scroll_into_view_crosses_every_ancestor() {
        let mut d = harness(Inner::Vertical);
        let row = support::id_of(&d, &format!("{INNER}/15"));
        d.shell().scroll_into_view(row, Some(Align::Start));
        d.frames(1);
        let (row, inner, outer) = (
            d.rect(Target::suffix(&format!("{INNER}/15"))),
            d.rect(Target::suffix(INNER)),
            d.rect(Target::suffix(OUTER)),
        );
        assert_eq!(
            row.min.y, inner.min.y,
            "shown at the top of the inner container"
        );
        assert_eq!(
            inner.min.y, outer.min.y,
            "whose top is shown at the top of the outer one"
        );
    }
}

mod bars {
    use super::*;
    use eggshell_ui::contract::ScrollLook;

    fn bar_shapes(d: &H, color: Option<Color32>) -> usize {
        let list = d.rect(Target::suffix(LIST));
        support::shapes(d)
            .into_iter()
            .filter(|shape| match shape {
                Shape::Rect(r) => {
                    r.rect.min.x >= list.max.x - BAR - 0.5
                        && r.rect.max.x <= list.max.x + 0.5
                        && r.rect.height() < list.height()
                        && color.map_or(r.fill != Color32::TRANSPARENT, |c| r.fill == c)
                        && !(0..10).any(|i| r.fill == color_of_row(i))
                }
                _ => false,
            })
            .count()
    }

    fn color_of_row(i: u32) -> Color32 {
        color(i)
    }

    fn thumb(d: &H) -> Color32 {
        d.shell().look().tokens.border
    }

    #[test]
    fn no_room_is_taken_for_the_bar_on_the_first_frame_whether_or_not_the_content_overflows() {
        for rows in [2, 10] {
            let d = harness(rows);
            assert_eq!(
                d.rect(Target::suffix(CONTENT)).width(),
                200.0,
                "{rows} rows"
            );
            assert_eq!(
                d.rect(Target::suffix(&row_path(0))).width(),
                200.0,
                "{rows} rows"
            );
            assert_eq!(
                d.rect(Target::suffix(LIST)).width(),
                200.0,
                "the container is as asked"
            );
            assert_eq!(viewport(&d).rect.width(), 200.0);
        }
        assert!(
            support::extent(&harness(10), LIST).height() > VIEWPORT_HEIGHT,
            "precondition: ten rows overflow"
        );
    }

    #[test]
    fn the_bar_is_drawn_only_when_the_content_overflows_and_appears_with_no_layout_change() {
        let mut d = harness(2);
        d.frames(5);
        assert!(
            support::extent(&d, LIST).height() <= VIEWPORT_HEIGHT,
            "precondition: it fits"
        );
        assert_eq!(bar_shapes(&d, Some(thumb(&d))), 0, "no bar when it fits");
        let before = (
            d.rect(Target::suffix(CONTENT)).width(),
            d.rect(Target::suffix(&row_path(0))),
        );
        d.app_mut().rows = 10;
        d.frames(8);
        assert!(
            support::extent(&d, LIST).height() > VIEWPORT_HEIGHT,
            "precondition: it overflows"
        );
        assert!(
            bar_shapes(&d, Some(thumb(&d))) > 0,
            "the thumb is drawn: {:?}",
            thumb(&d)
        );
        assert_eq!(
            (
                d.rect(Target::suffix(CONTENT)).width(),
                d.rect(Target::suffix(&row_path(0)))
            ),
            before,
            "nothing moved"
        );
    }

    #[test]
    fn a_horizontal_container_takes_no_room_from_the_height() {
        let d = harness_with(App {
            axis: Axis::X,
            ..App::default()
        });
        assert_eq!(support::extent(&d, LIST).height(), VIEWPORT_HEIGHT);
        assert_eq!(support::extent(&d, LIST).width(), 10.0 * 80.0);
    }

    #[test]
    fn the_timeline_is_continuous_while_scrolling() {
        let mut d = harness_with(App {
            kind: Rows::Animated,
            rows: 20,
            ..App::default()
        });
        record(d.ctx());
        d.frames(2);
        let at = inside(&d);
        d.carry_to(at);
        for delta in [-40.0, -90.0, 30.0, -25.0] {
            d.event(wheel_event(vec2(0.0, delta))).frames(7);
        }
        d.frames(30);
        assert!(offset(&d).y > 0.0, "precondition: it scrolled");
        Timeline::recorded(d.ctx()).assert_continuous();
    }

    #[test]
    fn a_container_look_changes_the_bar_and_the_thumb() {
        let own = |d: &H| {
            let mut look = d.shell().look().scroll;
            look.width = eggshell_ui::contract::Points::new(16.0);
            look.thumb = Color32::from_rgb(200, 30, 30);
            look
        };
        fn own_bars(b: &mut Builder<'_, '_, App>, app: &App) {
            let list = b.scroll("list", tw().w_px(200.0).h_px(100.0).focusable_none());
            let list = match app.look {
                Some(look) => list.scrollbar_look(look),
                None => list,
            };
            list.children(|s| {
                for i in 0..10u32 {
                    s.div_with_key(i, tw().h_px(ROW).w_full(), |_| {});
                }
            });
        }
        let mut d = support::driver(SIZE, base(), App::default(), own_bars).build();
        d.frames(1);
        let look: ScrollLook = own(&d);
        d.app_mut().look = Some(look);
        d.frames(8);
        assert_eq!(
            d.rect(Target::suffix(CONTENT)).width(),
            200.0,
            "the bar takes no room"
        );
        assert!(
            bar_shapes_with(&d, 16.0, Color32::from_rgb(200, 30, 30)) > 0,
            "the thumb has the look's colour"
        );
    }

    /// A track shorter than the look's shortest thumb: the thumb is the
    /// track, and a press on the bar scrolls instead of panicking in egui's
    /// clamp, which a window shrunk under a scroll container reached (#243).
    #[test]
    fn a_press_on_a_track_shorter_than_the_shortest_thumb_scrolls() {
        fn own_bars(b: &mut Builder<'_, '_, App>, app: &App) {
            let list = b.scroll("list", tw().w_px(200.0).h_px(100.0).focusable_none());
            let list = match app.look {
                Some(look) => list.scrollbar_look(look),
                None => list,
            };
            list.children(|s| {
                for i in 0..40u32 {
                    s.div_with_key(i, tw().h_px(ROW).w_full(), |_| {});
                }
            });
        }
        let mut d = support::driver(SIZE, base(), App::default(), own_bars).build();
        d.frames(1);
        let mut look = d.shell().look().scroll;
        look.min_thumb_length = eggshell_ui::contract::Points::new(150.0);
        d.app_mut().look = Some(look);
        d.frames(4);
        let list = d.rect(Target::suffix(LIST));
        assert!(
            list.height() < f32::from(look.min_thumb_length),
            "precondition: the track is shorter than the shortest thumb"
        );
        let bar = list.max.x - f32::from(look.width) / 2.0;
        press_and_release(&mut d, Pos2::new(bar, list.max.y - 2.0));
        d.frames(4);
        let bottom = offset(&d).y;
        press_and_release(&mut d, Pos2::new(bar, list.min.y + 2.0));
        d.frames(4);
        let top = offset(&d).y;
        assert!(
            bottom > 0.0,
            "a press near the bottom scrolls down: {bottom}"
        );
        assert!(
            top < bottom,
            "a press near the top scrolls up: {top} after {bottom}"
        );
    }

    fn bar_shapes_with(d: &H, width: f32, color: Color32) -> usize {
        let list = d.rect(Target::suffix(LIST));
        support::shapes(d)
            .into_iter()
            .filter(|shape| {
                matches!(shape, Shape::Rect(r) if r.fill == color
                    && r.rect.min.x >= list.max.x - width - 0.5)
            })
            .count()
    }

    #[test]
    fn the_shadcn_thumb_is_the_border_token_in_both_themes() {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let d = harness(10);
            d.ctx().set_theme(theme);
            let look = d.shell().look().scroll;
            let tokens = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
                .tokens(theme);
            assert_eq!(look.thumb, tokens.border, "{theme:?}");
            assert_eq!(look.width, eggshell_ui::contract::Points::new(10.0));
            assert_eq!(look.track, Color32::TRANSPARENT);
        }
    }
}

mod clipping {
    use super::*;

    struct Grid {
        axis: Axis,
        rows: u32,
        cols: u32,
    }

    /// ```html
    /// <div class="w-[200px] h-[100px] overflow-auto"> rows x cols cells of 80 by 30 </div>
    /// ```
    fn grid(b: &mut Builder<'_, '_, Grid>, g: &Grid) {
        b.scroll("list", tw().w_px(200.0).h_px(100.0).focusable_none())
            .axis(g.axis)
            .children(|s| {
                s.div(tw().flex().flex_col(), |s| {
                    for r in 0..g.rows {
                        s.div_with_key(r, tw().flex().shrink_0(), |s| {
                            for c in 0..g.cols {
                                s.div_with_key(
                                    c,
                                    tw().w_px(80.0).h_px(ROW).shrink_0().bg(color(r + c)),
                                    |_| {},
                                );
                            }
                        });
                    }
                });
            });
    }

    type G = Driver<Grid>;

    fn harness(axis: Axis, rows: u32, cols: u32) -> G {
        let mut d = support::driver(SIZE, base(), Grid { axis, rows, cols }, grid).build();
        d.frames(6);
        d
    }

    fn viewport(d: &G) -> Rect {
        let id = support::id_of(d, LIST);
        d.shell().viewport(id).expect("laid out").rect
    }

    /// The painted cells' clips and rects against the viewport.
    fn assert_content_stays_in_the_viewport(d: &G, what: &str) {
        let (view, list) = (viewport(d), d.rect(Target::suffix(LIST)));
        assert_eq!(
            view.min, list.min,
            "precondition: the viewport starts at the corner"
        );
        let cells: Vec<_> = d
            .harness()
            .output()
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(&clipped.shape, Shape::Rect(r)
                    if (0..20).any(|i| r.fill == color(i)) && r.rect.width() == 80.0)
            })
            .collect();
        assert!(!cells.is_empty(), "{what}: precondition: cells are painted");
        for clipped in cells {
            assert!(
                view.expand(0.5).contains_rect(clipped.clip_rect),
                "{what}: a cell's clip {:?} is outside the viewport {view:?}",
                clipped.clip_rect
            );
            let Shape::Rect(cell) = &clipped.shape else {
                continue;
            };
            let shown = cell.rect.intersect(clipped.clip_rect);
            assert!(
                shown.width() <= 0.0
                    || shown.height() <= 0.0
                    || view.expand(0.5).contains_rect(shown),
                "{what}: a cell paints outside the viewport: {shown:?} vs {view:?}"
            );
        }
    }

    #[test]
    fn content_is_clipped_to_the_viewport_on_every_axis_whether_or_not_it_overflows() {
        let cases = [
            (Axis::Y, 10, 1, "Y overflowing"),
            (Axis::Y, 2, 1, "Y fitting"),
            (Axis::X, 1, 10, "X overflowing"),
            (Axis::X, 1, 2, "X fitting"),
            (Axis::Both, 10, 10, "Both overflowing"),
            (Axis::Both, 10, 2, "Both, rows overflow"),
            (Axis::Both, 2, 10, "Both, columns overflow"),
            (Axis::Both, 2, 2, "Both fitting"),
        ];
        for (axis, rows, cols, what) in cases {
            let d = harness(axis, rows, cols);
            assert_content_stays_in_the_viewport(&d, what);
        }
    }

    #[test]
    fn content_stays_in_the_viewport_on_every_axis_with_the_pointer_over() {
        for (axis, rows, cols) in [(Axis::Y, 10, 1), (Axis::X, 1, 10), (Axis::Both, 10, 10)] {
            let mut d = harness(axis, rows, cols);
            let at = d.rect(Target::suffix(LIST)).center();
            d.carry_to(at).frames(4);
            assert_content_stays_in_the_viewport(&d, &format!("{axis:?}"));
        }
    }

    #[test]
    fn scrolled_to_the_end_on_both_axes_the_last_cell_ends_at_the_viewport_corner() {
        let mut d = harness(Axis::Both, 10, 10);
        let id = support::id_of(&d, LIST);
        d.shell().scroll_by(id, vec2(1e6, 1e6));
        d.frames(6);
        let view = viewport(&d);
        let last = d.rect(Target::suffix("/\"list\"/9/9"));
        assert_eq!(
            last.max, view.max,
            "the last cell ends at the viewport's corner"
        );
        assert_content_stays_in_the_viewport(&d, "scrolled to the end");
    }
}

mod container_layout {
    use super::*;

    const WIDTH: f32 = 200.0;

    type Spec = (eggshell_ui::Tw, u32, eggshell_ui::Tw);

    fn spec_view(b: &mut Builder<'_, '_, Spec>, (classes, kids, kid): &Spec) {
        b.scroll("list", classes.clone().focusable_none())
            .children(|s| {
                for i in 0..*kids {
                    s.div_with_key(i, kid.clone(), |_| {});
                }
            });
    }

    fn laid_out(classes: eggshell_ui::Tw, kids: u32, kid: eggshell_ui::Tw) -> Driver<Spec> {
        let mut d = support::driver(SIZE, base(), (classes, kids, kid), spec_view).build();
        d.frames(1);
        d
    }

    #[test]
    fn flex_col_and_gap_on_the_container_stack_its_children_with_the_gap() {
        let d = laid_out(
            tw().w_px(WIDTH).h_px(70.0).flex().flex_col().gap(2.0),
            3,
            tw().h_px(20.0).shrink_0(),
        );
        let content = support::extent(&d, LIST);
        for i in 0..3u32 {
            let row = d.rect(Target::suffix(&row_path(i)));
            assert_eq!(row.min.y - content.min.y, 28.0 * i as f32, "row {i}");
            assert_eq!(row.width(), WIDTH, "stretched across the column");
        }
        assert_eq!(content.height(), 3.0 * 20.0 + 2.0 * 8.0);
    }

    #[test]
    fn flex_row_wrap_wraps_inside_the_viewport_width() {
        let d = laid_out(
            tw().w_px(WIDTH)
                .h_px(30.0)
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_x(3.0),
            4,
            tw().w_px(80.0).h_px(20.0).shrink_0(),
        );
        let at = |i| d.rect(Target::suffix(&row_path(i)));
        assert_eq!(
            at(1).min.x - at(0).min.x,
            92.0,
            "two fit in 200: 80 + 12 + 80"
        );
        assert_eq!(at(0).min.y, at(1).min.y, "the first two share a line");
        assert_eq!(at(2).min.x, at(0).min.x, "the third wraps");
        assert_eq!(at(2).min.y, at(0).min.y + 20.0, "to the next line");
        assert_eq!(d.rect(Target::suffix(CONTENT)).width(), WIDTH);
    }

    #[test]
    fn a_grid_template_on_the_container_carries_over() {
        let d = laid_out(
            tw().w_px(WIDTH).h_px(40.0).grid().grid_cols(2).gap(0.0),
            4,
            tw().h_px(20.0),
        );
        let at = |i| d.rect(Target::suffix(&row_path(i)));
        assert_eq!(at(0).width(), WIDTH / 2.0);
        assert_eq!(at(1).min.x, at(0).max.x, "the second column");
        assert_eq!(at(2).min.y, at(0).max.y, "the next row");
    }

    #[test]
    fn alignment_on_the_container_places_the_children() {
        let d = laid_out(
            tw().w_px(WIDTH)
                .h_px(100.0)
                .flex()
                .flex_col()
                .items_center()
                .justify_end(),
            1,
            tw().w_px(50.0).h_px(20.0).shrink_0(),
        );
        let (content, kid) = (
            d.rect(Target::suffix(CONTENT)),
            d.rect(Target::suffix(&row_path(0))),
        );
        assert_eq!(kid.center().x, content.center().x, "centred across");
        assert_eq!(content.height(), 100.0);
        assert_eq!(kid.max.y, content.max.y, "pushed to the end");
    }

    #[test]
    fn the_frame_keeps_its_border_and_background() {
        let d = laid_out(
            tw().w_px(WIDTH)
                .h_px(100.0)
                .flex()
                .flex_col()
                .gap(2.0)
                .p(2.0)
                .border(2.0)
                .border_color(Color32::RED)
                .bg(Color32::GOLD),
            3,
            tw().h_px(20.0).shrink_0(),
        );
        let (list, content) = (
            d.rect(Target::suffix(LIST)),
            d.rect(Target::suffix(CONTENT)),
        );
        assert_eq!(list.size(), vec2(WIDTH, 100.0), "the frame's size");
        assert_eq!(content.min, list.min + vec2(2.0, 2.0), "inside the border");
        assert_eq!(
            d.rect(Target::suffix(&row_path(0))).min,
            content.min + vec2(8.0, 8.0),
            "and the padding"
        );
        assert_eq!(support::fill_of(&d, LIST), Some(Color32::GOLD));
    }

    #[test]
    fn a_hidden_container_stays_hidden() {
        let d = laid_out(tw().w_px(WIDTH).h_px(100.0).hidden(), 1, tw().h_px(20.0));
        assert_eq!(d.rect(Target::suffix(LIST)).size(), Vec2::ZERO);
    }
}

fn touch(phase: egui::TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase,
        pos,
        force: None,
    }
}

fn finger(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// One frame with `events`, and the list's offset after it.
fn touch_frame(d: &mut H, events: Vec<Event>) -> f32 {
    d.harness_mut().input_mut().events.extend(events);
    d.harness_mut().step();
    offset(d).y
}

/// A list of 400 rows at a sixtieth of a second a frame, on a display of
/// `scale`, that egui knows is a touch screen: it learns that from a first
/// touch.
fn touch_screen(scale: f32) -> H {
    let mut d = support::driver(
        SIZE,
        base(),
        App {
            rows: 400,
            ..App::default()
        },
        view,
    )
    .step(Duration::from_secs_f32(1.0 / 60.0))
    .pixels_per_point(eggshell_ui::testing::PixelsPerPoint::new(scale))
    .build();
    d.frames(2);
    let tap = Pos2::new(100.0, 140.0);
    touch_frame(
        &mut d,
        vec![touch(egui::TouchPhase::Start, tap), finger(tap, true)],
    );
    touch_frame(
        &mut d,
        vec![
            touch(egui::TouchPhase::End, tap),
            finger(tap, false),
            Event::PointerGone,
        ],
    );
    touch_frame(&mut d, vec![]);
    d
}

/// A finger that goes down at `start` and, after `still` frames, moves up by
/// each of `moves` in turn, a frame each: the list's offset after each frame.
fn touch_drag(d: &mut H, start: Pos2, still: usize, moves: &[f32]) -> Vec<f32> {
    use egui::TouchPhase;
    let mut offsets = vec![touch_frame(
        d,
        vec![touch(TouchPhase::Start, start), finger(start, true)],
    )];
    for _ in 0..still {
        offsets.push(touch_frame(d, vec![]));
    }
    let mut at = start;
    for step in moves {
        at.y -= step;
        offsets.push(touch_frame(
            d,
            vec![touch(TouchPhase::Move, at), Event::PointerMoved(at)],
        ));
    }
    offsets.push(touch_frame(d, vec![]));
    offsets
}

/// iOS holds a touch's moves back until the finger is past its slop, then
/// sends the distance at once: the content takes that first movement up and
/// follows the finger from there, rather than leaping it in one frame.
#[test]
fn a_touch_drags_first_movement_is_taken_up() {
    let mut d = touch_screen(1.0);
    let offsets = touch_drag(
        &mut d,
        Pos2::new(100.0, 140.0),
        2,
        &[30.0, 10.0, 10.0, 10.0],
    );
    let steps: Vec<f32> = offsets.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        steps.iter().all(|step| step.abs() <= 10.0),
        "no frame leaps the first movement: {offsets:?}"
    );
    assert_eq!(offsets.last().copied(), Some(30.0), "{offsets:?}");
}

/// Text is drawn on whole pixels, each paragraph rounded on its own: the
/// content is laid out at a whole-pixel offset, so a scroll moves it rigidly
/// rather than each paragraph stepping at its own moment.
#[test]
fn the_content_is_laid_out_at_whole_pixels_of_scroll() {
    const SCALE: f32 = 3.0;
    let mut d = touch_screen(SCALE);
    let offsets = touch_drag(
        &mut d,
        Pos2::new(100.0, 140.0),
        0,
        &[5.0, 0.2, 0.25, 0.4, 0.7],
    );
    assert!(
        offsets.iter().any(|offset| *offset > 0.0),
        "precondition: the drag scrolls: {offsets:?}"
    );
    for offset in &offsets {
        let pixels = offset * SCALE;
        assert!(
            (pixels - pixels.round()).abs() < 1e-3,
            "every offset is a whole number of pixels: {offsets:?}"
        );
    }
}

/// When the bars show, without the rigs' pin: on hover and while the
/// container scrolls, gone 600 ms (and a fade) after.
mod reveal {
    use super::*;

    const ROWS: u32 = 10;

    /// ```html
    /// <div class="w-[200px] h-[100px] overflow-y-auto"> ten rows of 30 </div>
    /// ```
    fn rows(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.scroll("list", tw().w_px(200.0).h_px(100.0).focusable_none())
            .children(|s| {
                for i in 0..ROWS {
                    s.div_with_key(i, tw().h_px(ROW).w_full(), |_| {});
                }
            });
    }

    fn driver() -> Driver<()> {
        let mut d = Driver::builder((), rows)
            .size(SIZE)
            .step(Duration::from_millis(16))
            .build();
        d.frames(2);
        d
    }

    fn list(d: &Driver<()>) -> Rect {
        d.rect(Target::suffix(LIST))
    }

    /// The painted rects in the strip of the vertical bar: the thumb, as
    /// the rows paint nothing and the track is clear.
    fn thumbs(d: &Driver<()>) -> Vec<(Rect, Color32)> {
        let list = list(d);
        support::shapes(d)
            .into_iter()
            .filter_map(|shape| match shape {
                Shape::Rect(r)
                    if r.rect.min.x >= list.max.x - BAR - 0.5
                        && r.rect.max.x <= list.max.x + 0.5
                        && r.fill.a() > 0 =>
                {
                    Some((r.rect, r.fill))
                }
                _ => None,
            })
            .collect()
    }

    fn opaque_thumb(d: &Driver<()>) -> Rect {
        let thumb = d.shell().look().scroll.thumb;
        let found = thumbs(d);
        assert!(
            matches!(found.as_slice(), [(_, fill)] if *fill == thumb),
            "one thumb at full contrast: {found:?}"
        );
        found[0].0
    }

    fn away(d: &Driver<()>) -> Pos2 {
        let list = list(d);
        assert!(SIZE.x > list.max.x + 50.0, "precondition: room beside");
        Pos2::new(list.max.x + 40.0, list.center().y)
    }

    fn hide_after(d: &Driver<()>) -> Duration {
        match d.shell().look().scroll.reveal {
            scroll::BarReveal::Hover { hide_delay, fade } => hide_delay + fade,
            scroll::BarReveal::Always => panic!("precondition: the preset reveals on hover"),
        }
    }

    #[test]
    fn the_bar_is_hidden_until_the_pointer_is_over_the_container() {
        let mut d = driver();
        assert!(
            support::extent(&d, LIST).height() > list(&d).height(),
            "precondition: it overflows"
        );
        assert!(thumbs(&d).is_empty(), "hidden at rest");
        let centre = list(&d).center();
        d.hover(centre);
        let thumb = opaque_thumb(&d);
        assert_eq!(thumb.width(), BAR, "the full width as soon as it shows");
        assert_eq!(thumb.max.x, list(&d).max.x, "over the viewport's edge");
    }

    #[test]
    fn the_bar_stays_the_delay_after_the_pointer_leaves_then_fades_out() {
        let mut d = driver();
        let centre = list(&d).center();
        d.hover(centre);
        let away = away(&d);
        d.hover(away);
        d.advance(Duration::from_millis(400));
        opaque_thumb(&d);
        let fading = Duration::from_millis(600 + 60) - Duration::from_millis(400);
        d.advance(fading);
        let thumb = d.shell().look().scroll.thumb;
        assert!(
            thumbs(&d)
                .iter()
                .all(|(_, fill)| fill.a() > 0 && fill.a() < thumb.a()),
            "fading: {:?}",
            thumbs(&d)
        );
        d.advance(hide_after(&d));
        assert!(thumbs(&d).is_empty(), "gone: {:?}", thumbs(&d));
    }

    #[test]
    fn a_scroll_without_the_pointer_shows_the_bar_until_the_delay_after_it() {
        let mut d = driver();
        let id = support::id_of(&d, LIST);
        d.shell().scroll_by(id, vec2(0.0, 40.0));
        d.frames(1);
        let thumb = opaque_thumb(&d);
        assert!(thumb.min.y > list(&d).min.y, "it scrolled: {thumb:?}");
        d.advance(hide_after(&d));
        assert!(thumbs(&d).is_empty(), "gone: {:?}", thumbs(&d));
    }

    #[test]
    fn the_bar_does_not_grow_under_the_pointer_and_takes_its_press() {
        let mut d = driver();
        let list = list(&d);
        let on_bar = Pos2::new(list.max.x - BAR / 2.0, list.max.y - 4.0);
        d.hover(on_bar);
        assert_eq!(opaque_thumb(&d).width(), BAR, "no wider on the bar");
        press_and_release(&mut d, on_bar);
        d.frames(4);
        let id = support::id_of(&d, LIST);
        let offset = d.shell().viewport(id).expect("laid out").offset();
        assert!(offset.y > 0.0, "the press scrolled: {offset:?}");
    }
}
