//! A touch drag on a horizontal scroll container inside a vertical page goes
//! to the one the finger runs along, judged by its first movement, through
//! the pointer and touch events as eframe web sends them.

use eggshell_ui::prelude::*;
use eggshell_ui::scroll::Axis;
use eggshell_ui::{Builder, tw};
use egui::{Color32, Pos2, Rect, Vec2, vec2};
use egui_kittest::Harness;

use crate::support::{self, Rig, rect_of};
use crate::touch_scroll::{
    Press, base, finger_down, finger_down_in_two_frames, finger_move, finger_up,
};

const PAGE: Vec2 = vec2(240.0, 320.0);
const LEAD: f32 = 40.0;
const CARD: Vec2 = vec2(150.0, 110.0);
const CARDS: u32 = 6;
const START_VALUE: f64 = 50.0;

/// Whether the page's content overflows it.
#[derive(Clone, Copy, Debug)]
enum Page {
    Tall,
    /// The content fits: nothing around the strip scrolls vertically.
    Short,
}

/// Where the finger goes down: all in the strip.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    /// A card's background.
    Card,
    Button,
    Slider,
}

struct App {
    page: Page,
    value: f64,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    let tail = match app.page {
        Page::Tall => 2000.0,
        Page::Short => 40.0,
    };
    b.scroll("page", tw().w_px(PAGE.x).h_px(PAGE.y))
        .children(|s| {
            s.div(tw().flex().flex_col(), |s| {
                s.div(tw().h_px(LEAD).shrink_0(), |_| {});
                s.scroll("strip", tw().w_full().h_px(CARD.y).shrink_0())
                    .axis(Axis::X)
                    .children(|s| {
                        s.div(tw().flex(), |s| {
                            for i in 0..CARDS {
                                s.div_with_key(
                                    i,
                                    tw().flex()
                                        .flex_col()
                                        .w_px(CARD.x)
                                        .h_px(CARD.y)
                                        .shrink_0()
                                        .bg(Color32::LIGHT_GRAY),
                                    |s| {
                                        if i == 0 {
                                            s.button("button", "Button").add();
                                            s.slider("slider", app.value, 0.0..=100.0)
                                                .named("Slider")
                                                .on_change(|app: &mut App, value| {
                                                    app.value = value;
                                                });
                                        }
                                    },
                                );
                            }
                        });
                    });
                s.div_with_key("tail", tw().h_px(tail).shrink_0(), |_| {});
            });
        });
}

type H = Harness<'static, Rig<App>>;

/// Whether a tap came before, so that egui already knows the pointer is a
/// finger.
#[derive(Clone, Copy, Debug)]
enum Session {
    Warm,
    Cold(Press),
}

fn harness(page: Page) -> H {
    let mut h = support::harness_stepped(
        vec2(300.0, 400.0),
        1.0 / 120.0,
        base(),
        App {
            page,
            value: START_VALUE,
        },
        view,
    );
    h.run_steps(4);
    h
}

fn path_ending(h: &H, name: &str) -> String {
    h.state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with(name))
        .unwrap_or_else(|| panic!("no node ending {name}"))
}

/// The rect of a control, whose node may be inside its path's.
fn rect_of_control(h: &H, name: &str) -> Rect {
    let inside = format!("{name}/");
    let path = h
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with(name) || path.contains(&inside))
        .unwrap_or_else(|| panic!("no control {name}"));
    rect_of(h, &path)
}

fn rect_ending(h: &H, name: &str) -> Rect {
    rect_of(h, &path_ending(h, name))
}

fn offset(h: &H, name: &str) -> Vec2 {
    let id = support::id_of(h, &path_ending(h, name));
    support::shell(h)
        .viewport(id)
        .map_or(Vec2::splat(f32::NAN), |viewport| viewport.offset())
}

fn page(h: &H) -> f32 {
    offset(h, "\"page\"").y
}

fn strip(h: &H) -> f32 {
    offset(h, "\"strip\"").x
}

fn start_at(h: &H, start: Start) -> Pos2 {
    match start {
        Start::Card => rect_ending(h, "\"strip\"/1").center(),
        Start::Button => rect_of_control(h, "\"button\"").center(),
        Start::Slider => rect_of_control(h, "\"slider\"").center(),
    }
}

/// Where both containers were a frame after the last move, with the finger
/// still down, and long after the release.
struct Swipe {
    held: (f32, f32),
    settled: (f32, f32),
    value: f64,
}

const STEPS: u16 = 8;

/// A finger that goes down on `start` in the strip, moves by `step` a frame
/// [`STEPS`] times, and lets go.
fn swipe(page_kind: Page, start: Start, step: Vec2, session: Session) -> Swipe {
    let mut h = harness(page_kind);
    if let Session::Warm = session {
        let tap = Pos2::new(PAGE.x / 2.0, LEAD / 2.0);
        finger_down(&mut h, tap);
        finger_up(&mut h, tap);
        h.run_steps(4);
    }
    let from = start_at(&h, start);
    let strip_rect = rect_ending(&h, "\"strip\"");
    let page_rect = rect_ending(&h, "\"page\"");
    assert!(
        strip_rect.contains(from),
        "precondition: the finger goes down on the strip"
    );
    assert!(
        page_rect.contains(from),
        "precondition: and inside the page"
    );
    assert!(
        rect_ending(&h, &format!("\"strip\"/{}", CARDS - 1)).max.x > strip_rect.max.x,
        "precondition: the strip overflows sideways"
    );
    let tail = rect_ending(&h, "\"tail\"").max.y;
    match page_kind {
        Page::Tall => assert!(
            tail > page_rect.max.y,
            "precondition: the page overflows downwards"
        ),
        Page::Short => assert!(
            tail < page_rect.max.y,
            "precondition: the page's content fits"
        ),
    }
    assert_eq!(
        (page(&h), strip(&h)),
        (0.0, 0.0),
        "precondition: both at the start"
    );
    match session {
        Session::Warm | Session::Cold(Press::OneFrame) => finger_down(&mut h, from),
        Session::Cold(Press::TwoFrames) => finger_down_in_two_frames(&mut h, from),
    }
    let mut at = from;
    for _ in 0..STEPS {
        at += step;
        finger_move(&mut h, at);
    }
    h.step();
    let held = (page(&h), strip(&h));
    finger_up(&mut h, at);
    h.run_steps(120);
    Swipe {
        held,
        settled: (page(&h), strip(&h)),
        value: h.state().app.value,
    }
}

/// How far the content follows a finger that moved `step` a frame along
/// one axis: every move but the first, which is taken up.
fn followed(step: f32) -> f32 {
    step.abs() * f32::from(STEPS - 1)
}

fn assert_page_scrolls(start: Start, step: Vec2, session: Session) {
    let s = swipe(Page::Tall, start, step, session);
    let what = format!("{start:?}, {step:?}, {session:?}");
    assert!(
        (s.held.0 - followed(step.y)).abs() < 0.5,
        "{what}: the page followed the finger to {}, not {}",
        s.held.0,
        followed(step.y)
    );
    assert!(s.settled.0 >= s.held.0, "{what}: the page coasted back");
    assert_eq!(
        (s.held.1, s.settled.1),
        (0.0, 0.0),
        "{what}: the strip moved"
    );
}

fn assert_strip_scrolls(start: Start, step: Vec2, session: Session) {
    let s = swipe(Page::Tall, start, step, session);
    let what = format!("{start:?}, {step:?}, {session:?}");
    assert!(
        (s.held.1 - followed(step.x)).abs() < 0.5,
        "{what}: the strip followed the finger to {}, not {}",
        s.held.1,
        followed(step.x)
    );
    assert_eq!(
        (s.held.0, s.settled.0),
        (0.0, 0.0),
        "{what}: the page moved"
    );
}

const UP: Vec2 = vec2(0.0, -10.0);
const LEFT: Vec2 = vec2(-10.0, 0.0);

#[test]
fn a_vertical_swipe_on_a_horizontal_strip_scrolls_the_page() {
    assert_page_scrolls(Start::Card, UP, Session::Warm);
    assert_page_scrolls(Start::Button, UP, Session::Warm);
}

#[test]
fn a_horizontal_swipe_on_a_horizontal_strip_scrolls_the_strip() {
    assert_strip_scrolls(Start::Card, LEFT, Session::Warm);
    assert_strip_scrolls(Start::Button, LEFT, Session::Warm);
}

#[test]
fn a_diagonal_swipe_goes_the_way_it_runs_most() {
    assert_page_scrolls(Start::Card, vec2(-6.0, -10.0), Session::Warm);
    assert_strip_scrolls(Start::Card, vec2(-10.0, -6.0), Session::Warm);
}

#[test]
fn a_vertical_swipe_on_a_strip_with_nothing_to_scroll_vertically_moves_nothing() {
    let s = swipe(Page::Short, Start::Card, UP, Session::Warm);
    assert_eq!(s.held, (0.0, 0.0));
    assert_eq!(s.settled, (0.0, 0.0));
}

#[test]
fn a_swipe_from_a_slider_in_the_strip_moves_the_slider() {
    for session in [
        Session::Warm,
        Session::Cold(Press::OneFrame),
        Session::Cold(Press::TwoFrames),
    ] {
        let s = swipe(Page::Tall, Start::Slider, vec2(-5.0, -10.0), session);
        assert_eq!(
            (s.held, s.settled),
            ((0.0, 0.0), (0.0, 0.0)),
            "{session:?}: a container moved"
        );
        assert!(
            s.value < START_VALUE,
            "{session:?}: the slider stayed at {}",
            s.value
        );
    }
}

#[test]
fn the_first_touch_of_a_session_goes_the_way_it_runs() {
    for press in [Press::OneFrame, Press::TwoFrames] {
        for start in [Start::Card, Start::Button] {
            assert_page_scrolls(start, UP, Session::Cold(press));
            assert_strip_scrolls(start, LEFT, Session::Cold(press));
        }
    }
}
