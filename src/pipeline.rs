//! The frame pipeline: [`LayoutState::build`] gives [`Built`], whose
//! [`layout`](Built::layout) gives [`Placed`].

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use egui::{Id, Rect, Role, Vec2, ViewportId, vec2};
use taffy::{
    AvailableSpace, Baselines, Dimension, Display, Layout, LayoutInput, LayoutOutput,
    LengthPercentageAuto, NodeId, Overflow, Point, Position, ResolveOrZero, Size, Style,
    compute_leaf_layout, style_helpers::length,
};

use crate::actions::Action;
use crate::builder::Builder;
use crate::collapse::{Collapse, Flight};
use crate::commands::{Commands, Declared};
use crate::debug::{DebugOverlay, Phase, Timer};
use crate::dismiss::Opening;
use crate::dnd::{Decls, EdgeScroll, NodeDrag};
use crate::finite;
use crate::focus;
use crate::kept::Handle;
use crate::key::{ReadablePath, Seen, layout_root, root_id};
use crate::layout_tree::LayoutTree;
use crate::measure::{Content, Measure, measure_content};
use crate::nodes::Nodes;
use crate::overlay::{Anchor, AnchorLookup, AnchorVisibility, Focus, MatchWidth, place};
use crate::owned::splitter::Side;
use crate::prim::Prim;
use crate::region::{self, RegionDecl};
use crate::roots::{
    ById, Form, Home, Layer, LayerKind, PlacedOverlay, PlacedRoot, PlacedRootKind, Presentation,
    RootDecl, modal_layout, root_of,
};
use crate::scroll::{Axis, Bars, Description, ScrollPlan, Settle};
use crate::shell::Shell;
use crate::stack::Stack;
use crate::text::{TextStyle, VAlign, WhiteSpace};
use crate::tw::{
    BoxPaint, Focusability, Grouping, PointerEvents, RingPlacement, Sensing, Sides, Variants,
    Visibility,
};

/// The kind of a node in the tree, the library's own roots and leaves among
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TreeKind {
    /// The root, as large as the area.
    Root,
    /// An anonymous container: [`div`](crate::Builder::div).
    Div,
    /// An identified container: [`div_with_key`](crate::Builder::div_with_key).
    KeyedDiv,
    /// An identified application leaf.
    Leaf,
    /// Anonymous text: [`text`](crate::Builder::text).
    Text,
    /// An identified text leaf: [`text_with_key`](crate::Builder::text_with_key).
    KeyedText,
    /// An anonymous icon: [`icon`](crate::Builder::icon).
    Icon,
    /// An identified icon: [`icon_with_key`](crate::Builder::icon_with_key).
    KeyedIcon,
    /// An anonymous image.
    Image,
    /// An anonymous empty box, typically a separator.
    Rule,
    /// Anonymous custom paint.
    Paint,
    /// An identified scroll container: a leaf of its tree, with the root of
    /// its content as its only child.
    Scroll,
    /// The root of a scroll container's content, laid out on its own.
    ScrollContent,
    /// The root of an overlay, laid out on its own and placed against its
    /// anchor.
    Overlay,
    /// TODO(prose): the root of a popped-out subtree, laid out in its window.
    Window,
    /// An identified region: a leaf that only layout sizes, with the root of
    /// its content built after the layout around it.
    Region,
    /// The root of a region's content, laid out at its leaf's content box.
    RegionContent,
}

impl TreeKind {
    /// The kind an application sees, or `None` for a root of the library's
    /// own.
    fn public(self) -> Option<NodeKind> {
        Some(match self {
            Self::Root | Self::ScrollContent | Self::RegionContent => return None,
            Self::Leaf => NodeKind::Leaf,
            Self::Div => NodeKind::Div,
            Self::KeyedDiv => NodeKind::KeyedDiv,
            Self::Text => NodeKind::Text,
            Self::KeyedText => NodeKind::KeyedText,
            Self::Icon => NodeKind::Icon,
            Self::KeyedIcon => NodeKind::KeyedIcon,
            Self::Image => NodeKind::Image,
            Self::Rule => NodeKind::Rule,
            Self::Paint => NodeKind::Paint,
            Self::Scroll => NodeKind::Scroll,
            Self::Overlay => NodeKind::Overlay,
            Self::Window => NodeKind::Window,
            Self::Region => NodeKind::Region,
        })
    }
}

/// The kind of a node an application declared, for diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NodeKind {
    /// An anonymous container: [`div`](crate::Builder::div).
    Div,
    /// An identified container: [`div_with_key`](crate::Builder::div_with_key).
    KeyedDiv,
    /// An application's own leaf, such as [`custom`](crate::Builder::custom).
    Leaf,
    /// Anonymous text: [`text`](crate::Builder::text).
    Text,
    /// An identified text leaf: [`text_with_key`](crate::Builder::text_with_key).
    KeyedText,
    /// An anonymous icon: [`icon`](crate::Builder::icon).
    Icon,
    /// An identified icon: [`icon_with_key`](crate::Builder::icon_with_key).
    KeyedIcon,
    /// An anonymous image.
    Image,
    /// An anonymous empty box, typically a separator.
    Rule,
    /// Anonymous custom paint.
    Paint,
    /// An identified scroll container.
    Scroll,
    /// The root of an overlay, placed against its anchor.
    Overlay,
    /// The root of a popped-out subtree, laid out in its window.
    Window,
    /// An identified region: a leaf that only layout sizes, its content built
    /// after the layout around it.
    Region,
}

/// Whether focus goes to a node as the overlay it is in opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum OpenFocus {
    /// To the overlay's first focusable, unless another node is chosen.
    #[default]
    Elsewhere,
    /// To this node: the current colour of a swatch picker.
    Here,
    /// To this node, unless another is marked [`Here`](Self::Here): an
    /// alert dialog's cancel button.
    Fallback,
}

/// Whether a node holds keyboard focus inside it this frame: a field box
/// asked to [`focus_now`](crate::owned::options::Interactive::focus_now)
/// gives it to its first control, unless a control inside already has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FocusInside {
    #[default]
    Never,
    Now,
}

/// taffy's per-node context.
pub(crate) struct Node {
    pub identity: Identity<ScrollNode>,
    pub path: String,
    pub kind: TreeKind,
    pub paint: BoxPaint,
    pub text: TextStyle,
    /// The look the node is built, measured and drawn with: the context's,
    /// or a [`with_look`](Builder::with_look) scope's.
    pub look: Arc<crate::Look>,
    pub text_valign: VAlign,
    pub prim: Option<Prim>,
    pub measure: Option<usize>,
    pub draw_kind: DrawKind,
    pub z: i16,
    pub inert: bool,
    pub pointer_events: PointerEvents,
    pub(crate) visibility: Option<Visibility>,
    pub interaction: Interaction,
    /// For a region's leaf, the root of its content, once built.
    pub region: Option<NodeId>,
    /// For a collapsible's wrapper that is opening or closing.
    pub collapse: Option<Collapse>,
    /// For a table's grid, the tracks of its columns, whose `auto` ones are
    /// laid out as a browser's auto table layout lays out its columns.
    pub table: Option<Box<[crate::Track]>>,
    pub description: Option<Box<Description>>,
    /// The role a library control announces from its draw closure.
    pub announced: Option<Role>,
    pub action: Option<Action>,
    pub open_focus: OpenFocus,
    pub focus_inside: FocusInside,
    /// For a splitter, the neighbour it sizes.
    pub pane: Option<Side>,
    /// For a group the arrow keys move through, what it does with its items.
    pub group: Option<crate::roving::Group>,
    /// For an item of a group, whether it is the chosen one.
    pub selection: Option<crate::owned::Mark>,
    /// For a child its container's rules by where it sits reached, the
    /// sides whose border they took away.
    pub joined: Option<Sides<bool>>,
    /// The class that set each of the node's properties, with `inspect`.
    #[cfg(feature = "inspect")]
    pub origins: Option<Box<crate::tw::Origins>>,
}

impl Node {
    /// A node with no identity, paint or behaviour.
    pub(crate) fn bare(
        kind: TreeKind,
        path: String,
        (text, look): (TextStyle, Arc<crate::Look>),
    ) -> Self {
        Self {
            identity: Identity::Anonymous,
            path,
            kind,
            paint: BoxPaint::default(),
            text,
            look,
            text_valign: VAlign::Top,
            prim: None,
            measure: None,
            draw_kind: DrawKind::Paint,
            z: 0,
            inert: false,
            pointer_events: PointerEvents::Auto,
            visibility: None,
            interaction: Interaction::default(),
            region: None,
            collapse: None,
            table: None,
            description: None,
            announced: None,
            action: None,
            open_focus: OpenFocus::Elsewhere,
            focus_inside: FocusInside::Never,
            pane: None,
            group: None,
            selection: None,
            joined: None,
            #[cfg(feature = "inspect")]
            origins: None,
        }
    }
}

/// Whether a node is identified, and what only an identified node carries.
/// `S` is what it carries as a scroll container: its leaf's [`ScrollNode`]
/// until layout, its [`ScrollPlan`] after.
#[derive(Debug)]
pub(crate) enum Identity<S> {
    Anonymous,
    Identified(Identified<S>),
}

#[derive(Debug)]
pub(crate) struct Identified<S> {
    pub(crate) id: Id,
    /// The index of its draw closure.
    pub(crate) draw: Option<usize>,
    pub(crate) drag: Option<Box<NodeDrag>>,
    pub(crate) scroll: Option<S>,
}

impl<S> Identity<S> {
    pub(crate) fn of(id: Option<Id>) -> Self {
        match id {
            Some(id) => Self::Identified(Identified {
                id,
                draw: None,
                drag: None,
                scroll: None,
            }),
            None => Self::Anonymous,
        }
    }

    pub(crate) fn id(&self) -> Option<Id> {
        self.identified().map(|identified| identified.id)
    }

    pub(crate) fn identified(&self) -> Option<&Identified<S>> {
        match self {
            Self::Identified(identified) => Some(identified),
            Self::Anonymous => None,
        }
    }

    pub(crate) fn identified_mut(&mut self) -> Option<&mut Identified<S>> {
        match self {
            Self::Identified(identified) => Some(identified),
            Self::Anonymous => None,
        }
    }

    pub(crate) fn draw(&self) -> Option<usize> {
        self.identified()?.draw
    }

    pub(crate) fn drag(&self) -> Option<&NodeDrag> {
        self.identified()?.drag.as_deref()
    }

    pub(crate) fn scroll(&self) -> Option<&S> {
        self.identified()?.scroll.as_ref()
    }

    pub(crate) fn scroll_mut(&mut self) -> Option<&mut S> {
        self.identified_mut()?.scroll.as_mut()
    }
}

/// Whether a node with this `interaction` and draw is a Tab stop by what its
/// classes declare, or its draw closure adds widgets that may be.
pub(crate) fn takes_tab(interaction: &Interaction, draw_kind: DrawKind) -> bool {
    draw_kind == DrawKind::Widgets
        || interaction
            .focusability
            .sense(interaction.sensing)
            .is_focusable()
}

/// What a node's draw closure does, for a node scrolled out of view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DrawKind {
    /// It paints. It does not run while the node is culled.
    #[default]
    Paint,
    /// It adds focusable or accessible widgets. It still runs while the node
    /// is culled, without painting.
    Widgets,
}

/// What a scroll container's leaf carries until layout.
pub(crate) struct ScrollNode {
    pub axis: Axis,
    pub edge: Option<EdgeScroll>,
    pub bars: Bars,
    pub tab: crate::scroll::TabRule,
    pub description: crate::scroll::Description,
    /// How far scrolling into view keeps a node from the edges.
    pub padding: crate::tw::Sides<f32>,
    /// The root of the content, laid out on its own.
    pub content: NodeId,
    /// How far the content reaches, once laid out: what it scrolls over.
    pub extent: egui::Vec2,
}

/// Where a node's text colour comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ColorSource {
    #[default]
    Own,
    Inherited,
}

/// Whether a node is hovered by the hit test, or whenever the pointer is
/// over its rect: a table row stays hovered under a button in one of its
/// cells, which lies over it as a sibling, not inside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum HoverBy {
    #[default]
    Hit,
    Rect,
}

/// Whether a node has a context menu of its own, which a secondary click on
/// the text inside it opens instead of the library's text menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ContextMenu {
    #[default]
    None,
    Own,
}

/// What a node does when the pointer meets it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Interaction {
    pub sensing: Sensing,
    pub focusability: Focusability,
    pub cursor: Option<egui::CursorIcon>,
    pub grouping: Grouping,
    pub variants: Variants,
    pub color_source: ColorSource,
    pub hover_by: HoverBy,
    pub tiling: crate::tiling::Tiling,
    /// How far past its hit rect, on each side, the node takes the pointer.
    pub hit_outset: egui::Vec2,
    pub touch_target: crate::finger::TouchTarget,
    pub context_menu: ContextMenu,
}

impl Interaction {
    /// The area a finger's press on the node with hit area `hit` lands in.
    pub(crate) fn touch_area(&self, hit: Rect) -> Rect {
        match self.touch_target {
            crate::finger::TouchTarget::AsHit => hit.expand2(self.hit_outset),
            crate::finger::TouchTarget::Finger => crate::finger::area(hit, self.hit_outset),
        }
    }
}

pub(crate) type MeasureFn<'f> = Box<dyn Fn(&Measure<'_>) -> Size<f32> + 'f>;
pub(crate) type DrawFn<A> = Box<dyn FnOnce(&mut A, &mut egui::Ui)>;
pub(crate) type AppFn<A> = Box<dyn FnOnce(&mut A)>;
/// What runs when the library dismisses an overlay, told why.
pub(crate) type DismissFn<A> = Box<dyn FnOnce(&mut A, crate::overlay::Dismissed)>;

/// Build data that persists across frames so allocations are reused.
pub(crate) struct BuildState {
    /// Names this state among those sharing a context: the owner a drag's
    /// gesture is tagged with.
    pub scope: Id,
    /// The id every node's path derives from.
    pub root: Id,
    pub name: Option<&'static str>,
    pub alive: std::sync::Arc<()>,
    /// Where the pass being built was started.
    pub built_at: &'static std::panic::Location<'static>,
    pub kept: Handle,
    pub tree: LayoutTree,
    pub seen: Seen,
    /// What the nodes built under a container with `has` rules say of
    /// themselves, until it closes.
    pub observed: std::collections::HashMap<NodeId, Vec<crate::tw::Observed>>,
    /// The classes of the nodes built as children of a container with rules
    /// over its children by where they sit, until it closes.
    pub placed: std::collections::HashMap<NodeId, crate::Tw>,
    /// The rules containers declared this frame, by the index `Rules` holds.
    pub links: Vec<crate::tw::Link>,
    /// What the look's sheet gave the parts built so far.
    pub sheets: crate::sheet::Memo,
    pub names: ReadablePath,
    pub pass: Pass,
    pub text_menu: crate::owned::menu::TextMenuSlot,
}

/// Whether what is being built is the frame, or a candidate measured and
/// thrown away ([`Builder::max_content_width`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pass {
    Live,
    Scratch,
}

impl BuildState {
    /// A state to build a candidate in: its own tree, its own memory, and no
    /// claim on any key, so that building it leaves nothing behind.
    pub(crate) fn scratch(&self) -> Self {
        Self {
            scope: self.scope,
            root: self.root,
            name: self.name,
            alive: self.alive.clone(),
            built_at: self.built_at,
            kept: Handle::new(self.kept.with(|kept| kept.look.clone())),
            tree: self.tree.scratch(),
            seen: Seen::default(),
            observed: std::collections::HashMap::new(),
            placed: std::collections::HashMap::new(),
            links: Vec::new(),
            sheets: crate::sheet::Memo::default(),
            names: ReadablePath::default(),
            pass: Pass::Scratch,
            text_menu: Default::default(),
        }
    }
}

#[cfg(debug_assertions)]
impl BuildState {
    pub(crate) fn claimant(&self) -> crate::key::claims::Layout {
        crate::key::claims::Layout {
            scope: self.scope,
            alive: self.alive.clone(),
        }
    }
}

/// What a frame's closures are built around, whatever application data they
/// take. A mount's builder shares it with the page's.
pub(crate) struct FrameCore<'f> {
    pub ctx: &'f egui::Context,
    pub measures: Vec<MeasureFn<'f>>,
    /// The roots, the base first and each overlay in the order it was
    /// declared: a slot is reserved before a body is built, so an overlay
    /// declared in a body comes after the overlay it is declared in.
    pub roots: Vec<RootDecl>,
    /// Every pop-out declared, inline or popped out.
    pub pop_outs: Vec<Id>,
    /// The root whose body is being built.
    pub current: usize,
    /// Whether a collapsible is opening or closing in this frame.
    pub size_in_flight: bool,
    /// Every mount declared, in the order they were.
    pub mounts: Vec<crate::mount::MountDecl>,
    /// The overlays whose exit finished in this frame.
    pub exits: Vec<Id>,
}

/// One frame's closures. `'f` is how long the build may borrow application data.
pub(crate) struct Frame<'f, A> {
    pub core: FrameCore<'f>,
    /// The draw closures of each slot a node names, run in order.
    pub draws: Vec<Vec<DrawFn<A>>>,
    pub drag: Decls<A>,
    /// The regions declared, by the index of the root each was declared in.
    pub regions: Vec<(usize, RegionDecl<'f, A>)>,
    /// What to run when an overlay is dismissed, by the overlay's id.
    pub dismiss: HashMap<Id, DismissFn<A>>,
    /// What to run when a pop-out's window is closed or moved, by its id.
    pub windows: HashMap<Id, crate::window::Hooks<A>>,
    /// What to run for the overlays that finished leaving this frame.
    pub exited: Vec<AppFn<A>>,
    pub build_built: Option<crate::owned::tooltip::BuildBuilt<A>>,
    /// The command tables each root declared, by the root's index.
    pub tables: Vec<(usize, Commands<A>)>,
    /// The application data the commands' enablement is read from.
    pub app: Option<&'f A>,
    /// What runs the chords of every table declared, the page's and the
    /// mounts'.
    pub commands: Vec<Declared<A>>,
}

impl<'f, A> std::ops::Deref for Frame<'f, A> {
    type Target = FrameCore<'f>;

    fn deref(&self) -> &FrameCore<'f> {
        &self.core
    }
}

impl<'f, A> std::ops::DerefMut for Frame<'f, A> {
    fn deref_mut(&mut self) -> &mut FrameCore<'f> {
        &mut self.core
    }
}

impl<'f> FrameCore<'f> {
    /// Takes the declaration of root `at` for layout, leaving an empty one
    /// that the closures of its regions declare into.
    pub(crate) fn take_decl(&mut self, at: usize) -> RootDecl {
        self.roots
            .get_mut(at)
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// The declaration of the root whose body is being built.
    pub(crate) fn current_mut(&mut self) -> Option<&mut RootDecl> {
        self.roots.get_mut(self.current)
    }

    /// Records `leaf` as a scroll container of the root being built.
    pub(crate) fn add_scroll(&mut self, leaf: NodeId) {
        if let Some(root) = self.current_mut() {
            root.scrolls.push(leaf);
        }
    }
}

impl<'f, A> Frame<'f, A> {
    pub(crate) fn new(ctx: &'f egui::Context) -> Self {
        Self {
            core: FrameCore {
                ctx,
                measures: Vec::new(),
                roots: vec![RootDecl::default()],
                pop_outs: Vec::new(),
                current: 0,
                size_in_flight: false,
                mounts: Vec::new(),
                exits: Vec::new(),
            },
            draws: Vec::new(),
            drag: Decls::default(),
            regions: Vec::new(),
            dismiss: HashMap::new(),
            windows: HashMap::new(),
            exited: Vec::new(),
            build_built: None,
            tables: Vec::new(),
            app: None,
            commands: Vec::new(),
        }
    }

    /// Takes the regions declared in root `at`, in the order they were
    /// declared.
    pub(crate) fn take_regions(&mut self, at: usize) -> Vec<RegionDecl<'f, A>> {
        let (taken, kept) = std::mem::take(&mut self.regions)
            .into_iter()
            .partition(|(root, _)| *root == at);
        self.regions = kept;
        taken.into_iter().map(|(_, region)| region).collect()
    }
}

/// Where a builder puts what it declares that takes application data: the
/// page's [`Frame`], or a mount's, which lifts each closure through its lens
/// into the frame around it.
pub(crate) trait Sink<'f, A>: std::ops::DerefMut<Target = FrameCore<'f>> {
    /// Runs `draw` after the draw closure in `slot`, if there is one, and
    /// returns the slot that runs both.
    fn attach_draw(&mut self, slot: Option<usize>, draw: DrawFn<A>) -> usize;
    fn add_drop(&mut self, decl: crate::dnd::DropDecl<A>) -> usize;
    fn add_end(&mut self, decl: crate::dnd::EndDecl<A>);
    /// Declares a region in the root being built.
    fn add_region(&mut self, region: RegionDecl<'f, A>);
    fn on_dismiss(&mut self, overlay: Id, then: DismissFn<A>);
    fn on_exited(&mut self, then: AppFn<A>);
    fn window_hooks(&mut self, window: Id, hooks: crate::window::Hooks<A>);
    fn build_built(&self) -> Option<crate::owned::tooltip::BuildBuilt<A>>;
    fn set_build_built(&mut self, build: crate::owned::tooltip::BuildBuilt<A>);
    /// Declares the command table of the root being built, or returns it if
    /// that root has one.
    fn declare_commands(&mut self, table: &Commands<A>, app: &'f A) -> Result<(), Twice>;
    /// The command `id` names, from the tables whose chords are live in the
    /// root being built, as the application data has it.
    fn command(&self, id: Id, shell: &crate::Shell) -> Option<crate::commands::Bound<A>>;
    /// The handler of the entries of the command `id`, from the same tables.
    fn entries(&self, id: Id) -> Option<crate::entries::Handler<A>>;
    /// Adds what runs a table's chords.
    fn dispatch(&mut self, declared: Declared<A>);
    /// The mount the builder builds in, if it is in one.
    fn within(&self) -> Option<crate::commands::Within>;
}

/// A root's command table, declared again in the same frame.
pub(crate) struct Twice;

impl<'f, A> Sink<'f, A> for Frame<'f, A> {
    fn attach_draw(&mut self, slot: Option<usize>, draw: DrawFn<A>) -> usize {
        if let Some(slot) = slot
            && let Some(at) = self.draws.get_mut(slot)
        {
            at.push(draw);
            return slot;
        }
        let at = self.draws.len();
        self.draws.push(vec![draw]);
        at
    }

    fn add_drop(&mut self, decl: crate::dnd::DropDecl<A>) -> usize {
        self.drag.push_drop(decl)
    }

    fn add_end(&mut self, decl: crate::dnd::EndDecl<A>) {
        self.drag.push_end(decl);
    }

    fn add_region(&mut self, region: RegionDecl<'f, A>) {
        self.regions.push((self.core.current, region));
    }

    fn on_dismiss(&mut self, overlay: Id, then: DismissFn<A>) {
        self.dismiss.insert(overlay, then);
    }

    fn on_exited(&mut self, then: AppFn<A>) {
        self.exited.push(then);
    }

    fn window_hooks(&mut self, window: Id, hooks: crate::window::Hooks<A>) {
        self.windows.insert(window, hooks);
    }

    fn build_built(&self) -> Option<crate::owned::tooltip::BuildBuilt<A>> {
        self.build_built
    }

    fn set_build_built(&mut self, build: crate::owned::tooltip::BuildBuilt<A>) {
        self.build_built = Some(build);
    }

    fn declare_commands(&mut self, table: &Commands<A>, app: &'f A) -> Result<(), Twice> {
        let root = self.core.current;
        if self.tables.iter().any(|(at, _)| *at == root) {
            return Err(Twice);
        }
        self.app = Some(app);
        self.tables.push((root, table.clone()));
        self.commands.push(Declared {
            root,
            within: None,
            table: crate::commands::Table::Own(table.clone()),
        });
        Ok(())
    }

    fn command(&self, id: Id, shell: &crate::Shell) -> Option<crate::commands::Bound<A>> {
        crate::commands::look_up(&self.core, &self.tables, (self.app?, shell), id)
    }

    fn entries(&self, id: Id) -> Option<crate::entries::Handler<A>> {
        crate::commands::look_up_entries(&self.core, &self.tables, id)
    }

    fn dispatch(&mut self, declared: Declared<A>) {
        self.commands.push(declared);
    }

    fn within(&self) -> Option<crate::commands::Within> {
        None
    }
}

/// TODO(prose): a style, light and dark, that every [`LayoutState`] made from
/// it builds and draws with; [`set`](Self::set) switches them all from their
/// next build. A cheap handle: clones share the style.
#[derive(Clone)]
pub struct SharedLook(
    std::sync::Arc<std::sync::Mutex<crate::contract::Themed<std::sync::Arc<crate::Look>>>>,
);

impl SharedLook {
    /// TODO(prose): a handle holding `look`: a [`Shadcn`](crate::theme::Shadcn)
    /// preset, or a light and dark pair of looks.
    pub fn new(look: impl Into<crate::contract::Themed<std::sync::Arc<crate::Look>>>) -> Self {
        Self(std::sync::Arc::new(std::sync::Mutex::new(look.into())))
    }

    /// TODO(prose): switches the style of every layout made from this handle,
    /// from their next build.
    pub fn set(&self, look: impl Into<crate::contract::Themed<std::sync::Arc<crate::Look>>>) {
        *crate::sync::lock(&self.0) = look.into();
    }

    /// TODO(prose): the style, light and dark.
    pub fn get(&self) -> crate::contract::Themed<std::sync::Arc<crate::Look>> {
        crate::sync::lock(&self.0).clone()
    }
}

/// Owns the state a frame is built in; reuse one across frames.
///
/// The root's text style defaults to the text of the layout's own
/// [`Look`](crate::Look) for the context's theme, in egui's text color,
/// recomputed on every build so theme changes apply. [`with_base_text`](Self::with_base_text)
/// replaces it, and [`set_base_text`](Self::set_base_text) changes or clears
/// that between builds. Any subtree can still override fields with text classes on a
/// div.
///
/// Eggshell's own state between frames (the overlay stack, the listbox
/// highlight, the layout animation) lives here, not in the egui context, so an
/// app that lays out a bar and a page in one context keeps them apart. egui
/// keeps egui's own (focus, text-edit memory, the clock), and diagnostics are
/// context-wide.
pub struct LayoutState {
    st: BuildState,
    base_text: Option<TextStyle>,
}

/// A fresh name for a [`LayoutState`].
fn fresh_scope() -> Id {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    root_id().with((
        "layout-state",
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
    ))
}

/// Gives egui the look of the layout's own look, both themes and its
/// fonts, when it differs from the one given last: egui's widgets read
/// their visuals and fonts from the context.
fn give_egui_its_look(ctx: &egui::Context, kept: &Handle) {
    use std::sync::Arc;
    let look = kept.with(|kept| kept.look.get());
    let given = kept.with(|kept| {
        kept.egui_applied.as_ref().is_some_and(|applied| {
            Arc::ptr_eq(&applied.light, &look.light) && Arc::ptr_eq(&applied.dark, &look.dark)
        })
    });
    if given {
        return;
    }
    crate::theme::warn_low_contrast(ctx, &look.light.tokens);
    if !Arc::ptr_eq(&look.light, &look.dark) {
        crate::theme::warn_low_contrast(ctx, &look.dark.tokens);
    }
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let half = look.get(theme).clone();
        ctx.style_mut_of(theme, |egui| half.egui_style(theme, egui));
    }
    for half in [&look.light, &look.dark] {
        for font in &half.fonts {
            ctx.add_font(font.clone());
        }
    }
    kept.with(|kept| kept.egui_applied = Some(look));
}

impl LayoutState {
    pub(crate) fn kept(&self) -> &Handle {
        &self.st.kept
    }

    /// The id every node's path derives from.
    #[cfg_attr(not(feature = "driver"), expect(dead_code))]
    pub(crate) fn root(&self) -> Id {
        self.st.root
    }

    /// This state, reached from where only `ctx` is at hand.
    pub fn shell(&self, ctx: &egui::Context) -> crate::Shell {
        crate::Shell::new(ctx, &self.st.kept)
    }

    /// TODO(prose): an empty state that builds, draws and gives egui its
    /// look in `look`'s style, the half for the context's theme; it follows
    /// [`SharedLook::set`].
    ///
    /// Node ids derive from a root shared by every unnamed state, so two
    /// unnamed states in one egui context must not use the same top-level
    /// key; [`named`](Self::named) keeps their ids apart.
    pub fn new(look: &SharedLook) -> Self {
        Self::with_name(None, look)
    }

    /// An empty state whose node ids are salted by `name`.
    ///
    /// Use it for each of several layouts that share an egui context (a bar
    /// and a page): their top-level keys then cannot collide in egui's
    /// per-id memory (focus, scroll offsets, text edits). The salt is a hash
    /// of the name, so the ids, and the state egui persists under them, are
    /// the same on every run.
    ///
    /// In debug builds, another state of the context built with the same
    /// name in the same pass is reported as
    /// [`Problem::LayoutNameClash`](crate::Problem::LayoutNameClash).
    pub fn named(name: &'static str, look: &SharedLook) -> Self {
        Self::with_name(Some(name), look)
    }

    fn with_name(name: Option<&'static str>, look: &SharedLook) -> Self {
        Self {
            st: BuildState {
                scope: fresh_scope(),
                root: layout_root(name),
                name,
                alive: std::sync::Arc::default(),
                built_at: std::panic::Location::caller(),
                kept: Handle::new(look.clone()),
                tree: LayoutTree::new(),
                seen: Seen::default(),
                observed: std::collections::HashMap::new(),
                placed: std::collections::HashMap::new(),
                links: Vec::new(),
                sheets: crate::sheet::Memo::default(),
                names: ReadablePath::default(),
                pass: Pass::Live,
                text_menu: Default::default(),
            },
            base_text: None,
        }
    }

    /// Uses `base` as the root text style of every build instead of the
    /// look's text.
    pub fn with_base_text(mut self, base: TextStyle) -> Self {
        self.base_text = Some(base);
        self
    }

    /// Uses `source` for the clipboard reads and writes of this layout, in
    /// place of the system's: a test's [`FakeClipboard`](crate::testing::FakeClipboard).
    pub fn with_clipboard(self, source: std::sync::Arc<dyn crate::ClipboardSource>) -> Self {
        self.set_clipboard(Some(source));
        self
    }

    /// Sets, or with `None` clears, the clipboard source of this layout.
    pub fn set_clipboard(&self, source: Option<std::sync::Arc<dyn crate::ClipboardSource>>) {
        self.st.kept.with(|kept| kept.clipboard = source);
    }

    /// Sets, or with `None` clears, the wgpu render state that
    /// [`Shell::screenshot`](crate::Shell::screenshot) paints pop-out windows
    /// with: eframe's, from `CreationContext::wgpu_render_state` or
    /// `Frame::wgpu_render_state`.
    #[cfg(all(
        feature = "window-shots",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    pub fn set_render_state(&self, state: Option<egui_wgpu::RenderState>) {
        self.st.kept.with(|kept| kept.shots.set_render_state(state));
    }

    /// Sets, or with `None` clears, the root text style of the builds that
    /// follow. Without one each build takes the look's text.
    pub fn set_base_text(&mut self, base: Option<TextStyle>) {
        self.base_text = base;
    }

    /// Builds one frame. This is the only way to obtain a [`Builder`].
    ///
    /// The root inherits the override from
    /// [`with_base_text`](Self::with_base_text) if set, else the text of the
    /// layout's own [`Look`](crate::Look). `ctx` is also used by
    /// [`Built::layout`] to measure text. `'f` covers this borrow, `ctx`, and
    /// the application data that the frame's measure closures capture.
    #[track_caller]
    pub fn build<'f, A>(
        &'f mut self,
        ctx: &'f egui::Context,
        f: impl FnOnce(&mut Builder<'_, 'f, A>),
    ) -> Built<'f, A> {
        let _timer = Timer::start(ctx, Phase::Build);
        #[cfg(feature = "inspect")]
        crate::tw::trace(crate::inspect::wants_trace(ctx));
        give_egui_its_look(ctx, &self.st.kept);
        let look = crate::Shell::new(ctx, &self.st.kept).look();
        crate::text::apply_faces(ctx, &look.faces);
        crate::symbols::install(ctx, &look.faces);
        crate::icons::install(ctx);
        let base = self
            .base_text
            .clone()
            .unwrap_or_else(|| TextStyle::of_look(ctx, &look));
        let st = &mut self.st;
        st.built_at = std::panic::Location::caller();
        #[cfg(debug_assertions)]
        if st.name.is_some() {
            crate::key::claims::name(ctx, st.root, &st.claimant(), st.built_at);
        }
        st.tree.reset(ctx);
        st.seen.clear();
        st.links.clear();
        st.placed.clear();
        st.names.clear();
        let mut frame = Frame::new(ctx);
        let mut kids = Vec::new();
        let mut builder = Builder::new(
            st,
            &mut frame,
            st.root,
            &mut kids,
            (&base, crate::builder::Ambient::PAGE, &look),
        );
        f(&mut builder);
        crate::owned::tooltip::declare(&mut builder);
        let root = st.tree.new_node(
            Style::default(),
            &kids,
            Node::bare(TreeKind::Root, "<root>".to_owned(), (base, look)),
        );
        Built {
            st,
            ctx,
            frame,
            root,
        }
    }
}

/// A built frame, ready to be laid out.
pub struct Built<'f, A> {
    st: &'f mut BuildState,
    ctx: &'f egui::Context,
    frame: Frame<'f, A>,
    root: NodeId,
}

impl<'f, A> Built<'f, A> {
    /// Solves layout in `area`, calling each application leaf's measure.
    ///
    /// Fonts must be available: run at least one egui pass on the context
    /// given to [`LayoutState::build`] first.
    /// The measure closures are dropped here, ending their borrows of
    /// application data. Rounding is disabled; rects are exact.
    pub fn layout(self, area: Rect) -> Placed<A> {
        let Self {
            st,
            ctx,
            mut frame,
            root,
        } = self;
        let _timer = Timer::start(ctx, Phase::Layout);
        st.tree.set_style(
            root,
            Style {
                display: Display::Block,
                size: Size {
                    width: length(area.width()),
                    height: length(area.height()),
                },
                ..Style::default()
            },
        );
        let base = frame.take_decl(0);
        solve(
            ctx,
            &frame.measures,
            &mut st.tree,
            root,
            Size {
                width: AvailableSpace::Definite(area.width()),
                height: AvailableSpace::Definite(area.height()),
            },
        );
        let regions = frame.take_regions(0);
        settle_below(ctx, st, &mut frame, 0, base.scrolls, regions);

        let mut nodes = Nodes::new(ctx);
        let mut prims = Vec::new();
        let outlines = DebugOverlay::of(ctx) == DebugOverlay::Outlines;
        let mut settle = Settle::new(Shell::new(ctx, &st.kept));
        collect(
            &mut st.tree,
            root,
            area.min,
            0,
            outlines
                .then_some(Probe {
                    ctx,
                    measures: &frame.measures,
                })
                .as_ref(),
            &mut settle,
            &mut nodes,
            &mut prims,
        );
        let mut by_id = ById::new();
        index_ids(&nodes, 0, &mut by_id);
        let mut roots = vec![PlacedRoot {
            first: 0,
            parent: None,
            home: Home::Page,
            kind: PlacedRootKind::Base,
            mount: None,
        }];
        let scope = st.scope;
        let root = st.root;
        let page = ctx.viewport_id();
        st.kept.viewport(page, |here| here.area = Some(area));
        let mut stacks: HashMap<ViewportId, (Stack, HashSet<Id>)> = HashMap::new();
        // Regions may declare overlays, which come after those declared in
        // the build.
        let mut at = 1;
        while at < frame.roots.len() {
            let RootDecl {
                layer,
                scrolls,
                mount,
            } = frame.take_decl(at);
            let regions = frame.take_regions(at);
            let Some(Layer { kind, parent, node }) = layer else {
                at += 1;
                continue;
            };
            let overlay = match kind {
                LayerKind::Window(decl) => {
                    let window = place_window(ctx, st, &frame.measures, node, decl, area);
                    let home = match window.presentation {
                        crate::window::Presentation::Native => Home::Window(roots.len()),
                        crate::window::Presentation::Embedded => Home::of(&roots, parent),
                    };
                    settle_below(ctx, st, &mut frame, at, scrolls, regions);
                    let first = nodes.len();
                    collect(
                        &mut st.tree,
                        node,
                        window.content.min,
                        0,
                        outlines
                            .then_some(Probe {
                                ctx,
                                measures: &frame.measures,
                            })
                            .as_ref(),
                        &mut settle,
                        &mut nodes,
                        &mut prims,
                    );
                    index_ids(&nodes, first, &mut by_id);
                    roots.push(PlacedRoot {
                        first,
                        parent: Some(parent),
                        home,
                        kind: PlacedRootKind::Window(window),
                        mount,
                    });
                    at += 1;
                    continue;
                }
                LayerKind::Overlay(overlay) => *overlay,
            };
            let home = Home::of(&roots, parent);
            let (viewport, area) = home
                .window(&roots)
                .map_or((page, area), |window| (window.viewport(), window.content));
            let (stack, present) = stacks
                .entry(viewport)
                .or_insert_with(|| (Stack::load(&st.kept, viewport), HashSet::new()));
            let opening = stack.enter(overlay.id, overlay.band);
            let mut open = stack.get_mut(overlay.id);
            if opening == Opening::Opened
                && overlay.behavior.focus != Focus::None
                && home == Home::Page
                && let Some(open) = open.as_deref_mut()
            {
                open.restore = overlay
                    .behavior
                    .restores(ctx.memory(|memory| memory.focused()));
            }
            let (anchor_decl, anchor, anchored, lookup, rect, form, bounds, natural) = match overlay
                .presentation
            {
                Presentation::Floating {
                    anchor: anchor_decl,
                    placement,
                    match_width,
                    aligned,
                } => {
                    let (anchor, anchored, lookup) =
                        resolve_anchor(anchor_decl, area, &nodes, &by_id, &roots, || {
                            let latest = || {
                                ctx.input_for(viewport, |input| input.pointer.latest_pos())
                                    .unwrap_or(area.min)
                            };
                            match open {
                                Some(open) => *open.pointer.get_or_insert_with(latest),
                                None => latest(),
                            }
                        });
                    let boundary = placement.boundary_node().map(|id| {
                        by_id
                            .get(&id)
                            .and_then(|&index| nodes.node(index))
                            .map(PlacedNode::rect)
                            .ok_or(id)
                    });
                    let (placement, lookup) = match boundary {
                        Some(Ok(rect)) => (placement.with_node_rect(rect), lookup),
                        Some(Err(_)) => (placement, AnchorLookup::Missing),
                        None => (placement, lookup),
                    };
                    if lookup == AnchorLookup::Missing
                        && overlay.band == crate::overlay::Band::Tooltip
                    {
                        // A tooltip opens a frame after its trigger asked,
                        // and the trigger may be gone by then.
                        if let Anchor::Node(trigger) = anchor_decl {
                            st.kept
                                .viewport(viewport, |here| here.tooltips.forget(trigger));
                        }
                    } else if lookup == AnchorLookup::Missing && opening == Opening::Opened {
                        let missing = match (anchor_decl, boundary) {
                            (Anchor::Node(id), _) if !by_id.contains_key(&id) => {
                                Some(("anchored to", id))
                            }
                            (_, Some(Err(id))) => Some(("bounded by", id)),
                            _ => None,
                        };
                        if let Some((what, id)) = missing {
                            let path = st
                                .tree
                                .node(node)
                                .map_or_else(String::new, |context| context.path.clone());
                            crate::report::report_at(
                                ctx,
                                crate::Problem::MissingAnchor,
                                Some(overlay.id),
                                overlay.declared_at,
                                || {
                                    format!(
                                        "overlay {path} is {what} a node that doesn't exist in \
                                         this frame ({id:?}); it is hidden and dismissed"
                                    )
                                },
                            );
                        }
                    }
                    let window = match home {
                        Home::Page => ctx.content_rect(),
                        Home::Window(_) => area,
                    };
                    let loose = Size {
                        width: AvailableSpace::MaxContent,
                        height: AvailableSpace::MaxContent,
                    };
                    let value = aligned.and_then(|aligned| {
                        let value = by_id.get(&aligned.value)?;
                        Some((aligned, nodes.node(*value)?.rect()))
                    });
                    let laid_over = value.and_then(|(aligned, value)| {
                        let kept = stack.get_mut(overlay.id).and_then(|open| open.aligned);
                        let mut style = st.tree.style(node).clone();
                        style.min_size.width = LengthPercentageAuto::auto();
                        let rect = match kept {
                            Some(kept) => crate::overlay::keep_inside(
                                kept.translate(anchor.min.to_vec2()),
                                placement.area(window),
                            ),
                            None => {
                                st.tree.set_style(node, style.clone());
                                solve(ctx, &frame.measures, &mut st.tree, node, loose);
                                let natural = laid_size(&st.tree, node);
                                let laid = measure_item(&st.tree, node, natural, aligned)?;
                                let spot = crate::overlay::align_item(
                                    anchor,
                                    value,
                                    &laid,
                                    placement.area(window),
                                );
                                if let Some(open) = stack.get_mut(overlay.id) {
                                    open.aligned = Some(spot.rect.translate(-anchor.min.to_vec2()));
                                    open.fit = if spot.rect.height() < natural.y {
                                        crate::overlay::Fit::Short {
                                            natural,
                                            height: spot.rect.height(),
                                            scrolled: spot.scrolled,
                                        }
                                    } else {
                                        crate::overlay::Fit::Fits
                                    };
                                }
                                spot.rect
                            }
                        };
                        style.size = Size {
                            width: Dimension::length(rect.width()),
                            height: Dimension::length(rect.height()),
                        };
                        st.tree.set_style(node, style);
                        solve(
                            ctx,
                            &frame.measures,
                            &mut st.tree,
                            node,
                            Size {
                                width: AvailableSpace::Definite(rect.width()),
                                height: AvailableSpace::Definite(rect.height()),
                            },
                        );
                        Some(rect)
                    });
                    if let Some(rect) = laid_over {
                        let seen = if anchor.intersects(window) {
                            AnchorVisibility::Attached
                        } else {
                            AnchorVisibility::Detached
                        };
                        (
                            anchor_decl,
                            anchor,
                            anchored.and(seen),
                            lookup,
                            rect,
                            Form::Floating(crate::overlay::Side::Bottom),
                            placement.region(window),
                            rect.size(),
                        )
                    } else {
                        let mut style = st.tree.style(node).clone();
                        style.min_size.width = match match_width {
                            MatchWidth::Anchor => LengthPercentageAuto::length(anchor.width()),
                            MatchWidth::Content => LengthPercentageAuto::auto(),
                        };
                        st.tree.set_style(node, style.clone());
                        solve(ctx, &frame.measures, &mut st.tree, node, loose);
                        let natural = laid_size(&st.tree, node);
                        let mut spot = place(anchor, natural, &placement, window);
                        let room = Size {
                            width: (natural.x > spot.available.x).then_some(spot.available.x),
                            height: (natural.y > spot.available.y).then_some(spot.available.y),
                        };
                        if room.width.is_some() || room.height.is_some() {
                            style.size = Size {
                                width: room.width.map_or(Dimension::auto(), Dimension::length),
                                height: room.height.map_or(Dimension::auto(), Dimension::length),
                            };
                            st.tree.set_style(node, style);
                            let definite = |room: Option<f32>| {
                                room.map_or(AvailableSpace::MaxContent, AvailableSpace::Definite)
                            };
                            solve(
                                ctx,
                                &frame.measures,
                                &mut st.tree,
                                node,
                                Size {
                                    width: definite(room.width),
                                    height: definite(room.height),
                                },
                            );
                            spot =
                                spot.refit(anchor, laid_size(&st.tree, node), &placement, window);
                        }
                        if let Some(open) = stack.get_mut(overlay.id) {
                            open.fit = match room.height {
                                Some(height) => crate::overlay::Fit::Short {
                                    natural,
                                    height,
                                    scrolled: 0.0,
                                },
                                None => crate::overlay::Fit::Fits,
                            };
                        }
                        (
                            anchor_decl,
                            anchor,
                            anchored.and(spot.anchored),
                            lookup,
                            spot.rect,
                            Form::Floating(spot.side),
                            placement.region(window),
                            natural,
                        )
                    }
                }
                Presentation::Modal(modal) => {
                    let screen = match home {
                        Home::Page => ctx.content_rect(),
                        Home::Window(_) => area,
                    };
                    st.tree.set_style(node, modal_layout(modal, screen));
                    solve(
                        ctx,
                        &frame.measures,
                        &mut st.tree,
                        node,
                        Size {
                            width: AvailableSpace::Definite(screen.width()),
                            height: AvailableSpace::Definite(screen.height()),
                        },
                    );
                    (
                        Anchor::Screen,
                        screen,
                        AnchorVisibility::Attached,
                        AnchorLookup::Found,
                        screen,
                        Form::Modal(modal),
                        screen,
                        screen.size(),
                    )
                }
            };
            present.insert(overlay.id);
            settle_below(ctx, st, &mut frame, at, scrolls, regions);
            let first = nodes.len();
            collect(
                &mut st.tree,
                node,
                rect.min,
                0,
                outlines
                    .then_some(Probe {
                        ctx,
                        measures: &frame.measures,
                    })
                    .as_ref(),
                &mut settle,
                &mut nodes,
                &mut prims,
            );
            index_ids(&nodes, first, &mut by_id);
            let declared_in = roots
                .get(parent)
                .and_then(PlacedRoot::overlay)
                .map_or(AnchorVisibility::Attached, |parent| parent.anchored);
            roots.push(PlacedRoot {
                first,
                parent: Some(parent),
                home,
                mount,
                kind: PlacedRootKind::Overlay(PlacedOverlay {
                    id: overlay.id,
                    band: overlay.band,
                    form,
                    anchored: anchored.and(declared_in),
                    anchor,
                    bounds,
                    natural,
                    anchor_decl,
                    opening,
                    lookup,
                    behavior: overlay.behavior,
                    stack_index: 0,
                    description: overlay.description,
                    staged: overlay.staged,
                    showing: overlay.showing,
                }),
            });
            at += 1;
        }
        settle.finish();
        stacks
            .entry(page)
            .or_insert_with(|| (Stack::load(&st.kept, page), HashSet::new()));
        let viewport_of = |roots: &[PlacedRoot], home: Home| {
            home.window(roots)
                .map_or(page, crate::window::PlacedWindow::viewport)
        };
        for (&viewport, (stack, present)) in &mut stacks {
            let closed = stack.keep_only(present);
            if viewport == page {
                focus::restore(ctx, &st.kept, &closed);
            } else {
                st.kept
                    .viewport(viewport, |here| here.focus.closed.extend(closed));
            }
        }
        let viewports: Vec<ViewportId> = roots
            .iter()
            .map(|root| viewport_of(&roots, root.home))
            .collect();
        for (root, viewport) in roots.iter_mut().zip(viewports) {
            if let PlacedRootKind::Overlay(overlay) = &mut root.kind {
                let found = stacks
                    .get(&viewport)
                    .and_then(|(stack, _)| stack.index_of(overlay.id));
                if found.is_none() {
                    crate::report::report(
                        ctx,
                        crate::Problem::Internal("overlay not in the stack"),
                        Some(overlay.id),
                        || "an open overlay is not in its viewport's stack".to_owned(),
                    );
                }
                overlay.stack_index = found.unwrap_or_default();
            }
        }
        for (viewport, (stack, _)) in stacks {
            stack.store(&st.kept, viewport);
        }
        st.kept.with(|kept| {
            kept.windows.retain(|id, _| {
                roots
                    .iter()
                    .any(|root| root.window().is_some_and(|window| window.id == *id))
            });
            kept.carried.retain(|id, _| frame.pop_outs.contains(id));
            kept.inline.retain(|id, _| frame.pop_outs.contains(id));
            for id in &frame.pop_outs {
                let popped = roots
                    .iter()
                    .any(|root| root.window().is_some_and(|window| window.id == *id));
                let inline = by_id.get(id).and_then(|&index| nodes.get(index));
                if let (false, Some(node)) = (popped, inline) {
                    kept.inline.insert(*id, node.rect().size());
                }
            }
        });
        st.kept.with(|kept| {
            kept.presences.sweep();
            let gone = kept.lists.sweep(ctx.cumulative_pass_nr());
            crate::nav::forget_lists(kept, &gone);
        });
        let Frame {
            core:
                FrameCore {
                    measures,
                    pop_outs,
                    size_in_flight,
                    mounts,
                    exits,
                    ..
                },
            draws,
            drag,
            dismiss,
            windows,
            exited,
            commands,
            ..
        } = frame;
        drop(measures);
        st.kept.with(|kept| kept.mounts.set_mounts(&mounts));
        Placed {
            frame: PlacedFrame {
                ctx: ctx.clone(),
                scope,
                root,
                kept: st.kept.clone(),
                nodes,
                by_id,
                prims,
                roots,
                text_menu: None,
            },
            draws,
            drag,
            dismiss,
            windows,
            pop_outs,
            exited,
            exits,
            commands,
            size_in_flight,
            text_menu: st.text_menu.clone(),
        }
    }
}

/// The most of the page a window that was never laid out inline opens at.
const FIRST_OPEN_SHARE: f32 = 0.75;

/// Lays out the root `node` of a popped-out subtree at the size its window
/// had when it was last drawn, or, when it opens, at the size the
/// application's frame gives it, else the size the subtree had inline, else
/// its max-content size within [`FIRST_OPEN_SHARE`] of the page; never below
/// its minimum. `area` is where an embedded window opens on the page.
fn place_window(
    ctx: &egui::Context,
    st: &mut BuildState,
    measures: &[MeasureFn<'_>],
    node: NodeId,
    decl: crate::window::WindowDecl,
    area: Rect,
) -> crate::window::PlacedWindow {
    use crate::window::{MinSize, Presentation};
    let presentation = if ctx.embed_viewports() {
        Presentation::Embedded
    } else {
        Presentation::Native
    };
    let _timer = (presentation == Presentation::Native).then(|| {
        Timer::window(
            ctx,
            Phase::Layout,
            ctx.viewport_id(),
            (decl.id, &decl.window.title),
        )
    });
    let mut style = st.tree.style(node).clone();
    let mut sized = |size: Option<Vec2>, available: AvailableSpace| {
        style.size = Size {
            width: size.map_or(Dimension::auto(), |size| Dimension::length(size.x)),
            height: size.map_or(Dimension::auto(), |size| Dimension::length(size.y)),
        };
        st.tree.set_style(node, style.clone());
        let available = Size {
            width: size.map_or(available, |size| AvailableSpace::Definite(size.x)),
            height: size.map_or(available, |size| AvailableSpace::Definite(size.y)),
        };
        solve(ctx, measures, &mut st.tree, node, available);
        laid_size(&st.tree, node)
    };
    let min = match decl.window.min_size {
        MinSize::Content => sized(None, AvailableSpace::MinContent),
        MinSize::Points(size) => size,
    };
    let (seen, inline, chrome) = st.kept.with(|kept| {
        (
            kept.windows.get(&decl.id).and_then(|seen| seen.content),
            kept.inline.get(&decl.id).copied(),
            kept.chrome,
        )
    });
    let size = seen
        .map(|content| content.size())
        .or_else(|| decl.window.frame.map(|frame| frame.size))
        .or(inline)
        .unwrap_or_else(|| {
            sized(None, AvailableSpace::MaxContent).min(area.size() * FIRST_OPEN_SHARE)
        })
        .max(min);
    let origin = match presentation {
        Presentation::Native => egui::Pos2::ZERO,
        Presentation::Embedded => seen.map_or_else(
            || {
                let offset = chrome.map_or(Vec2::ZERO, |chrome| chrome.offset);
                decl.window
                    .frame
                    .and_then(|frame| frame.position)
                    .map_or(area.center() - size / 2.0, |position| position + offset)
            },
            |content| content.min,
        ),
    };
    sized(Some(size), AvailableSpace::MaxContent);
    crate::window::PlacedWindow {
        id: decl.id,
        viewport: decl.viewport(),
        window: decl.window,
        presentation,
        content: Rect::from_min_size(origin, size),
        min,
    }
}

/// Solves the tree under `root` in the room `available`, calling the
/// application leaves' measures.
pub(crate) fn solve(
    ctx: &egui::Context,
    measures: &[MeasureFn<'_>],
    tree: &mut LayoutTree,
    root: NodeId,
    available: Size<AvailableSpace>,
) {
    crate::collapse::solve_in_motion(tree, root, |tree| {
        crate::owned::table::solve(tree, root, |tree| {
            tree.compute(root, available, |input, _, node, style| {
                let Some(node) = node else {
                    return leaf_layout(input, style, |_| {
                        LayoutOutput::from_outer_size(Size::ZERO)
                    });
                };
                leaf_layout(input, style, |input| {
                    measure_content(
                        ctx,
                        node_content(node, measures),
                        (&node.text, &node.look),
                        &input,
                    )
                })
            });
        });
    });
}

/// Lays out what hangs off a root that has been solved: the content of its
/// scroll containers, an enclosing one first, and then its regions, each built
/// at its leaf's size and solved before the regions and scroll containers that
/// it declared in turn.
fn settle_below<'f, A>(
    ctx: &egui::Context,
    st: &mut BuildState,
    frame: &mut Frame<'f, A>,
    at: usize,
    scrolls: Vec<NodeId>,
    regions: Vec<RegionDecl<'f, A>>,
) {
    for leaf in scrolls.into_iter().rev() {
        solve_content(&mut st.tree, leaf, &|tree, root, available| {
            solve(ctx, &frame.measures, tree, root, available);
        });
    }
    for region in regions {
        let (scrolls, regions) = region::run(ctx, st, frame, at, region);
        settle_below(ctx, st, frame, at, scrolls, regions);
    }
}

/// What an item-aligned overlay laid out at its `natural` size under `root`
/// measures of its item, or `None` if its item's text is not among its nodes.
fn measure_item(
    tree: &LayoutTree,
    root: NodeId,
    natural: egui::Vec2,
    aligned: crate::overlay::ItemAligned,
) -> Option<crate::overlay::ItemLayout> {
    let laid = |wanted: Id| {
        let whole = Rect::from_min_size(egui::Pos2::ZERO, natural);
        let mut stack: Vec<_> = tree
            .children(root)
            .into_iter()
            .map(|kid| (kid, whole))
            .collect();
        while let Some((node, parent)) = stack.pop() {
            let layout = tree.layout(node);
            let rect = Rect::from_min_size(
                parent.min + vec2(layout.location.x, layout.location.y),
                vec2(layout.size.width, layout.size.height),
            );
            if tree.node(node).and_then(|node| node.identity.id()) == Some(wanted) {
                return Some((rect, parent));
            }
            stack.extend(tree.children(node).into_iter().map(|kid| (kid, rect)));
        }
        None
    };
    let (text, item) = laid(aligned.text)?;
    Some(crate::overlay::ItemLayout {
        natural,
        item,
        text_left: text.left(),
        among: aligned.among,
        cover: laid(aligned.cover).map_or(0.0, |(cover, _)| cover.bottom()),
    })
}

fn laid_size(tree: &LayoutTree, node: NodeId) -> egui::Vec2 {
    let size = tree.layout(node).size;
    vec2(size.width, size.height)
}

/// Notes the identified nodes from `from` on.
fn index_ids(nodes: &Nodes, from: usize, by_id: &mut ById) {
    by_id.extend(
        nodes
            .iter()
            .enumerate()
            .skip(from)
            .filter_map(|(index, node)| Some((node.id()?, index))),
    );
}

/// The rect `anchor` stands for among the nodes collected so far, and
/// whether it can be seen: a node's rect cut by the clips and scroll
/// viewports above it. An anchor that is not among them (declared in a later
/// overlay, or not at all) cannot be seen.
fn resolve_anchor(
    anchor: Anchor,
    area: Rect,
    nodes: &Nodes,
    by_id: &ById,
    roots: &[PlacedRoot],
    pointer: impl FnOnce() -> egui::Pos2,
) -> (Rect, AnchorVisibility, AnchorLookup) {
    let point = |at: egui::Pos2| {
        (
            Rect::from_min_max(at, at),
            AnchorVisibility::Attached,
            AnchorLookup::Found,
        )
    };
    match anchor {
        Anchor::Node(id) => {
            let Some((index, node)) = by_id
                .get(&id)
                .and_then(|&index| Some((index, nodes.node(index)?)))
            else {
                return (area, AnchorVisibility::Detached, AnchorLookup::Missing);
            };
            let root = root_of(roots, index).and_then(|root| roots.get(root));
            let seen = root.map_or(Rect::NOTHING, |root| {
                reachable(nodes, root.first, index, area)
            });
            let under_hidden = root
                .and_then(PlacedRoot::overlay)
                .is_some_and(|overlay| overlay.anchored == AnchorVisibility::Detached);
            let sees = seen.min.x <= seen.max.x && seen.min.y <= seen.max.y;
            let anchored = if sees && !under_hidden {
                AnchorVisibility::Attached
            } else {
                AnchorVisibility::Detached
            };
            (node.rect(), anchored, AnchorLookup::Found)
        }
        Anchor::Point(at) => point(at),
        Anchor::Rect(rect) => (rect, AnchorVisibility::Attached, AnchorLookup::Found),
        Anchor::Pointer => point(pointer()),
        Anchor::Screen => (area, AnchorVisibility::Attached, AnchorLookup::Found),
    }
}

/// The part of the node at `index` that lies within the clips of its
/// ancestors in the root at `root`, starting from `clip`: its rect cut by
/// every `overflow` clip and scroll viewport above it. Empty (negative) when
/// the pointer cannot reach any of it.
pub(crate) fn reachable(nodes: &Nodes, root: usize, index: usize, clip: Rect) -> Rect {
    let mut at = root;
    let mut clip = clip;
    while at != index {
        let (Some(node), Some(child)) = (nodes.node(at), nodes.child_towards(at, index)) else {
            return Rect::NOTHING;
        };
        clip = node.clip_for_children(clip);
        at = child;
    }
    nodes
        .node(index)
        .map_or(Rect::NOTHING, |node| node.rect().intersect(clip))
}

/// Lays out the content of the scroll container `leaf`, whose own size its
/// tree has solved, as CSS lays out a scroll container's content: the root at
/// the viewport's size, with what overflows it along the axes that scroll as
/// the extent.
fn solve_content(
    tree: &mut LayoutTree,
    leaf: NodeId,
    solve: &impl Fn(&mut LayoutTree, NodeId, Size<AvailableSpace>),
) {
    let own = tree.layout(leaf);
    let Some((axis, root)) = tree
        .scroll(leaf)
        .map(|scroll| (scroll.axis, scroll.content))
    else {
        return;
    };
    let viewport = Size {
        width: (own.size.width - own.border.left - own.border.right).max(0.0),
        height: (own.size.height - own.border.top - own.border.bottom).max(0.0),
    };
    let mut style = tree.style(root).clone();
    style.size = viewport.map(length);
    tree.set_style(root, style);
    solve(tree, root, viewport.map(AvailableSpace::Definite));
    let in_flow: Vec<Layout> = tree
        .children(root)
        .into_iter()
        .filter(|&child| {
            let style = tree.style(child);
            style.display != Display::None && style.position != Position::Absolute
        })
        .map(|child| tree.layout(child))
        .collect();
    let extent = extent(&tree.layout(root), &in_flow, axis.enabled());
    if let Some(scroll) = tree.scroll_mut(leaf) {
        scroll.extent = extent;
    }
}

/// How far a scroll container's content reaches, given its root's layout
/// `root` and its in-flow children's: along an axis in `scrolls`, to the
/// farthest of taffy's scrollable overflow and the children's margin boxes,
/// then the root's end padding, and never short of the root; along the
/// others, the root's size. A child with no area reaches nowhere, as in
/// taffy's overflow.
fn extent(root: &Layout, children: &[Layout], scrolls: egui::Vec2b) -> egui::Vec2 {
    let has_area = |child: &&Layout| child.size.width > 0.0 && child.size.height > 0.0;
    let margin_end = |end: fn(&Layout) -> f32| {
        children
            .iter()
            .filter(has_area)
            .map(end)
            .fold(0.0, f32::max)
    };
    let width = root.scrollable_overflow_rect.right.max(margin_end(|child| {
        child.location.x + child.size.width + child.margin.right
    })) + root.padding.right;
    let height = root
        .scrollable_overflow_rect
        .bottom
        .max(margin_end(|child| {
            child.location.y + child.size.height + child.margin.bottom
        }))
        + root.padding.bottom;
    vec2(
        if scrolls.x {
            width.max(root.size.width)
        } else {
            root.size.width
        },
        if scrolls.y {
            height.max(root.size.height)
        } else {
            root.size.height
        },
    )
}

/// A leaf's layout: taffy's own, which adds padding and border around what
/// `measure` reports for the content box, with the content's first baseline
/// moved down by the top inset.
///
/// Taffy hands the measure the content-box size of the space on offer but the
/// border-box size of a dimension layout has fixed (a stretched flex item);
/// both reach `measure` as content-box here, so a text leaf wraps at the
/// width it is drawn at.
fn leaf_layout(
    input: LayoutInput,
    style: &Style,
    measure: impl FnOnce(LayoutInput) -> LayoutOutput,
) -> LayoutOutput {
    let resolve = |length: taffy::LengthPercentage| {
        length.resolve_or_zero(input.parent_size.width, |_, _| 0.0)
    };
    let inset = Size {
        width: resolve(style.padding.left)
            + resolve(style.padding.right)
            + resolve(style.border.left)
            + resolve(style.border.right),
        height: resolve(style.padding.top)
            + resolve(style.padding.bottom)
            + resolve(style.border.top)
            + resolve(style.border.bottom),
    };
    let mut baselines = Baselines::NONE;
    let mut output = compute_leaf_layout(
        input,
        style,
        |_, _| 0.0,
        |known_dimensions, available_space| {
            let measured = measure(LayoutInput {
                known_dimensions: Size {
                    width: known_dimensions
                        .width
                        .map(|width| (width - inset.width).max(0.0)),
                    height: known_dimensions
                        .height
                        .map(|height| (height - inset.height).max(0.0)),
                },
                available_space,
                ..input
            });
            baselines = measured.baselines;
            measured.size
        },
    );
    let inset_top = resolve(style.padding.top) + resolve(style.border.top);
    output.baselines = Baselines {
        first: baselines.first.map(|first| first + inset_top),
        last: None,
    };
    output
}

fn node_content<'a>(node: &'a Node, measures: &'a [MeasureFn<'_>]) -> Content<'a> {
    match (&node.prim, node.measure) {
        (Some(prim), _) => Content::Prim(prim),
        (None, Some(index)) => measures
            .get(index)
            .map_or(Content::Empty, |measure| Content::Leaf(&**measure)),
        (None, None) => Content::Empty,
    }
}

/// Measures the application's leaves again at their final content width, for
/// the debug overlay: their measure closures end with the layout, so this is
/// the only time they can be asked. The library's own leaves are measured on
/// demand, by [`wanted`].
struct Probe<'a, 'f> {
    ctx: &'a egui::Context,
    measures: &'a [MeasureFn<'f>],
}

impl Probe<'_, '_> {
    fn wanted(&self, node: &Node, content: Size<f32>) -> Option<egui::Vec2> {
        match node_content(node, self.measures) {
            Content::Leaf(measure) => wanted(
                self.ctx,
                Content::Leaf(measure),
                (&node.text, &node.look),
                content,
            ),
            _ => None,
        }
    }
}

/// The size a leaf's content wants in a content box `content` wide, or `None`
/// for a leaf with no content or an icon, which is rasterised to whatever box
/// it is given. Truncated text is cut to the box by design, so it never wants
/// more than the box's width.
pub(crate) fn wanted(
    ctx: &egui::Context,
    content_of: Content<'_>,
    text: (&TextStyle, &Arc<crate::Look>),
    content: Size<f32>,
) -> Option<egui::Vec2> {
    if matches!(content_of, Content::Empty | Content::Prim(Prim::Icon(_))) {
        return None;
    }
    let input = LayoutInput {
        known_dimensions: Size::NONE,
        available_space: Size {
            width: AvailableSpace::Definite(content.width),
            height: AvailableSpace::MaxContent,
        },
        ..LayoutInput::HIDDEN
    };
    let size = measure_content(ctx, content_of, text, &input).size;
    let width = match text.0.white_space {
        WhiteSpace::Truncate => size.width.min(content.width),
        _ => size.width,
    };
    Some(vec2(width, size.height))
}

/// How far past a node's border box its own painting reaches: its shadow and
/// ring, and a little for the offsets that hover and press variants apply.
fn paint_reach(paint: &BoxPaint) -> f32 {
    const OFFSETS: f32 = 16.0;
    let shadow = paint.shadow.map_or(0.0, |shadow| {
        let offset = shadow.offset[0].abs().max(shadow.offset[1].abs());
        f32::from(offset) + f32::from(shadow.blur) + f32::from(shadow.spread)
    });
    let ring = match paint.ring_placement {
        RingPlacement::Outside => paint.ring_width.unwrap_or(0.0),
        RingPlacement::Inside => 0.0,
    };
    OFFSETS + shadow.max(ring)
}

#[allow(clippy::too_many_arguments, reason = "the walk's state, passed down")]
fn collect(
    tree: &mut LayoutTree,
    id: NodeId,
    parent_origin: egui::Pos2,
    depth: usize,
    probe: Option<&Probe<'_, '_>>,
    settle: &mut Settle,
    nodes: &mut Nodes,
    prims: &mut Vec<Option<Prim>>,
) {
    let layout = tree.layout(id);
    let rect = finite::rect_or_empty(
        Rect::from_min_size(
            parent_origin + vec2(layout.location.x, layout.location.y),
            vec2(layout.size.width, layout.size.height),
        ),
        parent_origin,
    );
    let min = rect.min;
    let style = tree.style(id);
    let flow = match (style.display, style.position) {
        (Display::None, _) => Flow::Hidden,
        (_, Position::Absolute) => Flow::Absolute,
        _ => Flow::Normal,
    };
    let overflow = style.overflow;
    let edges = |rect: taffy::Rect<f32>| Sides {
        top: finite::length_or_zero(rect.top),
        right: finite::length_or_zero(rect.right),
        bottom: finite::length_or_zero(rect.bottom),
        left: finite::length_or_zero(rect.left),
    };
    let (border, padding) = (edges(layout.border), edges(layout.padding));
    let is_leaf = tree.children(id).is_empty();
    let Some(node) = tree.node_mut(id) else {
        return;
    };
    let measured = probe
        .filter(|_| is_leaf && flow != Flow::Hidden)
        .and_then(|probe| {
            let inset = Size {
                width: layout.padding.left
                    + layout.padding.right
                    + layout.border.left
                    + layout.border.right,
                height: layout.padding.top
                    + layout.padding.bottom
                    + layout.border.top
                    + layout.border.bottom,
            };
            probe.wanted(
                node,
                Size {
                    width: (layout.size.width - inset.width).max(0.0),
                    height: (layout.size.height - inset.height).max(0.0),
                },
            )
        });
    prims.push(node.prim.take());
    let mut content = None;
    let identity = match node.identity.identified_mut() {
        None => Identity::Anonymous,
        Some(identified) => {
            let id = identified.id;
            let scroll = identified.scroll.take().map(|scroll| {
                let padding_box = crate::draw::inset(rect, border);
                let viewport = padding_box;
                let offset = settle.offset(id, scroll.axis, scroll.extent, viewport.size());
                content = Some((scroll.content, viewport.min - offset));
                ScrollPlan {
                    axis: scroll.axis,
                    edge: scroll.edge,
                    bars: scroll.bars,
                    tab: scroll.tab,
                    description: scroll.description,
                    padding: scroll.padding,
                    extent: scroll.extent,
                    offset,
                    moved: false,
                }
            });
            Identity::Identified(Identified {
                id,
                draw: identified.draw,
                drag: identified.drag.take(),
                scroll,
            })
        }
    };
    let region = node.region.take();
    let tiling = node.interaction.tiling;
    let index = nodes.push(PlacedNode {
        identity,
        path: std::mem::take(&mut node.path),
        kind: node.kind,
        depth,
        end: 0,
        rect,
        reach: rect
            .expand(paint_reach(&node.paint))
            .union(node.interaction.touch_area(rect)),
        hit: rect,
        border,
        padding,
        overflow,
        flow,
        paint: node.paint,
        text: node.text.clone(),
        look: node.look.clone(),
        text_valign: node.text_valign,
        z: node.z,
        inert: node.inert,
        collapsible: node.collapse.is_some(),
        flight: node.collapse.and_then(|collapse| collapse.flight),
        pointer_events: node.pointer_events,
        visibility: node.visibility,
        interaction: node.interaction.clone(),
        draw_kind: node.draw_kind,
        description: node.description.take(),
        announced: node.announced,
        action: node.action,
        open_focus: node.open_focus,
        focus_inside: node.focus_inside,
        pane: node.pane,
        group: node.group,
        selection: node.selection,
        joined: node.joined,
        measured,
        #[cfg(feature = "inspect")]
        origins: node.origins.take(),
    });
    let mut children = Vec::new();
    for child in tree.children(id) {
        let at = nodes.len();
        collect(tree, child, min, depth + 1, probe, settle, nodes, prims);
        widen_reach(nodes, index, at);
        children.push(at);
    }
    if tiling == crate::tiling::Tiling::Tiled {
        tile_hits(nodes, crate::draw::inset(rect, border), &children);
    }
    if let Some(content) = region {
        let (inset, _) = region::content_box(tree, id);
        let at = nodes.len();
        collect(
            tree,
            content,
            min + inset,
            depth + 1,
            probe,
            settle,
            nodes,
            prims,
        );
        widen_reach(nodes, index, at);
    }
    if let Some((content, origin)) = content {
        collect(
            tree,
            content,
            origin,
            depth + 1,
            probe,
            settle,
            nodes,
            prims,
        );
        settle.settle(nodes, index);
    }
    nodes.close(index);
}

/// Widens the reach of the node at `index` by that of its child at `child`,
/// which a child missing from the tree did not add.
fn widen_reach(nodes: &mut Nodes, index: usize, child: usize) {
    if let Some(reach) = nodes.get(child).map(|child| child.reach)
        && let Some(node) = nodes.node_mut(index)
    {
        node.reach = node.reach.union(reach);
    }
}

/// Gives each sensing child among `children` its tile of `area`.
fn tile_hits(nodes: &mut Nodes, area: Rect, children: &[usize]) {
    let cells: Vec<usize> = children
        .iter()
        .copied()
        .filter(|&at| {
            nodes
                .node(at)
                .is_some_and(|child| child.flow == Flow::Normal && child.senses())
        })
        .collect();
    let rects: Vec<Rect> = cells
        .iter()
        .filter_map(|&at| nodes.node(at).map(PlacedNode::rect))
        .collect();
    for (at, hit) in cells.into_iter().zip(crate::tiling::tile(area, &rects)) {
        if let Some(child) = nodes.node_mut(at) {
            child.hit = hit;
        }
    }
}

/// How a node takes part in its parent's layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    Normal,
    Absolute,
    /// `display: none`: neither laid out nor drawn.
    Hidden,
}

/// A scroll container of a laid-out frame.
#[derive(Clone, Copy)]
pub(crate) struct ScrollRef<'a> {
    pub(crate) id: Id,
    pub(crate) plan: &'a ScrollPlan,
    /// Where the content is laid out and clipped: see
    /// [`PlacedNode::scroll_viewport`].
    pub(crate) viewport: Rect,
}

/// A scroll container of a frame being laid out.
pub(crate) struct ScrollMut<'a> {
    pub(crate) id: Id,
    pub(crate) plan: &'a mut ScrollPlan,
    pub(crate) viewport: Rect,
}

/// One node of a laid-out frame.
#[derive(Debug)]
pub struct PlacedNode {
    identity: Identity<ScrollPlan>,
    path: String,
    kind: TreeKind,
    depth: usize,
    /// One past the last descendant's index.
    pub(crate) end: usize,
    rect: Rect,
    /// Where the node and its descendants may paint: for culling.
    pub(crate) reach: Rect,
    /// Where the node takes the pointer: its rect, or its tile of a parent
    /// whose children tile it.
    pub(crate) hit: Rect,
    pub(crate) border: Sides<f32>,
    pub(crate) padding: Sides<f32>,
    pub(crate) overflow: Point<Overflow>,
    pub(crate) flow: Flow,
    paint: BoxPaint,
    pub(crate) text: TextStyle,
    pub(crate) look: Arc<crate::Look>,
    text_valign: VAlign,
    z: i16,
    inert: bool,
    /// Whether the node is a collapsible's wrapper.
    pub(crate) collapsible: bool,
    flight: Option<Flight>,
    pointer_events: PointerEvents,
    visibility: Option<Visibility>,
    pub(crate) interaction: Interaction,
    draw_kind: DrawKind,
    description: Option<Box<Description>>,
    announced: Option<Role>,
    action: Option<Action>,
    open_focus: OpenFocus,
    focus_inside: FocusInside,
    pub(crate) pane: Option<Side>,
    group: Option<crate::roving::Group>,
    selection: Option<crate::owned::Mark>,
    pub(crate) joined: Option<Sides<bool>>,
    /// What the content of an application-measured leaf wants at its final
    /// width; recorded only while [`DebugOverlay::Outlines`] is set. The library's
    /// own leaves are measured when asked ([`PlacedFrame::overflowing`](crate::testing::PlacedFrame::overflowing)).
    pub(crate) measured: Option<egui::Vec2>,
    /// The class that set each of the node's properties, with `inspect`.
    #[cfg(feature = "inspect")]
    origins: Option<Box<crate::tw::Origins>>,
}

impl PlacedNode {
    /// An anonymous node at `depth`, with nothing to lay out or draw.
    #[cfg(test)]
    pub(crate) fn stub(depth: usize) -> Self {
        Self {
            identity: Identity::Anonymous,
            path: String::new(),
            kind: TreeKind::Div,
            depth,
            end: 0,
            rect: Rect::NOTHING,
            reach: Rect::NOTHING,
            hit: Rect::NOTHING,
            border: Sides::default(),
            padding: Sides::default(),
            overflow: Point {
                x: Overflow::Visible,
                y: Overflow::Visible,
            },
            flow: Flow::Normal,
            paint: BoxPaint::default(),
            text: crate::text::tests::base(),
            look: crate::text::tests::look(),
            text_valign: VAlign::Top,
            z: 0,
            inert: false,
            collapsible: false,
            flight: None,
            pointer_events: PointerEvents::Auto,
            visibility: None,
            interaction: Interaction::default(),
            draw_kind: DrawKind::Paint,
            description: None,
            announced: None,
            action: None,
            open_focus: OpenFocus::Elsewhere,
            focus_inside: FocusInside::Never,
            pane: None,
            group: None,
            selection: None,
            joined: None,
            measured: None,
            #[cfg(feature = "inspect")]
            origins: None,
        }
    }

    /// TODO(prose): why the node has the value it has for `property`: the class that set it and, if the node was traced when it was built, those it beat. With the `inspect` feature only.
    #[cfg(feature = "inspect")]
    pub fn why(&self, property: crate::Property) -> Option<crate::Why> {
        self.origins.as_ref()?.get(property).cloned()
    }

    /// The properties with a recorded winner, in their own order.
    #[cfg(feature = "inspect")]
    pub(crate) fn why_all(&self) -> Vec<(crate::Property, &crate::Why)> {
        self.origins
            .as_ref()
            .map_or_else(Vec::new, |origins| origins.properties())
    }

    /// Moves the node by `by`: the content of a scroll container that was
    /// laid out at another offset.
    pub(crate) fn translate(&mut self, by: egui::Vec2) {
        self.rect = self.rect.translate(by);
        self.reach = self.reach.translate(by);
        self.hit = self.hit.translate(by);
    }

    /// The clip the node's descendants are painted and reached within, given
    /// the clip of the node itself: its `overflow` and, for a scroll
    /// container, its viewport.
    pub(crate) fn clip_for_children(&self, clip: Rect) -> Rect {
        let padding = crate::draw::inset(self.rect, self.border);
        let inner = crate::draw::content_clip(clip, padding, self.overflow);
        match self.scroll_viewport() {
            Some(viewport) => inner.intersect(viewport),
            None => inner,
        }
    }

    /// The node's own visibility class; `None` inherits its parent's.
    pub(crate) fn visibility(&self) -> Option<Visibility> {
        self.visibility
    }

    /// Whether the node, by itself, lets the pointer through.
    pub(crate) fn pointer_events(&self) -> PointerEvents {
        self.pointer_events
    }

    /// Whether the node paints a background or a border: it is a box, which
    /// the pointer cannot pass through unless it asked to.
    pub(crate) fn paints_box(&self) -> bool {
        let paints_border = [
            (self.paint.border_colors.top, self.border.top),
            (self.paint.border_colors.right, self.border.right),
            (self.paint.border_colors.bottom, self.border.bottom),
            (self.paint.border_colors.left, self.border.left),
        ]
        .into_iter()
        .any(|(color, width)| color.is_some() && width > 0.0);
        self.paint.background.is_some() || paints_border
    }

    /// Whether the node takes the pointer from what lies beneath it: it paints
    /// a box, or it is the root of an overlay, and it did not ask to let the
    /// pointer through.
    ///
    /// The draw registers a hit-test widget for such a node, and
    /// [`Placed::root_at`] asks it of the roots.
    pub(crate) fn blocks_pointer(&self) -> bool {
        self.pointer_events == PointerEvents::Auto
            && (matches!(self.kind, TreeKind::Overlay | TreeKind::Window) || self.paints_box())
    }

    /// The node as a scroll container, if it is one.
    pub(crate) fn as_scroll(&self) -> Option<ScrollRef<'_>> {
        let identified = self.identity.identified()?;
        let plan = identified.scroll.as_ref()?;
        Some(ScrollRef {
            id: identified.id,
            plan,
            viewport: self.viewport_of(),
        })
    }

    pub(crate) fn as_scroll_mut(&mut self) -> Option<ScrollMut<'_>> {
        let (rect, border) = (self.rect, self.border);
        let identified = self.identity.identified_mut()?;
        let plan = identified.scroll.as_mut()?;
        Some(ScrollMut {
            id: identified.id,
            viewport: crate::draw::inset(rect, border),
            plan,
        })
    }

    /// The scroll plan, if the node is a scroll container.
    pub(crate) fn scroll(&self) -> Option<&ScrollPlan> {
        self.identity.scroll()
    }

    /// The index of the node's draw closure, if it has one.
    pub(crate) fn draw(&self) -> Option<usize> {
        self.identity.draw()
    }

    /// For a node with a draw closure, its id and the closure's index.
    pub(crate) fn draw_with_id(&self) -> Option<(Id, usize)> {
        let identified = self.identity.identified()?;
        Some((identified.id, identified.draw?))
    }

    pub(crate) fn drag(&self) -> Option<&NodeDrag> {
        self.identity.drag()
    }

    fn viewport_of(&self) -> Rect {
        crate::draw::inset(self.rect, self.border)
    }

    /// For a scroll container, its viewport: the padding box. The content is
    /// laid out in it and clipped to it, and the bars overlay its edges.
    pub(crate) fn scroll_viewport(&self) -> Option<Rect> {
        self.scroll().map(|_| self.viewport_of())
    }

    /// The egui id, for identified nodes.
    pub fn id(&self) -> Option<Id> {
        self.identity.id()
    }

    /// The readable key path. Anonymous nodes end in their kind, as in `/"props"/<text>`.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// What kind of node the application declared this as, or `None` for
    /// a root the library adds.
    pub fn kind(&self) -> Option<NodeKind> {
        self.kind.public()
    }

    pub(crate) fn tree_kind(&self) -> TreeKind {
        self.kind
    }

    /// Distance from the root.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// The border box in absolute coordinates.
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// The node's box paint.
    pub fn paint(&self) -> &BoxPaint {
        &self.paint
    }

    /// The widths of the node's border, side by side, in points.
    pub fn border(&self) -> Sides<f32> {
        self.border
    }

    /// Where the node's own text sits in a box taller than it.
    pub(crate) fn text_valign(&self) -> VAlign {
        self.text_valign
    }

    /// The node's text style, resolved against its ancestors.
    pub fn text(&self) -> &TextStyle {
        &self.text
    }

    /// Sibling paint and hit order.
    pub fn z(&self) -> i16 {
        self.z
    }

    pub(crate) fn is_drag_source(&self) -> bool {
        self.drag().is_some_and(|drag| drag.source.is_some())
    }

    /// For a collapsible's wrapper that is opening or closing, where it is
    /// going and where it is.
    pub fn size_flight(&self) -> Option<Flight> {
        self.flight
    }

    /// Whether the node was marked inert.
    pub fn is_inert(&self) -> bool {
        self.inert
    }

    /// Whether the node declares a sense, directly or through a variant, and
    /// so gets one hit test.
    pub fn senses(&self) -> bool {
        !self.interaction.sensing.is_none()
    }

    /// How the node is announced to assistive technology, if it was given a
    /// role or a name with [`NodeHandle::role`](crate::NodeHandle::role).
    pub(crate) fn description(&self) -> Option<&Description> {
        self.description.as_deref()
    }

    /// What the node's own hit test announces, and the role it is announced
    /// as when it was given none: the one given with
    /// [`NodeHandle::role`](crate::NodeHandle::role) to a node that senses,
    /// else a scroll container's description.
    pub(crate) fn announcement(&self) -> Option<(&Description, Role)> {
        let own = self
            .description()
            .filter(|description| description.is_set())
            .map(|description| (description, Role::GenericContainer));
        let scroll = self
            .scroll()
            .map(|plan| (&plan.description, Role::ScrollView));
        if !self.senses() {
            return scroll.or(own);
        }
        own.or(scroll.filter(|(description, _)| description.is_set()))
    }

    /// The key the node answers, if it is a default or cancel button.
    pub(crate) fn action(&self) -> Option<Action> {
        self.action
    }

    /// Whether the node is a button: Return pressed while it has focus is
    /// its own.
    pub(crate) fn is_button(&self) -> bool {
        self.description()
            .and_then(|description| description.role)
            .or(self.announced)
            == Some(Role::Button)
    }

    /// Whether the overlay the node is in gives it focus as it opens.
    pub(crate) fn open_focus(&self) -> OpenFocus {
        self.open_focus
    }

    /// Whether focus is kept inside the node this frame.
    pub(crate) fn focus_inside(&self) -> FocusInside {
        self.focus_inside
    }

    /// Whether the node is an item of a menu, a listbox, a grid or a group: it
    /// has an item role.
    pub(crate) fn is_item(&self) -> bool {
        let Some(description) = self.description() else {
            return false;
        };
        description.member == crate::scroll::Member::Marked
            || description.role.is_some_and(|role| {
                matches!(
                    role,
                    Role::MenuItem
                        | Role::MenuItemCheckBox
                        | Role::MenuItemRadio
                        | Role::ListBoxOption
                        | Role::GridCell
                        | Role::Tab
                        | Role::RadioButton
                        | Role::TreeItem
                )
            })
    }

    /// Whether focus on the node shows as its hover look: an item of a menu,
    /// a listbox or a grid, and a splitter, which is hot while hovered or
    /// focused (#53). A group's tab or radio button, and a tree's row, draw a
    /// focus ring.
    pub(crate) fn hovers_when_focused(&self) -> bool {
        let role = self.description().and_then(|description| description.role);
        role == Some(Role::Splitter)
            || (self.is_item()
                && !matches!(role, Some(Role::Tab | Role::RadioButton | Role::TreeItem)))
    }

    /// For a group the arrow keys move through, what it does with its items.
    pub(crate) fn group(&self) -> Option<crate::roving::Group> {
        self.group
    }

    /// For an item of a group, whether it is the chosen one.
    pub(crate) fn selection(&self) -> Option<crate::owned::Mark> {
        self.selection
    }

    /// Whether the node is an option of a listbox, which may be a row of a
    /// virtual list rather than an item of an overlay.
    pub(crate) fn is_listbox_option(&self) -> bool {
        self.description().and_then(|description| description.role) == Some(Role::ListBoxOption)
    }

    /// Whether the node must register its widgets while it is scrolled out
    /// of view: Tab can reach it and assistive technology can read it. A
    /// scroll container does, if it turns out to be focusable.
    pub(crate) fn registers(&self) -> bool {
        self.takes_tab() || self.scroll().is_some() || (self.senses() && self.draw().is_some())
    }

    /// Whether the node is a Tab stop by what its classes declare, or its
    /// draw closure adds widgets that may be.
    pub(crate) fn takes_tab(&self) -> bool {
        takes_tab(&self.interaction, self.draw_kind)
    }

    /// Whether the node is a control: it takes clicks, drags or the
    /// keyboard focus, or is announced in a role that holds no members, as a
    /// disabled menu item is. The text in a control is its face.
    pub(crate) fn is_control(&self) -> bool {
        let sensing = self.interaction.sensing;
        let role = self
            .description()
            .and_then(|description| description.role)
            .or(self.announced);
        sensing.clicks()
            || sensing.drags()
            || self.takes_tab()
            || role.is_some_and(|role| !crate::members::holds_members(role))
    }

    /// Whether the node's draw closure adds widgets: it runs while the node
    /// is culled.
    pub(crate) fn draws_widgets(&self) -> bool {
        self.draw().is_some() && self.registers()
    }

    /// Whether the node carries a draw closure.
    pub fn has_draw(&self) -> bool {
        self.draw().is_some()
    }
}

/// A laid-out frame. Nodes are in pre-order: the root first, then each
/// node followed by its descendants.
///
/// TODO(prose): it is a [`PlacedFrame`], the frame's nodes, with the closures the view
/// declared for drawing it: every query of the frame is asked through
/// [`Deref`](std::ops::Deref).
pub struct Placed<A> {
    pub(crate) frame: PlacedFrame,
    pub(crate) draws: Vec<Vec<DrawFn<A>>>,
    pub(crate) drag: Decls<A>,
    pub(crate) dismiss: HashMap<Id, DismissFn<A>>,
    /// What to run when a pop-out's window is closed or moved, by its id.
    pub(crate) windows: HashMap<Id, crate::window::Hooks<A>>,
    /// Every pop-out declared, inline or popped out.
    pub(crate) pop_outs: Vec<Id>,
    pub(crate) exited: Vec<AppFn<A>>,
    /// The overlays whose exit finished in this frame.
    pub(crate) exits: Vec<Id>,
    /// The command tables declared, the page's and the mounts'.
    pub(crate) commands: Vec<Declared<A>>,
    /// Whether a collapsible is opening or closing in this frame.
    pub(crate) size_in_flight: bool,
    pub(crate) text_menu: crate::owned::menu::TextMenuSlot,
}

impl<A> std::ops::Deref for Placed<A> {
    type Target = PlacedFrame;

    fn deref(&self) -> &PlacedFrame {
        &self.frame
    }
}

/// TODO(prose): the nodes of a laid-out frame and where they were placed, without the
/// closures that draw it: what a test asks a frame, before or after it is
/// drawn. Nodes are in pre-order: the root first, then each node followed by
/// its descendants.
pub struct PlacedFrame {
    pub(crate) ctx: egui::Context,
    pub(crate) scope: Id,
    pub(crate) root: Id,
    pub(crate) kept: Handle,
    pub(crate) nodes: Nodes,
    pub(crate) by_id: HashMap<Id, usize>,
    pub(crate) prims: Vec<Option<Prim>>,
    /// The base root, then the overlays in the order they were declared.
    pub(crate) roots: Vec<PlacedRoot>,
    /// The library's text menu, drawn after the frame while it is open.
    pub(crate) text_menu: Option<Box<PlacedFrame>>,
}

impl PlacedFrame {
    /// The native pop-out window the node at `index` is drawn in; none for
    /// a node on the page.
    #[cfg(feature = "driver")]
    pub(crate) fn window_of(&self, index: usize) -> Option<&crate::window::PlacedWindow> {
        let root = root_of(&self.roots, index)?;
        Home::of(&self.roots, root).window(&self.roots)
    }

    /// The state of the layout this was placed by.
    pub fn shell(&self) -> Shell {
        Shell::new(&self.ctx, &self.kept)
    }

    /// The rect of an identified node.
    pub fn rect(&self, id: Id) -> Option<Rect> {
        self.node(id).map(|node| node.rect)
    }

    /// The identified node with this id.
    pub fn node(&self, id: Id) -> Option<&PlacedNode> {
        self.nodes.get(*self.by_id.get(&id)?)
    }

    /// TODO(prose): why the node at the readable `path` has the value it has for `property`. The classes that lost are kept only for a node [pinned](crate::DebugOverlay::pin) the frame before. With the `inspect` feature only.
    #[cfg(feature = "inspect")]
    pub fn why(&self, path: &str, property: crate::Property) -> Option<crate::Why> {
        self.nodes
            .iter()
            .find(|node| node.path() == path)?
            .why(property)
    }

    /// TODO(prose): the Computed-style table of the node at the readable `path`: each property a class set, the class that won it, and, for a node pinned the frame before, each it beat. It is what the debug overlay shows for a pinned node. With the `inspect` feature only.
    #[cfg(feature = "inspect")]
    pub fn computed_style(&self, path: &str) -> Option<String> {
        self.nodes
            .iter()
            .find(|node| node.path() == path)
            .map(crate::inspect::table)
    }

    /// Every node, anonymous ones included, in pre-order.
    pub fn nodes(&self) -> impl ExactSizeIterator<Item = &PlacedNode> {
        self.nodes.iter()
    }

    /// The paths of the nodes whose content does not fit them: the nodes the
    /// debug overlay outlines in red.
    ///
    /// Independent of the overlay. A normal frame pays nothing for it; asking
    /// measures the text, icons and images of every leaf once more at its
    /// final width (about the cost of the layout's text measuring), so call
    /// it from tests and tools, not every frame. Leaves measured by an
    /// application closure ([`Builder::leaf`](crate::Builder)) cannot be
    /// measured after the layout; they are included only while
    /// [`DebugOverlay::Outlines`] is set.
    pub fn overflowing(&self) -> Vec<&str> {
        let overflows = crate::debug::overflow(&self.ctx, &self.nodes, &self.prims);
        self.nodes
            .iter()
            .zip(overflows)
            .filter(|(_, overflows)| *overflows)
            .map(|(node, _)| node.path())
            .collect()
    }

    /// The number of nodes, the root included.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Always false: the root is a node.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// One line per node: indentation by depth, the readable path, the kind and the rect.
    pub fn dump(&self) -> String {
        let mut out = String::new();
        for node in &self.nodes {
            let Rect { min, max } = node.rect;
            out += &format!(
                "{:indent$}{} {:?} [{:.1}, {:.1} .. {:.1}, {:.1}]\n",
                "",
                node.path,
                node.kind,
                min.x,
                min.y,
                max.x,
                max.y,
                indent = node.depth * 2,
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use egui::vec2;

    use super::*;
    use crate::testing::{Headless, assert_no_reports};
    use crate::tw;

    #[test]
    fn only_an_identified_node_carries_an_id_and_what_hangs_off_it() {
        let anonymous: Identity<ScrollPlan> = Identity::of(None);
        assert!(anonymous.id().is_none());
        assert!(anonymous.identified().is_none());
        assert!(anonymous.draw().is_none() && anonymous.drag().is_none());
        assert!(anonymous.scroll().is_none());
        let id = Id::NULL.with("node");
        let identified: Identity<ScrollPlan> = Identity::of(Some(id));
        assert_eq!(identified.id(), Some(id));
        assert!(identified.draw().is_none() && identified.scroll().is_none());
    }

    #[test]
    fn a_scroll_container_is_one_with_its_id_and_plan() {
        let mut headless = Headless::new(vec2(200.0, 200.0));
        let placed = headless.layout(&(), |b, _| {
            b.scroll("list", tw().h_px(50.0)).children(|s| {
                s.div(tw().h_px(500.0), |_| {});
            });
        });
        let list = placed.at("list");
        let scroll = list.node().and_then(PlacedNode::as_scroll);
        assert_eq!(scroll.map(|scroll| scroll.id), list.id());
        assert!(scroll.is_some_and(|scroll| scroll.viewport.height() <= 50.0));
        let others: Vec<&PlacedNode> = placed
            .nodes()
            .filter(|node| node.tree_kind() != TreeKind::Scroll)
            .collect();
        assert!(!others.is_empty(), "precondition: other nodes");
        assert!(others.iter().all(|node| node.as_scroll().is_none()));
        assert_no_reports(headless.ctx());
    }

    #[test]
    fn a_node_handle_carries_the_id_of_its_node() {
        let handed = Cell::new(None);
        let mut headless = Headless::new(vec2(200.0, 200.0));
        let placed = headless.layout(&(), |b, _| {
            handed.set(Some(b.div_with_key("card", tw(), |_| {}).id()));
        });
        assert!(handed.get().is_some(), "precondition: the view ran");
        assert_eq!(handed.get(), placed.at("card").id());
    }

    #[test]
    fn a_nested_overlay_names_the_root_it_was_declared_in() {
        use crate::overlay::Anchor;
        let mut headless = Headless::new(vec2(400.0, 300.0));
        let placed = headless.layout(&(), |b, _| {
            b.overlay("outer")
                .anchor(Anchor::Point(egui::pos2(10.0, 10.0)))
                .children(|s| {
                    s.div_with_key("box", tw().w_px(50.0).h_px(50.0), |_| {});
                    s.overlay("inner")
                        .anchor(Anchor::Point(egui::pos2(100.0, 100.0)))
                        .children(|s| {
                            s.div_with_key("in", tw().w_px(20.0).h_px(20.0), |_| {});
                        });
                });
        });
        let parents: Vec<Option<usize>> = placed.roots.iter().map(|root| root.parent).collect();
        assert_eq!(parents, [None, Some(0), Some(1)]);
        let outer = placed.roots.get(1).map(|root| root.first);
        let boxed = placed.at("outer").at("box").node().map(PlacedNode::rect);
        assert!(
            boxed.is_some_and(|rect| rect.width() == 50.0),
            "the body is laid out"
        );
        assert!(outer.is_some_and(|first| {
            placed
                .nodes
                .descendants(first)
                .iter()
                .any(|node| node.path().ends_with("\"box\""))
        }));
        assert_no_reports(headless.ctx());
    }

    #[test]
    fn a_frame_without_the_root_asked_for_hands_back_an_empty_one() {
        let ctx = egui::Context::default();
        let mut frame: Frame<'_, ()> = Frame::new(&ctx);
        let taken = frame.take_decl(5);
        assert!(taken.layer.is_none() && taken.scrolls.is_empty());
        let base = frame.take_decl(0);
        assert!(base.parent().is_none() && !base.is_modal());
    }
}
