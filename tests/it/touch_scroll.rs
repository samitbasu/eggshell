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
const IDLE: Color32 = Color32::from_rgb(20, 20, 20);
const PRESSED: Color32 = Color32::from_rgb(220, 20, 20);
const HOVER_RING: Color32 = Color32::from_rgb(20, 220, 20);
const LIT: Color32 = Color32::from_rgb(20, 20, 220);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    Background,
    Button,
    Field,
    Slider,
    /// A box that paints `hover:` and `active:` looks, in a `group` whose
    /// other child paints a `group_hover:` look.
    Pressable,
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
                    Start::Pressable => {
                        s.div_with_key(
                            "grp",
                            tw().flex().flex_col().items_stretch().group().sense_hover(),
                            |s| {
                                s.div_with_key(
                                    "ctl",
                                    tw().h_px(40.0)
                                        .bg(IDLE)
                                        .hover(|p| p.ring(2.0).ring_color(HOVER_RING))
                                        .active(|p| p.bg(PRESSED)),
                                    |_| {},
                                )
                                .clickable()
                                .on_click(|app: &mut App| app.clicks += 1);
                                s.div_with_key(
                                    "mark",
                                    tw().h_px(10.0).bg(IDLE).group_hover(|p| p.bg(LIT)),
                                    |_| {},
                                );
                            },
                        );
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

pub(crate) fn base() -> TextStyle {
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
pub(crate) fn frame<A>(h: &mut Harness<'static, Rig<A>>, events: impl IntoIterator<Item = Event>) {
    h.input_mut().events.extend(events);
    h.step();
}

/// `touchstart`.
pub(crate) fn finger_down<A>(h: &mut Harness<'static, Rig<A>>, pos: Pos2) {
    frame(h, [primary(pos, true), touch_event(TouchPhase::Start, pos)]);
}

/// A finger going down as a phone's browser reports it: `pointerdown`, which
/// eframe runs a frame for at once, then `touchstart`, which presses again.
pub(crate) fn finger_down_in_two_frames<A>(h: &mut Harness<'static, Rig<A>>, pos: Pos2) {
    frame(h, [primary(pos, true)]);
    finger_down(h, pos);
}

/// `touchmove`.
pub(crate) fn finger_move<A>(h: &mut Harness<'static, Rig<A>>, pos: Pos2) {
    frame(
        h,
        [Event::PointerMoved(pos), touch_event(TouchPhase::Move, pos)],
    );
}

/// `touchend`.
pub(crate) fn finger_up<A>(h: &mut Harness<'static, Rig<A>>, pos: Pos2) {
    frame(
        h,
        [
            primary(pos, false),
            Event::PointerGone,
            touch_event(TouchPhase::End, pos),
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
pub(crate) enum Press {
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

fn control_path(h: &H) -> String {
    h.state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with("\"ctl\"") || path.contains("\"ctl\"/"))
        .expect("the control was laid out")
}

fn rect_of_control(h: &H) -> egui::Rect {
    rect_of(h, &control_path(h))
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

/// The looks the pressable control and its group paint.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Looks {
    pressed: bool,
    hovered: bool,
    group_hovered: bool,
}

const AT_REST: Looks = Looks {
    pressed: false,
    hovered: false,
    group_hovered: false,
};

const HELD: Looks = Looks {
    pressed: true,
    hovered: true,
    group_hovered: true,
};

fn looks(h: &H) -> Looks {
    let mark = h
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with("\"mark\""))
        .expect("the group's mark was laid out");
    let control = rect_of_control(h);
    let ring = support::ring_at(h, control);
    Looks {
        pressed: support::try_box_at(h, control).is_some_and(|fill| fill.fill == PRESSED),
        hovered: ring.is_some_and(|ring| ring.stroke.color == HOVER_RING),
        group_hovered: support::fill_of(h, &mark) == Some(LIT),
    }
}

#[test]
fn a_held_touch_on_a_control_in_a_scroll_container_paints_it_pressed_and_hovered() {
    for warm in [false, true] {
        let mut h = harness(Start::Pressable);
        if warm {
            let tap = Pos2::new(150.0, 100.0);
            finger_down(&mut h, tap);
            finger_up(&mut h, tap);
            h.run_steps(4);
        }
        let at = rect_of_control(&h).center();
        assert_eq!(looks(&h), AT_REST, "warm: {warm}");
        finger_down(&mut h, at);
        h.run_steps(3);
        assert_eq!(looks(&h), HELD, "warm: {warm}");
        finger_up(&mut h, at);
        h.run_steps(2);
        assert_eq!(looks(&h), AT_REST, "warm: {warm}");
        assert_eq!(h.state().app.clicks, 1, "warm: {warm}");
    }
}

#[test]
fn a_touch_that_scrolls_from_a_control_drops_its_pressed_and_hovered_looks() {
    let mut h = harness(Start::Pressable);
    let at = rect_of_control(&h).center();
    finger_down(&mut h, at);
    h.run_steps(2);
    assert_eq!(looks(&h), HELD, "precondition: pressed");
    for travelled in [10.0, 20.0, 30.0] {
        finger_move(&mut h, Pos2::new(at.x, at.y - travelled));
    }
    h.step();
    assert!(offset(&h) > 0.0, "precondition: the content scrolled");
    assert_eq!(looks(&h), AT_REST);
    finger_up(&mut h, Pos2::new(at.x, at.y - 30.0));
    h.run_steps(2);
    assert_eq!(looks(&h), AT_REST);
    assert_eq!(h.state().app.clicks, 0);
}

#[test]
fn a_mouse_press_on_a_control_in_a_scroll_container_paints_it_pressed_and_hovered() {
    let mut h = harness(Start::Pressable);
    let at = rect_of_control(&h).center();
    h.input_mut().events.push(Event::PointerMoved(at));
    h.step();
    assert_eq!(
        looks(&h),
        Looks {
            pressed: false,
            ..HELD
        },
        "a mouse over the control hovers it"
    );
    frame(&mut h, [primary(at, true)]);
    h.run_steps(2);
    assert_eq!(looks(&h), HELD);
    frame(&mut h, [primary(at, false)]);
    h.run_steps(2);
    assert_eq!(
        looks(&h),
        Looks {
            pressed: false,
            ..HELD
        }
    );
    assert_eq!(h.state().app.clicks, 1);
}

#[test]
fn a_touch_drag_from_a_slider_moves_the_slider_and_not_the_content() {
    assert_slider_takes_drag(true, Press::OneFrame);
}

/// A slow drag on an iPhone at 3 pixels a point, from the touch's start, as
/// Safari sent it and eframe read it: each move's time in milliseconds and
/// its y in whole points. Safari knew the finger to a third of a point
/// (480.0, 483.3, 486.3, 489.3, 492.3…); eframe reads only whole points.
/// The finger went down at y 463 and let go at 665, 1469 ms in.
const PHONE_DRAG: [(u16, u16); 87] = [
    (30, 476),
    (47, 480),
    (64, 483),
    (81, 486),
    (97, 489),
    (114, 492),
    (130, 495),
    (147, 499),
    (164, 502),
    (181, 505),
    (197, 508),
    (214, 510),
    (231, 512),
    (247, 514),
    (264, 515),
    (281, 517),
    (297, 519),
    (314, 521),
    (330, 523),
    (347, 524),
    (364, 526),
    (381, 526),
    (398, 527),
    (414, 529),
    (431, 530),
    (447, 532),
    (464, 534),
    (481, 535),
    (498, 537),
    (515, 539),
    (531, 541),
    (548, 543),
    (565, 545),
    (581, 547),
    (598, 549),
    (614, 550),
    (631, 552),
    (648, 554),
    (665, 556),
    (681, 556),
    (698, 558),
    (715, 559),
    (732, 560),
    (748, 561),
    (765, 562),
    (781, 562),
    (798, 563),
    (815, 564),
    (832, 565),
    (848, 566),
    (865, 567),
    (881, 568),
    (899, 570),
    (915, 571),
    (932, 572),
    (948, 573),
    (965, 575),
    (982, 576),
    (998, 577),
    (1015, 579),
    (1032, 581),
    (1048, 583),
    (1065, 584),
    (1082, 585),
    (1099, 586),
    (1116, 588),
    (1132, 589),
    (1149, 590),
    (1165, 591),
    (1182, 593),
    (1199, 594),
    (1216, 597),
    (1232, 599),
    (1249, 601),
    (1266, 604),
    (1283, 606),
    (1299, 609),
    (1316, 611),
    (1332, 614),
    (1349, 616),
    (1366, 619),
    (1382, 622),
    (1399, 626),
    (1416, 632),
    (1433, 643),
    (1449, 657),
    (1466, 665),
];
const PHONE_DOWN: u16 = 463;
const PHONE_UP: (u16, u16) = (1469, 665);
/// The moves of [`PHONE_DRAG`] at a slow, steady 1 to 3 points a frame:
/// after the first, which is taken up, and before the closing flick.
const PHONE_SLOW: std::ops::Range<usize> = 1..71;
const PHONE_PPP: f32 = 3.0;
/// The phone's finger moved down the page; here it moves up the same
/// distances, so that the content, scrolled to the top, has room to follow.
const PHONE_MIRROR: f32 = 740.0;

/// A drag replayed, a frame for each move at its time, as eframe runs a
/// frame for each animation frame: the offset each frame laid the content
/// out at.
struct Replay {
    /// The offset laid out in the frame of each move.
    laid: Vec<f32>,
    /// The offsets laid out in the frames after the release.
    coasted: Vec<f32>,
}

/// A finger that goes down at `down`, moves as `moves` say, each at its
/// time in milliseconds, and lets go as `up` says, its y mirrored by
/// [`PHONE_MIRROR`], on a phone's screen.
fn replay(down: u16, moves: &[(u16, u16)], up: (u16, u16)) -> Replay {
    let mut h = support::harness_at(
        vec2(430.0, 740.0),
        PHONE_PPP,
        base(),
        App {
            start: Start::Background,
            text: String::new(),
            value: 50.0,
            clicks: 0,
        },
        phone_view,
    );
    h.run_steps(4);
    let tap = Pos2::new(200.0, 300.0);
    finger_down(&mut h, tap);
    finger_up(&mut h, tap);
    h.run_steps(4);
    assert_eq!(offset(&h), 0.0, "precondition: at the top");
    let start = 10.0;
    let at = |ms: u16| start + f64::from(ms) / 1000.0;
    let pos = |y: u16| Pos2::new(200.0, PHONE_MIRROR - f32::from(y));
    let frame = |h: &mut H, ms: u16, events: Vec<Event>| {
        h.input_mut().time = Some(at(ms));
        h.input_mut().events.extend(events);
        h.step();
    };
    let down = pos(down);
    frame(
        &mut h,
        0,
        vec![
            Event::PointerButton {
                pos: down,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            touch_event(TouchPhase::Start, down),
        ],
    );
    let mut laid = Vec::new();
    for &(ms, y) in moves {
        let to = pos(y);
        frame(
            &mut h,
            ms,
            vec![Event::PointerMoved(to), touch_event(TouchPhase::Move, to)],
        );
        laid.push(offset(&h));
    }
    let (ms, y) = up;
    let up = pos(y);
    frame(
        &mut h,
        ms,
        vec![
            Event::PointerButton {
                pos: up,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
            Event::PointerGone,
            touch_event(TouchPhase::End, up),
        ],
    );
    let mut coasted = vec![offset(&h)];
    for frame_after in 1..20u16 {
        frame(&mut h, ms + frame_after * 17, Vec::new());
        coasted.push(offset(&h));
    }
    Replay { laid, coasted }
}

fn phone_view(b: &mut Builder<'_, '_, App>, _: &App) {
    b.scroll("list", tw().w_px(430.0).h_px(740.0))
        .children(|s| {
            s.div(tw().h_px(3000.0).shrink_0().bg(Color32::GRAY), |_| {});
        });
}

pub(crate) fn touch_event(phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos,
        force: None,
    }
}

/// How far the finger has moved the content, as egui reports it, after the
/// move at `at`: from the first move on, which is taken up.
fn reported_finger(at: usize) -> f32 {
    f32::from(PHONE_DRAG[at].1) - f32::from(PHONE_DRAG[0].1)
}

fn pixel_steps(offsets: &[f32]) -> Vec<i32> {
    offsets
        .windows(2)
        .map(|pair| ((pair[1] - pair[0]) * PHONE_PPP).round() as i32)
        .collect()
}

fn spread(values: &[i32]) -> f32 {
    let n = values.len() as f32;
    let mean = values.iter().map(|&v| v as f32).sum::<f32>() / n;
    (values
        .iter()
        .map(|&v| (v as f32 - mean).powi(2))
        .sum::<f32>()
        / n)
        .sqrt()
}

/// A slow drag moves the content as evenly as the finger moves: eframe's
/// whole points step it 1, 1, 2, 1… points, 3, 3, 6, 3… pixels, a frame
/// where the finger moved about 4.
#[test]
fn a_slow_phone_drag_moves_the_content_evenly() {
    let replay = replay(PHONE_DOWN, &PHONE_DRAG, PHONE_UP);
    let slow = &replay.laid[PHONE_SLOW];
    let steps = pixel_steps(slow);
    let changes: Vec<i32> = steps.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let largest = changes.iter().map(|c| c.abs()).max().unwrap_or(0);
    eprintln!(
        "slow drag: steps {steps:?}\n  step sd {:.2} px, step change sd {:.2} px, largest change {largest} px",
        spread(&steps),
        spread(&changes),
    );
    assert!(
        steps.iter().all(|&step| step >= 0),
        "precondition: the drag scrolls one way, {steps:?}"
    );
    assert!(
        spread(&changes) < 1.8 && largest < 6,
        "steps {steps:?} change by {:.2} px (sd), {largest} px at most",
        spread(&changes)
    );
}

/// The content follows the finger as egui reports it to within a point and
/// a half, the leeway it has to lead a move by two frames, and so to within
/// that of what the report cannot say, a frame behind as layout is:
/// smoothing it never drifts.
#[test]
fn a_slow_phone_drag_keeps_the_content_by_the_finger() {
    let replay = replay(PHONE_DOWN, &PHONE_DRAG, PHONE_UP);
    let pixel = 1.0 / PHONE_PPP;
    for (at, &laid) in replay.laid.iter().enumerate().skip(1) {
        let finger = reported_finger(at - 1);
        assert!(
            (laid - finger).abs() <= 1.5 + pixel / 2.0 + 1e-3,
            "move {at}: the finger moved the content {finger}, laid out at {laid}"
        );
    }
}

/// A finger at a steady 4/3 points a frame, 60 frames a second, as eframe
/// reports it: steps of 1, 1, 2 points.
fn steady_slow_drag(frames: u16) -> Vec<(u16, u16)> {
    (1..=frames)
        .map(|frame| (frame * 17, PHONE_DOWN + frame * 4 / 3))
        .collect()
}

/// Letting go of a slow drag coasts on from where the content was drawn, at
/// about the pace it was moving: no step at the hand-over stands out.
#[test]
fn letting_go_of_a_slow_drag_coasts_on_from_where_it_was_drawn() {
    let moves = steady_slow_drag(40);
    let &(last, y) = moves.last().expect("moves");
    let replay = replay(PHONE_DOWN, &moves, (last + 17, y));
    let held = &replay.laid[moves.len() - 8..];
    let across: Vec<f32> = held.iter().chain(&replay.coasted[..6]).copied().collect();
    let steps = pixel_steps(&across);
    eprintln!("across the release: steps {steps:?}");
    assert!(
        steps.iter().all(|step| (3..=5).contains(step)),
        "the content was drawn {across:?} across the release, stepping {steps:?} pixels"
    );
}

/// A finger that comes to rest between two whole points and lets go leaves
/// the content where it was drawn, rather than where egui had it.
#[test]
fn letting_go_of_a_finger_at_rest_leaves_the_content_where_it_was_drawn() {
    let moves = steady_slow_drag(42);
    let &(last, y) = moves.last().expect("moves");
    let replay = replay(PHONE_DOWN, &moves, (last + 200, y));
    // Layout runs a frame behind egui: the release's frame draws the last move.
    let drawn = replay.coasted[0];
    let reported = f32::from(y - moves[0].1);
    assert!(
        (drawn - reported).abs() * PHONE_PPP >= 0.5,
        "precondition: the content is drawn off the whole point the finger is reported at, {drawn} for {reported}"
    );
    assert!(
        replay.coasted.iter().all(|&at| at == drawn),
        "drawn at {drawn} where the finger let go, then at {:?}",
        replay.coasted
    );
}

#[test]
fn a_tap_on_a_button_in_a_scroll_container_clicks_it() {
    let mut h = harness(Start::Button);
    let center = rect_of_control(&h).center();
    finger_down(&mut h, center);
    finger_up(&mut h, center);
    h.run_steps(4);
    assert_eq!(h.state().app.clicks, 1);
    assert_eq!(offset(&h), 0.0, "a tap scrolls nothing");
}

/// A finger that goes down at `down` at time 0 and moves to each of
/// `touches`, (milliseconds, y in points), replayed on frames at `frames`
/// milliseconds as eframe runs one on each animation frame: each frame takes
/// the moves that came since the last. The offset each frame laid out at.
fn replay_on_frames(down: f32, touches: &[(f64, f32)], frames: &[f64]) -> Vec<f32> {
    drag_on_frames(down, touches, frames)
        .into_iter()
        .map(|(laid, _)| laid)
        .collect()
}

/// [`replay_on_frames`], with whether each frame asked for another.
fn drag_on_frames(down: f32, touches: &[(f64, f32)], frames: &[f64]) -> Vec<(f32, bool)> {
    let mut h = support::harness_at(
        vec2(430.0, 740.0),
        PHONE_PPP,
        base(),
        App {
            start: Start::Background,
            text: String::new(),
            value: 50.0,
            clicks: 0,
        },
        phone_view,
    );
    h.run_steps(4);
    let tap = Pos2::new(200.0, 300.0);
    finger_down(&mut h, tap);
    finger_up(&mut h, tap);
    h.run_steps(4);
    assert_eq!(offset(&h), 0.0, "precondition: at the top");
    let start = 10.0;
    let pos = |y: f32| Pos2::new(200.0, PHONE_MIRROR - y);
    let down = pos(down);
    h.input_mut().time = Some(start);
    frame(
        &mut h,
        [primary(down, true), touch_event(TouchPhase::Start, down)],
    );
    let mut touches = touches.iter().peekable();
    let mut laid = Vec::new();
    for &at in frames {
        let mut events = Vec::new();
        while let Some(&&(ms, y)) = touches.peek()
            && ms <= at
        {
            events.extend([
                Event::PointerMoved(pos(y)),
                touch_event(TouchPhase::Move, pos(y)),
            ]);
            touches.next();
        }
        h.input_mut().time = Some(start + at / 1000.0);
        frame(&mut h, events);
        laid.push((offset(&h), h.ctx.has_requested_repaint()));
    }
    laid
}

const FRAME_MS: f64 = 1000.0 / 60.0;

/// A finger at `speed` points a frame from `y`, moving at each frame's
/// time up to `until` milliseconds, then still, as eframe reports it: whole
/// points.
fn steady_finger(y: f64, speed: f64, until: f64) -> Vec<(f64, f32)> {
    (1..)
        .map(|frame| f64::from(frame) * FRAME_MS)
        .take_while(|&at| at <= until)
        .map(|at| (at, (y + speed * at / FRAME_MS).floor() as f32))
        .collect()
}

/// Animation frames, from `from` milliseconds to `to`, out of phase with
/// the moves by `phase`.
fn animation_frames(from: f64, to: f64, phase: f64) -> Vec<f64> {
    (0..)
        .map(|frame| from + f64::from(frame) * FRAME_MS + phase)
        .take_while(|&at| at <= to)
        .collect()
}

/// The iPhone's drag on the browser's animation frames, which drift
/// against its moves: a frame without a move, then one with two, draws the
/// content still and then two steps at once, unless the frame between
/// leads the last move along the finger's line.
#[test]
fn a_phone_drag_on_its_animation_frames_moves_the_content_evenly() {
    let touches: Vec<(f64, f32)> = PHONE_DRAG[..71]
        .iter()
        .map(|&(ms, y)| (f64::from(ms), f32::from(y)))
        .collect();
    let frames = animation_frames(30.0, 1216.0, 0.3);
    let per_frame: Vec<usize> = frames
        .windows(2)
        .map(|pair| {
            touches
                .iter()
                .filter(|&&(ms, _)| pair[0] < ms && ms <= pair[1])
                .count()
        })
        .collect();
    assert!(
        per_frame.contains(&0) && per_frame.contains(&2),
        "precondition: frames without a move and with two, {per_frame:?}"
    );
    let laid = replay_on_frames(f32::from(PHONE_DOWN), &touches, &frames);
    let steps = pixel_steps(&laid[3..]);
    let changes: Vec<i32> = steps.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let largest = changes.iter().map(|c| c.abs()).max().unwrap_or(0);
    eprintln!(
        "on animation frames: steps {steps:?}\n  step change sd {:.2} px, largest change {largest} px",
        spread(&changes),
    );
    assert!(
        spread(&changes) < 2.0 && largest <= 10,
        "steps {steps:?} change by {:.2} px (sd), {largest} px at most",
        spread(&changes)
    );
}

/// A finger that stops is led along its line for two frames, as one that
/// went on would be, then the content settles back to where the line put it
/// at the last move. On a stop as sudden as this, from 1.5 points a frame,
/// the lead runs on past the finger, but by less than a point and a half,
/// never past the report by more than a point and a half, and not for long.
#[test]
fn a_finger_that_stops_is_led_less_than_a_point_and_a_half_and_settles_back() {
    let (y, speed, stop) = (463.37, 1.5, 600.0);
    let touches = steady_finger(y, speed, stop);
    // Each move is taken on the frame this long after it.
    let phase = 8.0;
    let frames = animation_frames(FRAME_MS, 1000.0, phase);
    let laid = replay_on_frames(463.0, &touches, &frames);
    let &(last, reported) = touches.last().expect("moves");
    let first = touches[0].1;
    let finger = (y + speed * last / FRAME_MS) as f32 - first;
    let report = reported - first;
    // Layout runs a frame behind egui: from the frame after the one with
    // the last move.
    let still: Vec<(f64, f32)> = frames
        .iter()
        .zip(&laid)
        .filter(|&(&at, _)| at > last + FRAME_MS)
        .map(|(&at, &drawn)| (at - last, drawn))
        .collect();
    let pixel = 1.0 / PHONE_PPP;
    let &(_, settled) = still.last().expect("frames after the stop");
    let furthest = still
        .iter()
        .map(|&(_, drawn)| drawn)
        .fold(f32::MIN, f32::max);
    eprintln!("finger at {finger}, reported at {report}; after the stop {still:?}");
    assert!(
        furthest - finger < 1.5 && furthest - report <= 1.5 + pixel / 2.0 + 1e-3,
        "led to {furthest}, past the finger at {finger} and its report at {report}"
    );
    assert!(
        still
            .iter()
            .filter(|&&(since, _)| since > phase + 34.0 + 100.0 + FRAME_MS)
            .all(|&(_, drawn)| drawn == settled),
        "the content comes to rest a frame after it stops leading: {still:?}"
    );
    assert!(
        (settled - report).abs() <= 0.5 + pixel / 2.0 + 1e-3 && settled <= finger,
        "it rests at {settled}, not past the finger at {finger}, within half a point of its report at {report}"
    );
}

/// A finger held still asks for frames while the content leads its last
/// move and settles back, and then no more: eframe paints a frame after a
/// move, not the ones after that.
#[test]
fn a_held_drag_asks_for_frames_only_while_it_leads() {
    let touches = steady_finger(463.37, 1.5, 300.0);
    let &(last, _) = touches.last().expect("moves");
    let mut frames: Vec<f64> = touches.iter().map(|&(at, _)| at).collect();
    frames.extend((1..30).map(|frame| last + f64::from(frame) * 8.0));
    let drawn = drag_on_frames(463.0, &touches, &frames);
    let still: Vec<(f64, bool)> = frames
        .iter()
        .zip(&drawn)
        .filter(|&(&at, _)| at > last)
        .map(|(&at, &(_, asks))| (at - last, asks))
        .collect();
    assert!(
        still
            .iter()
            .all(|&(since, asks)| asks == (since < 127.0) || (127.0..142.0).contains(&since)),
        "frames after the last move, (ms since, asks for another): {still:?}"
    );
}

/// A finger that lands just beside a slider's 16 point row, where a
/// fingertip aimed at it often does, drags the slider and not the content.
#[test]
fn a_finger_just_beside_a_slider_drags_it() {
    let mut h = harness(Start::Slider);
    let tap = Pos2::new(150.0, 100.0);
    finger_down(&mut h, tap);
    finger_up(&mut h, tap);
    h.run_steps(4);
    let slider = rect_of_control(&h);
    let from = slider.center() - vec2(0.0, slider.height() / 2.0 + 8.0);
    assert!(
        !slider.contains(from) && rect_of(&h, "/\"list\"").contains(from),
        "precondition: the finger goes down beside the slider, on the container"
    );
    finger_down(&mut h, from);
    for step in 1..=10 {
        finger_move(&mut h, Path::UpAndLeft.at(from, 4.0 * step as f32));
    }
    h.step();
    let held = offset(&h);
    finger_up(&mut h, Path::UpAndLeft.at(from, 40.0));
    h.run_steps(60);
    assert!(
        held == 0.0 && offset(&h) == 0.0 && h.state().app.value < START_VALUE,
        "the content moved to {held} then {}, the slider to {}",
        offset(&h),
        h.state().app.value
    );
}
