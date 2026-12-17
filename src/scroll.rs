//! Scroll containers: [`Builder::scroll`](crate::Builder::scroll).
//!
//! A scroll container is a leaf of the tree it sits in, sized by its classes
//! like any other leaf. What it scrolls is a separate root, laid out in the
//! same frame as the tree around it, as CSS lays out a scroll container's
//! content: the root is the viewport's size on every axis, and what overflows
//! it along the axes that scroll is what the container scrolls over, its
//! **extent**. The extent reaches the farthest descendant's box and each
//! child's end margin, then the root's end padding; a box with no width or
//! no height reaches nowhere. It is therefore right in the first frame, with
//! nothing remembered from the last one.
//!
//! As on the web, a child can size itself against the viewport on the axis
//! that scrolls (`basis_full`, `basis_frac(1.0, 3.0)`, `w_full`, `h_full`),
//! and so the children of a flex container shrink to fit it like any flex
//! items: **items in a horizontal scroller need `shrink_0`**, as do
//! fixed-height items when the container is `flex flex-col`. A block child is
//! as wide as the viewport, so text in a horizontal scroller wraps at it
//! unless it is told not to.
//!
//! ```
//! use eggshell_ui::scroll::Axis;
//! use eggshell_ui::testing::Headless;
//! use eggshell_ui::tw;
//! use egui::vec2;
//!
//! let placed = Headless::new(vec2(400.0, 200.0)).layout(&(), |b, _| {
//!     b.scroll("strip", tw().flex().w_px(300.0).h_px(100.0).scrollbar_none())
//!         .axis(Axis::X)
//!         .children(|s| {
//!             for n in 0..6 {
//!                 s.div_with_key(("kept", n), tw().w_px(120.0).shrink_0(), |_| {});
//!             }
//!         });
//!     b.scroll("squeezed", tw().flex().w_px(300.0).h_px(100.0).scrollbar_none())
//!         .axis(Axis::X)
//!         .children(|s| {
//!             for n in 0..6 {
//!                 s.div_with_key(n, tw().w_px(120.0), |_| {});
//!             }
//!         });
//! });
//! assert_eq!(placed.at("strip").at(("kept", 5)).rect().width(), 120.0);
//! assert_eq!(placed.at("squeezed").at(5).rect().width(), 50.0, "shrunk to fit");
//! ```
//!
//! egui draws it. The content is shown inside a [`egui::ScrollArea`] keyed by
//! the node's id, so egui owns the offset, the wheel, the scroll bars and the
//! momentum, and the offset survives rebuilds. The content is laid out at the
//! offset egui is at (clamped to the content's size), so the content root's
//! rect moves as the container scrolls and the rects of the nodes inside are
//! screen rects at every moment. A node's position within its parent does not
//! change, which is what `animate_layout` compares: scrolling alone starts
//! no slide.
//!
//! The viewport clips both painting and hit testing, and the draw does not
//! paint nodes that are entirely outside it: their draw closures do not run.
//! A scrolled-out node that is focusable or has an accessible role or name
//! still registers its widget at its real rect, painting nothing: Tab
//! reaches it, scrolls it into view, and assistive technology reads it. That
//! is the node's one hit test and, if it adds widgets, its draw closure with
//! the opacity at zero ([`NodeHandle::draw_widgets`](crate::NodeHandle::draw_widgets));
//! a node that only paints costs a counter lookup. Text selection does not
//! extend into culled text. A node that holds the keyboard focus, or the
//! drag that is in progress, is always visited.
//!
//! # The keyboard
//!
//! A focused container scrolls with ↑ ↓ ← → (one line: the container's text
//! line height), PageUp / PageDown (the viewport less one line), Home / End
//! and Space / Shift+Space, as a browser does; the target is the innermost
//! container that holds the focus, or, with nothing focused, the one last
//! pressed in. A focused control that uses a key (a text field, a slider)
//! has it first, and a key never chains to the container around at an edge.
//! A container is a Tab stop, as Chrome's keyboard-focusable scrollers, when
//! its content can scroll (it is larger than the viewport on an axis it
//! scrolls) and nothing inside it is focusable, or always with
//! [`Focusable::Always`]; [`ScrollChain::role`] and
//! [`named`](crate::owned::options::Configure::named) describe it to assistive technology. Whether something inside is
//! focusable follows from the classes of what is inside, when the container
//! is built (a widget added by a draw closure counts only if it was added
//! with [`NodeHandle::draw_widgets`](crate::NodeHandle::draw_widgets)); the
//! overflow is the layout's, so a container becomes a stop as its content
//! grows. Being a stop affects no layout. A focused container paints the
//! look's focus ring inside its border box, **last**: over its content, bars
//! and fades, as a browser's outline, taking no space and following the
//! container's corner radius. A container whose classes set a `focus:` look
//! keeps that look and gets no ring. Focus that moves to a node
//! scrolls it into view.
//!
//! # Scroll bars
//!
//! The bars overlay the viewport's edge, as the bars of shadcn's
//! `ScrollArea` do (Radix positions them absolutely over the viewport): a
//! container takes no space for them, and lays its content out at its full
//! size whether or not the content overflows. Layout is single-pass: nothing
//! depends on overflow, and content that grows past the viewport does not
//! reflow. [`Viewport::rect`] is the whole inside of the container's border.
//! `overflow-y-auto` and `overflow-y-scroll` mean this and nothing else, and
//! a container's own overflow classes are replaced by it.
//!
//! A bar is drawn only on an axis where the content is larger than the
//! viewport, and only while [`ScrollLook::reveal`] says: by default, as
//! Radix's `type="hover"`, while the pointer is over the container, while it
//! scrolls (by the wheel, a drag, the keys or a request such as
//! [`Shell::scroll_by`]) and while its bar is held, fading out 600 ms after
//! the last of those. When it shows, it is the look's full width at full
//! contrast and does not grow under the pointer; while it shows it takes the
//! pointer within its rect, and while it is hidden it takes nothing.
//!
//! So a bar covers the content's edge while it shows. Give what scrolls
//! padding on that side, as shadcn does with `ScrollArea` and `p-4` inside,
//! and the bar sits over the padding rather than over a control.
//!
//! ```
//! use eggshell_ui::testing::Headless;
//! use eggshell_ui::tw;
//! use egui::vec2;
//!
//! let placed = Headless::new(vec2(240.0, 300.0)).layout(&(), |b, _| {
//!     b.scroll("list", tw().w_px(240.0).h_px(300.0).p(4.0)).children(|s| {
//!         for row in 0..50 {
//!             s.div_with_key(("row", row), tw().w_full().h_px(24.0), |_| {});
//!         }
//!     });
//! });
//! let row = placed.at("list").at(("row", 0)).rect();
//! assert_eq!(row.width(), 240.0 - 2.0 * 16.0, "no room is taken for the bar");
//! ```
//!
//! A focus ring is drawn outside its node ([`Tw::ring`](crate::Tw::ring),
//! like CSS's `outline`), and a container clips to its viewport. A focusable
//! flush with the viewport's edge loses the ring's outer strip on that side,
//! as under CSS's `overflow: auto`. Inside a scroll container, leave at least
//! the ring's width as padding, as shadcn's and Radix's lists do with `p-1`.
//!
//! The bar is egui's, which handles its drag, painted with the colours of
//! [`ScrollLook`] ([`Look::scroll`](crate::contract::Look::scroll); the
//! shadcn preset gives shadcn's `ScrollArea`). [`ScrollChain::scrollbar_look`]
//! changes it for one container.
//!
//! # The wheel
//!
//! The innermost container that can still move takes the wheel; at its edge
//! egui lets the wheel chain to the container around it. The wheel works
//! while another widget is being dragged.
//!
//! # Touch
//!
//! On a touch screen a finger dragging the content scrolls the innermost
//! container under it, unless its first movement runs more across that
//! container's axes than along them: then the drag goes to the nearest
//! container around it that scrolls that way, as a vertical swipe on a
//! horizontal strip of cards scrolls the page. A container that scrolls
//! both ways, or has none around it that scrolls the way the finger went,
//! keeps the drag. A drag that starts on a control that takes drags, such as
//! a slider, is the control's, as is one that starts within a fingertip of a
//! thin one, such as a splitter. After a touch the
//! bars only show where the content is.
//!
//! # Drags
//!
//! While a drag is live ([`Shell::drag_pointer`]) and the
//! pointer is near the edge of a container, the container scrolls by
//! [`EdgeScroll`]'s velocity and the frame is repainted, without any code of
//! the application. [`ScrollChain::edge_scroll`] changes the band and the
//! speed and [`ScrollChain::no_edge_scroll`] turns it off. Of nested
//! containers, the innermost that can move in the direction wins.
//!
//! # Programmatic scrolling
//!
//! [`Shell::scroll_by`], [`Shell::scroll_to_rect`] and
//! [`Shell::scroll_into_view`] ask for a scroll. The request is applied by the next layout, to that frame's rects,
//! so a node added in the same frame can be scrolled to. They move at once,
//! without egui's animation. [`Shell::viewport`] reads where the viewport and the
//! content are.

use std::collections::HashMap;
use std::time::Duration;

use crate::Align;
use egui::{Context, Id, Pos2, Rect, Role, Vec2, Vec2b};

use crate::Opacity;
use crate::builder::{Builder, NodeHandle, Slot};
pub use crate::contract::{BarReveal, EdgeFade, ScrollLook};
use crate::dnd::EdgeScroll;
use crate::finite::clamp_vec2;
use crate::key::Key;
use crate::layout_tree::LayoutTree;
use crate::nodes::Nodes;
use crate::owned::options::{Options, Resolved};
use crate::pipeline::{ScrollMut, takes_tab};
use crate::shell::Shell;
use crate::touch_path::TouchPath;
use crate::tw::{Focusability, Scrollbar, Sides, Tw};

/// Along which axes a scroll container scrolls. The content's root is the
/// viewport's size either way; what overflows it scrolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
// Exhaustive: vertical, horizontal or both.
pub enum Axis {
    /// Vertically: the content scrolls over what overflows the viewport's
    /// height.
    #[default]
    Y,
    /// Horizontally: the content scrolls over what overflows the viewport's
    /// width. Flex items here need `shrink_0` not to shrink into it.
    X,
    /// Both ways.
    Both,
}

impl Axis {
    pub(crate) fn enabled(self) -> Vec2b {
        match self {
            Self::Y => Vec2b::new(false, true),
            Self::X => Vec2b::new(true, false),
            Self::Both => Vec2b::TRUE,
        }
    }
}

/// Whether a scroll container is a Tab stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Focusable {
    /// Only when its content can scroll and nothing inside it is a Tab stop,
    /// as Chrome's keyboard-focusable scrollers: plain scrolling text is
    /// reachable with Tab, a list of controls is reached through them, and
    /// content that fits is no stop.
    #[default]
    Auto,
    /// Always, before the controls inside it, as a transcript with
    /// `tabindex="0"`.
    Always,
}

/// When a scroll container is a Tab stop, as decided when it is built from
/// its classes and the classes of what is inside it. It has no effect on
/// layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TabRule {
    #[default]
    Never,
    Always,
    /// Only while the content overflows the viewport on an axis that scrolls.
    WhenScrollable,
}

impl TabRule {
    /// The rule of a container built from `classes`, with the nodes `kids`
    /// as its content.
    pub(crate) fn of(
        focusable: Focusable,
        classes: &Tw,
        tree: &LayoutTree,
        kids: &[taffy::NodeId],
    ) -> Self {
        let takes = classes.focusability == Focusability::Tab && !classes.inert;
        match focusable {
            _ if !takes => Self::Never,
            Focusable::Always => Self::Always,
            Focusable::Auto if holds_tab_stop(tree, kids) => Self::Never,
            Focusable::Auto => Self::WhenScrollable,
        }
    }
}

/// Whether one of `nodes`, or of their descendants, is a Tab stop by what its
/// classes declare. A nested scroll container counts: it is one or holds
/// one. Inert and hidden subtrees do not.
pub(crate) fn holds_tab_stop(tree: &LayoutTree, nodes: &[taffy::NodeId]) -> bool {
    nodes.iter().any(|&id| {
        let hidden = tree.style(id).display == taffy::Display::None;
        match tree.node(id) {
            Some(node) if node.inert || hidden => false,
            Some(node) if node.identity.scroll().is_some() => true,
            Some(node) if takes_tab(&node.interaction, node.draw_kind) => true,
            _ => holds_tab_stop(tree, &tree.children(id)),
        }
    })
}

/// A scroll container, started with [`Builder::scroll`] and finished with
/// [`children`](Self::children).
///
/// The shared options of [`Configure`](crate::owned::options::Configure) are the container's: its classes, its
/// accessible name and a tooltip over it.
///
/// The container is a leaf of the tree it sits in: give it a size with its
/// classes (`h_full`, `grow`, `h_px(200.0)`). Its children are scoped under
/// its key.
///
/// As in CSS, the container is the flex or grid container of its children
/// and the whole thing scrolls. The classes split in two:
///
/// - **the content's**, which scroll with it: padding and everything that
///   lays out the children: `display` (`flex`, `grid`, `block`), `direction`,
///   `text-align`, flex direction and wrap, `gap`, `align-items`,
///   `align-content`, `justify-content`, `justify-items`, and the grid
///   templates (rows, columns, areas, line names) and auto tracks and flow;
/// - **the frame's**, which stay put: size, min/max size, aspect ratio,
///   margin, border, background, radius, shadow,
///   opacity, and the container's own placement in its parent (`self-*`,
///   `grow`, `shrink`, `basis`, position and inset, grid placement).
///
/// `hidden` hides the container, content and all. The split is
/// `take_content_layout` in this module, the one list of it.
///
/// The content's root is the viewport's size, as a CSS scroll container's
/// content box is, and the container scrolls over what overflows it (see
/// [the module](self)): flex items of a horizontal container need `shrink_0`
/// to keep their width.
///
/// ```
/// use eggshell_ui::scroll::Axis;
/// use eggshell_ui::{Builder, tw};
///
/// fn log(b: &mut Builder<'_, '_, ()>, lines: &[String]) {
///     b.scroll("log", tw().h_px(200.0).p(2.0))
///         .axis(Axis::Y)
///         .children(|s| {
///             for (n, line) in lines.iter().enumerate() {
///                 s.div_with_key(n, tw(), |s| s.text(tw(), line.clone()));
///             }
///         });
/// }
/// ```
#[must_use = "a scroll container is not added until you call `.children(..)`"]
pub struct ScrollChain<'a, 'f, A> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    opts: Options,
    axis: Axis,
    edge: Option<EdgeScroll>,
    bars: Option<ScrollLook>,
    fade: Option<EdgeFade>,
    focusable: Focusable,
    role: Option<Role>,
}

impl<A> crate::owned::options::sealed::HasOptions for ScrollChain<'_, '_, A> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A> crate::owned::options::Configure for ScrollChain<'_, '_, A> {}

impl<'a, 'f, A: 'static> ScrollChain<'a, 'f, A> {
    pub(crate) fn new<K: Key>(b: Builder<'a, 'f, A>, key: K, classes: Tw) -> Self {
        let slot = b.slot(&key);
        Self::with_slot(b, slot, classes)
    }

    /// The container's id.
    pub(crate) fn id(&self) -> Id {
        self.slot.id
    }

    pub(crate) fn builder(&self) -> &Builder<'a, 'f, A> {
        &self.b
    }

    pub(crate) fn with_slot(b: Builder<'a, 'f, A>, slot: Slot, classes: Tw) -> Self {
        Self {
            slot,
            b,
            opts: Options::with_classes(classes),
            axis: Axis::default(),
            edge: Some(EdgeScroll::default()),
            bars: None,
            fade: None,
            focusable: Focusable::default(),
            role: None,
        }
    }

    /// Whether the container is a Tab stop. [`Focusable::Auto`] unless set.
    /// A focused container scrolls with the keys (arrows, PageUp/PageDown,
    /// Home/End, Space); a focused control inside it gets them first.
    pub fn focusable(mut self, focusable: Focusable) -> Self {
        self.focusable = focusable;
        self
    }

    /// The container's accessible role, such as [`Role::Log`] for a
    /// transcript. [`Role::ScrollView`] unless set.
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// Which way the container scrolls. [`Axis::Y`] unless set.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// The container's scroll bar, instead of the look's
    /// ([`Look::scroll`](crate::contract::Look::scroll)).
    pub fn scrollbar_look(mut self, bars: ScrollLook) -> Self {
        self.bars = Some(bars);
        self
    }

    /// Fades the container's edges by `fade` where more content lies beyond
    /// them, for a carousel or a tab strip. Containers do not fade unless
    /// this is set ([`ScrollLook::fade`] is off).
    pub fn fade_edges(mut self, fade: EdgeFade) -> Self {
        self.fade = Some(fade);
        self
    }

    /// Scrolls the container by `edge` when a drag is near its edge. The
    /// default is [`EdgeScroll::default`].
    pub fn edge_scroll(mut self, edge: EdgeScroll) -> Self {
        self.edge = Some(edge);
        self
    }

    /// Does not scroll the container when a drag is near its edge.
    pub fn no_edge_scroll(mut self) -> Self {
        self.edge = None;
        self
    }

    /// Builds `body` as the content and adds the container. The returned
    /// handle attaches behaviour to the container's node.
    #[track_caller]
    pub fn children(self, body: impl FnOnce(&mut Builder<'_, 'f, A>)) -> NodeHandle<'a, 'f, A> {
        self.children_with(body).0
    }

    /// [`children`](Self::children), answering what `body` returns too.
    #[track_caller]
    pub(crate) fn children_with<R>(
        self,
        body: impl FnOnce(&mut Builder<'_, 'f, A>) -> R,
    ) -> (NodeHandle<'a, 'f, A>, R) {
        let Self {
            mut b,
            slot,
            opts,
            axis,
            edge,
            bars,
            fade,
            focusable,
            role,
        } = self;
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(&mut b, slot.id);
        let mut look = bars.unwrap_or_else(|| b.look().clone().scroll);
        if let Some(fade) = fade {
            look.fade = fade;
        }
        let bars = Bars::new(look, axis, classes.scrollbar);
        let options = ScrollOptions {
            axis,
            edge,
            bars,
            focusable,
            description: Description {
                role,
                name,
                controls: None,
                parent: None,
                named_by: None,
                names_its_control: None,
                description: None,
                member: Member::ByRole,
                current: None,
                url: None,
                tree: None,
            },
        };
        let (handle, built) = b.scroll_with(&slot, classes, options, body);
        (handle.tip_whole(tooltip), built)
    }
}

/// Where a scroll container's viewport and content are in screen space, as
/// the last layout of the container put them.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Viewport {
    /// The visible part: the inside of the container's border.
    pub rect: Rect,
    /// What the container scrolls over: its top-left is the content root's,
    /// the origin of the content's coordinates (a point `p` in the content
    /// is at `content.min + p` on the screen), and its size is the content's
    /// extent, at least the viewport's.
    pub content: Rect,
}

impl Viewport {
    /// How far the content is scrolled: the content coordinates of the
    /// viewport's top-left.
    pub fn offset(&self) -> Vec2 {
        self.rect.min - self.content.min
    }

    /// `rect`, a screen rect, in content coordinates.
    pub fn to_content(&self, rect: Rect) -> Rect {
        rect.translate(-self.content.min.to_vec2())
    }

    /// `rect`, in content coordinates, as a screen rect.
    pub fn to_screen(&self, rect: Rect) -> Rect {
        rect.translate(self.content.min.to_vec2())
    }
}

impl Shell {
    /// The viewport of the scroll container `scroll`, as the last layout of
    /// this state put it, or `None` if none was laid out. A draw closure sees
    /// its own frame's; a build sees the previous frame's.
    pub fn viewport(&self, scroll: Id) -> Option<Viewport> {
        self.kept
            .with(|kept| kept.scrolls.viewports.get(&scroll).copied())
    }

    /// Scrolls the container `scroll` by `delta`: positive y shows what is
    /// further down, positive x what is further right. The offset stays
    /// within the content.
    ///
    /// It takes the container's `Id`, not a key: a handler runs after the
    /// build, where a key, which names a node relative to where it was
    /// written, means nothing. Take the id with
    /// [`Builder::id_of`](crate::Builder::id_of) while building.
    pub fn scroll_by(&self, scroll: Id, delta: Vec2) {
        self.submit(Request {
            container: Some(scroll),
            wish: Wish::By(delta),
            ..Request::new(&self.ctx)
        });
    }

    /// Scrolls the container `scroll` to show `rect`, a rect in the
    /// content's coordinates ([`Viewport::to_content`]). With an `align`, the
    /// rect is aligned in the viewport that way; without, the content moves
    /// the least that shows it (CSS `nearest`), and a rect larger than the
    /// viewport shows its start. `scroll` is an `Id`, as for
    /// [`scroll_by`](Self::scroll_by).
    pub fn scroll_to_rect(&self, scroll: Id, rect: Rect, align: Option<Align>) {
        self.submit(Request {
            container: Some(scroll),
            wish: Wish::Rect { rect, align },
            ..Request::new(&self.ctx)
        });
    }

    /// Scrolls every scroll container that holds the node `node` to show it,
    /// the innermost first: the focused control of a nested list is shown in
    /// each of its ancestors. `align` as in [`scroll_to_rect`](Self::scroll_to_rect).
    /// `node` is an `Id`, as for [`scroll_by`](Self::scroll_by).
    pub fn scroll_into_view(&self, node: Id, align: Option<Align>) {
        self.submit(Request {
            container: None,
            wish: Wish::Node { node, align },
            ..Request::new(&self.ctx)
        });
    }

    /// The scrolling by a delta asked of the container `scroll` that the next
    /// layout will apply, in total.
    pub(crate) fn requested_by(&self, scroll: Id) -> Vec2 {
        let pass = self.ctx.cumulative_pass_nr();
        self.kept.with(|kept| {
            kept.scrolls
                .pending
                .iter()
                .filter(|request| {
                    request.container == Some(scroll)
                        && pass <= request.pass.saturating_add(REQUEST_LIFE)
                })
                .filter_map(|request| match request.wish {
                    Wish::By(delta) => Some(delta),
                    _ => None,
                })
                .fold(Vec2::ZERO, |total, delta| total + delta)
        })
    }

    fn submit(&self, request: Request) {
        self.kept.with(|kept| kept.scrolls.pending.push(request));
        self.ctx.request_repaint();
    }
}

/// What a state's scroll containers published and were asked.
#[derive(Default)]
pub(crate) struct Scrolls {
    pending: Vec<Request>,
    viewports: HashMap<Id, Viewport>,
    bar_holds: HashMap<Id, bool>,
    /// The `vlist::Shell::scroll_to_row` of each list, until its layout takes it up.
    pub(crate) rows: HashMap<Id, crate::vlist::ScrollTo>,
}

/// A request is kept this many passes for a layout to apply it.
const REQUEST_LIFE: u64 = 2;

#[derive(Clone, Debug)]
enum Wish {
    By(Vec2),
    Rect { rect: Rect, align: Option<Align> },
    Node { node: Id, align: Option<Align> },
}

#[derive(Clone, Debug)]
struct Request {
    pass: u64,
    container: Option<Id>,
    wish: Wish,
    applied: bool,
}

impl Request {
    fn new(ctx: &Context) -> Self {
        Self {
            pass: ctx.cumulative_pass_nr(),
            container: None,
            wish: Wish::By(Vec2::ZERO),
            applied: false,
        }
    }
}

/// Records whether the pointer's button is down on a bar of the container
/// `scroll`, whose `ScrollArea` is `area`. egui sets the offset from the
/// pointer's place on a held bar in every frame, so the offset a layout
/// would move to by other means is undone in the frame it is drawn.
pub(crate) fn note_bar_hold(shell: &Shell, scroll: Id, area: Id) -> bool {
    let held = (0..2).any(|axis| {
        shell
            .ctx
            .read_response(area.with(axis))
            .is_some_and(|bar| bar.is_pointer_button_down_on())
    });
    shell
        .kept
        .with(|kept| kept.scrolls.bar_holds.insert(scroll, held));
    held
}

/// Whether the pointer's button was down on a bar of the container `scroll`
/// in the last frame drawn.
pub(crate) fn bar_held(shell: &Shell, scroll: Id) -> bool {
    shell
        .kept
        .with(|kept| kept.scrolls.bar_holds.get(&scroll).copied())
        == Some(true)
}

/// The salt of the `ScrollArea`'s id.
pub(crate) const AREA_SALT: &str = "area";

/// What scrolls a container's `ScrollArea`: egui's default, named once so
/// that what the draw says of dragging the content is what the area does.
/// After a touch the bars only show where the content is, as a phone's do:
/// a finger that lands on one beside a drag handle such as a splitter's
/// would otherwise scroll by it (see [`crate::finger`]).
pub(crate) fn source(ctx: &Context) -> egui::scroll_area::ScrollSource {
    egui::scroll_area::ScrollSource {
        scroll_bar: !crate::overlay_input::touch_was_last(ctx),
        ..egui::scroll_area::ScrollSource::default()
    }
}

/// Whether dragging the content of a scroll container scrolls it now.
pub(crate) fn drag_scrolls(ctx: &Context) -> bool {
    source(ctx).drag.enabled(ctx)
}

/// Whether dragging content scrolled in the pass before this one and does in
/// this one.
#[derive(Clone, Copy)]
struct DragsScrolled {
    pass: u64,
    before: bool,
    now: bool,
}

/// Notes, once a pass, whether dragging content scrolls.
pub(crate) fn note_drags(ctx: &Context) {
    let key = crate::key::viewport_id(ctx, "drags-scrolled");
    let pass = ctx.cumulative_pass_nr();
    let now = drag_scrolls(ctx);
    ctx.data_mut(|data| {
        let last = data.get_temp::<DragsScrolled>(key);
        if last.is_some_and(|last| last.pass == pass) {
            return;
        }
        let before = last.is_some_and(|last| last.now);
        data.insert_temp(key, DragsScrolled { pass, before, now });
    });
}

/// Whether dragging content scrolls from this pass on and did not in the
/// last: egui saw its first touch this pass.
pub(crate) fn drags_began_scrolling(ctx: &Context) -> bool {
    let key = crate::key::viewport_id(ctx, "drags-scrolled");
    ctx.data(|data| data.get_temp::<DragsScrolled>(key))
        .is_some_and(|noted| noted.now && !noted.before)
}

/// A touch drag on the content of a container, from its first movement on.
///
/// That first movement is taken up instead of scrolled. iOS holds a touch's
/// moves back until the finger has travelled past its slop, then sends them
/// at once, and egui would scroll that whole distance in one frame: a
/// coasting page caught by a finger would stand still, then leap. As UIKit's
/// scroll views do, the content follows the finger from where it is when its
/// first movement arrives.
///
/// From there the content follows the finger along its [`TouchPath`], not
/// egui's offset, which moves by the whole points the finger is reported in.
/// Where the finger lets go, the draw hands egui the offset the content was
/// laid out at, and egui coasts on from there.
#[derive(Clone)]
struct TouchDrag(TouchPath);

/// The salt egui gives the id dragging a `ScrollArea`'s content senses on.
const CONTENT_DRAG_SALT: &str = "area";

/// The offset a container returns to: egui's before the drag's first
/// movement. Layout reads it in place of egui's, and the draw hands it back.
#[derive(Clone, Copy)]
struct Rewind(Vec2);

fn touch_drag_id(node: Id) -> Id {
    touch_drag_of(content_drag_id(node))
}

fn touch_drag_of(content_drag: Id) -> Id {
    content_drag.with("touch-drag")
}

fn rewind_id(node: Id) -> Id {
    state_id(node).with("rewind")
}

/// The id of the widget dragging the content of the container `node` senses
/// on.
pub(crate) fn content_drag_id(node: Id) -> Id {
    state_id(node).with(CONTENT_DRAG_SALT)
}

/// Whether the widget `widget` scrolls the container `node`: its content
/// or one of egui's bars, which take the id of the axis they scroll.
pub(crate) fn scrolled_by(node: Id, widget: Id) -> bool {
    let state = state_id(node);
    widget == content_drag_id(node) || (0..2_usize).any(|axis| widget == state.with(axis))
}

fn touch_drag(ctx: &Context, node: Id) -> Option<TouchPath> {
    ctx.data(|data| data.get_temp::<TouchDrag>(touch_drag_id(node)))
        .map(|TouchDrag(path)| path)
}

/// Whether the drag egui holds is a touch drag whose content has begun to
/// follow the finger: the touch became a scroll.
pub(crate) fn touch_scrolling(ctx: &Context) -> bool {
    ctx.dragged_id().is_some_and(|dragged| {
        ctx.data(|data| data.get_temp::<TouchDrag>(touch_drag_of(dragged)).is_some())
    })
}

/// Whether the draw hands the offset layout read back to egui this frame:
/// the offset before a drag's first movement, taken up last frame, or where
/// a touch drag lets go, which the content coasts on from.
pub(crate) fn hands_back(ctx: &Context, node: Id) -> bool {
    let rewound = ctx.data_mut(|data| {
        let rewound = data.get_temp::<Rewind>(rewind_id(node)).is_some();
        data.remove::<Rewind>(rewind_id(node));
        rewound
    });
    let let_go =
        ctx.drag_stopped_id() == Some(content_drag_id(node)) && touch_drag(ctx, node).is_some();
    rewound || let_go
}

/// The scroll containers around a node, nearest first along each axis: the
/// ids their content drags on, of those whose content overflows that way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scrollers {
    x: Option<Id>,
    y: Option<Id>,
}

impl Scrollers {
    /// The containers around the content of the container `node`, which
    /// scrolls along `scrolls`.
    pub(crate) fn within(self, node: Id, scrolls: Vec2b) -> Self {
        let nearest = |scrolls: bool, around: Option<Id>| {
            if scrolls {
                Some(content_drag_id(node))
            } else {
                around
            }
        };
        Self {
            x: nearest(scrolls.x, self.x),
            y: nearest(scrolls.y, self.y),
        }
    }

    /// Where a touch drag on a container that scrolls along `scrolls` goes
    /// on its first `movement`, if not to that container: one that runs
    /// across it, more one way than the other, goes to the nearest container
    /// around it that scrolls that way. A container that scrolls both ways,
    /// or has none around it the way the finger went, keeps the drag.
    fn taking(self, movement: Vec2, scrolls: Vec2b) -> Option<Id> {
        let (across, way) = if movement.x.abs() > movement.y.abs() {
            (!scrolls.x, self.x)
        } else if movement.y.abs() > movement.x.abs() {
            (!scrolls.y, self.y)
        } else {
            return None;
        };
        way.filter(|_| across)
    }
}

/// Follows a touch drag on the content of the container `node`, which
/// scrolls along `scrolls` within the containers `around` it: egui moved its
/// offset from `before` this frame. On the drag's first movement, hands it to
/// the container around that the finger goes along, or else takes that
/// movement up; adds each later one to the drag's path.
pub(crate) fn follow_touch_drag(
    ctx: &Context,
    node: Id,
    before: Option<Vec2>,
    (scrolls, around): (Vec2b, Scrollers),
) {
    let dragging =
        ctx.dragged_id() == Some(content_drag_id(node)) && ctx.input(|input| input.any_touches());
    if !dragging {
        ctx.data_mut(|data| data.remove::<TouchDrag>(touch_drag_id(node)));
        return;
    }
    let (Some(before), Some(state)) = (before, egui::scroll_area::State::load(ctx, state_id(node)))
    else {
        return;
    };
    let offset = state.unclamped_offset();
    let now = crate::intent::now(ctx);
    let moved = ctx.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Touch {
                    phase: egui::TouchPhase::Move,
                    ..
                }
            )
        })
    });
    let path = match touch_drag(ctx, node) {
        None if !moved && offset == before => return,
        None => {
            if offset != before {
                ctx.data_mut(|data| data.insert_temp(rewind_id(node), Rewind(before)));
                ctx.request_repaint();
            }
            let movement = ctx.input(|input| {
                input
                    .pointer
                    .press_origin()
                    .zip(input.pointer.latest_pos())
                    .map_or(Vec2::ZERO, |(from, to)| to - from)
            });
            if let Some(taker) = around.taking(movement, scrolls) {
                ctx.set_dragged_id(taker);
                return;
            }
            TouchPath::starting(now, before)
        }
        Some(mut path) => {
            let (last, followed) = path.latest();
            // Something other than the finger moved the offset since the last
            // move: the path goes on from there.
            if followed != before {
                path = TouchPath::starting(last, before);
            }
            if moved || offset != before {
                path.push(now, offset);
            }
            path.at(now);
            if path.leads() {
                ctx.request_repaint();
            }
            path
        }
    };
    ctx.data_mut(|data| data.insert_temp(touch_drag_id(node), TouchDrag(path)));
}

/// The scope of the `Ui` a container's `ScrollArea` is shown in.
pub(crate) fn area_scope(node: Id) -> Id {
    node.with("eggshell-scroll")
}

/// The id egui keeps the container's scroll state under: the one
/// `ScrollArea::id_salt` makes in `area_scope`.
pub(crate) fn state_id(node: Id) -> Id {
    area_scope(node).with(egui::IdSalt::new(AREA_SALT))
}

/// Splits a scroll container's `frame` layout in two. The returned layout is the
/// content root's: every property that lays out the container's children,
/// moved out of `frame`. What stays in `frame` is the container's box.
///
/// This is the one list of the split; [`ScrollChain`]'s docs describe it.
/// A `display: none` container stays hidden and its content is a block.
pub(crate) fn take_content_layout(frame: &mut taffy::Style) -> taffy::Style {
    use std::mem::replace;
    use taffy::Display;
    let fresh = taffy::Style::default();
    let display = match frame.display {
        Display::None => Display::Block,
        _ => std::mem::replace(&mut frame.display, Display::Block),
    };
    taffy::Style {
        display,
        direction: replace(&mut frame.direction, fresh.direction),
        text_align: replace(&mut frame.text_align, fresh.text_align),
        padding: replace(&mut frame.padding, fresh.padding),
        flex_direction: replace(&mut frame.flex_direction, fresh.flex_direction),
        flex_wrap: replace(&mut frame.flex_wrap, fresh.flex_wrap),
        gap: replace(&mut frame.gap, fresh.gap),
        align_items: replace(&mut frame.align_items, fresh.align_items),
        align_content: replace(&mut frame.align_content, fresh.align_content),
        justify_content: replace(&mut frame.justify_content, fresh.justify_content),
        justify_items: replace(&mut frame.justify_items, fresh.justify_items),
        grid_template_rows: replace(&mut frame.grid_template_rows, fresh.grid_template_rows),
        grid_template_columns: replace(
            &mut frame.grid_template_columns,
            fresh.grid_template_columns,
        ),
        grid_template_areas: replace(&mut frame.grid_template_areas, fresh.grid_template_areas),
        grid_template_row_names: replace(
            &mut frame.grid_template_row_names,
            fresh.grid_template_row_names,
        ),
        grid_template_column_names: replace(
            &mut frame.grid_template_column_names,
            fresh.grid_template_column_names,
        ),
        grid_auto_rows: replace(&mut frame.grid_auto_rows, fresh.grid_auto_rows),
        grid_auto_columns: replace(&mut frame.grid_auto_columns, fresh.grid_auto_columns),
        grid_auto_flow: replace(&mut frame.grid_auto_flow, fresh.grid_auto_flow),
        ..taffy::Style::default()
    }
}

/// What a scroll container is built with.
pub(crate) struct ScrollOptions {
    pub(crate) axis: Axis,
    pub(crate) edge: Option<EdgeScroll>,
    pub(crate) bars: Bars,
    pub(crate) focusable: Focusable,
    pub(crate) description: Description,
}

/// How a container is announced by assistive technology, if it is.
#[derive(Clone, Debug, Default)]
pub(crate) struct Description {
    pub(crate) role: Option<Role>,
    pub(crate) name: Option<String>,
    /// The node it controls, announced only while that node is too.
    pub(crate) controls: Option<egui::Id>,
    /// The node assistive technology finds this one inside, in place of the
    /// group it is drawn in.
    pub(crate) parent: Option<crate::members::Parent>,
    /// What on screen names the node, in place of its name, while it is in
    /// the tree.
    pub(crate) named_by: Option<crate::relation::NamedBy>,
    /// What on screen names the first control among its members, unless the
    /// control is named by a label of its own: a form row's label.
    pub(crate) names_its_control: Option<crate::relation::NamedBy>,
    /// The accessible description, read after the name.
    pub(crate) description: Option<String>,
    /// Whether the node is an item of its group by what it declared rather
    /// than by its role.
    pub(crate) member: Member,
    pub(crate) current: Option<crate::Current>,
    /// Where the node links to, when it is a link.
    pub(crate) url: Option<String>,
    /// Where the node is in a tree, when it is a tree's row.
    pub(crate) tree: Option<crate::roving::TreeLink>,
}

/// How a node comes to be an item of the group it is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Member {
    /// By its role: a menu item, a tab, a radio button.
    #[default]
    ByRole,
    /// By [`nav_item`](crate::NodeHandle::nav_item).
    Marked,
}

impl Description {
    pub(crate) fn is_set(&self) -> bool {
        self.role.is_some()
            || self.name.is_some()
            || self.named_by.is_some()
            || self.description.is_some()
            || self.member == Member::Marked
            || self.current.is_some()
            || self.url.is_some()
    }

    /// Announces `response`'s widget as described, as a `fallback` when no
    /// role is set.
    pub(crate) fn announce(
        &self,
        response: &egui::Response,
        enablement: crate::owned::Enablement,
        fallback: Role,
    ) {
        let role = self.role.unwrap_or(fallback);
        let name = self.name.as_deref().unwrap_or_default();
        crate::owned::describe(response, enablement, role, None, name);
        if let Some(description) = &self.description {
            response.ctx.accesskit_node_builder(response.id, |node| {
                node.set_description(description.as_str());
            });
        }
        if let Some(current) = self.current {
            response.ctx.accesskit_node_builder(response.id, |node| {
                node.set_aria_current(current.into());
            });
        }
        if let Some(url) = &self.url {
            response.ctx.accesskit_node_builder(response.id, |node| {
                node.set_url(url.as_str());
            });
        }
    }
}

/// The bars of a container: their look, whether they show at all, and the
/// axes they are on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bars {
    pub(crate) look: ScrollLook,
    /// Whether the container shows its bars at all.
    pub(crate) visibility: Scrollbar,
    axis: Axis,
}

impl Bars {
    fn new(look: ScrollLook, axis: Axis, visibility: Scrollbar) -> Self {
        Self {
            look,
            visibility,
            axis,
        }
    }

    /// These bars as the node's settled classes say: a `scrollbar-none` a
    /// look's sheet gives the node is known only once the sheet is applied.
    pub(crate) fn settled(mut self, visibility: Scrollbar) -> Self {
        self.visibility = visibility;
        self
    }

    /// egui's scroll style for these bars over a viewport of `viewport`:
    /// floating, so that they take no room, and as wide when they show as
    /// when the pointer is on them. How much they show is up to
    /// [`paint_in`](Self::paint_in), so egui's own opacities are all 1.
    pub(crate) fn egui(
        &self,
        base: &egui::style::ScrollStyle,
        viewport: Vec2,
    ) -> egui::style::ScrollStyle {
        let width = self.look.bar_width();
        egui::style::ScrollStyle {
            floating: true,
            bar_width: width,
            floating_width: width,
            floating_allocated_width: 0.0,
            bar_inner_margin: 0.0,
            bar_outer_margin: 0.0,
            handle_min_length: self.shortest_thumb(viewport),
            foreground_color: false,
            dormant_background_opacity: 1.0,
            active_background_opacity: 1.0,
            interact_background_opacity: 1.0,
            dormant_handle_opacity: 1.0,
            active_handle_opacity: 1.0,
            interact_handle_opacity: 1.0,
            fade: egui::style::ScrollFadeStyle {
                strength: self.look.fade.strength.into(),
                size: self.look.fade.size.into(),
            },
            ..*base
        }
    }

    /// The rect egui lays the bars along in `viewport`, where the content
    /// overflows along `scrolls`: with bars on both axes, each stops short
    /// of the corner the other runs through, as Radix's corner.
    pub(crate) fn track(&self, viewport: Rect, scrolls: Vec2b) -> Rect {
        if scrolls.x && scrolls.y {
            let width = self.look.bar_width();
            Rect::from_min_max(
                viewport.min,
                (viewport.max - Vec2::splat(width)).max(viewport.min),
            )
        } else {
            viewport
        }
    }

    /// The look's shortest thumb, but at most half of the shortest track
    /// beside `viewport`: a thumb longer than its track has nowhere to move,
    /// and egui's bar panics on a press beside it.
    fn shortest_thumb(&self, viewport: Vec2) -> f32 {
        let enabled = self.axis.enabled();
        let tracks = [
            enabled.y.then_some(viewport.y),
            enabled.x.then_some(viewport.x),
        ];
        tracks
            .into_iter()
            .flatten()
            .fold(f32::from(self.look.min_thumb_length), |shortest, track| {
                shortest.min(track / 2.0)
            })
            .max(0.0)
    }

    /// Paints the bar with `look`'s colours at `shown` of their opacity:
    /// egui paints it from the widget visuals of the `Ui` it is shown in.
    pub(crate) fn paint_in(&self, visuals: &mut egui::Visuals, shown: Opacity) {
        let look = &self.look;
        let at = |color: egui::Color32| color.gamma_multiply(shown.into());
        let widgets = &mut visuals.widgets;
        widgets.inactive.bg_fill = at(look.thumb);
        widgets.hovered.bg_fill = at(look.thumb_hover);
        widgets.active.bg_fill = at(look.thumb_active);
        for widget in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            widget.corner_radius = look.radius.into();
        }
        visuals.extreme_bg_color = at(look.track);
    }

    /// What egui does with the bars of a container that overflows along
    /// `scrolls` when they show at `shown`. egui animates a bar's width in
    /// as it appears; the bar is put at its full width at once instead.
    pub(crate) fn egui_visibility(
        &self,
        ctx: &Context,
        node: Id,
        (scrolls, shown): (Vec2b, Opacity),
    ) -> egui::scroll_area::ScrollBarVisibility {
        use egui::scroll_area::ScrollBarVisibility;
        let on = self.visibility != Scrollbar::None && f32::from(shown) > 0.0;
        for (d, salt) in ["h", "v"].into_iter().enumerate() {
            ctx.animate_bool_with_time(state_id(node).with(salt), on && scrolls[d], 0.0);
        }
        if on {
            ScrollBarVisibility::AlwaysVisible
        } else {
            ScrollBarVisibility::AlwaysHidden
        }
    }
}

/// When a container's bars were last called for, and the offset it was at.
#[derive(Clone, Copy, Debug, Default)]
struct BarActivity {
    called: Option<Duration>,
    offset: Option<Vec2>,
}

fn bar_activity_id(node: Id) -> Id {
    state_id(node).with("bar-activity")
}

fn pinned_id() -> Id {
    Id::NULL.with("eggshell-scroll-bars-pinned")
}

/// Shows every scroll container's bars on `ctx` whenever its content
/// overflows, as [`BarReveal::Always`], whatever the look says.
pub(crate) fn pin_bars(ctx: &Context) {
    ctx.data_mut(|data| data.insert_temp(pinned_id(), true));
}

fn bars_pinned(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(pinned_id()))
        .unwrap_or(false)
}

/// How much the bars of the container `node` show this frame, by `reveal`,
/// when something calls for them now if `called`: the pointer over the
/// container, a scroll layout made, the bar held.
pub(crate) fn bar_opacity(ctx: &Context, node: Id, reveal: BarReveal, called: bool) -> Opacity {
    let now = crate::intent::now(ctx);
    let last = ctx.data_mut(|data| {
        let activity = data.get_temp_mut_or_default::<BarActivity>(bar_activity_id(node));
        if called {
            activity.called = Some(now);
        }
        activity.called
    });
    let (hide_delay, fade) = match reveal {
        _ if bars_pinned(ctx) => return Opacity::OPAQUE,
        BarReveal::Always => return Opacity::OPAQUE,
        BarReveal::Hover { hide_delay, fade } => {
            (hide_delay, crate::transition::allowed(ctx, fade))
        }
    };
    let Some(last) = last else {
        return Opacity::TRANSPARENT;
    };
    let since = now.saturating_sub(last);
    if let Some(left) = hide_delay.checked_sub(since).filter(|left| !left.is_zero()) {
        ctx.request_repaint_after(left);
        return Opacity::OPAQUE;
    }
    let fading = since.saturating_sub(hide_delay);
    if fading < fade {
        ctx.request_repaint();
        return Opacity::new(1.0 - fading.as_secs_f32() / fade.as_secs_f32());
    }
    Opacity::TRANSPARENT
}

/// Notes the offset the container `node` is at once egui has scrolled it
/// this frame, and whether its bar is `held`: an offset that moved since the
/// last frame, by whatever means, calls for the bars, from the next frame if
/// they were hidden in this one.
pub(crate) fn note_bar_activity(
    ctx: &Context,
    node: Id,
    offset: Vec2,
    (held, shown): (bool, Opacity),
) {
    let now = crate::intent::now(ctx);
    let called = ctx.data_mut(|data| {
        let activity = data.get_temp_mut_or_default::<BarActivity>(bar_activity_id(node));
        let scrolled = activity.offset.is_some_and(|last| last != offset);
        activity.offset = Some(offset);
        if scrolled || held {
            activity.called = Some(now);
        }
        scrolled || held
    });
    if called && f32::from(shown) < 1.0 {
        ctx.request_repaint();
    }
}

/// What a container knows about itself once it is laid out.
#[derive(Clone, Debug)]
pub(crate) struct ScrollPlan {
    pub(crate) axis: Axis,
    pub(crate) edge: Option<EdgeScroll>,
    pub(crate) bars: Bars,
    pub(crate) tab: TabRule,
    pub(crate) description: Description,
    /// How far scrolling into view keeps a node from the edges.
    pub(crate) padding: Sides<f32>,
    /// How far the content reaches: what it scrolls over.
    pub(crate) extent: Vec2,
    /// How far the content is scrolled.
    pub(crate) offset: Vec2,
    /// Whether layout moved the offset away from egui's, which then has to
    /// be told.
    pub(crate) moved: bool,
}

impl ScrollPlan {
    /// Whether the content is larger than a viewport of size `viewport` on an
    /// axis that scrolls.
    pub(crate) fn overflows(&self, viewport: Vec2) -> Vec2b {
        let enabled = self.axis.enabled();
        Vec2b::new(
            enabled.x && self.extent.x > viewport.x,
            enabled.y && self.extent.y > viewport.y,
        )
    }

    /// Whether the container is a Tab stop in this layout.
    pub(crate) fn is_tab_stop(&self, viewport: Vec2) -> bool {
        match self.tab {
            TabRule::Never => false,
            TabRule::Always => true,
            TabRule::WhenScrollable => self.overflows(viewport).any(),
        }
    }
}

/// The farthest the content can be scrolled along each axis.
fn limit(extent: Vec2, viewport: Vec2) -> Vec2 {
    (extent - viewport).max(Vec2::ZERO)
}

/// The offset egui keeps for the container, within the content's limit
/// unless egui is deliberately past it (rubber-banding).
pub(crate) fn stored_offset(
    ctx: &Context,
    node: Id,
    axis: Axis,
    extent: Vec2,
    viewport: Vec2,
) -> Vec2 {
    let Some(state) = egui::scroll_area::State::load(ctx, state_id(node)) else {
        return Vec2::ZERO;
    };
    let rewind = ctx.data(|data| data.get_temp::<Rewind>(rewind_id(node)));
    let reported = state.unclamped_offset();
    let offset = match (rewind, touch_drag(ctx, node)) {
        (Some(Rewind(to)), _) => to,
        (None, Some(path)) => path.followed(reported),
        (None, None) => reported,
    };
    let offset = if state.overscroll() == Vec2::ZERO {
        clamp_vec2(offset, Vec2::ZERO, limit(extent, viewport))
    } else {
        offset
    };
    // Text is drawn on whole physical pixels, each paragraph rounded on its
    // own: at a fractional offset, paragraphs round differently from frame to
    // frame and shimmer against each other. A whole-pixel offset moves the
    // content rigidly, as a browser's scroll does.
    let pixels_per_point = ctx.pixels_per_point();
    let offset = (offset * pixels_per_point).round() / pixels_per_point;
    masked(offset, axis)
}

/// `vector` with the components along axes that do not scroll zeroed.
fn masked(vector: Vec2, axis: Axis) -> Vec2 {
    let enabled = axis.enabled();
    Vec2::new(
        if enabled.x { vector.x } else { 0.0 },
        if enabled.y { vector.y } else { 0.0 },
    )
}

/// How far to move the offset along one axis to show `item` in `view`, both
/// as `(start, end)`. With an `align` the item is aligned that way; without,
/// it moves the least, and an item larger than the view shows its start.
pub(crate) fn reveal(view: (f32, f32), item: (f32, f32), align: Option<Align>) -> f32 {
    match align {
        Some(align) => {
            let at = align.to_factor();
            let lerp = |(start, end): (f32, f32)| start + (end - start) * at;
            lerp(item) - lerp(view)
        }
        None if item.0 < view.0 => item.0 - view.0,
        None if item.1 > view.1 => (item.1 - view.1).min(item.0 - view.0),
        None => 0.0,
    }
}

/// Whether a drag has already scrolled a container this layout.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Taken {
    Free,
    Scrolled,
}

/// The scrolling one layout does: the requests made since the last, and the
/// drag's pull at the edges.
pub(crate) struct Settle {
    shell: Shell,
    pending: Vec<Request>,
    pointer: Option<Pos2>,
    dt: f32,
    edge: Taken,
}

impl Settle {
    pub(crate) fn new(shell: Shell) -> Self {
        let ctx = &shell.ctx;
        let pass = ctx.cumulative_pass_nr();
        let pending = shell
            .kept
            .with(|kept| std::mem::take(&mut kept.scrolls.pending))
            .into_iter()
            .filter(|request| pass <= request.pass.saturating_add(REQUEST_LIFE))
            .collect();
        Self {
            pending,
            pointer: shell.drag_pointer(),
            dt: ctx.input(|input| input.stable_dt).min(0.1),
            edge: Taken::Free,
            shell,
        }
    }

    pub(crate) fn offset(&self, node: Id, axis: Axis, extent: Vec2, viewport: Vec2) -> Vec2 {
        stored_offset(&self.shell.ctx, node, axis, extent, viewport)
    }

    /// Applies what is wanted of the container at `nodes[at]` to its content,
    /// the nodes after it, which are laid out at the plan's offset: moves
    /// them if the offset changes, and publishes the viewport.
    pub(crate) fn settle(&mut self, nodes: &mut Nodes, at: usize) {
        let Some((node, content)) = nodes.split_after_mut(at) else {
            return;
        };
        let Some(ScrollMut { id, viewport, plan }) = node.as_scroll_mut() else {
            return;
        };
        let start = plan.offset;
        let max = limit(plan.extent, viewport.size());
        let enabled = plan.axis.enabled();
        let origin = |offset: Vec2| viewport.min.to_vec2() - offset;

        let mut want = start;
        for request in &mut self.pending {
            let item = match &request.wish {
                Wish::By(delta) if request.container == Some(id) => {
                    want += *delta;
                    request.applied = true;
                    continue;
                }
                Wish::Rect { rect, align } if request.container == Some(id) => {
                    Some((rect.translate(origin(want)), *align))
                }
                Wish::Node { node, align } => content
                    .iter()
                    .find(|candidate| candidate.id() == Some(*node))
                    .map(|found| (found.rect().translate(origin(want) - origin(start)), *align)),
                _ => None,
            };
            if let Some((item, align)) = item {
                request.applied = true;
                if enabled.x {
                    want.x += reveal(
                        (
                            viewport.min.x + plan.padding.left,
                            viewport.max.x - plan.padding.right,
                        ),
                        (item.min.x, item.max.x),
                        align,
                    );
                }
                if enabled.y {
                    want.y += reveal(
                        (
                            viewport.min.y + plan.padding.top,
                            viewport.max.y - plan.padding.bottom,
                        ),
                        (item.min.y, item.max.y),
                        align,
                    );
                }
            }
        }
        if bar_held(&self.shell, id) {
            want = start;
        }
        if want != start {
            want = clamp_vec2(masked(want, plan.axis), Vec2::ZERO, max);
        }
        if let (Some(edge), Some(pointer), Taken::Free) = (plan.edge, self.pointer, self.edge)
            && viewport.expand(f32::from(edge.band)).contains(pointer)
        {
            let step = masked(edge.velocity(viewport, pointer) * self.dt, plan.axis);
            let next = clamp_vec2(want + step, Vec2::ZERO, max);
            if next != want {
                want = next;
                self.edge = Taken::Scrolled;
                self.shell.ctx.request_repaint();
            }
        }

        if want != start {
            let by = start - want;
            for node in content.iter_mut() {
                node.translate(by);
            }
            plan.offset = want;
            plan.moved = true;
        }
        let published = Viewport {
            rect: viewport,
            content: content.first().map_or(Rect::NOTHING, |root| {
                Rect::from_min_size(root.rect().min, plan.extent)
            }),
        };
        self.shell
            .kept
            .with(|kept| kept.scrolls.viewports.insert(id, published));
    }

    /// Keeps the requests no container has applied yet, for the next layout.
    pub(crate) fn finish(self) {
        let kept: Vec<Request> = self
            .pending
            .into_iter()
            .filter(|request| !request.applied)
            .collect();
        self.shell.kept.with(|state| {
            state.scrolls.pending.splice(0..0, kept);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn children_with_answers_what_the_body_returns() {
        let mut headless = crate::testing::Headless::new(egui::vec2(100.0, 100.0));
        let built = std::cell::Cell::new(None);
        headless.layout(&(), |b, _| {
            let (_, count) = b.scroll("list", crate::tw()).children_with(|s| {
                s.text(crate::tw(), "one");
                1
            });
            built.set(Some(count));
        });
        assert_eq!(built.get(), Some(1));
    }

    #[test]
    fn reveal_moves_the_least_that_shows_the_item() {
        let view = (100.0, 200.0);
        assert_eq!(reveal(view, (120.0, 180.0), None), 0.0, "already visible");
        assert_eq!(
            reveal(view, (50.0, 90.0), None),
            -50.0,
            "above: its top to the top"
        );
        assert_eq!(
            reveal(view, (210.0, 260.0), None),
            60.0,
            "below: its bottom to the bottom"
        );
    }

    #[test]
    fn reveal_shows_the_start_of_an_item_larger_than_the_view() {
        let view = (100.0, 200.0);
        assert_eq!(reveal(view, (150.0, 400.0), None), 50.0);
        assert_eq!(reveal(view, (20.0, 400.0), None), -80.0);
    }

    #[test]
    fn reveal_aligns_the_item_when_asked() {
        let view = (100.0, 200.0);
        let item = (300.0, 340.0);
        assert_eq!(reveal(view, item, Some(Align::Start)), 200.0);
        assert_eq!(reveal(view, item, Some(Align::Center)), 170.0);
        assert_eq!(reveal(view, item, Some(Align::End)), 140.0);
    }

    #[test]
    fn the_limit_is_zero_for_content_that_fits() {
        assert_eq!(
            limit(Vec2::new(50.0, 80.0), Vec2::new(100.0, 100.0)),
            Vec2::ZERO
        );
        assert_eq!(
            limit(Vec2::new(150.0, 300.0), Vec2::new(100.0, 100.0)),
            Vec2::new(50.0, 200.0)
        );
    }

    #[test]
    fn axes_that_do_not_scroll_keep_no_offset() {
        let offset = Vec2::new(5.0, 7.0);
        assert_eq!(masked(offset, Axis::Y), Vec2::new(0.0, 7.0));
        assert_eq!(masked(offset, Axis::X), Vec2::new(5.0, 0.0));
        assert_eq!(masked(offset, Axis::Both), offset);
    }
}
