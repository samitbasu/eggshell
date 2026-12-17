//! Regions: a subtree built after the layout around it, at the size layout
//! gave its leaf.
//!
//! [`Builder::region`] adds a leaf that nothing but layout sizes. Once the
//! root it is in has been laid out (with the content of that root's scroll
//! containers), its closure runs with the leaf's content-box size and builds a
//! tree of its own, laid out at exactly that size in the same frame. What the
//! closure declares (scroll containers, overlays, more regions) is handled as
//! if it had been declared in the root the region is in: the scroll containers
//! and regions first, in the order they were declared, an enclosing region's
//! closure always before the ones inside it.

use egui::{Id, Vec2, vec2};
use std::sync::Arc;
use taffy::{AvailableSpace, Display, NodeId, Size, Style, style_helpers::length};

use crate::builder::{Ambient, Builder};
use crate::layout_tree::LayoutTree;
use crate::mount::Mount;
use crate::pipeline::{BuildState, Frame, Node, TreeKind, solve};
use crate::text::TextStyle;
use crate::vlist::ListRun;

/// What a region's body is given besides a builder under the region's key.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct RegionInfo {
    /// The content-box size of the region's leaf, which its content is laid
    /// out at.
    pub size: Vec2,
    /// The region's own id, which [`Boundary::Node`](crate::Boundary::Node)
    /// and [`Anchor::Node`](crate::overlay::Anchor::Node) accept. Inside the
    /// body, [`Builder::id_of`] of the region's key names a child of the
    /// region instead.
    pub id: Id,
}

pub(crate) type RegionFn<'f, A> = Box<dyn FnOnce(&mut Builder<'_, 'f, A>, RegionInfo) + 'f>;

/// What builds a region's content: the application's closure, or the rows of
/// a virtual list, which the library places and measures.
pub(crate) enum RegionBody<'f, A> {
    Closure(RegionFn<'f, A>),
    List(ListRun<'f, A>),
}

impl<'f, S: 'static> RegionDecl<'f, S> {
    /// The same region, declared from a mount's builder into the frame
    /// around it: its body is built under the mount again.
    pub(crate) fn lift<R: 'static>(self, mount: Mount<'f, R, S>) -> RegionDecl<'f, R> {
        let body = match self.body {
            RegionBody::Closure(body) => {
                RegionBody::Closure(Box::new(move |b: &mut Builder<'_, 'f, R>, region| {
                    b.within(&mount, |b| body(b, region));
                }))
            }
            RegionBody::List(list) => RegionBody::List(list.lift(mount)),
        };
        RegionDecl {
            leaf: self.leaf,
            id: self.id,
            readable: self.readable,
            text: self.text,
            ambient: self.ambient,
            look: self.look,
            body,
        }
    }
}

/// A region from the moment it is declared until its closure runs.
pub(crate) struct RegionDecl<'f, A> {
    pub(crate) leaf: NodeId,
    /// The id the region's children are keyed under: a closure's leaf's own
    /// id, but a virtual list's, not its rows leaf's.
    pub(crate) id: Id,
    pub(crate) readable: String,
    pub(crate) text: TextStyle,
    pub(crate) ambient: Ambient,
    pub(crate) look: Arc<crate::Look>,
    pub(crate) body: RegionBody<'f, A>,
}

/// The distance from a laid-out leaf's border box to its content box, and the
/// content box's size.
pub(crate) fn content_box(tree: &LayoutTree, leaf: NodeId) -> (Vec2, Vec2) {
    let layout = tree.layout(leaf);
    let inset = vec2(
        layout.border.left + layout.padding.left,
        layout.border.top + layout.padding.top,
    );
    let size = vec2(
        (layout.size.width - inset.x - layout.border.right - layout.padding.right).max(0.0),
        (layout.size.height - inset.y - layout.border.bottom - layout.padding.bottom).max(0.0),
    );
    (inset, size)
}

/// The layout of the root of a region's content: the size of the leaf's
/// content box, with its children placed as the base root's are.
fn content_layout(size: Vec2) -> Style {
    Style {
        display: Display::Block,
        size: Size {
            width: length(size.x),
            height: length(size.y),
        },
        ..Style::default()
    }
}

/// Runs the closure of `region`, declared in the root `at`, and lays out what
/// it built. Returns the scroll containers and regions it declared, which are
/// still to be laid out.
pub(crate) fn run<'f, A>(
    ctx: &egui::Context,
    st: &mut BuildState,
    frame: &mut Frame<'f, A>,
    at: usize,
    region: RegionDecl<'f, A>,
) -> (Vec<NodeId>, Vec<RegionDecl<'f, A>>) {
    let RegionDecl {
        leaf,
        id,
        readable,
        text,
        ambient,
        look,
        body,
    } = region;
    let (_, size) = content_box(&st.tree, leaf);
    frame.current = at;
    st.names.reset_to(&readable);
    let mut kids = Vec::new();
    let laid = match body {
        RegionBody::Closure(body) => {
            body(
                &mut Builder::new(st, frame, id, &mut kids, (&text, ambient, &look)),
                RegionInfo { size, id },
            );
            None
        }
        RegionBody::List(mut list) => {
            let view = list.view(ctx, &st.tree, leaf, size.x);
            Some(list.build(
                &mut Builder::new(st, frame, id, &mut kids, (&text, ambient, &look)),
                view,
            ))
        }
    };
    let content = st.tree.new_node(
        content_layout(size),
        &kids,
        Node::bare(
            TreeKind::RegionContent,
            format!("{readable}/<regioncontent>"),
            (text, look),
        ),
    );
    if let Some(leaf) = st.tree.node_mut(leaf) {
        leaf.region = Some(content);
    }
    solve(
        ctx,
        &frame.measures,
        &mut st.tree,
        content,
        Size {
            width: AvailableSpace::Definite(size.x),
            height: AvailableSpace::Definite(size.y),
        },
    );
    if let Some(laid) = laid {
        laid.settle(ctx, &mut st.tree);
    }
    let scrolls = frame
        .roots
        .get_mut(at)
        .map(|declared| std::mem::take(&mut declared.scrolls))
        .unwrap_or_default();
    (scrolls, frame.take_regions(at))
}
