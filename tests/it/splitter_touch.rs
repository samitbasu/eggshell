//! A splitter between two scroll containers, through the pointer and touch
//! events as eframe web sends them: a finger that goes down on or beside its
//! line and drags moves the splitter, and scrolls neither pane.

use eggshell_ui::Builder;
use eggshell_ui::owned::splitter::PaneSize;
use eggshell_ui::prelude::*;
use eggshell_ui::tw;
use egui::{Color32, Pos2, Vec2, vec2};
use egui_kittest::Harness;

use crate::support::{self, Rig, rect_of};
use crate::touch_scroll::{
    Press, base, finger_down, finger_down_in_two_frames, finger_move, finger_up,
};

const WINDOW: Vec2 = vec2(400.0, 300.0);
const START: f32 = 180.0;
const ROWS: usize = 40;

struct App {
    pane: PaneSize,
    taps: u32,
    slider: Option<f64>,
}

/// ```html
/// <div class="flex size-full">
///   <div class="overflow-auto" style="width: 180px"> rows… </div> <splitter/>
///   <div class="overflow-auto flex-1"> rows… </div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key("frame", tw().flex().size_full(), |b| {
        rows(b, ("left", None), tw().w_px(app.pane.into()).shrink_0());
        b.splitter("split")
            .before(app.pane)
            .named("Panes")
            .on_resize(|app: &mut App, size| app.pane = size);
        rows(b, ("right", app.slider), tw().flex_1());
    });
}

/// A pane of rows that count taps, led by a slider when there is one.
fn rows(
    b: &mut Builder<'_, '_, App>,
    (key, slider): (&'static str, Option<f64>),
    frame: eggshell_ui::Tw,
) {
    b.scroll(key, frame.h_full().min_w_0()).children(|s| {
        s.div(tw().flex().flex_col().items_stretch(), |s| {
            if let Some(value) = slider {
                s.slider("slider", value, 0.0..=100.0)
                    .named("Slider")
                    .on_change(|app: &mut App, value| app.slider = Some(value));
            }
            for row in 0..ROWS {
                let shade = if row % 2 == 0 { 200 } else { 230 };
                s.div_with_key(
                    ("row", row),
                    tw().h_px(30.0)
                        .shrink_0()
                        .sense_click()
                        .bg(Color32::from_gray(shade)),
                    |_| {},
                )
                .clickable()
                .on_click(|app: &mut App| app.taps += 1);
            }
        });
    });
}

type H = Harness<'static, Rig<App>>;

fn harness() -> H {
    harness_with(None)
}

fn harness_with(slider: Option<f64>) -> H {
    let mut h = support::harness_stepped(
        WINDOW,
        1.0 / 120.0,
        base(),
        App {
            pane: PaneSize::new(START),
            taps: 0,
            slider,
        },
        view,
    );
    h.run_steps(4);
    h
}

const SPLIT: &str = "/\"frame\"/\"split\"";

fn pane(h: &H) -> f32 {
    h.state().app.pane.into()
}

fn scrolled(h: &H, key: &str) -> Vec2 {
    let id = support::id_of(h, &format!("/\"frame\"/\"{key}\""));
    support::shell(h)
        .viewport(id)
        .map_or(Vec2::splat(f32::NAN), |viewport| viewport.offset())
}

/// The middle of the splitter's line.
fn line(h: &H) -> Pos2 {
    rect_of(h, SPLIT).center()
}

/// A finger that has touched the screen before, so the panes take drags.
fn warm(h: &mut H) {
    let tap = Pos2::new(300.0, 280.0);
    finger_down(h, tap);
    finger_up(h, tap);
    h.run_steps(4);
}

/// Where a drag left the splitter and the panes.
#[derive(Debug)]
struct Dragged {
    moved: f32,
    left: Vec2,
    right: Vec2,
}

/// A finger that goes down `beside` points right of the line, halfway down,
/// and drags by `by` in steps of 4 points, then lets go.
fn drag(h: &mut H, beside: f32, by: Vec2, press: Press) -> Dragged {
    let from = line(h) + vec2(beside, 0.0);
    assert!(
        rect_of(h, "/\"frame\"").contains(from),
        "precondition: the finger goes down in the frame"
    );
    match press {
        Press::OneFrame => finger_down(h, from),
        Press::TwoFrames => finger_down_in_two_frames(h, from),
    }
    let steps = (by.length() / 4.0).ceil() as usize;
    for step in 1..=steps {
        finger_move(h, from + by * (step as f32 / steps as f32));
    }
    h.step();
    let dragged = Dragged {
        moved: pane(h) - START,
        left: scrolled(h, "left"),
        right: scrolled(h, "right"),
    };
    finger_up(h, from + by);
    h.run_steps(60);
    dragged
}

const DIAGONAL: Vec2 = vec2(40.0, -40.0);

fn takes(beside: f32, warmth: Warmth, press: Press) -> Result<(), String> {
    let mut h = harness();
    assert_eq!(
        rect_of(&h, SPLIT).width(),
        7.0,
        "precondition: the mouse's grab area, the line and 3 points a side"
    );
    if warmth == Warmth::Warm {
        warm(&mut h);
    }
    let d = drag(&mut h, beside, DIAGONAL, press);
    if (d.moved - DIAGONAL.x).abs() < 0.5 && d.left == Vec2::ZERO && d.right == Vec2::ZERO {
        Ok(())
    } else {
        Err(format!(
            "a finger {beside} points beside the line ({warmth:?}, {press:?}) dragged by {DIAGONAL:?}: {d:?}"
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Warmth {
    /// The finger's first touch.
    Cold,
    Warm,
}

/// Points beside the line, either way, within the finger's grab area.
const BESIDE: [f32; 7] = [0.0, 2.0, -3.0, 6.0, ON_THE_BAR, 16.0, -21.0];

/// On the left pane's bar, which runs down its edge beside the line.
const ON_THE_BAR: f32 = -10.0;

#[test]
fn a_finger_on_or_beside_the_line_drags_the_splitter() {
    let mut failures = Vec::new();
    for beside in BESIDE {
        for warmth in [Warmth::Warm, Warmth::Cold] {
            // The first touch of a session lands on a bar that still takes
            // a mouse's press, and egui gives that press to it.
            if (beside, warmth) == (ON_THE_BAR, Warmth::Cold) {
                continue;
            }
            for press in [Press::OneFrame, Press::TwoFrames] {
                failures.extend(takes(beside, warmth, press).err());
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Just past the finger's grab area, the finger scrolls the pane again.
#[test]
fn a_finger_past_the_grab_area_scrolls_the_pane() {
    let mut h = harness();
    warm(&mut h);
    let d = drag(&mut h, 30.0, vec2(0.0, -40.0), Press::OneFrame);
    assert!(
        d.moved == 0.0 && d.right.y > 20.0,
        "a finger 30 points beside the line dragged up: {d:?}"
    );
}

/// The grab area takes a finger's drags, not its taps: a tap beside the line
/// taps the row under it.
#[test]
fn a_tap_beside_the_line_taps_the_row_beneath() {
    let mut h = harness();
    warm(&mut h);
    let taps = h.state().app.taps;
    let at = line(&h) + vec2(12.0, 0.0);
    finger_down(&mut h, at);
    finger_up(&mut h, at);
    h.run_steps(4);
    assert_eq!((h.state().app.taps - taps, pane(&h)), (1, START));
}

/// A control in the grab area keeps the drags that land on it: a slider at
/// the edge of the pane beside the line.
#[test]
fn a_slider_beside_the_line_keeps_its_drag() {
    let mut h = harness_with(Some(50.0));
    warm(&mut h);
    let path = h
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.contains("\"slider\""))
        .expect("the slider was laid out");
    let slider = rect_of(&h, &path);
    let at = Pos2::new(line(&h).x + 12.0, slider.center().y);
    assert!(
        slider.contains(at),
        "precondition: the slider reaches into the grab area"
    );
    finger_down(&mut h, at);
    for step in 1..=10 {
        finger_move(&mut h, at + vec2(4.0 * step as f32, 0.0));
    }
    finger_up(&mut h, at + vec2(40.0, 0.0));
    h.run_steps(4);
    assert_eq!(pane(&h), START, "the splitter stayed");
    assert!(
        h.state().app.slider.is_some_and(|value| value != 50.0),
        "the slider moved: {:?}",
        h.state().app.slider
    );
}

/// A mouse keeps the line's 7 point grab area: a press 6 points beside it is
/// the pane's.
#[test]
fn a_mouse_beside_the_line_leaves_the_splitter() {
    let mut h = harness();
    let from = line(&h) + vec2(6.0, 0.0);
    h.input_mut().events.push(egui::Event::PointerMoved(from));
    h.step();
    h.drag_at(from);
    h.step();
    for step in 1..=10 {
        h.hover_at(from + vec2(4.0 * step as f32, 0.0));
        h.step();
    }
    h.drop_at(from + vec2(40.0, 0.0));
    h.run_steps(4);
    assert_eq!(pane(&h), START);
}
