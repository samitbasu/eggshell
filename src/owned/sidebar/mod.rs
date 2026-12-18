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
//! and a [sub-menu](Ext::sidebar_menu_sub).
//!
//! ```
//! use eggshell_ui::prelude::*;
//! use eggshell_ui::owned::sidebar::{Side, Variant};
//!
//! #[derive(Clone, Copy, PartialEq)]
//! enum Page { Inbox, Drafts }
//!
//! struct App { page: Page }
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
//!         .add();
//!         p.inset(|b| b.text(tw(), "The page"));
//!     })
//!     .add();
//! }
//! ```
//!
//! The sidebar's colors are the tokens' `sidebar` ones. Tab moves through
//! the sidebar's controls in the order they are built, then into the inset;
//! a sidebar on the right comes after the inset.

mod menu;

pub use menu::{
    Action, ButtonSize, GroupChain, Labeled, MenuButton, Skeleton, SubButton, SubButtonSize,
    Unlabeled,
};

use egui::Role;

use crate::contract::{Points, Variant as SheetVariant};
use crate::rule::k;
use crate::sheet::{Key as SheetKey, Sheet, when};
use crate::{Builder, Key, tw};

/// A sidebar's anatomy for the style's sheet: shadcn's `sidebar`.
///
/// The container and inner box see the sidebar's `data-[side=…]` and its
/// variant; a menu button's badge and action see the button's size and
/// whether it is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// The provider's row: shadcn's `SidebarProvider`.
    Wrapper,
    /// The sidebar's column in the row, as wide as the provider says.
    Container,
    /// The sidebar's box inside its column, which holds its parts.
    Inner,
    /// The main content beside the sidebar: shadcn's `SidebarInset`.
    Inset,
    /// The top of the sidebar, which does not scroll.
    Header,
    /// The foot of the sidebar, which does not scroll.
    Footer,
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
            Self::Inset => "sidebar-inset",
            Self::Header => "sidebar-header",
            Self::Footer => "sidebar-footer",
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

/// The width of a sidebar unless its provider says otherwise: shadcn's
/// `--sidebar-width`, 16rem.
pub const WIDTH: Points = Points::new(256.0);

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
/// side.
pub(crate) fn write_exceptions(sheet: &mut Sheet) {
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
}

/// Adds [`sidebar_provider`](Self::sidebar_provider) and the sidebar's parts
/// to the builder.
pub trait Ext<'b, 'f, A> {
    /// A row that lays out the sidebars and the inset that `body` declares
    /// on its [`Provider`], filling the space it is built in. Finish it with
    /// [`add`](ProviderChain::add).
    fn sidebar_provider<'p, K: Key, B: FnOnce(&mut Provider<'p, 'f, A>)>(
        &mut self,
        key: K,
        body: B,
    ) -> ProviderChain<'_, 'b, 'f, 'p, A, K, B>;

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
            lifetime: std::marker::PhantomData,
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

/// A builder of what a sidebar's parts hold.
type Body<'p, 'f, A> = Box<dyn for<'x> FnOnce(&mut Builder<'x, 'f, A>) + 'p>;

/// A builder of a sidebar's parts.
type SidebarBody<'p, 'f, A> = Box<dyn for<'x, 'y> FnOnce(&mut Sidebar<'x, 'y, 'f, A>) + 'p>;

/// A sidebar a provider lays out.
struct Declared<'p, 'f, A> {
    side: Side,
    variant: Variant,
    body: SidebarBody<'p, 'f, A>,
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
/// <div data-slot="sidebar" data-side="left" data-variant="sidebar">
///   <div data-slot="sidebar-container" class="flex h-full w-(--sidebar-width) group-data-[side=left]:border-r">
///     <div data-slot="sidebar-inner" class="flex size-full flex-col bg-sidebar">…</div>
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

    /// Adds the sidebar to its provider.
    pub fn add(self) {
        self.provider.sidebars.push(self.declared);
    }
}

/// A provider being declared. Start one with
/// [`sidebar_provider`](Ext::sidebar_provider) and finish it with
/// [`add`](Self::add).
///
/// ```html
/// <div data-slot="sidebar-wrapper" style="--sidebar-width: 16rem" class="flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar">…</div>
/// ```
#[must_use = "a sidebar provider is not added until you call `.add()`"]
pub struct ProviderChain<'s, 'b, 'f, 'p, A, K, B> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    body: B,
    width: Points,
    lifetime: std::marker::PhantomData<&'p ()>,
}

impl<'f, 'p, A: 'static, K: Key, B: FnOnce(&mut Provider<'p, 'f, A>)>
    ProviderChain<'_, '_, 'f, 'p, A, K, B>
{
    /// The width of the provider's sidebars. [`WIDTH`] unless set.
    pub fn width(mut self, width: Points) -> Self {
        self.width = width;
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
            ..
        } = self;
        let mut provider = Provider {
            sidebars: Vec::new(),
            inset: None,
        };
        body(&mut provider);
        let Provider { sidebars, inset } = provider;
        let inset_beside = sidebars
            .iter()
            .find(|s| s.variant == Variant::Inset)
            .map(|s| s.side);
        let wrapper_keys: Vec<SheetKey> = inset_beside
            .map(|_| Variant::Inset.key())
            .into_iter()
            .collect();
        let classes = b.part(Part::Wrapper, &wrapper_keys, tw().h_full());
        let (left, right): (Vec<_>, Vec<_>) =
            sidebars.into_iter().partition(|s| s.side == Side::Left);
        let slot = b.slot(&key);
        b.div_in(&slot, classes, |b| {
            for sidebar in left {
                build_sidebar(b, sidebar, width);
            }
            if let Some(inset) = inset {
                let mut keys = Vec::new();
                if let Some(side) = inset_beside {
                    keys.extend([Variant::Inset.key(), side.key()]);
                }
                let classes = b.part(Part::Inset, &keys, tw().sense_hover().min_w_0());
                b.div_with_key(Node::Inset, classes, |b| inset(b))
                    .role(Role::Main);
            }
            for sidebar in right {
                build_sidebar(b, sidebar, width);
            }
        });
    }
}

/// The nodes a provider names.
#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Sidebar(Side),
    Inset,
}

/// Builds `sidebar`'s column, `width` wide, and its box.
fn build_sidebar<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    sidebar: Declared<'_, 'f, A>,
    width: Points,
) {
    let Declared {
        side,
        variant,
        body,
    } = sidebar;
    let keys = [variant.key(), side.key()];
    let own = tw()
        .w_px(width.into())
        .h_full()
        .shrink_0()
        .attr("side", side.name());
    let classes = b.part(Part::Container, &keys, own);
    let inner_keys: Vec<SheetKey> = (variant == Variant::Floating)
        .then(|| variant.key())
        .into_iter()
        .collect();
    b.div_with_key(Node::Sidebar(side), classes, |b| {
        let inner = b.part(Part::Inner, &inner_keys, tw().min_h_0());
        b.div(inner, |b| body(&mut Sidebar { b }));
    });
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
        let classes = b.part(Part::Content, &[], tw());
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
