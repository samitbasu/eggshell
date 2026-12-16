//! A finger held still on text selects the word under it: in a text field
//! and in selectable text, inside a scroll container, through the events
//! eframe web sends.

use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, tw};
use egui::{Color32, Event, OutputCommand, Pos2, Rect, Vec2, vec2};
use egui_kittest::Harness;

use crate::support::{self, Rig, rect_of};
use crate::touch_scroll::{base, finger_down, finger_move, finger_up, frame};

const FIELD_TEXT: &str = "bravo charlie";
const PROSE: &str = "delta echo";

struct App {
    text: String,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.scroll("list", tw().w_px(240.0).h_px(300.0))
        .children(|s| {
            s.div(tw().flex().flex_col().items_stretch(), |s| {
                s.div(tw().h_px(100.0).shrink_0().bg(Color32::LIGHT_GRAY), |_| {});
                s.text_field("field", app.text.clone())
                    .named("Field")
                    .on_change(|app: &mut App, text| app.text = text);
                s.div_with_key("prose", tw(), |s| {
                    s.text(tw(), PROSE);
                });
                s.div(tw().h_px(2000.0).shrink_0().bg(Color32::GRAY), |_| {});
            });
        });
}

type H = Harness<'static, Rig<App>>;

/// Steps of 1/120 s.
const STEP: f32 = 1.0 / 120.0;

fn harness() -> H {
    harness_stepped(STEP)
}

/// Steps of `step` seconds: a pass each, as a phone runs a page that is slow
/// to lay out.
fn harness_stepped(step: f32) -> H {
    let mut h = support::harness_stepped(
        vec2(300.0, 400.0),
        step,
        base(),
        App {
            text: FIELD_TEXT.to_owned(),
        },
        view,
    );
    h.run_steps(4);
    h
}

/// The steps that pass `seconds`.
fn steps(seconds: f32) -> usize {
    (seconds / STEP).ceil() as usize
}

fn offset(h: &H) -> f32 {
    let id = support::id_of(h, "/\"list\"");
    support::shell(h)
        .viewport(id)
        .map_or(f32::NAN, |viewport| viewport.offset().y)
}

fn node_rect<A>(h: &Harness<'static, Rig<A>>, key: &str) -> Rect {
    let path = h
        .state()
        .nodes
        .iter()
        .map(|(path, _)| path.clone())
        .find(|path| path.ends_with(&format!("\"{key}\"")))
        .unwrap_or_else(|| panic!("no node {key}"));
    rect_of(h, &path)
}

/// On the first word of the field's text, past its padding.
fn on_field_word(h: &H) -> Pos2 {
    let field = node_rect(h, "field");
    Pos2::new(field.left() + 20.0, field.center().y)
}

fn on_prose_word(h: &H) -> Pos2 {
    let prose = node_rect(h, "prose");
    Pos2::new(prose.left() + 8.0, prose.center().y)
}

/// The selections egui reported as settled in the last step.
fn settled<'a, A>(h: &'a Harness<'static, Rig<A>>) -> impl Iterator<Item = String> + 'a {
    h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            OutputCommand::TextSelectionSettled(text) => Some(text.clone()),
            _ => None,
        })
}

/// The selections egui reported as settled in the last step and `count`
/// more.
fn settled_over<A>(h: &mut Harness<'static, Rig<A>>, count: usize) -> Vec<String> {
    let mut all: Vec<String> = settled(h).collect();
    for _ in 0..count {
        h.step();
        all.extend(settled(h));
    }
    all
}

/// The repaint egui was asked for after the last step.
fn repaint_after(h: &H) -> f32 {
    h.output()
        .viewport_output
        .values()
        .map(|viewport| viewport.repaint_delay.as_secs_f32())
        .fold(f32::INFINITY, f32::min)
}

fn lift(h: &mut H, at: Pos2) -> Vec<String> {
    finger_up(h, at);
    settled_over(h, 4)
}

#[test]
fn a_finger_held_on_a_field_selects_the_word_under_it() {
    let mut h = harness();
    let at = on_field_word(&h);
    assert!(
        node_rect(&h, "field").contains(at),
        "precondition: on the field"
    );
    finger_down(&mut h, at);
    assert!(
        repaint_after(&h) <= 0.5,
        "the press books a frame for its deadline, not {}",
        repaint_after(&h)
    );
    h.run_steps(steps(0.6));
    assert_eq!(lift(&mut h, at), ["bravo"]);
    assert_eq!(offset(&h), 0.0);
}

#[test]
fn a_finger_held_on_selectable_text_selects_the_word_under_it() {
    let mut h = harness();
    let at = on_prose_word(&h);
    assert!(
        node_rect(&h, "prose").contains(at),
        "precondition: on the text"
    );
    finger_down(&mut h, at);
    h.run_steps(steps(0.6));
    assert_eq!(lift(&mut h, at), ["delta"]);
}

/// egui counts a release as a click only within `max_click_duration` (0.8 s)
/// of its press: on a page whose passes are a quarter second apart, the
/// replayed lift comes later than that after the finger went down.
#[test]
fn a_long_press_selects_a_word_on_a_page_slow_to_lay_out() {
    const SLOW: f32 = 0.25;
    let max_click = egui::InputOptions::default().max_click_duration;
    assert!(
        f64::from(0.5 + 2.0 * SLOW) > max_click,
        "precondition: the deadline and two passes outlast a click"
    );
    for (at, word) in [
        (on_field_word as fn(&H) -> Pos2, "bravo"),
        (on_prose_word, "delta"),
    ] {
        let mut h = harness_stepped(SLOW);
        let at = at(&h);
        finger_down(&mut h, at);
        h.run_steps(8);
        assert_eq!(lift(&mut h, at), [word]);
    }
}

#[test]
fn a_finger_that_moves_before_the_deadline_scrolls_and_selects_nothing() {
    let mut h = harness();
    let at = on_field_word(&h);
    finger_down(&mut h, at);
    h.run_steps(steps(0.2));
    let mut to = at;
    for _ in 0..4 {
        to.y -= 10.0;
        finger_move(&mut h, to);
    }
    h.run_steps(steps(0.6));
    h.step();
    let scrolled = offset(&h);
    assert!(
        scrolled > 10.0,
        "the content followed the finger: {scrolled}"
    );
    assert_eq!(lift(&mut h, to), Vec::<String>::new());
}

#[test]
fn a_drag_after_the_deadline_extends_the_selection_by_words_and_does_not_scroll() {
    for (key, word, along) in [
        ("field", "bravo charlie", 60.0),
        ("prose", "delta echo", 40.0),
    ] {
        let mut h = harness();
        let at = match key {
            "field" => on_field_word(&h),
            _ => on_prose_word(&h),
        };
        finger_down(&mut h, at);
        h.run_steps(steps(0.6));
        let mut to = at;
        for _ in 0..6 {
            to += Vec2::new(along / 6.0, 0.5);
            finger_move(&mut h, to);
        }
        // Past egui's own long touch, with the finger still.
        h.run_steps(steps(1.0));
        assert_eq!(offset(&h), 0.0, "{key}: the drag scrolled");
        assert_eq!(lift(&mut h, to), [word], "{key}");
        assert_eq!(offset(&h), 0.0, "{key}: lifting scrolled");
    }
}

#[test]
fn a_held_mouse_press_selects_nothing() {
    let mut h = harness();
    let at = on_field_word(&h);
    let press = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&mut h, [Event::PointerMoved(at), press(true)]);
    h.run_steps(steps(1.0));
    frame(&mut h, [press(false)]);
    assert_eq!(settled_over(&mut h, 4), Vec::<String>::new());
}

#[test]
fn a_tap_on_a_field_places_the_caret_and_selects_nothing() {
    let mut h = harness();
    let at = on_field_word(&h);
    finger_down(&mut h, at);
    h.run_steps(2);
    assert_eq!(lift(&mut h, at), Vec::<String>::new());
}

fn copied(h: &H) -> Vec<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn bubble(h: &H) -> Option<Rect> {
    use egui_kittest::kittest::Queryable as _;
    h.query_by_label("Copy").map(|node| node.rect())
}

/// Selects the word at `at` with a long press, and lifts.
fn long_press(h: &mut H, at: Pos2) {
    finger_down(h, at);
    h.run_steps(steps(0.6));
    finger_up(h, at);
    h.run_steps(3);
}

#[test]
fn lifting_shows_a_copy_bubble_above_the_selection_that_copies_it() {
    for key in ["field", "prose"] {
        let mut h = harness();
        let at = match key {
            "field" => on_field_word(&h),
            _ => on_prose_word(&h),
        };
        assert_eq!(bubble(&h), None, "{key}: precondition: no bubble");
        long_press(&mut h, at);
        let shown = bubble(&h).unwrap_or_else(|| panic!("{key}: no bubble after lifting"));
        assert!(
            shown.bottom() <= at.y,
            "{key}: the bubble {shown:?} is above the finger at {at:?}"
        );
        finger_down(&mut h, shown.center());
        finger_up(&mut h, shown.center());
        let word = if key == "field" { "bravo" } else { "delta" };
        assert_eq!(copied(&h), [word], "{key}");
        h.run_steps(2);
        assert_eq!(bubble(&h), None, "{key}: the bubble stays after copying");
    }
}

#[test]
fn a_tap_elsewhere_clears_the_selection_and_its_bubble() {
    for key in ["field", "prose"] {
        let mut h = harness();
        let at = match key {
            "field" => on_field_word(&h),
            _ => on_prose_word(&h),
        };
        long_press(&mut h, at);
        assert!(bubble(&h).is_some(), "{key}: precondition: a bubble");
        let elsewhere = Pos2::new(120.0, 250.0);
        assert!(
            !node_rect(&h, "field").contains(elsewhere)
                && !node_rect(&h, "prose").contains(elsewhere),
            "precondition: the tap is off the text"
        );
        finger_down(&mut h, elsewhere);
        finger_up(&mut h, elsewhere);
        h.run_steps(2);
        assert_eq!(bubble(&h), None, "{key}: the bubble stays");
        frame(&mut h, [Event::Copy]);
        assert_eq!(
            copied(&h),
            Vec::<String>::new(),
            "{key}: the selection stays"
        );
    }
}

#[test]
fn a_tap_on_another_word_of_selectable_text_clears_the_selection() {
    let mut h = harness();
    let at = on_prose_word(&h);
    long_press(&mut h, at);
    let other = at + Vec2::new(40.0, 0.0);
    assert!(
        node_rect(&h, "prose").contains(other),
        "precondition: on the text"
    );
    finger_down(&mut h, other);
    finger_up(&mut h, other);
    h.run_steps(2);
    frame(&mut h, [Event::Copy]);
    assert_eq!(copied(&h), Vec::<String>::new());
}

/// Selectable text in a card that takes clicks, as a table's row: a tap on
/// the text clicks the card.
mod in_a_clicking_card {
    use super::*;

    const CARD_TEXT: &str = "foxtrot golf";

    struct Card {
        clicks: u32,
    }

    fn view(b: &mut Builder<'_, '_, Card>, _: &Card) {
        b.div(tw().p(4.0), |b| {
            b.div_with_key("card", tw().p(8.0).sense_click(), |b| {
                b.text(tw().select_text(), CARD_TEXT);
            })
            .clickable()
            .on_click(|card: &mut Card| card.clicks += 1);
        });
    }

    fn harness() -> Harness<'static, Rig<Card>> {
        harness_stepped(STEP)
    }

    fn harness_stepped(step: f32) -> Harness<'static, Rig<Card>> {
        let mut h =
            support::harness_stepped(vec2(300.0, 400.0), step, base(), Card { clicks: 0 }, view);
        h.run_steps(4);
        h
    }

    fn on_word(h: &Harness<'static, Rig<Card>>) -> Pos2 {
        let text = rect_of(h, "/\"card\"/<text>");
        let at = Pos2::new(text.left() + 8.0, text.center().y);
        assert!(
            node_rect(h, "card").contains(at),
            "precondition: the text lies in the card"
        );
        at
    }

    #[test]
    fn a_tap_on_the_text_clicks_the_card() {
        let mut h = harness();
        let at = on_word(&h);
        finger_down(&mut h, at);
        h.run_steps(2);
        finger_up(&mut h, at);
        h.run_steps(2);
        assert_eq!(h.state().app.clicks, 1);
    }

    #[test]
    fn a_long_press_on_the_text_selects_a_word_and_does_not_click_the_card() {
        let mut h = harness();
        let at = on_word(&h);
        finger_down(&mut h, at);
        h.run_steps(steps(0.6));
        finger_up(&mut h, at);
        let settled = settled_over(&mut h, 4);
        assert_eq!(h.state().app.clicks, 0, "the card was clicked");
        assert_eq!(settled, ["foxtrot"]);
    }

    #[test]
    fn on_a_page_slow_to_lay_out_a_long_press_selects_a_word_and_does_not_click_the_card() {
        let mut h = harness_stepped(0.25);
        let at = on_word(&h);
        finger_down(&mut h, at);
        h.run_steps(8);
        finger_up(&mut h, at);
        let settled = settled_over(&mut h, 4);
        assert_eq!(h.state().app.clicks, 0, "the card was clicked");
        assert_eq!(settled, ["foxtrot"]);
    }
}
