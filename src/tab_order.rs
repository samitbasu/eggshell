//! Tab follows layout order while `z` decides painting and hit-testing, as
//! Tab follows the DOM in a browser whatever the `z-index`.
//!
//! egui's Tab visits widgets in the order they register, and its hit test
//! takes the last registered as the topmost, so the draw walk registers in
//! paint order. Where a node's children paint out of layout order the walk
//! notes, per child, how many widgets it registered: enough to put the
//! layer's registrations back in layout order. At the start of a pass, a
//! Tab from a widget whose neighbour in layout order is not its neighbour
//! in registration order is moved here; one that leaves its layer is left
//! to egui from the layer's edge, and where egui enters such a layer at its
//! first or last registration the focus is put on its first or last in
//! layout order.

use std::collections::HashMap;
use std::ops::Range;

use egui::{Context, FocusDirection, Id, Key, LayerId, Modifiers, WidgetRect};

/// The children of one node, in the order their widgets registered, with
/// how many each registered, from the `start`th registration of `layer`.
#[derive(Clone, Debug)]
pub(crate) struct Reorder {
    layer: LayerId,
    start: usize,
    blocks: Vec<Block>,
}

#[derive(Clone, Copy, Debug)]
struct Block {
    /// The child's place among its siblings in layout order.
    rank: usize,
    len: usize,
}

impl Reorder {
    pub(crate) fn new(layer: LayerId, start: usize) -> Self {
        Self {
            layer,
            start,
            blocks: Vec::new(),
        }
    }

    /// Notes that the child `rank` registered the widgets up to `end`.
    pub(crate) fn push(&mut self, rank: usize, end: usize) {
        let len = end.saturating_sub(self.end());
        self.blocks.push(Block { rank, len });
    }

    fn end(&self) -> usize {
        self.start
            .saturating_add(self.blocks.iter().map(|block| block.len).sum())
    }

    fn span(&self) -> Range<usize> {
        self.start..self.end()
    }
}

/// The registrations `range` of `layer`, in layout order. `reorders` are
/// those of the walk that registered them, children before their parents.
pub(crate) fn layout_order(
    reorders: &[Reorder],
    layer: LayerId,
    range: Range<usize>,
) -> Vec<usize> {
    let mut order: Vec<usize> = range.clone().collect();
    for reorder in reorders {
        let span = reorder.span();
        if reorder.layer != layer || span.start < range.start || span.end > range.end {
            continue;
        }
        let at = span.start - range.start;
        let Some(segment) = order.get_mut(at..at + span.len()) else {
            continue;
        };
        let mut pieces = Vec::with_capacity(reorder.blocks.len());
        let mut rest: &[usize] = segment;
        for block in &reorder.blocks {
            let (piece, after) = rest.split_at(block.len.min(rest.len()));
            pieces.push((block.rank, piece));
            rest = after;
        }
        pieces.sort_by_key(|&(rank, _)| rank);
        let sorted: Vec<usize> = pieces
            .into_iter()
            .flat_map(|(_, piece)| piece)
            .copied()
            .collect();
        segment.copy_from_slice(&sorted);
    }
    order
}

/// The reorders of each layer in the pass that wrote them.
#[derive(Clone, Default)]
struct Recorded {
    pass: u64,
    by_layer: HashMap<LayerId, Vec<Reorder>>,
}

fn recorded_id(ctx: &Context) -> Id {
    crate::key::viewport_id(ctx, "tab-order")
}

/// Adds a layout's reorders of this pass to the context's.
pub(crate) fn store(ctx: &Context, reorders: Vec<Reorder>) {
    let pass = ctx.cumulative_pass_nr();
    let key = recorded_id(ctx);
    ctx.data_mut(|data| {
        let recorded = data.get_temp_mut_or_default::<Recorded>(key);
        if recorded.pass != pass {
            recorded.by_layer.clear();
            recorded.pass = pass;
        }
        for reorder in reorders {
            recorded
                .by_layer
                .entry(reorder.layer)
                .or_default()
                .push(reorder);
        }
    });
}

/// The last pass's widgets of `layer` in layout order, or `None` where that
/// is the order they registered in.
pub(crate) fn last_pass_widgets(ctx: &Context, layer: LayerId) -> Option<Vec<WidgetRect>> {
    let (pass, key) = (ctx.cumulative_pass_nr(), recorded_id(ctx));
    let reorders = ctx.data(|data| {
        data.get_temp::<Recorded>(key)
            .filter(|recorded| recorded.pass.saturating_add(1) == pass)
            .and_then(|recorded| recorded.by_layer.get(&layer).cloned())
    })?;
    ctx.viewport(|viewport| {
        let widgets = viewport
            .prev_pass
            .widgets
            .layers()
            .find(|(candidate, _)| **candidate == layer)?
            .1;
        Some(
            layout_order(&reorders, layer, 0..widgets.len())
                .into_iter()
                .filter_map(|at| widgets.get(at).copied())
                .collect(),
        )
    })
}

/// The last pass's widgets of `layer`, in layout order.
pub(crate) fn last_pass_in_layout_order(ctx: &Context, layer: LayerId) -> Option<Vec<WidgetRect>> {
    last_pass_widgets(ctx, layer).or_else(|| {
        ctx.viewport(|viewport| {
            viewport
                .prev_pass
                .widgets
                .layers()
                .find(|(candidate, _)| **candidate == layer)
                .map(|(_, widgets)| widgets.to_vec())
        })
    })
}

fn stops(widgets: &[WidgetRect]) -> Vec<Id> {
    widgets
        .iter()
        .filter(|widget| widget.enabled && widget.sense.is_focusable())
        .map(|widget| widget.id)
        .collect()
}

/// The Tab stops of the layer `widget` registered in last pass, in layout
/// order then in registration order, where the two differ.
fn orders_around(ctx: &Context, widget: Id) -> Option<(Vec<Id>, Vec<Id>)> {
    let (layer, _) = ctx.viewport(|viewport| viewport.prev_pass.widgets.order(widget))?;
    let laid_out = stops(&last_pass_widgets(ctx, layer)?);
    let registered = ctx.viewport(|viewport| {
        stops(
            &viewport
                .prev_pass
                .widgets
                .get_layer(layer)
                .copied()
                .collect::<Vec<_>>(),
        )
    });
    Some((laid_out, registered))
}

/// A Tab left to egui in the pass it was pressed: where egui puts the focus
/// is checked at the start of the next.
#[derive(Clone, Copy)]
struct LeftToEgui {
    pass: u64,
    direction: FocusDirection,
    /// Whether it has waited a pass already for egui to give the focus on.
    waited: bool,
}

fn left_id(ctx: &Context) -> Id {
    crate::key::viewport_id(ctx, "tab-left-to-egui")
}

/// Notes that this pass's Tab, in `direction`, is egui's to move.
pub(crate) fn leave_to_egui(ctx: &Context, direction: FocusDirection) {
    let left = LeftToEgui {
        pass: ctx.cumulative_pass_nr(),
        direction,
        waited: false,
    };
    let key = left_id(ctx);
    ctx.data_mut(|data| data.insert_temp(key, left));
}

/// Moves this pass's Tab from `focused` where its layout order and its
/// registration order disagree.
pub(crate) fn route(ctx: &Context, focused: Id, direction: FocusDirection) {
    let Some((laid_out, registered)) = orders_around(ctx, focused) else {
        leave_to_egui(ctx, direction);
        return;
    };
    let neighbour = |order: &[Id]| {
        let at = order.iter().position(|&id| id == focused)?;
        match direction {
            FocusDirection::Next => order.get(at.checked_add(1)?).copied(),
            FocusDirection::Previous => order.get(at.checked_sub(1)?).copied(),
            _ => None,
        }
    };
    if laid_out.iter().all(|&id| id != focused) {
        leave_to_egui(ctx, direction);
        return;
    }
    match neighbour(&laid_out) {
        Some(target) if Some(target) == neighbour(&registered) => leave_to_egui(ctx, direction),
        Some(target) => {
            let modifiers = match direction {
                FocusDirection::Previous => Modifiers::SHIFT,
                _ => Modifiers::NONE,
            };
            ctx.input_mut(|input| input.consume_key(modifiers, Key::Tab));
            ctx.memory_mut(|memory| {
                memory.request_focus(target);
                memory.move_focus(FocusDirection::None);
            });
        }
        None => {
            let edge = match direction {
                FocusDirection::Previous => registered.first(),
                _ => registered.last(),
            };
            if let Some(&edge) = edge {
                ctx.memory_mut(|memory| memory.request_focus(edge));
            }
            leave_to_egui(ctx, direction);
        }
    }
}

/// Puts the focus that egui's Tab of the last pass brought into a layer at
/// its first (or, going back, last) registration on the layer's first (or
/// last) in layout order. Run at the start of a pass, before any widget.
pub(crate) fn settle(ctx: &Context) {
    let key = left_id(ctx);
    let Some(left) = ctx.data_mut(|data| {
        let left = data.get_temp::<LeftToEgui>(key);
        data.remove::<LeftToEgui>(key);
        left
    }) else {
        return;
    };
    if left.pass.saturating_add(1) != ctx.cumulative_pass_nr() {
        return;
    }
    let Some(focused) = ctx.memory(egui::Memory::focused) else {
        if !left.waited && left.direction == FocusDirection::Next {
            let waiting = LeftToEgui {
                pass: ctx.cumulative_pass_nr(),
                waited: true,
                ..left
            };
            ctx.data_mut(|data| data.insert_temp(key, waiting));
        }
        return;
    };
    let Some((laid_out, registered)) = orders_around(ctx, focused) else {
        return;
    };
    let (entered, wanted) = match left.direction {
        FocusDirection::Next => (registered.first(), laid_out.first()),
        FocusDirection::Previous => (registered.last(), laid_out.last()),
        _ => return,
    };
    if entered == Some(&focused)
        && let Some(&wanted) = wanted
        && wanted != focused
    {
        ctx.memory_mut(|memory| memory.request_focus(wanted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer() -> LayerId {
        LayerId::background()
    }

    fn reorder(start: usize, blocks: &[(usize, usize)]) -> Reorder {
        let mut reorder = Reorder::new(layer(), start);
        let mut end = start;
        for &(rank, len) in blocks {
            end += len;
            reorder.push(rank, end);
        }
        reorder
    }

    #[test]
    fn a_raised_child_goes_back_to_its_place() {
        // Children 1, 3 and 2 (raised) registered 2, 1 and 3 widgets after
        // their parent's one.
        let reorders = [reorder(1, &[(1, 2), (3, 1), (2, 3)])];
        assert_eq!(
            layout_order(&reorders, layer(), 0..7),
            [0, 1, 2, 4, 5, 6, 3]
        );
    }

    #[test]
    fn nested_reorders_apply_inside_out() {
        // The raised child (rank 2) registered two widgets of its own, then
        // painted its raised child (rank 5) before that one's sibling (rank 4).
        let reorders = [reorder(2, &[(5, 2), (4, 1)]), reorder(0, &[(2, 5), (1, 1)])];
        assert_eq!(layout_order(&reorders, layer(), 0..6), [5, 0, 1, 4, 2, 3]);
    }

    #[test]
    fn reorders_outside_the_range_or_layer_are_left_out() {
        let reorders = [
            reorder(0, &[(2, 1), (1, 1)]),
            Reorder {
                layer: LayerId::debug(),
                ..reorder(2, &[(2, 1), (1, 1)])
            },
        ];
        assert_eq!(layout_order(&reorders, layer(), 1..4), [1, 2, 3]);
        assert_eq!(layout_order(&reorders, layer(), 0..4), [1, 0, 2, 3]);
    }
}
