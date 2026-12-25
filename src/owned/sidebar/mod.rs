//! The owned sidebar: an app's column of navigation beside its main
//! content, as shadcn's `Sidebar`.
//!
//! A [provider](Ext::sidebar_provider) lays a sidebar out beside the inset
//! that holds the page, on the left or on the right, as a plain column, a
//! floating box or an inset one. The sidebar is a [`header`](Sidebar::header),
//! a [`content`](Sidebar::content) that scrolls and a
//! [`footer`](Sidebar::footer); its content is
//! [groups](Ext::sidebar_group) of [menus](Ext::sidebar_menu) of
//! [buttons](Ext::sidebar_menu_button), which may carry a badge, an action
//! and a [sub-menu](Ext::sidebar_menu_sub). A header may hold a
//! [search field](Ext::sidebar_input).
//!
//! The provider's sidebars open and close together: by a
//! [trigger](Ext::sidebar_trigger), by a sidebar's [rail](SidebarChain::rail)
//! or by the provider's [shortcut](ProviderChain::shortcut), Ctrl+B (Cmd+B
//! on macOS) unless set. A sidebar [collapses](SidebarChain::collapsible)
//! off the edge of the row, or down to its icons.
//!
//! ```
//! use eggshell_ui::prelude::*;
//! use eggshell_ui::overlay::Shown;
//! use eggshell_ui::owned::sidebar::{Collapsible, Side, Variant};
//!
//! #[derive(Clone, Copy, PartialEq)]
//! enum Page { Inbox, Drafts }
//!
//! struct App { page: Page, nav: Shown }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     let page = app.page;
//!     b.sidebar_provider("app", |p| {
//!         p.sidebar(|s| {
//!             s.content("nav", |b| {
//!                 b.sidebar_group("mail", |b| {
//!                     b.sidebar_menu("pages", |b| {
//!                         for (key, label) in [(Page::Inbox, "Inbox"), (Page::Drafts, "Drafts")] {
//!                             b.sidebar_menu_item(label, |b| {
//!                                 b.sidebar_menu_button(label, label)
//!                                     .is_active(page == key)
//!                                     .on_click(move |app: &mut App| app.page = key);
//!                             });
//!                         }
//!                     });
//!                 })
//!                 .label("Mail")
//!                 .add();
//!             })
//!             .add();
//!         })
//!         .side(Side::Right)
//!         .variant(Variant::Inset)
//!         .collapsible(Collapsible::Icon)
//!         .rail()
//!         .add();
//!         p.inset(|b| {
//!             b.sidebar_trigger("toggle").add();
//!             b.text(tw(), "The page");
//!         });
//!     })
//!     .open(app.nav, |app: &mut App, open| app.nav = open.into())
//!     .add();
//! }
//! ```
//!
//! The sidebar's colors are the tokens' `sidebar` ones. Tab moves through
//! the sidebar's controls in the order they are built, then into the inset;
//! a sidebar on the right comes after the inset. A sidebar closed off the
//! edge is not built, so Tab passes it by.

mod menu;

pub use menu::{
    Action, ButtonSize, GroupChain, Labeled, MenuButton, Skeleton, SubButton, SubButtonSize,
    Unlabeled,
};

use egui::{Context, CursorIcon, Id, Role};

use crate::builder::Slot;
use crate::collapse::{CollapseAxis, CollapsibleChain};
use crate::contract::{Points, Variant as SheetVariant};
use crate::overlay::Shown;
use crate::owned::button::{self, Face};
use crate::rule::k;
use crate::sheet::{Key as SheetKey, Sheet, when};
use crate::theme::size;
use crate::tw::Progress;
use crate::{Builder, Chord, Icon, Key, NodeUi as _, Tw, icons, tw};

/// A sidebar's anatomy for the style's sheet: shadcn's `sidebar`.
///
/// The container and inner box see the sidebar's `data-[side=…]` and its
/// variant; a menu button's badge and action see the button's size and
/// whether it is active. The parts inside a sidebar collapsed to its icons
/// see `data-[collapsible=icon]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// The provider's row: shadcn's `SidebarProvider`.
    Wrapper,
    /// The sidebar's column in the row, as wide as the provider says.
    Container,
    /// The sidebar's box inside its column, which holds its parts.
    Inner,
    /// The strip along the sidebar's inner edge that opens and closes it.
    Rail,
    /// The line the rail shows while hovered: shadcn's rail's `after:`.
    RailLine,
    /// The main content beside the sidebar: shadcn's `SidebarInset`.
    Inset,
    /// The top of the sidebar, which does not scroll.
    Header,
    /// The foot of the sidebar, which does not scroll.
    Footer,
    /// A text field in the sidebar, drawn in the input's look over the
    /// sidebar's background.
    Input,
    /// A rule across the sidebar.
    Separator,
    /// The middle of the sidebar, which scrolls.
    Content,
    /// A titled section of the content.
    Group,
    /// A group's title.
    GroupLabel,
    /// A button in a group's top corner.
    GroupAction,
    /// What a group holds under its title.
    GroupContent,
    /// A list of menu items.
    Menu,
    /// One entry of a menu: a button, and its badge, action and sub-menu.
    MenuItem,
    /// The button of a menu item.
    MenuButton,
    /// A button at the end of a menu item.
    MenuAction,
    /// A count at the end of a menu item.
    MenuBadge,
    /// A menu item's placeholder while its data loads.
    MenuSkeleton,
    /// The icon of a placeholder.
    MenuSkeletonIcon,
    /// The text of a placeholder.
    MenuSkeletonText,
    /// A menu nested under a menu item.
    MenuSub,
    /// One entry of a sub-menu.
    MenuSubItem,
    /// The link of a sub-menu item.
    MenuSubButton,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "sidebar.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Wrapper => "sidebar-wrapper",
            Self::Container => "sidebar-container",
            Self::Inner => "sidebar-inner",
            Self::Rail => "sidebar-rail",
            Self::RailLine => "sidebar-rail-line",
            Self::Inset => "sidebar-inset",
            Self::Header => "sidebar-header",
            Self::Footer => "sidebar-footer",
            Self::Input => "sidebar-input",
            Self::Separator => "sidebar-separator",
            Self::Content => "sidebar-content",
            Self::Group => "sidebar-group",
            Self::GroupLabel => "sidebar-group-label",
            Self::GroupAction => "sidebar-group-action",
            Self::GroupContent => "sidebar-group-content",
            Self::Menu => "sidebar-menu",
            Self::MenuItem => "sidebar-menu-item",
            Self::MenuButton => "sidebar-menu-button",
            Self::MenuAction => "sidebar-menu-action",
            Self::MenuBadge => "sidebar-menu-badge",
            Self::MenuSkeleton => "sidebar-menu-skeleton",
            Self::MenuSkeletonIcon => "sidebar-menu-skeleton-icon",
            Self::MenuSkeletonText => "sidebar-menu-skeleton-text",
            Self::MenuSub => "sidebar-menu-sub",
            Self::MenuSubItem => "sidebar-menu-sub-item",
            Self::MenuSubButton => "sidebar-menu-sub-button",
        }
    }
}

/// The edge of the provider's row a sidebar stands at: shadcn's `side`.
// Exhaustive: a row has two ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Side {
    /// Before the inset.
    #[default]
    Left,
    /// After the inset.
    Right,
}

impl Side {
    fn key(self) -> SheetKey {
        SheetKey::Attr("side", self.name())
    }

    fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// How a sidebar's box sits beside the inset: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Variant {
    /// A column the height of the row, bordered on the inset's side.
    #[default]
    Sidebar,
    /// A rounded, ringed box with a shadow, inset from the row's edges.
    Floating,
    /// A column on the row's sidebar color, beside an inset that is a
    /// rounded, shadowed card.
    Inset,
}

impl Variant {
    fn key(self) -> SheetKey {
        SheetKey::Variant(SheetVariant(match self {
            Self::Sidebar => "sidebar",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }))
    }
}

/// How a sidebar closes: shadcn's `collapsible`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Collapsible {
    /// It slides off its edge of the row, and the inset takes its place.
    #[default]
    Offcanvas,
    /// It narrows to [`ICON_WIDTH`], showing its menu buttons' icons, each
    /// of which shows its tooltip.
    Icon,
    /// It stays open.
    None,
}

impl Collapsible {
    /// `data-collapsible`, as a closed sidebar says it.
    fn key(self) -> Option<SheetKey> {
        match self {
            Self::Offcanvas => Some(SheetKey::Attr("collapsible", "offcanvas")),
            Self::Icon => Some(SheetKey::Attr("collapsible", "icon")),
            Self::None => None,
        }
    }
}

/// The key that opens and closes a provider's sidebars. Give it to
/// [`ProviderChain::shortcut`].
///
/// A shortcut never fires while a text field has the keyboard, and a
/// [command](crate::Command) on the same chord takes the key first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// Exhaustive: a provider listens for its chord, or does not.
pub enum Shortcut {
    /// No key opens or closes the sidebars, which leaves the chord to the
    /// app.
    Off,
    /// The chord opens and closes the sidebars.
    Chord(Chord),
}

impl Shortcut {
    /// Ctrl+B, Cmd+B on macOS: shadcn's.
    pub const TOGGLE: Self =
        Self::Chord(match Chord::new(egui::Modifiers::COMMAND, egui::Key::B) {
            Some(chord) => chord,
            None => panic!("Cmd+B is not a chord the library keeps"),
        });
}

impl Default for Shortcut {
    fn default() -> Self {
        Self::TOGGLE
    }
}

/// The width of a sidebar unless its provider says otherwise: shadcn's
/// `--sidebar-width`, 16rem.
pub const WIDTH: Points = Points::new(256.0);

/// The width of a sidebar collapsed to its icons: shadcn's
/// `--sidebar-width-icon`, 3rem. A floating or inset sidebar's column is
/// 16 points wider, for its padding, and its box 2 more, for its ring, over
/// the inset's margin.
pub const ICON_WIDTH: Points = Points::new(48.0);

/// The name of a trigger and a rail, for assistive technology.
const TOGGLE_NAME: &str = "Toggle Sidebar";

/// What the nodes built inside a provider know of it: the provider, and the
/// side of their sidebar while it is collapsed to its icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Within {
    provider: Option<Id>,
    icons: Option<Side>,
}

impl Within {
    pub(crate) const NONE: Self = Self {
        provider: None,
        icons: None,
    };

    /// What an overlay opened from inside the provider knows: the provider,
    /// and no collapse, as it is not in the sidebar's column.
    pub(crate) fn cut(self) -> Self {
        Self {
            icons: None,
            ..self
        }
    }
}

/// The side of the sidebar `b` builds in, while it is collapsed to its
/// icons.
fn collapsed_to<A>(b: &Builder<'_, '_, A>) -> Option<Side> {
    b.sidebar_within().icons
}

/// The key that says a part is in a sidebar collapsed to its icons.
fn collapse_key<A>(b: &Builder<'_, '_, A>) -> Option<SheetKey> {
    collapsed_to(b).and_then(|_| Collapsible::Icon.key())
}

/// Where a provider keeps what it was asked since it last answered.
fn toggle_id(provider: Id) -> Id {
    provider.with("sidebar-toggle")
}

/// Where an uncontrolled provider keeps whether its sidebars are open.
fn open_id(provider: Id) -> Id {
    provider.with("sidebar-open")
}

/// Asks `provider` to open its sidebars if they are closed, or close them.
fn request_toggle(ctx: &Context, provider: Id) {
    ctx.data_mut(|data| data.insert_temp(toggle_id(provider), true));
    ctx.request_repaint();
}

/// Whether `provider` was asked to toggle, which it answers now.
fn take_toggle(ctx: &Context, provider: Id) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(toggle_id(provider)))
        .unwrap_or(false)
}

/// Writes the sidebar's recorded exceptions over its generated look.
///
/// The container is in the flow, so it takes the text color shadcn gives
/// the fixed root around it (`text-sidebar-foreground`). A sub-menu's line
/// stands a point to the right of its margin and its links a point back,
/// shadcn's `translate-x-px` and `-translate-x-px`, as margins and padding:
/// eggshell translates only a state's paint. An outline menu
/// button's 1 px outline is a ring, shadcn's
/// `shadow-[0_0_0_1px_var(--sidebar-border)]`, `--sidebar-accent` under the
/// pointer, and its focus ring keeps `ring-sidebar-ring`. An inset beside an
/// inset sidebar on the right keeps its margin on the left and drops it on
/// the right, the mirror of shadcn's `ml-0`, which shadcn writes for either
/// side, and takes it back while the sidebar is closed.
///
/// A menu button collapsed to its icon is `size-8 p-2`, `p-0` when large,
/// over its size's height and padding: shadcn's `!`, which the generated
/// rules lose by their order.
///
/// The rail straddles the sidebar's inner edge, half over the inset:
/// shadcn's `-right-4` and `-translate-x-1/2` as one inset, since a
/// translation moves no hit area here. Its line is a part of its own,
/// shadcn's `after:` element, which shows while the rail is hovered; on a
/// sidebar closed off its edge it stands outside the rail, toward the
/// inset, mirrored for a sidebar on the right, where shadcn's would be off
/// the row.
pub(crate) fn write_exceptions(sheet: &mut Sheet) {
    let left = || when().attr("side", "left");
    let right = || when().attr("side", "right");
    sheet.rule(Part::Container, |t| t.text_color(k::sidebar_foreground));
    sheet.rule(Part::MenuSub, |t| t.ml(3.75).mr(3.25).pl(2.25).pr(2.75));
    sheet.rule_when(
        Part::MenuButton,
        when().variant(SheetVariant("outline")),
        |t| {
            t.ring(1.0)
                .ring_color(k::sidebar_border)
                .hover(|p| p.ring_color(k::sidebar_accent))
                .focus(|p| p.ring_color(k::sidebar_ring))
        },
    );
    sheet.rule_when(
        Part::Inset,
        when().variant(SheetVariant("inset")).attr("side", "right"),
        |t| t.ml(2.0).mr(0.0),
    );
    sheet.rule_when(
        Part::Inset,
        when()
            .variant(SheetVariant("inset"))
            .attr("side", "right")
            .attr("state", "collapsed"),
        |t| t.mr(2.0),
    );
    sheet.rule_when(Part::MenuButton, when().attr("collapsible", "icon"), |t| {
        t.size(8.0).p(2.0)
    });
    sheet.rule_when(
        Part::MenuButton,
        when()
            .size(crate::contract::Size("lg"))
            .attr("collapsible", "icon"),
        |t| t.p(0.0),
    );
    sheet.rule(Part::Rail, |t| t.group());
    sheet.rule_when(Part::Rail, left(), |t| t.right(-2.0));
    sheet.rule_when(Part::Rail, right(), |t| t.left(-2.0));
    sheet.rule(Part::RailLine, |t| {
        t.absolute()
            .inset_y(0.0)
            .left_frac(1.0, 2.0)
            .w(0.5)
            .group_hover(|p| p.bg(k::sidebar_border))
    });
    sheet.rule_when(
        Part::RailLine,
        when().attr("collapsible", "offcanvas"),
        |t| t.left_full(),
    );
    sheet.rule_when(
        Part::RailLine,
        right().attr("collapsible", "offcanvas"),
        |t| t.left_auto().right_full(),
    );
}

/// Adds [`sidebar_provider`](Self::sidebar_provider) and the sidebar's parts
/// to the builder.
pub trait Ext<'b, 'f, A> {
    /// A row that lays out the sidebars and the inset that `body` declares
    /// on its [`Provider`], filling the space it is built in. Finish it with
    /// [`add`](ProviderChain::add).
    ///
    /// The keys the sidebars and the inset build are scoped under `key`
    /// alone, so they share one scope: a key built in two of them is a
    /// duplicate, reported as [`DuplicateKey`](crate::Problem::DuplicateKey)
    /// in debug builds, and the second gets an id of its own.
    fn sidebar_provider<'p, K: Key, B: FnOnce(&mut Provider<'p, 'f, A>)>(
        &mut self,
        key: K,
        body: B,
    ) -> ProviderChain<'_, 'b, 'f, 'p, A, K, B>;

    /// A ghost icon button that opens the nearest provider's sidebars if
    /// they are closed and closes them if they are open: shadcn's
    /// `SidebarTrigger`. Build it inside a provider, in its inset or a
    /// sidebar, and finish it with [`add`](Trigger::add).
    fn sidebar_trigger<K: Key>(&mut self, key: K) -> Trigger<'_, 'b, 'f, A, K>;

    /// A titled section of a sidebar's content holding what `body` builds:
    /// shadcn's `SidebarGroup` around its `SidebarGroupContent`. Name it with
    /// [`label`](GroupChain::label) and finish it with
    /// [`add`](GroupChain::add).
    fn sidebar_group<K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)>(
        &mut self,
        key: K,
        body: B,
    ) -> GroupChain<'_, 'b, 'f, A, K, B, Unlabeled>;

    /// A list of the menu items `body` builds: shadcn's `SidebarMenu`.
    fn sidebar_menu<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>));

    /// One entry of a menu, holding the button `body` builds and what goes
    /// with it: shadcn's `SidebarMenuItem`.
    fn sidebar_menu_item<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>));

    /// A menu item's button reading `label`: shadcn's `SidebarMenuButton`.
    /// Build it in a [`sidebar_menu_item`](Self::sidebar_menu_item), and
    /// finish it with [`on_click`](MenuButton::on_click).
    fn sidebar_menu_button<K: Key>(
        &mut self,
        key: K,
        label: impl Into<String>,
    ) -> MenuButton<'_, 'b, 'f, A, K>;

    /// A menu nested under a menu item, holding the sub-items `body` builds:
    /// shadcn's `SidebarMenuSub`.
    fn sidebar_menu_sub<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>));

    /// One entry of a sub-menu, holding the link `body` builds: shadcn's
    /// `SidebarMenuSubItem`.
    fn sidebar_menu_sub_item<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>));

    /// A sub-menu item's link reading `label`: shadcn's
    /// `SidebarMenuSubButton`. Finish it with
    /// [`on_click`](SubButton::on_click).
    fn sidebar_menu_sub_button<K: Key>(
        &mut self,
        key: K,
        label: impl Into<String>,
    ) -> SubButton<'_, 'b, 'f, A, K>;

    /// A menu item's placeholder while its data loads, shaped as `skeleton`
    /// says: shadcn's `SidebarMenuSkeleton`. Its text is between half and
    /// nine tenths of the item's width, fixed by `key`.
    fn sidebar_menu_skeleton<K: Key>(&mut self, key: K, skeleton: Skeleton);

    /// A rule across the sidebar: shadcn's `SidebarSeparator`.
    fn sidebar_separator(&mut self);

    /// A text field editing `text`, as wide as the sidebar, in the input's
    /// look over the sidebar's background: shadcn's `SidebarInput`. It is a
    /// [`text_field`](Builder::text_field) in all else, finished with
    /// [`on_change`](crate::owned::text_field::Chain::on_change); a
    /// [`leading`](crate::owned::text_field::Chain::leading) icon goes
    /// inside its box.
    ///
    /// ```
    /// use eggshell_ui::prelude::*;
    /// use eggshell_ui::{Icon, icons};
    ///
    /// struct App { query: String }
    ///
    /// fn header(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     b.sidebar_input("search", &app.query)
    ///         .placeholder("Search the docs...")
    ///         .leading(Icon::new(icons::SEARCH))
    ///         .named("Search the docs")
    ///         .on_change(|app, query| app.query = query);
    /// }
    /// ```
    ///
    /// ```html
    /// <input data-slot="sidebar-input" data-sidebar="input" class="h-8 w-full bg-background shadow-none …">
    /// ```
    fn sidebar_input<K: Key>(
        &mut self,
        key: K,
        text: impl Into<String>,
    ) -> crate::owned::text_field::Chain<'_, 'f, A>;
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn sidebar_provider<'p, K: Key, B: FnOnce(&mut Provider<'p, 'f, A>)>(
        &mut self,
        key: K,
        body: B,
    ) -> ProviderChain<'_, 'b, 'f, 'p, A, K, B> {
        ProviderChain {
            b: self,
            key,
            body,
            width: WIDTH,
            open: Open::Own,
            shortcut: Shortcut::default(),
            lifetime: std::marker::PhantomData,
        }
    }

    fn sidebar_trigger<K: Key>(&mut self, key: K) -> Trigger<'_, 'b, 'f, A, K> {
        Trigger {
            b: self,
            key,
            opts: button::Options::new(),
        }
    }

    fn sidebar_group<K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)>(
        &mut self,
        key: K,
        body: B,
    ) -> GroupChain<'_, 'b, 'f, A, K, B, Unlabeled> {
        GroupChain::new(self, key, body)
    }

    #[track_caller]
    fn sidebar_menu<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        menu::list(self, key, Part::Menu, body);
    }

    #[track_caller]
    fn sidebar_menu_item<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        menu::item(self, key, Part::MenuItem, body);
    }

    fn sidebar_menu_button<K: Key>(
        &mut self,
        key: K,
        label: impl Into<String>,
    ) -> MenuButton<'_, 'b, 'f, A, K> {
        MenuButton::new(self, key, label.into())
    }

    #[track_caller]
    fn sidebar_menu_sub<K: Key>(&mut self, key: K, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        menu::list(self, key, Part::MenuSub, body);
    }

    #[track_caller]
    fn sidebar_menu_sub_item<K: Key>(
        &mut self,
        key: K,
        body: impl FnOnce(&mut Builder<'_, 'f, A>),
    ) {
        menu::item(self, key, Part::MenuSubItem, body);
    }

    fn sidebar_menu_sub_button<K: Key>(
        &mut self,
        key: K,
        label: impl Into<String>,
    ) -> SubButton<'_, 'b, 'f, A, K> {
        SubButton::new(self, key, label.into())
    }

    #[track_caller]
    fn sidebar_menu_skeleton<K: Key>(&mut self, key: K, skeleton: Skeleton) {
        menu::skeleton(self, key, skeleton);
    }

    fn sidebar_input<K: Key>(
        &mut self,
        key: K,
        text: impl Into<String>,
    ) -> crate::owned::text_field::Chain<'_, 'f, A> {
        use crate::owned::options::Configure as _;
        self.text_field(key, text)
            .framed_by(crate::owned::input::FramePart::Sidebar)
            .classes(tw().w_full())
    }

    #[track_caller]
    fn sidebar_separator(&mut self) {
        let classes = self.part(
            Part::Separator,
            &[SheetKey::Attr("orientation", "horizontal")],
            tw().attr("orientation", "horizontal"),
        );
        self.div(classes, |_| {});
    }
}

/// A sidebar trigger being declared. Start one with
/// [`sidebar_trigger`](Ext::sidebar_trigger) and finish it with
/// [`add`](Self::add).
///
/// Assistive technology sees a `Role::Button` named "Toggle Sidebar".
/// Built outside any provider it toggles nothing, and reports
/// [`Problem::TriggerWithoutSidebar`](crate::Problem::TriggerWithoutSidebar).
///
/// ```html
/// <button data-slot="sidebar-trigger" data-variant="ghost" data-size="icon-sm"><svg><!-- panel-left --></svg><span class="sr-only">Toggle Sidebar</span></button>
/// ```
#[must_use = "a sidebar trigger is not added until you call `.add()`"]
pub struct Trigger<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    opts: button::Options,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Trigger<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut crate::owned::options::Options {
        crate::owned::options::sealed::HasOptions::options(&mut self.opts)
    }
}

impl<A, K> crate::owned::options::Configure for Trigger<'_, '_, '_, A, K> {}

impl<A: 'static, K: Key> Trigger<'_, '_, '_, A, K> {
    /// Adds the trigger.
    #[track_caller]
    pub fn add(self) {
        let Self { b, key, opts } = self;
        let provider = b.sidebar_within().provider;
        if provider.is_none() {
            let id = b.slot(&key).id;
            crate::report::report(
                b.ctx(),
                crate::Problem::TriggerWithoutSidebar,
                Some(id),
                || "a sidebar trigger outside any sidebar provider toggles nothing".to_owned(),
            );
        }
        b.button(key, Face::icon(Icon::new(icons::PANEL_LEFT), TOGGLE_NAME))
            .variant(button::variant::GHOST)
            .size(size::ICON_SM)
            .with_options(opts)
            .on_click_with(move |_, ctx| {
                if let Some(provider) = provider {
                    request_toggle(ctx, provider);
                }
            });
    }
}

/// A builder of what a sidebar's parts hold.
type Body<'p, 'f, A> = Box<dyn for<'x> FnOnce(&mut Builder<'x, 'f, A>) + 'p>;

/// A builder of a sidebar's parts.
type SidebarBody<'p, 'f, A> = Box<dyn for<'x, 'y> FnOnce(&mut Sidebar<'x, 'y, 'f, A>) + 'p>;

/// Whether a sidebar has a rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rail {
    Without,
    With,
}

/// A sidebar a provider lays out.
struct Declared<'p, 'f, A> {
    side: Side,
    variant: Variant,
    collapsible: Collapsible,
    rail: Rail,
    body: SidebarBody<'p, 'f, A>,
}

impl<A> Declared<'_, '_, A> {
    /// The `data-collapsible` the sidebar says while its provider is `open`.
    fn collapsed(&self, open: bool) -> Option<Collapsible> {
        (!open && self.collapsible != Collapsible::None).then_some(self.collapsible)
    }
}

/// What a [`sidebar_provider`](Ext::sidebar_provider)'s body declares: its
/// sidebars and its inset, which it lays out once the body returns,
/// whatever order they were declared in.
pub struct Provider<'p, 'f, A> {
    sidebars: Vec<Declared<'p, 'f, A>>,
    inset: Option<Body<'p, 'f, A>>,
}

impl<'p, 'f, A: 'static> Provider<'p, 'f, A> {
    /// A sidebar whose parts `body` builds: shadcn's `Sidebar`. Finish it
    /// with [`add`](SidebarChain::add).
    pub fn sidebar(
        &mut self,
        body: impl for<'x, 'y> FnOnce(&mut Sidebar<'x, 'y, 'f, A>) + 'p,
    ) -> SidebarChain<'_, 'p, 'f, A> {
        SidebarChain {
            provider: self,
            declared: Declared {
                side: Side::default(),
                variant: Variant::default(),
                collapsible: Collapsible::default(),
                rail: Rail::Without,
                body: Box::new(body),
            },
        }
    }

    /// The main content beside the sidebars, which `body` builds: shadcn's
    /// `SidebarInset`. Assistive technology sees it as the page's
    /// `Role::Main`. A second inset replaces the first.
    pub fn inset(&mut self, body: impl for<'x> FnOnce(&mut Builder<'x, 'f, A>) + 'p) {
        self.inset = Some(Box::new(body));
    }
}

/// A sidebar being declared. Start one with [`Provider::sidebar`] and
/// finish it with [`add`](Self::add).
///
/// ```html
/// <div data-slot="sidebar" data-state="expanded" data-collapsible="" data-side="left" data-variant="sidebar">
///   <div data-slot="sidebar-gap" class="w-(--sidebar-width) transition-[width] duration-200 ease-linear"></div>
///   <div data-slot="sidebar-container" class="fixed inset-y-0 flex h-svh w-(--sidebar-width) group-data-[side=left]:border-r">
///     <div data-slot="sidebar-inner" class="flex size-full flex-col bg-sidebar">…</div>
///     <button data-slot="sidebar-rail" aria-label="Toggle Sidebar" tabindex="-1" class="absolute inset-y-0 z-20 w-4 -right-4 -translate-x-1/2 after:w-[2px] hover:after:bg-sidebar-border"></button>
///   </div>
/// </div>
/// ```
#[must_use = "a sidebar is not added until you call `.add()`"]
pub struct SidebarChain<'s, 'p, 'f, A> {
    provider: &'s mut Provider<'p, 'f, A>,
    declared: Declared<'p, 'f, A>,
}

impl<A> SidebarChain<'_, '_, '_, A> {
    /// The edge the sidebar stands at. [`Side::Left`] unless set.
    pub fn side(mut self, side: Side) -> Self {
        self.declared.side = side;
        self
    }

    /// How the sidebar's box sits. [`Variant::Sidebar`] unless set.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.declared.variant = variant;
        self
    }

    /// How the sidebar closes. [`Collapsible::Offcanvas`] unless set. Its
    /// width moves over 200 ms, linearly, as shadcn's does.
    pub fn collapsible(mut self, collapsible: Collapsible) -> Self {
        self.declared.collapsible = collapsible;
        self
    }

    /// A strip along the sidebar's inner edge, half over the inset, that
    /// toggles the provider's sidebars when pressed, shows a line and a
    /// resize cursor while hovered, and stays at the row's edge while the
    /// sidebar is closed: shadcn's `SidebarRail`. Tab passes it by, as the
    /// trigger and the shortcut reach the same.
    pub fn rail(mut self) -> Self {
        self.declared.rail = Rail::With;
        self
    }

    /// Adds the sidebar to its provider.
    pub fn add(self) {
        self.provider.sidebars.push(self.declared);
    }
}

/// What the app is told a trigger, a rail or the shortcut asks for.
type OnOpenChange<A> = Box<dyn FnOnce(&mut A, bool)>;

/// Who keeps whether a provider's sidebars are open.
enum Open<A> {
    /// The provider, from frame to frame: open at first.
    Own,
    /// The app, which is told what a trigger, a rail or the shortcut asks.
    Controlled(Shown, OnOpenChange<A>),
}

/// A provider being declared. Start one with
/// [`sidebar_provider`](Ext::sidebar_provider) and finish it with
/// [`add`](Self::add).
///
/// Unless given [`open`](Self::open), the provider keeps whether its
/// sidebars are open itself, and they start open.
///
/// ```html
/// <div data-slot="sidebar-wrapper" style="--sidebar-width: 16rem; --sidebar-width-icon: 3rem" class="flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar">…</div>
/// ```
#[must_use = "a sidebar provider is not added until you call `.add()`"]
pub struct ProviderChain<'s, 'b, 'f, 'p, A, K, B> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    body: B,
    width: Points,
    open: Open<A>,
    shortcut: Shortcut,
    lifetime: std::marker::PhantomData<&'p ()>,
}

impl<'f, 'p, A: 'static, K: Key, B: FnOnce(&mut Provider<'p, 'f, A>)>
    ProviderChain<'_, '_, 'f, 'p, A, K, B>
{
    /// The width of the provider's sidebars while open. [`WIDTH`] unless
    /// set.
    pub fn width(mut self, width: Points) -> Self {
        self.width = width;
        self
    }

    /// Whether the sidebars are open, as the app keeps it: `on_open_change`
    /// is given what a trigger, a rail or the shortcut asks for, and the
    /// sidebars open or close once the app's state says so. shadcn's `open`
    /// and `onOpenChange`.
    pub fn open(
        mut self,
        shown: Shown,
        on_open_change: impl FnOnce(&mut A, bool) + 'static,
    ) -> Self {
        self.open = Open::Controlled(shown, Box::new(on_open_change));
        self
    }

    /// The key that opens and closes the sidebars. [`Shortcut::TOGGLE`],
    /// Ctrl+B or Cmd+B, unless set; [`Shortcut::Off`] leaves every key to
    /// the app.
    pub fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = shortcut;
        self
    }

    /// Adds the row: the sidebars on the left, the inset, then the sidebars
    /// on the right.
    #[track_caller]
    pub fn add(self) {
        let Self {
            b,
            key,
            body,
            width,
            open,
            shortcut,
            ..
        } = self;
        let slot = b.slot(&key);
        let provider = slot.id;
        let is_open = match &open {
            Open::Own => b
                .ctx()
                .data(|data| data.get_temp::<bool>(open_id(provider)))
                .unwrap_or(true),
            Open::Controlled(shown, _) => shown.is_open(),
        };
        let mut declared = Provider {
            sidebars: Vec::new(),
            inset: None,
        };
        body(&mut declared);
        let Provider { sidebars, inset } = declared;
        let inset_beside = sidebars
            .iter()
            .find(|s| s.variant == Variant::Inset)
            .map(|s| (s.side, s.collapsed(is_open).is_some()));
        let wrapper_keys: Vec<SheetKey> = inset_beside
            .map(|_| Variant::Inset.key())
            .into_iter()
            .collect();
        let classes = b.part(Part::Wrapper, &wrapper_keys, tw().h_full());
        let (left, right): (Vec<_>, Vec<_>) =
            sidebars.into_iter().partition(|s| s.side == Side::Left);
        let placed = Placed {
            provider,
            width,
            open: is_open,
        };
        let within = Within {
            provider: Some(provider),
            icons: None,
        };
        b.div_in(&slot, classes, |b| {
            b.within_sidebar(within, |b| {
                for sidebar in left {
                    build_sidebar(b, sidebar, placed);
                }
                if let Some(inset) = inset {
                    let mut keys = Vec::new();
                    if let Some((side, collapsed)) = inset_beside {
                        keys.extend([Variant::Inset.key(), side.key()]);
                        if collapsed {
                            keys.push(SheetKey::Attr("state", "collapsed"));
                        }
                    }
                    let classes = b.part(Part::Inset, &keys, tw().sense_hover().min_w_0());
                    let slot = b.internal_slot(&Node::Inset);
                    b.div_in(&slot, classes, |b| inset(b)).role(Role::Main);
                }
                for sidebar in right {
                    build_sidebar(b, sidebar, placed);
                }
            });
        });
        let ctx = b.ctx().clone();
        b.after_draw(move |app| {
            let asked = take_toggle(&ctx, provider);
            let pressed = match shortcut {
                Shortcut::Off => false,
                Shortcut::Chord(chord) => {
                    !ctx.text_edit_focused() && crate::commands::take(&ctx, chord.into())
                }
            };
            if !(asked || pressed) {
                return;
            }
            match open {
                Open::Own => {
                    ctx.data_mut(|data| data.insert_temp(open_id(provider), !is_open));
                }
                Open::Controlled(_, on_open_change) => on_open_change(app, !is_open),
            }
            ctx.request_repaint();
        });
    }
}

/// What a provider gives each of its sidebars.
#[derive(Clone, Copy, Debug)]
struct Placed {
    provider: Id,
    width: Points,
    open: bool,
}

/// The nodes a provider names.
#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Sidebar(Side),
    Inset,
    Clip,
    Gap,
    Container,
    Rail,
}

/// Builds `sidebar`'s column and its box: a column as wide as the sidebar
/// is, whose width moves as it opens and closes, and the sidebar's box
/// over it, as wide as it is open while it slides off its edge, or as wide
/// as the column while it narrows to its icons.
fn build_sidebar<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    sidebar: Declared<'_, 'f, A>,
    Placed {
        provider,
        width,
        open,
    }: Placed,
) {
    let collapsed = sidebar.collapsed(open);
    let Declared {
        side,
        variant,
        collapsible,
        rail,
        body,
    } = sidebar;
    let kept = match collapsible {
        Collapsible::Offcanvas => Points::ZERO,
        Collapsible::Icon => match variant {
            Variant::Sidebar => ICON_WIDTH,
            Variant::Floating | Variant::Inset => ICON_WIDTH + Points::new(16.0),
        },
        Collapsible::None => width,
    };
    let moving = width - kept;
    let keys = [variant.key(), side.key()];
    let placed = match collapsible {
        Collapsible::Offcanvas => {
            let edge = tw().w_px(width.into());
            match side {
                Side::Left => edge.left_auto().right(0.0),
                Side::Right => edge.left(0.0).right_auto(),
            }
        }
        Collapsible::Icon if collapsed.is_some() && variant != Variant::Sidebar => match side {
            Side::Left => tw().left(0.0).right(-0.5),
            Side::Right => tw().left(-0.5).right(0.0),
        },
        Collapsible::Icon | Collapsible::None => tw().inset_x(0.0),
    };
    let own = tw()
        .absolute()
        .inset_y(0.0)
        .merge(placed)
        .attr("side", side.name());
    let inner_keys: Vec<SheetKey> = (variant == Variant::Floating)
        .then(|| variant.key())
        .into_iter()
        .collect();
    let within = Within {
        provider: Some(provider),
        icons: (collapsed == Some(Collapsible::Icon)).then_some(side),
    };
    let column_slot = b.internal_slot(&Node::Sidebar(side));
    let clip_slot = b.internal_slot_in(&column_slot, &Node::Clip);
    let container = |b: &mut Builder<'_, 'f, A>| {
        let classes = b.part(Part::Container, &keys, own);
        let slot = b.internal_slot_in(&clip_slot, &Node::Container);
        b.div_in(&slot, classes, |b| {
            let inner = b.part(Part::Inner, &inner_keys, tw().min_h_0());
            b.div(inner, |b| {
                b.within_sidebar(within, |b| body(&mut Sidebar { b }));
            });
        });
    };
    let column = tw().relative().flex().h_full().shrink_0().z(10);
    b.div_in(&column_slot, column, |b| {
        let clip = tw().relative().flex().h_full().shrink_0();
        let clip = if collapsible == Collapsible::Offcanvas {
            clip.overflow_hidden()
        } else {
            clip
        };
        b.div_in(&clip_slot, clip, |b| {
            if kept > Points::ZERO {
                b.div(tw().w_px(kept.into()).h_full().shrink_0(), |_| {});
            }
            if moving > Points::ZERO {
                let gap = b.internal_slot_in(&clip_slot, &Node::Gap);
                CollapsibleChain::new(b.reborrow(), gap, Shown::from(collapsed.is_none()))
                    .axis(CollapseAxis::Width)
                    .ease_linear()
                    .classes(tw().shrink_0())
                    .content(tw().w_px(moving.into()))
                    .children_with_header(
                        |b, progress| {
                            let gone = collapsed == Some(Collapsible::Offcanvas)
                                && progress == Progress::START;
                            if !gone {
                                container(b);
                            }
                        },
                        |_| {},
                    );
            } else {
                container(b);
            }
        });
        if rail == Rail::With {
            build_rail(b, &column_slot, side, collapsed, provider);
        }
    });
}

/// Builds the rail of the sidebar at `side`, closed as `collapsed` says.
#[track_caller]
fn build_rail<A: 'static>(
    b: &mut Builder<'_, '_, A>,
    column: &Slot,
    side: Side,
    collapsed: Option<Collapsible>,
    provider: Id,
) {
    let mut keys = vec![side.key()];
    if collapsed == Some(Collapsible::Offcanvas) {
        keys.extend(Collapsible::Offcanvas.key());
    }
    let cursor = match (side, collapsed) {
        (Side::Left, None) | (Side::Right, Some(_)) => CursorIcon::ResizeWest,
        (Side::Right, None) | (Side::Left, Some(_)) => CursorIcon::ResizeEast,
    };
    let slot = b.internal_slot_in(column, &Node::Rail);
    let classes = b.part(Part::Rail, &keys, rail_own().attr("side", side.name()));
    b.div_in(&slot, classes, |b| {
        let line = b.part(Part::RailLine, &keys, tw());
        b.div(line, |_| {});
    })
    .role(Role::Button)
    .named(TOGGLE_NAME)
    .draw(move |_, ui| {
        let response = ui.node_response();
        if response.hovered() {
            ui.ctx().set_cursor_icon(cursor);
        }
        if response.clicked() {
            request_toggle(ui.ctx(), provider);
        }
    });
}

/// What a rail is beyond its look: pressed, and never focused.
fn rail_own() -> Tw {
    tw().sense_click().focusable_none()
}

/// What a sidebar holds, which [`Provider::sidebar`]'s body builds: its
/// header, content and footer, top to bottom in the order they are built.
pub struct Sidebar<'s, 'b, 'f, A> {
    b: &'s mut Builder<'b, 'f, A>,
}

impl<'b, 'f, A: 'static> Sidebar<'_, 'b, 'f, A> {
    /// The top of the sidebar, holding what `body` builds, which stays put
    /// while the content scrolls: shadcn's `SidebarHeader`.
    #[track_caller]
    pub fn header(&mut self, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        let classes = self.b.part(Part::Header, &[], tw());
        self.b.div(classes, body);
    }

    /// The foot of the sidebar, holding what `body` builds, which stays put
    /// while the content scrolls: shadcn's `SidebarFooter`.
    #[track_caller]
    pub fn footer(&mut self, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        let classes = self.b.part(Part::Footer, &[], tw());
        self.b.div(classes, body);
    }

    /// The middle of the sidebar, holding what `body` builds and taking the
    /// height the header and footer leave: shadcn's `SidebarContent`. Finish
    /// it with [`add`](ContentChain::add).
    pub fn content<K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)>(
        &mut self,
        key: K,
        body: B,
    ) -> ContentChain<'_, 'b, 'f, A, K, B> {
        ContentChain {
            b: &mut *self.b,
            key,
            body,
            scroll: Scroll::Own,
        }
    }

    /// A rule across the sidebar, between its parts: shadcn's
    /// `SidebarSeparator`.
    #[track_caller]
    pub fn separator(&mut self) {
        Ext::sidebar_separator(self.b);
    }
}

/// What scrolls a sidebar's content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scroll {
    Own,
    Child,
}

/// A sidebar's content being declared. Start one with
/// [`Sidebar::content`] and finish it with [`add`](Self::add).
///
/// The content scrolls what overflows it, without a bar, as shadcn's
/// `overflow-auto no-scrollbar`. A content whose one child scrolls itself,
/// such as a [virtual list](crate::Builder::virtual_list) given
/// `flex_1().min_h_0()`, says [`child_scrolls`](Self::child_scrolls): it
/// then hands its whole height to what it holds and does not scroll.
///
/// ```html
/// <div data-slot="sidebar-content" class="flex min-h-0 flex-1 flex-col gap-2 overflow-auto no-scrollbar">…</div>
/// ```
#[must_use = "a sidebar's content is not added until you call `.add()`"]
pub struct ContentChain<'s, 'b, 'f, A, K, B> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    body: B,
    scroll: Scroll,
}

impl<'f, A: 'static, K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)> ContentChain<'_, '_, 'f, A, K, B> {
    /// The content does not scroll: what it holds fills its height and
    /// scrolls itself.
    pub fn child_scrolls(mut self) -> Self {
        self.scroll = Scroll::Child;
        self
    }

    /// Adds the content.
    #[track_caller]
    pub fn add(self) {
        let Self {
            b,
            key,
            body,
            scroll,
        } = self;
        let keys: Vec<SheetKey> = collapse_key(b).into_iter().collect();
        let classes = b.part(Part::Content, &keys, tw());
        match scroll {
            Scroll::Own => {
                b.scroll(key, classes).children(body);
            }
            Scroll::Child => {
                b.div_with_key(key, classes, body);
            }
        }
    }
}
