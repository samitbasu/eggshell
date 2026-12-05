//! Scratch for #586: the form on a phone after a long press, for each
//! candidate look of the Copy bubble and the selection handles.
//! `EGGSHELL_LONG_PRESS_DIR=dir cargo test --features snapshots --test it long_press_candidates -- --ignored`

use eggshell_examples::common;
use eggshell_ui::testing::screenshot::{self, Pixels, Scale};
use eggshell_ui::testing::{Driver, LongPressCandidate, set_long_press_candidate};
use eggshell_ui::theme::ShadcnStyle;
use egui::text::CCursor;
use egui::{Event, Pos2, Theme, TouchDeviceId, TouchId, TouchPhase, vec2};

use crate::support;

#[path = "../../examples/form.rs"]
#[allow(dead_code, reason = "the example's main is not run here")]
mod form;

const NOTE: &str = "Enter a name and an email address to save.";

fn out() -> std::path::PathBuf {
    let dir = std::env::var("EGGSHELL_LONG_PRESS_DIR").expect("EGGSHELL_LONG_PRESS_DIR");
    std::fs::create_dir_all(&dir).expect("dir");
    dir.into()
}

fn touch(d: &mut Driver<form::State>, events: Vec<Event>) {
    let h = d.harness_mut();
    h.input_mut().events.extend(events);
    h.step();
}

fn finger(phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos,
        force: None,
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Where the character `index` of the painted `text` is, in its row.
fn at_char(d: &Driver<form::State>, text: &str, index: usize) -> Pos2 {
    let painted = d.painted();
    let painted = painted.expect(text);
    let galley = painted.galley();
    let origin = painted.rect().min - galley.rect.min.to_vec2();
    galley.pos_from_cursor(CCursor::new(index)).center() + origin.to_vec2()
}

/// Holds a finger at character `from` of `text`, drags it to character
/// `to`, and lifts.
fn long_press(d: &mut Driver<form::State>, text: &str, (from, to): (usize, usize)) {
    let start = at_char(d, text, from);
    let end = at_char(d, text, to);
    touch(
        d,
        vec![button(start, true), finger(TouchPhase::Start, start)],
    );
    d.frames(45);
    for step in 1..=8 {
        let at = start + (end - start) * (step as f32 / 8.0);
        touch(
            d,
            vec![Event::PointerMoved(at), finger(TouchPhase::Move, at)],
        );
    }
    d.frames(2);
    touch(
        d,
        vec![
            button(end, false),
            Event::PointerGone,
            finger(TouchPhase::End, end),
        ],
    );
    d.frames(4);
}

fn shoot(candidate: LongPressCandidate, scene: &str) {
    let (theme, style, scale) = (Theme::Light, ShadcnStyle::Vega, Scale::X2);
    let state = form::State {
        name: "Ada Lovelace".into(),
        bio: "Wrote the first program for the Analytical Engine.".into(),
        ..Default::default()
    };
    let mut d = support::prepared_driver(
        vec2(390.0, 760.0),
        common::base_text_styled(theme, style),
        state,
        form::view,
        form::prepare,
    )
    .with_harness(screenshot::builder(scale, theme, Pixels::Exact).expect("lavapipe"))
    .setup(move |ctx| common::set_style(ctx, style))
    .build();
    support::set_companion(&d, support::Companion::Alone);
    support::set_page(&d, support::Page::Themed);
    d.set_theme(theme);
    set_long_press_candidate(&d.harness_mut().ctx, candidate);
    d.frames(4);
    match scene {
        "field" => long_press(&mut d, "Ada Lovelace", (6, 6)),
        "bio" => long_press(
            &mut d,
            "Wrote the first program for the Analytical Engine.",
            (10, 22),
        ),
        _ => long_press(&mut d, NOTE, (20, 28)),
    }
    let image = screenshot::render(d.harness_mut()).expect("renders");
    image
        .save(out().join(format!("{scene}_{candidate:?}.png")))
        .expect("saves");
}

#[test]
#[ignore = "writes review images"]
fn long_press_candidates() {
    for candidate in [
        LongPressCandidate::Nothing,
        LongPressCandidate::TooltipBubble,
        LongPressCandidate::PopoverBubble,
        LongPressCandidate::Handles,
        LongPressCandidate::TooltipBubbleAndHandles,
    ] {
        for scene in ["field", "bio", "note"] {
            shoot(candidate, scene);
        }
    }
}
