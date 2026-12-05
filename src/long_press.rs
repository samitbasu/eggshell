//! A finger held still on text selects the word under it, as a phone's
//! browser does, and once it lifts a Copy bubble shows above the selection.
//!
//! egui selects a word on the second press of a double click, and a drag
//! from there extends the selection by words, in a text field and across
//! selectable text alike. Once a touch has been held still on text for
//! [`DEADLINE`], the next pass lifts the finger and presses it again where it
//! is (the plugin's `input_hook`), and egui takes the hold for that second
//! press. The text takes drags from the pass before the second press until
//! the finger lifts, so moving extends the selection instead of scrolling.
//!
//! The bubble copies the text egui reports as the settled selection
//! (`OutputCommand::TextSelectionSettled`), read in the plugin's
//! `output_hook`: egui keeps the selection of selectable text to itself.

use core::time::Duration;
use std::sync::Arc;

use egui::text::CCursor;
use egui::text_selection::CCursorRange;
use egui::text_selection::text_cursor_state::{ccursor_next_word, ccursor_previous_word};
use egui::{
    Color32, Context, CornerRadius, Event, FontId, FullOutput, Galley, Id, Modifiers, Order,
    OutputCommand, PointerButton, Pos2, RawInput, Rect, Response, Sense, Shadow, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::contract::Style;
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
    /// The finger rested past the deadline at `at`: the next pass presses
    /// there again.
    Due { text: Id, at: Pos2 },
    /// The text took the second press, and selects by words until the
    /// finger lifts.
    Selecting { text: Id, at: Pos2, shown: Shown },
    /// The finger lifted: the bubble shows once egui reports what is
    /// selected.
    Selected {
        shown: Shown,
        copy: Option<String>,
        bubble: Option<Rect>,
    },
}

/// Where the selection is on screen, and the look its bubble takes from the
/// text's style.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    selection: Option<Selection>,
    look: Option<Arc<Look>>,
}

impl Shown {
    const NONE: Self = Self {
        selection: None,
        look: None,
    };
}

/// The ends of a selection, each the caret's rect there, and the box around
/// its rows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Selection {
    ends: [Rect; 2],
    rows: Rect,
}

/// TODO(#586): candidate looks, until the user picks one.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Candidate {
    /// No bubble and no handles.
    Nothing,
    /// shadcn's tooltip: `bg-primary`, `text-primary-foreground`, `text-xs`,
    /// with its arrow.
    #[default]
    TooltipBubble,
    /// shadcn's popover: `bg-popover`, a border and `shadow-md`, `text-sm`.
    PopoverBubble,
    /// Handles at the selection's ends, no bubble.
    Handles,
    /// The tooltip bubble and the handles.
    TooltipBubbleAndHandles,
}

impl Candidate {
    fn bubble(self) -> Option<Bubble> {
        match self {
            Self::TooltipBubble | Self::TooltipBubbleAndHandles => Some(Bubble::Tooltip),
            Self::PopoverBubble => Some(Bubble::Popover),
            Self::Nothing | Self::Handles => None,
        }
    }

    fn handles(self) -> bool {
        matches!(self, Self::Handles | Self::TooltipBubbleAndHandles)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bubble {
    Tooltip,
    Popover,
}

fn candidate_id() -> Id {
    crate::key::root_id().with("long-press-candidate")
}

/// TODO(#586): shows `candidate`'s look in `ctx`, until the user picks one.
#[doc(hidden)]
pub fn set_candidate(ctx: &Context, candidate: Candidate) {
    ctx.data_mut(|data| data.insert_temp(candidate_id(), candidate));
}

fn candidate(ctx: &Context) -> Candidate {
    ctx.data(|data| data.get_temp(candidate_id()))
        .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq)]
struct Look {
    fill: Color32,
    text: Color32,
    border: Stroke,
    shadow: Shadow,
    radius: f32,
    font: FontId,
    padding: Vec2,
    arrow: Option<f32>,
    handle: Color32,
}

impl Look {
    fn of(ctx: &Context, style: &Style, bubble: Bubble) -> Self {
        let tokens = &style.tokens;
        let units = |units: Vec2| units * f32::from(tokens.spacing);
        let font = |size: crate::contract::TextSize| {
            crate::TextSpec {
                size: size.size,
                ..style.text.clone()
            }
            .font_id(ctx)
        };
        let handle = tokens.primary;
        match bubble {
            Bubble::Tooltip => Self {
                fill: tokens.primary,
                text: tokens.primary_foreground,
                border: Stroke::NONE,
                shadow: Shadow::NONE,
                radius: tokens.radius.md(),
                font: font(tokens.text.xs),
                padding: units(vec2(3.0, 1.5)),
                arrow: style.tooltip.arrow.map(|arrow| arrow.size),
                handle,
            },
            Bubble::Popover => Self {
                fill: tokens.popover,
                text: tokens.popover_foreground,
                border: Stroke::new(1.0, tokens.border),
                shadow: tokens.shadow_md,
                radius: tokens.radius.md(),
                font: font(tokens.text.sm),
                padding: units(vec2(3.0, 1.5)),
                arrow: None,
                handle,
            },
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

/// Whether the text `text` takes drags: a long press selects in it.
pub(crate) fn takes_drags(ctx: &Context, text: Id) -> bool {
    matches!(
        hold(ctx),
        Some(Hold::Due { text: held, .. } | Hold::Selecting { text: held, .. }) if held == text
    )
}

/// Follows a touch on the text `response` is for: one that goes down on it
/// starts the wait, and while a long press selects in it, its drag stays
/// with it, so egui's own long touch does not end it.
pub(crate) fn follow(response: &Response) {
    let ctx = &response.ctx;
    register(ctx);
    match hold(ctx) {
        Some(Hold::Selecting { text, .. }) => {
            if text == response.id && ctx.input(|input| input.pointer.primary_down()) {
                ctx.set_dragged_id(text);
            }
            return;
        }
        Some(Hold::Due { .. }) => return,
        _ => {}
    }
    if !response.is_pointer_button_down_on() {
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
    let bubble = candidate(ctx).bubble().unwrap_or(Bubble::Tooltip);
    let look = shown.look.or_else(|| {
        Some(Arc::new(Look::of(
            ctx,
            &crate::NodeUi::node_style(ui),
            bubble,
        )))
    });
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
    let ends = [first, last].map(|end| galley.pos_from_cursor(end).translate(origin.to_vec2()));
    let [start, end] = ends;
    let x = if start.top() == end.top() {
        start.x_range().union(end.x_range())
    } else {
        galley.rect.translate(origin.to_vec2()).x_range()
    };
    Selection {
        ends,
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
                Hold::Due { text, at }
            } else {
                ctx.request_repaint_after(DEADLINE.saturating_sub(held));
                Hold::Waiting {
                    text,
                    origin,
                    since,
                }
            }
        }),
        Some(Hold::Selecting { shown, .. }) if !ctx.input(|input| input.pointer.primary_down()) => {
            Some(Hold::Selected {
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
    ctx.plugin::<egui::text_selection::LabelSelectionState>()
        .lock()
        .clear_selection();
}

/// Lifts and presses the finger again where it rests, before the pass's own
/// input, once the hold is due.
fn repress(ctx: &Context, input: &mut RawInput) {
    let Some(Hold::Due { text, at }) = hold(ctx) else {
        return;
    };
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    input.events.splice(0..0, [button(false), button(true)]);
    set_hold(
        ctx,
        Some(Hold::Selecting {
            text,
            at,
            shown: Shown::NONE,
        }),
    );
}

/// Keeps what egui reports as selected once the finger has lifted, for the
/// bubble to copy.
fn note_settled(ctx: &Context, output: &FullOutput) {
    let Some(Hold::Selected { shown, bubble, .. }) = hold(ctx) else {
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
                shown,
                copy: Some(copy),
                bubble,
            }),
        );
        ctx.request_repaint();
    }
}

/// Shows the bubble and the handles of a selection a long press made, once a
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
    let layer = egui::LayerId::new(Order::Tooltip, hold_id().with("handles"));
    if candidate(ctx).handles() {
        paint_handles(&ctx.layer_painter(layer), selection, look.handle);
    }
    let Some(copy) = copy.filter(|_| candidate(ctx).bubble().is_some()) else {
        return;
    };
    let bubble = show_bubble(ctx, &look, selection.rows);
    if bubble.clicked {
        ctx.copy_text(copy);
        set_hold(ctx, None);
        return;
    }
    if let Some(Hold::Selected { shown, copy, .. }) = hold(ctx) {
        set_hold(
            ctx,
            Some(Hold::Selected {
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
fn show_bubble(ctx: &Context, look: &Look, rows: Rect) -> BubbleResponse {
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
            painter.add(look.shadow.as_shape(rect, CornerRadius::from(look.radius)));
            painter.rect(
                rect,
                look.radius,
                look.fill,
                look.border,
                StrokeKind::Inside,
            );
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

/// The handles at a selection's ends, as iOS draws them: a bar the height
/// of the row with a knob above the start and below the end.
fn paint_handles(painter: &egui::Painter, selection: Selection, color: Color32) {
    let [start, end] = selection.ends;
    for (end, knob) in [(start, start.top()), (end, end.bottom())] {
        let bar = Rect::from_x_y_ranges(end.left() - 1.0..=end.left() + 1.0, end.y_range());
        painter.rect_filled(bar, 0.0, color);
        painter.circle_filled(pos2(end.left(), knob), 4.5, color);
    }
}

struct LongPress;

impl egui::Plugin for LongPress {
    fn debug_name(&self) -> &'static str {
        "eggshell-ui long press"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        repress(ctx, input);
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
