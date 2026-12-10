//! Where Tab starts from when nothing has focus: after a click, from the
//! point clicked, as a browser's sequential focus navigation starting point
//! does. egui's Tab with no focus goes to the first focusable widget of the
//! whole window, so a reader who clicks into a page's text and presses Tab
//! would start over at the top of the page instead of at the next link.
//!
//! The smallest widget under the press stands for the point in the widgets'
//! layout order, which is the order Tab follows: a container such as a scrolling
//! list registers its own widget after its contents. Tab
//! moves to the first focusable widget after it, except those inside it that
//! come before the point; Shift+Tab to the last before it, counting those.

use egui::{Context, FocusDirection, Id, LayerId, Pos2, Rect, WidgetRect};

#[derive(Clone, Copy, Debug)]
struct Start {
    at: Pos2,
    layer: LayerId,
    widget: Id,
    rect: Rect,
}

struct TabStart;

impl egui::Plugin for TabStart {
    fn debug_name(&self) -> &'static str {
        "eggshell-ui tab start"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let key = start_id(ctx);
        if let Some(start) = pressed(ctx) {
            ctx.data_mut(|data| data.insert_temp(key, start));
        }
        let direction = ctx.input(|input| {
            if !input.key_pressed(egui::Key::Tab) {
                None
            } else if input.modifiers.is_none() {
                Some(FocusDirection::Next)
            } else if input.modifiers.shift_only() {
                Some(FocusDirection::Previous)
            } else {
                None
            }
        });
        crate::tab_order::settle(ctx);
        let Some(direction) = direction else { return };
        if let Some(focused) = ctx.memory(egui::Memory::focused) {
            crate::tab_order::route(ctx, focused, direction);
            return;
        }
        let target = ctx
            .data(|data| data.get_temp::<Start>(key))
            .and_then(|start| {
                let widgets = crate::tab_order::last_pass_in_layout_order(ctx, start.layer)?;
                next(&widgets, start, direction)
            });
        match target {
            Some(target) => ctx.memory_mut(|memory| {
                memory.request_focus(target);
                memory.move_focus(FocusDirection::None);
            }),
            None => crate::tab_order::leave_to_egui(ctx, direction),
        }
    }
}

fn start_id(ctx: &Context) -> Id {
    crate::key::viewport_id(ctx, "tab-start")
}

/// The point a press began this pass, and the widget it fell on, as the
/// last pass drew them.
fn pressed(ctx: &Context) -> Option<Start> {
    let at = ctx.input(|input| {
        input
            .pointer
            .any_pressed()
            .then(|| input.pointer.interact_pos())
            .flatten()
    })?;
    let layer = ctx.layer_id_at(at)?;
    ctx.viewport(|viewport| {
        let widgets = viewport
            .prev_pass
            .widgets
            .layers()
            .find(|(candidate, _)| **candidate == layer)?
            .1;
        let under = widgets
            .iter()
            .filter(|widget| widget.interact_rect.contains(at))
            .min_by(|a, b| a.interact_rect.area().total_cmp(&b.interact_rect.area()))?;
        Some(Start {
            at,
            layer,
            widget: under.id,
            rect: under.interact_rect,
        })
    })
}

/// The widget Tab (or Shift+Tab, by `direction`) moves to from `start`,
/// among `widgets` in layout order.
fn next(widgets: &[WidgetRect], start: Start, direction: FocusDirection) -> Option<Id> {
    let anchor = widgets
        .iter()
        .position(|widget| widget.id == start.widget)?;
    let before_point = |rect: Rect| {
        start.rect.contains(rect.center())
            && (rect.bottom() <= start.at.y
                || (rect.top() <= start.at.y && rect.center().x < start.at.x))
    };
    let mut candidates = widgets
        .iter()
        .enumerate()
        .filter(|(_, widget)| widget.enabled && widget.sense.is_focusable())
        .map(|(at, widget)| (at, widget.id, before_point(widget.rect)));
    match direction {
        FocusDirection::Next => candidates
            .find(|&(at, _, before)| at > anchor && !before)
            .map(|(_, id, _)| id),
        FocusDirection::Previous => candidates
            .rfind(|&(at, _, before)| at < anchor || before)
            .map(|(_, id, _)| id),
        _ => None,
    }
}

/// Keeps where Tab starts from in every pass of `ctx`.
pub(crate) fn register(ctx: &Context) {
    if ctx.plugin_opt::<TabStart>().is_none() {
        ctx.add_plugin(TabStart);
    }
}
