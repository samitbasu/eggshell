//! A finger held still on text selects the word under it, as a phone's
//! browser does, and once it lifts a Copy bubble shows above the selection.
//!
//! egui selects a word on the second press of a double click, and a drag
//! from there extends the selection by words, in a text field and across
//! selectable text alike. Once a touch has been held still on text for
//! [`DEADLINE`], the next passes press, lift and press the finger again
//! where it is (the plugin's `input_hook`, see [`Step`]), and egui takes the
//! hold for that second press. The text takes the pointer from the deadline until the
//! finger lifts, so moving extends the selection instead of scrolling.
//!
//! The bubble copies the text egui reports as the settled selection
//! (`OutputCommand::TextSelectionSettled`), read in the plugin's
//! `output_hook`, of a text field and of selectable text alike. A press on
//! it leaves the selection, as one on the text menu does
//! ([`crate::text_select::chrome_shown`]).

use core::time::Duration;
use std::sync::Arc;

use egui::text::CCursor;
use egui::text_selection::CCursorRange;
use egui::text_selection::text_cursor_state::{ccursor_next_word, ccursor_previous_word};
use egui::{
    Color32, Context, Event, FontId, FullOutput, Galley, Id, Modifiers, Order, OutputCommand,
    PointerButton, Pos2, RawInput, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2,
};

use crate::contract::Look;
use crate::intent::now;

/// How long a finger rests on text before the word under it is selected.
pub(crate) const DEADLINE: Duration = Duration::from_millis(500);

/// How far a finger may wander from where it went down and still be held
/// still.
const SLOP: f32 = 10.0;

/// The space between the selection and the bubble's arrow.
const GAP: f32 = 4.0;

/// How close to the screen's edge the bubble comes.
const MARGIN: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
enum Hold {
    /// A touch went down on the text `text` at `origin`, at `since`.
    Waiting {
        text: Id,
        origin: Pos2,
        since: Duration,
    },
    /// The finger rested past the deadline at `at`: the next passes press,
    /// lift and press there again, one `step` a pass.
    Replaying { text: Id, at: Pos2, step: Step },
    /// The text took the second press, and selects by words until the
    /// finger lifts.
    Selecting { text: Id, at: Pos2, shown: Shown },
    /// The finger lifted: the bubble shows once egui reports what is
    /// selected.
    Selected {
        text: Id,
        shown: Shown,
        copy: Option<String>,
        bubble: Option<Rect>,
    },
}

/// A step of replaying a held finger as the second press of a double click,
/// each in a pass of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// The finger presses afresh and the pointer leaves. egui counts a
    /// release as a click only within `max_click_duration` of its press,
    /// which a finger resting past the deadline on a slow pass may outlast.
    /// Leaving makes egui forget the widget pressed, which the lift would
    /// otherwise click: selectable text lets the click of a press reach what
    /// lies beneath it.
    PressAndLeave,
    /// The finger lifts: egui counts a click, but clicks no widget.
    Lift,
    /// The finger presses again. A pass of its own, as egui hovers no widget
    /// in a pass where the pointer is released and still down.
    Press,
}

/// Where the selection is on screen, and the look its bubble takes from the
/// text's look.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    selection: Option<Selection>,
    look: Option<Arc<BubbleLook>>,
}

impl Shown {
    const NONE: Self = Self {
        selection: None,
        look: None,
    };
}

/// The box around the rows a selection spans.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Selection {
    rows: Rect,
}

/// The bubble's look: shadcn's tooltip, `bg-primary`,
/// `text-primary-foreground`, `text-xs`, with its arrow.
#[derive(Clone, Debug, PartialEq)]
struct BubbleLook {
    fill: Color32,
    text: Color32,
    radius: f32,
    font: FontId,
    padding: Vec2,
    arrow: Option<f32>,
}

impl BubbleLook {
    fn of(ctx: &Context, look: &Look) -> Self {
        let tokens = &look.tokens;
        Self {
            fill: tokens.primary,
            text: tokens.primary_foreground,
            radius: tokens.part_radius(crate::contract::RadiusStep::Md),
            font: crate::TextSpec {
                size: tokens.text.xs.size.into(),
                ..look.text.clone()
            }
            .font_id(ctx),
            padding: vec2(3.0, 1.5) * f32::from(tokens.spacing),
            arrow: look.tooltip.arrow.map(|arrow| arrow.size.into()),
        }
    }
}

fn hold_id() -> Id {
    crate::key::root_id().with("long-press")
}

fn hold(ctx: &Context) -> Option<Hold> {
    ctx.data(|data| data.get_temp::<Hold>(hold_id()))
}

fn set_hold(ctx: &Context, hold: Option<Hold>) {
    ctx.data_mut(|data| match hold {
        Some(hold) => {
            data.insert_temp(hold_id(), hold);
        }
        None => data.remove::<Hold>(hold_id()),
    });
}

/// Whether the text `text` takes the pointer, clicks and drags alike: a
/// long press selects in it.
pub(crate) fn takes_pointer(ctx: &Context, text: Id) -> bool {
    matches!(
        hold(ctx),
        Some(Hold::Replaying { text: held, .. } | Hold::Selecting { text: held, .. }) if held == text
    )
}

/// Keeps the drag of a long press that selects in the text `text` with it,
/// so egui's own long touch does not end it. The text takes it before it
/// registers, so egui hovers it on the press the hold replays.
pub(crate) fn hold_drag(ctx: &Context, text: Id) {
    if matches!(hold(ctx), Some(Hold::Selecting { text: held, .. }) if held == text)
        && ctx.input(|input| input.pointer.primary_down())
    {
        ctx.set_dragged_id(text);
    }
}

/// Follows a touch on the text `response` is for: one that goes down on it
/// starts the wait.
pub(crate) fn follow(response: &Response) {
    let ctx = &response.ctx;
    register(ctx);
    if matches!(
        hold(ctx),
        Some(Hold::Selecting { .. } | Hold::Replaying { .. })
    ) {
        return;
    }
    if !response.is_pointer_button_down_on() && !crate::draw::press_lands_on_text(ctx, response.id)
    {
        return;
    }
    let press = ctx.input(|input| {
        (input.any_touches() && input.pointer.any_pressed())
            .then(|| {
                input
                    .pointer
                    .press_origin()
                    .zip(input.pointer.press_start_time())
            })
            .flatten()
    });
    if let Some((origin, since)) = press {
        let since = Duration::try_from_secs_f64(since.max(0.0)).unwrap_or_default();
        set_hold(
            ctx,
            Some(Hold::Waiting {
                text: response.id,
                origin,
                since,
            }),
        );
        ctx.request_repaint_after(DEADLINE);
    }
}

/// Notes where the selection a long press makes in the text `text` is: its
/// `galley`, painted with its origin at `origin`, has `range` selected, or
/// for selectable text, whose selection egui keeps, the words from where the
/// finger rested to where it is.
pub(crate) fn place(
    ui: &Ui,
    text: Id,
    (galley, origin): (&Galley, Pos2),
    range: Option<CCursorRange>,
) {
    let ctx = ui.ctx();
    let Some(Hold::Selecting {
        text: held,
        at,
        shown,
    }) = hold(ctx)
    else {
        return;
    };
    if held != text {
        return;
    }
    let range = range.or_else(|| {
        let finger = ctx.input(|input| input.pointer.latest_pos())?;
        let cursor = |point: Pos2| galley.cursor_from_pos(point - origin);
        let [from, to] = CCursorRange::two(cursor(at), cursor(finger)).sorted_cursors();
        Some(CCursorRange::two(
            ccursor_previous_word(galley.text(), from),
            ccursor_next_word(galley.text(), to),
        ))
    });
    let selection = range
        .filter(|range| !range.is_empty())
        .map(|range| selection(galley, origin, range.sorted_cursors()));
    let look = shown
        .look
        .or_else(|| Some(Arc::new(BubbleLook::of(ctx, &crate::NodeUi::node_look(ui)))));
    set_hold(
        ctx,
        Some(Hold::Selecting {
            text,
            at,
            shown: Shown { selection, look },
        }),
    );
}

fn selection(galley: &Galley, origin: Pos2, [first, last]: [CCursor; 2]) -> Selection {
    let [start, end] =
        [first, last].map(|end| galley.pos_from_cursor(end).translate(origin.to_vec2()));
    let x = if start.top() == end.top() {
        start.x_range().union(end.x_range())
    } else {
        galley.rect.translate(origin.to_vec2()).x_range()
    };
    Selection {
        rows: Rect::from_x_y_ranges(x, start.y_range().union(end.y_range())),
    }
}

/// The finger, if it is still down and within the slop of `origin`.
fn resting(ctx: &Context, origin: Pos2) -> Option<Pos2> {
    ctx.input(|input| {
        let down = input.any_touches() && input.pointer.primary_down();
        input
            .pointer
            .latest_pos()
            .filter(|at| down && at.distance(origin) <= SLOP)
    })
}

/// Moves the hold on at the start of a pass.
fn begin_pass(ctx: &Context) {
    let next = match hold(ctx) {
        Some(Hold::Waiting {
            text,
            origin,
            since,
        }) => resting(ctx, origin).map(|at| {
            let held = now(ctx).saturating_sub(since);
            if held >= DEADLINE {
                ctx.request_repaint();
                Hold::Replaying {
                    text,
                    at,
                    step: Step::PressAndLeave,
                }
            } else {
                ctx.request_repaint_after(DEADLINE.saturating_sub(held));
                Hold::Waiting {
                    text,
                    origin,
                    since,
                }
            }
        }),
        Some(Hold::Selecting { text, shown, .. })
            if !ctx.input(|input| input.pointer.primary_down()) =>
        {
            Some(Hold::Selected {
                text,
                shown,
                copy: None,
                bubble: None,
            })
        }
        Some(Hold::Selected { bubble, .. }) if dismissed(ctx, bubble) => {
            clear_text_selection(ctx);
            None
        }
        held => held,
    };
    set_hold(ctx, next);
}

/// Whether this pass's input ends a selection a long press made: a press
/// anywhere but on its bubble, or typing.
fn dismissed(ctx: &Context, bubble: Option<Rect>) -> bool {
    ctx.input(|input| {
        let pressed_elsewhere = input.pointer.any_pressed()
            && input
                .pointer
                .press_origin()
                .is_none_or(|at| !bubble.is_some_and(|bubble| bubble.contains(at)));
        let typed = input
            .events
            .iter()
            .any(|event| matches!(event, Event::Text(_) | Event::Key { pressed: true, .. }));
        pressed_elsewhere || typed
    })
}

/// Clears the selection in selectable text. A press on other selectable text
/// keeps egui's, as a click there could begin a drag that extends it.
fn clear_text_selection(ctx: &Context) {
    crate::text_select::clear(ctx);
}

/// Takes the next step of replaying a held finger, around the pass's own
/// input. A finger that lifts meanwhile ends the hold.
fn replay(ctx: &Context, input: &mut RawInput) {
    let Some(Hold::Replaying { text, at, step }) = hold(ctx) else {
        return;
    };
    let lifted = input.events.iter().any(|event| {
        matches!(
            event,
            Event::PointerGone | Event::PointerButton { pressed: false, .. }
        )
    });
    if lifted {
        set_hold(ctx, None);
        return;
    }
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let next = match step {
        Step::PressAndLeave => {
            input.events.insert(0, button(true));
            input.events.push(Event::PointerGone);
            Hold::Replaying {
                text,
                at,
                step: Step::Lift,
            }
        }
        Step::Lift => {
            input.events.insert(0, button(false));
            Hold::Replaying {
                text,
                at,
                step: Step::Press,
            }
        }
        Step::Press => {
            input.events.insert(0, button(true));
            Hold::Selecting {
                text,
                at,
                shown: Shown::NONE,
            }
        }
    };
    set_hold(ctx, Some(next));
    ctx.request_repaint();
}

/// Keeps what egui reports as selected once the finger has lifted, for the
/// bubble to copy.
fn note_settled(ctx: &Context, output: &FullOutput) {
    let Some(Hold::Selected {
        text,
        shown,
        bubble,
        ..
    }) = hold(ctx)
    else {
        return;
    };
    let settled = output
        .platform_output
        .commands
        .iter()
        .rev()
        .find_map(|command| match command {
            OutputCommand::TextSelectionSettled(text) => Some(text.clone()),
            _ => None,
        });
    if let Some(copy) = settled {
        set_hold(
            ctx,
            Some(Hold::Selected {
                text,
                shown,
                copy: Some(copy),
                bubble,
            }),
        );
        ctx.request_repaint();
    }
}

/// Shows the Copy bubble of a selection a long press made, once a
/// pass: from the draw, as a plugin's end of pass may not add widgets.
pub(crate) fn show(ctx: &Context) {
    let pass = ctx.cumulative_pass_nr();
    let shown_id = hold_id().with("shown-in-pass");
    let again = ctx.data_mut(|data| {
        let again = data.get_temp::<u64>(shown_id) == Some(pass);
        data.insert_temp(shown_id, pass);
        again
    });
    if again {
        return;
    }
    let Some(Hold::Selected {
        shown: Shown {
            selection: Some(selection),
            look,
        },
        copy,
        ..
    }) = hold(ctx)
    else {
        return;
    };
    let Some(look) = look else {
        return;
    };
    let Some(copy) = copy else {
        return;
    };
    let bubble = show_bubble(ctx, &look, selection.rows);
    crate::text_select::chrome_shown(ctx);
    if bubble.clicked {
        ctx.copy_text(copy);
        set_hold(ctx, None);
        return;
    }
    if let Some(Hold::Selected {
        text, shown, copy, ..
    }) = hold(ctx)
    {
        set_hold(
            ctx,
            Some(Hold::Selected {
                text,
                shown,
                copy,
                bubble: Some(bubble.rect),
            }),
        );
    }
}

struct BubbleResponse {
    rect: Rect,
    clicked: bool,
}

/// Shows the bubble above `rows`, or below them where there is no room
/// above.
fn show_bubble(ctx: &Context, look: &BubbleLook, rows: Rect) -> BubbleResponse {
    let galley = ctx
        .fonts_mut(|fonts| fonts.layout_no_wrap("Copy".to_owned(), look.font.clone(), look.text));
    let size = galley.size() + 2.0 * look.padding;
    let arrow = look.arrow.unwrap_or(0.0);
    let screen = ctx.content_rect().shrink(MARGIN);
    let above = rows.top() - GAP - arrow - size.y;
    let (top, points_down) = if above >= screen.top() {
        (above, true)
    } else {
        (rows.bottom() + GAP + arrow, false)
    };
    let left = (rows.center().x - size.x / 2.0)
        .min(screen.right() - size.x)
        .max(screen.left());
    let rect = Rect::from_min_size(pos2(left, top).round(), size);
    let response = egui::Area::new(hold_id().with("bubble"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let painter = ui.painter();
            painter.rect_filled(rect, look.radius, look.fill);
            if arrow > 0.0 {
                let x = crate::finite::clamp(
                    rows.center().x,
                    rect.left() + look.radius + arrow,
                    rect.right() - look.radius - arrow,
                );
                let (base, tip) = if points_down {
                    (rect.bottom(), rect.bottom() + arrow)
                } else {
                    (rect.top(), rect.top() - arrow)
                };
                painter.add(Shape::convex_polygon(
                    vec![pos2(x - arrow, base), pos2(x, tip), pos2(x + arrow, base)],
                    look.fill,
                    Stroke::NONE,
                ));
            }
            painter.galley(rect.min + look.padding, galley, look.text);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Copy"));
            response
        })
        .inner;
    BubbleResponse {
        rect: response.rect,
        clicked: response.clicked(),
    }
}

struct LongPress;

impl egui::Plugin for LongPress {
    fn debug_name(&self) -> &'static str {
        "eggshell-ui long press"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        replay(ctx, input);
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        begin_pass(ui.ctx());
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) {
        note_settled(ctx, output);
    }
}

fn register(ctx: &Context) {
    if ctx.plugin_opt::<LongPress>().is_none() {
        ctx.add_plugin(LongPress);
    }
}
