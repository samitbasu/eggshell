//! A touch the system cancels, as iOS Safari does when it takes a gesture
//! over, lets go of what it held as a lifted finger would.
//!
//! The release comes a pass after the pointer leaves: egui forgets the widget
//! pressed when the pointer leaves, and a release in the same pass would
//! click it.

use std::collections::{HashMap, HashSet};

use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, TouchPhase, ViewportId};

#[derive(Default)]
struct Touches {
    down: HashSet<(u64, u64)>,
    /// Where the last touch was cancelled, to release the pointer there in
    /// the next pass.
    release_at: Option<Pos2>,
}

impl Touches {
    fn follow(&mut self, ctx: &Context, input: &mut RawInput) {
        if let Some(pos) = self.release_at.take()
            && ctx.input(|input| input.pointer.primary_down())
        {
            input
                .events
                .splice(0..0, [release(pos), Event::PointerGone]);
        }
        let mut cancelled = None;
        for event in &input.events {
            if let Event::Touch {
                device_id,
                id,
                phase,
                pos,
                ..
            } = *event
            {
                match phase {
                    TouchPhase::Start => {
                        self.down.insert((device_id.0, id.0));
                    }
                    TouchPhase::Move => {}
                    TouchPhase::End => {
                        self.down.remove(&(device_id.0, id.0));
                    }
                    TouchPhase::Cancel => {
                        self.down.remove(&(device_id.0, id.0));
                        cancelled = Some(pos);
                    }
                }
            }
        }
        let primary_down = input
            .events
            .iter()
            .rev()
            .find_map(|event| match event {
                Event::PointerButton {
                    button: PointerButton::Primary,
                    pressed,
                    ..
                } => Some(*pressed),
                _ => None,
            })
            .unwrap_or_else(|| ctx.input(|input| input.pointer.primary_down()));
        if let Some(pos) = cancelled
            && self.down.is_empty()
            && primary_down
        {
            input.events.push(Event::PointerGone);
            self.release_at = Some(pos);
            ctx.request_repaint();
        }
    }
}

fn release(pos: Pos2) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }
}

#[derive(Default)]
struct TouchCancel(HashMap<ViewportId, Touches>);

impl egui::Plugin for TouchCancel {
    fn debug_name(&self) -> &'static str {
        "eggshell-ui touch cancel"
    }

    // eframe's `touchcancel` sends no release, and egui-winit's only a
    // `PointerGone`: egui's pointer stays down and its drag held.
    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        self.0
            .entry(input.viewport_id)
            .or_default()
            .follow(ctx, input);
    }
}

pub(crate) fn register(ctx: &Context) {
    if ctx.plugin_opt::<TouchCancel>().is_none() {
        ctx.add_plugin(TouchCancel::default());
    }
}
