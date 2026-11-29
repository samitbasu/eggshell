//! A touch drag on a scroll container, through the pointer and touch events
//! as eframe web sends them: how far the content moves for how far the finger
//! does, from the background and from a control, and that it coasts on.

use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, TextSpec, TextStyle, Weight, tw};
use egui::{Color32, Event, FontFamily, Pos2, TouchDeviceId, TouchId, TouchPhase, Vec2, vec2};
use egui_kittest::Harness;

use crate::support::{self, Rig, rect_of};

const VIEWPORT: Vec2 = vec2(200.0, 300.0);
const LEAD: f32 = 220.0;
const CONTENT: f32 = 2000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    Background,
    Button,
    Field,
    Slider,
}

struct App {
    start: Start,
    text: String,
    value: f64,
    clicks: u32,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.scroll("list", tw().w_px(VIEWPORT.x).h_px(VIEWPORT.y))
        .children(|s| {
            s.div(tw().flex().flex_col().items_stretch(), |s| {
                s.div(tw().h_px(LEAD).shrink_0().bg(Color32::LIGHT_GRAY), |_| {});
                match app.start {
                    Start::Background => {}
                    Start::Button => {
                        s.button("ctl", "Button")
                            .on_click(|app: &mut App| app.clicks += 1);
                    }
                    Start::Field => {
                        s.text_field("ctl", app.text.clone())
                            .named("Field")
                            .on_change(|app: &mut App, text| app.text = text);
                    }
                    Start::Slider => {
                        s.slider("ctl", app.value, 0.0..=100.0)
                            .named("Slider")
                            .on_change(|app: &mut App, value| app.value = value);
                    }
                }
                s.div(tw().h_px(CONTENT).shrink_0().bg(Color32::GRAY), |_| {});
            });
        });
}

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

type H = Harness<'static, Rig<App>>;

fn harness(start: Start) -> H {
    let mut h = support::harness_stepped(
        vec2(300.0, 400.0),
        1.0 / 120.0,
        base(),
        App {
            start,
            text: String::new(),
            value: START_VALUE,
            clicks: 0,
        },
        view,
    );
    h.run_steps(4);
    h
}

fn offset(h: &H) -> f32 {
    let id = support::id_of(h, "/\"list\"");
    support::shell(h)
        .viewport(id)
        .map_or(f32::NAN, |viewport| viewport.offset().y)
}

fn touch(phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos,
        force: None,
    }
}

fn primary(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Runs one frame with `events`, as eframe web runs one for the events of
/// a browser event. `Harness::event` would run a frame for each.
fn frame(h: &mut H, events: impl IntoIterator<Item = Event>) {
    h.input_mut().events.extend(events);
    h.step();
}

/// `touchstart`.
fn finger_down(h: &mut H, pos: Pos2) {
    frame(h, [primary(pos, true), touch(TouchPhase::Start, pos)]);
}

/// A finger going down as a phone's browser reports it: `pointerdown`, which
/// eframe runs a frame for at once, then `touchstart`, which presses again.
fn finger_down_in_two_frames(h: &mut H, pos: Pos2) {
    frame(h, [primary(pos, true)]);
    finger_down(h, pos);
}

/// `touchmove`.
fn finger_move(h: &mut H, pos: Pos2) {
    frame(h, [Event::PointerMoved(pos), touch(TouchPhase::Move, pos)]);
}

/// `touchend`.
fn finger_up(h: &mut H, pos: Pos2) {
    frame(
        h,
        [
            primary(pos, false),
            Event::PointerGone,
            touch(TouchPhase::End, pos),
        ],
    );
}

struct Drag {
    /// The offset a frame after the last move, with the finger still down.
    held: f32,
    /// The offset long after the release.
    settled: f32,
    /// The slider's value long after the release.
    value: f64,
}

/// Which way the finger moves.
#[derive(Clone, Copy, Debug)]
enum Path {
    Up,
    /// Up, and as far to the left.
    UpAndLeft,
}

impl Path {
    fn at(self, from: Pos2, travelled: f32) -> Pos2 {
        match self {
            Self::Up => Pos2::new(from.x, from.y - travelled),
            Self::UpAndLeft => Pos2::new(from.x - travelled, from.y - travelled),
        }
    }
}

const START_VALUE: f64 = 50.0;

/// How the finger goes down: in the frame of its touch, or a frame before
/// it, as a phone's browser sends it.
#[derive(Clone, Copy, Debug)]
enum Press {
    OneFrame,
    TwoFrames,
}

/// A finger that goes down at `from` and moves up by `distance` at `speed`
/// points a frame, and lets go.
fn drag(start: Start, distance: f32, speed: f32, warm: bool) -> Drag {
    drag_pressed(start, distance, speed, warm, (Press::OneFrame, Path::Up))
}

fn drag_pressed(
    start: Start,
    distance: f32,
    speed: f32,
    warm: bool,
    (press, path): (Press, Path),
) -> Drag {
    let mut h = harness(start);
    if warm {
        let tap = Pos2::new(150.0, 100.0);
        finger_down(&mut h, tap);
        finger_up(&mut h, tap);
        h.run_steps(4);
    }
    let from = match start {
        Start::Background => Pos2::new(100.0, 120.0),
        _ => rect_of_control(&h).center(),
    };
    assert_eq!(offset(&h), 0.0, "precondition: at the top");
    assert_eq!(
        h.state().app.value,
        START_VALUE,
        "precondition: the slider at its start"
    );
    assert!(
        rect_of(&h, "/\"list\"").contains(from),
        "precondition: the finger goes down on the container"
    );
    if start != Start::Background {
        assert!(
            rect_of_control(&h).contains(from),
            "precondition: the finger goes down on the {start:?}"
        );
    }
    match press {
        Press::OneFrame => finger_down(&mut h, from),
        Press::TwoFrames => finger_down_in_two_frames(&mut h, from),
    }
    let mut travelled = 0.0;
    while travelled < distance {
        travelled += speed.min(distance - travelled);
        finger_move(&mut h, path.at(from, travelled));
    }
    // The layout takes up the offset egui moved to in the frame after.
    h.step();
    let held = offset(&h);
    finger_up(&mut h, path.at(from, travelled));
    h.run_steps(120);
    Drag {
        held,
        settled: offset(&h),
        value: h.state().app.value,
    }
}

fn rect_of_control(h: &H) -> egui::Rect {
    let path = h
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with("\"ctl\"") || path.contains("\"ctl\"/"))
        .expect("the control was laid out");
    rect_of(h, &path)
}

const DISTANCES: [f32; 3] = [10.0, 50.0, 200.0];
const FLICK: f32 = 10.0;

/// The content follows the finger from its first movement on: that movement
/// is taken up, as a phone holds a touch's moves back until the finger is
/// past its slop and then sends them at once.
fn assert_follows_finger(start: Start, warm: bool) {
    assert_follows_finger_pressed(start, warm, Press::OneFrame);
}

fn assert_follows_finger_pressed(start: Start, warm: bool, press: Press) {
    for distance in DISTANCES {
        let held = drag_pressed(start, distance, FLICK, warm, (press, Path::Up)).held;
        let followed = distance - FLICK.min(distance);
        assert!(
            (held - followed).abs() < 0.5,
            "{start:?} (warm: {warm}, {press:?}): a finger that moved {distance}, its first {FLICK} taken up, moved the content {held}"
        );
    }
}

/// A drag that starts on a slider is the slider's, whichever way it goes, as
/// shadcn's `touch-none` slider takes it: the content stays where it was.
fn assert_slider_takes_drag(warm: bool, press: Press) {
    for distance in DISTANCES {
        let d = drag_pressed(
            Start::Slider,
            distance,
            FLICK,
            warm,
            (press, Path::UpAndLeft),
        );
        assert!(
            d.held == 0.0 && d.settled == 0.0,
            "Slider (warm: {warm}, {press:?}): a finger that moved {distance} up and left moved the content to {} and then {}",
            d.held,
            d.settled
        );
        assert!(
            d.value < START_VALUE,
            "Slider (warm: {warm}, {press:?}): a finger that moved {distance} up and left left the slider at {}",
            d.value
        );
    }
}

#[test]
fn a_touch_drag_from_the_background_moves_the_content_by_the_finger() {
    assert_follows_finger(Start::Background, true);
}

#[test]
fn a_touch_drag_from_a_button_moves_the_content_by_the_finger() {
    assert_follows_finger(Start::Button, true);
}

#[test]
fn a_touch_drag_from_a_text_field_moves_the_content_by_the_finger() {
    assert_follows_finger(Start::Field, true);
}

#[test]
fn letting_go_of_a_drag_coasts_on_in_its_direction() {
    let d = drag(Start::Background, 50.0, FLICK, true);
    assert!(
        d.settled > d.held + 1.0,
        "held at {}, settled at {}",
        d.held,
        d.settled
    );
}

#[test]
fn the_first_touch_of_a_session_scrolls() {
    for start in [Start::Background, Start::Button, Start::Field] {
        assert_follows_finger(start, false);
    }
    assert_slider_takes_drag(false, Press::OneFrame);
}

#[test]
fn the_first_touch_of_a_session_scrolls_when_its_press_comes_a_frame_early() {
    for start in [Start::Background, Start::Button, Start::Field] {
        assert_follows_finger_pressed(start, false, Press::TwoFrames);
    }
    assert_slider_takes_drag(false, Press::TwoFrames);
}

#[test]
fn a_tap_on_a_button_with_the_first_touch_of_a_session_clicks_it() {
    let mut h = harness(Start::Button);
    let at = rect_of_control(&h).center();
    finger_down(&mut h, at);
    finger_up(&mut h, at);
    h.run_steps(2);
    assert_eq!(h.state().app.clicks, 1);
}

#[test]
fn a_touch_drag_from_a_slider_moves_the_slider_and_not_the_content() {
    assert_slider_takes_drag(true, Press::OneFrame);
}
