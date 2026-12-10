//! Groups of items on the page that the arrow keys move the focus through:
//! a tab list, a radio group ([`NodeHandle::nav`](crate::NodeHandle::nav)).
//!
//! A group is one Tab stop unless it keeps every item one
//! ([`TabStops::Every`]). While the focus is on one of its items, that item
//! is the stop; otherwise the item marked selected is, or, with none, the
//! first enabled item. The other items are left out of the Tab order, so the
//! stop is settled before the frame's widgets are drawn: the arrow keys move
//! the focus first, and the item they reach is focusable in the same frame.

use std::collections::HashSet;

use egui::{Context, Id, Key, Modifiers, Rect};

use crate::kept::Handle;
use crate::nodes::Nodes;
use crate::overlay::{Nav, Shown, TabStops, Wrap};
use crate::owned::Mark;
use crate::pipeline::PlacedNode;

/// What a node declared with [`NodeHandle::nav`](crate::NodeHandle::nav)
/// does with its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Group {
    pub(crate) nav: Nav,
    pub(crate) wrap: Wrap,
    pub(crate) follows: Follows,
    pub(crate) stops: TabStops,
}

impl Group {
    /// A group that navigates as `nav`: an accordion's headers
    /// ([`Nav::Column`]) are each a Tab stop, the others one. A tree's
    /// arrows stop at its ends.
    pub(crate) fn new(nav: Nav) -> Self {
        let stops = match nav {
            Nav::Column => TabStops::Every,
            _ => TabStops::One,
        };
        let wrap = match nav {
            Nav::Tree => Wrap::Stop,
            _ => Wrap::default(),
        };
        Self {
            nav,
            wrap,
            follows: Follows::Focus,
            stops,
        }
    }
}

/// Where a row of a tree ([`Nav::Tree`]) is: the row of the folder it is
/// in, and what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TreeLink {
    pub(crate) parent: Option<Id>,
    pub(crate) branch: Branch,
}

/// Whether a tree's row holds rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(feature = "disclosure"),
    expect(dead_code, reason = "only the disclosure feature's tree has rows")
)]
pub(crate) enum Branch {
    /// A file.
    Leaf,
    /// A folder, open or closed.
    Folder(Shown),
}

impl TreeLink {
    /// The row Left or Right moves the focus to from the row `id`, whose
    /// next row is `next`, taking the key, or none. Right on a closed folder
    /// and Left on an open one are left to the row, which opens or closes it.
    fn moved(self, ctx: &Context, id: Id, next: Option<&Item>) -> Option<Id> {
        let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        match self.branch {
            Branch::Folder(Shown::Closed) => {}
            Branch::Folder(Shown::Open) => {
                if take(Key::ArrowRight) {
                    return next
                        .filter(|next| next.tree.is_some_and(|link| link.parent == Some(id)))
                        .map(|next| next.id);
                }
                return None;
            }
            Branch::Leaf => {
                take(Key::ArrowRight);
            }
        }
        if take(Key::ArrowLeft) {
            return self.parent;
        }
        None
    }
}

/// What reaching an item with an arrow key does besides focusing it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Follows {
    /// Nothing: Enter or Space activates it.
    #[default]
    Focus,
    /// It activates the item, as a click would.
    Selection,
}

/// A group of a laid-out frame and its items, in paint order.
struct Placed {
    group: Group,
    items: Vec<Item>,
}

struct Item {
    id: Id,
    rect: Rect,
    selected: bool,
    enabled: bool,
    tree: Option<TreeLink>,
}

impl Placed {
    /// The row a tree's Left or Right moves the focus to from `focused`.
    fn tree_move(&self, ctx: &Context, focused: Id) -> Option<Id> {
        if self.group.nav != Nav::Tree {
            return None;
        }
        let at = self.items.iter().position(|item| item.id == focused)?;
        let item = self.items.get(at)?;
        item.tree?.moved(ctx, item.id, self.items.get(at + 1))
    }

    fn enabled(&self) -> Vec<(Id, Rect)> {
        self.items
            .iter()
            .filter(|item| item.enabled)
            .map(|item| (item.id, item.rect))
            .collect()
    }

    /// The item that is the group's Tab stop while `focused` has the focus.
    fn stop(&self, focused: Option<Id>) -> Option<Id> {
        let enabled = || self.items.iter().filter(|item| item.enabled);
        enabled()
            .find(|item| Some(item.id) == focused)
            .or_else(|| enabled().find(|item| item.selected))
            .or_else(|| enabled().next())
            .map(|item| item.id)
    }
}

/// The indices of the items under the node at `first`, an overlay's root
/// or a group: the nodes with an item role, leaving out the items of a group
/// nested under it, which are that group's.
pub(crate) fn items_under(nodes: &Nodes, first: usize) -> Vec<usize> {
    let span = nodes.span(first);
    let mut items = Vec::new();
    let mut at = span.start.saturating_add(1);
    while at < span.end {
        let Some(node) = nodes.get(at) else { break };
        if node.group().is_some() {
            at = node.end.max(at.saturating_add(1));
            continue;
        }
        if node.is_item() && node.id().is_some() {
            items.push(at);
        }
        at = at.saturating_add(1);
    }
    items
}

/// Whether the node at `index` and every node above it up to the one at
/// `top` take input.
fn live(nodes: &Nodes, top: usize, index: usize) -> bool {
    let inert = |node: Option<&PlacedNode>| node.is_some_and(PlacedNode::is_inert);
    !inert(nodes.get(index))
        && !nodes
            .ancestors(index)
            .take_while(|&above| above >= top)
            .any(|above| inert(nodes.get(above)))
}

fn placed(nodes: &Nodes) -> Vec<Placed> {
    nodes
        .iter()
        .enumerate()
        .filter_map(|(index, node)| Some((index, node.group()?)))
        .filter(|(_, group)| group.nav.on_page())
        .map(|(index, group)| Placed {
            group,
            items: items_under(nodes, index)
                .into_iter()
                .filter_map(|at| {
                    let node = nodes.get(at)?;
                    Some(Item {
                        id: node.id()?,
                        rect: node.rect(),
                        selected: node.selection() == Some(Mark::On),
                        enabled: node.senses() && live(nodes, index, at),
                        tree: node.description().and_then(|d| d.tree),
                    })
                })
                .collect(),
        })
        .collect()
}

/// Moves the focus on the frame's arrow key within the group that holds it,
/// and answers the items that are not their group's Tab stop. Run before the
/// frame's widgets.
pub(crate) fn settle(ctx: &Context, kept: &Handle, nodes: &Nodes) -> HashSet<Id> {
    let groups = placed(nodes);
    let focused = ctx.memory(|memory| memory.focused());
    if let Some(focused) = focused
        && let Some(group) = groups
            .iter()
            .find(|group| group.items.iter().any(|item| item.id == focused))
        && let Some(to) = crate::nav::rove(
            ctx,
            (group.group.nav, group.group.wrap),
            &group.enabled(),
            focused,
        )
        .or_else(|| group.tree_move(ctx, focused))
    {
        ctx.memory_mut(|memory| memory.request_focus(to));
        if group.group.follows == Follows::Selection {
            crate::nav::request_activation(ctx, kept, to);
        }
    }
    let focused = ctx.memory(|memory| memory.focused());
    groups
        .iter()
        .flat_map(|group| {
            let stop = group.stop(focused);
            let roving = group.group.stops == TabStops::One;
            group
                .items
                .iter()
                .map(|item| item.id)
                .filter(move |&id| roving && Some(id) != stop)
        })
        .collect()
}
