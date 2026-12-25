//! A sidebar's groups, menus and their buttons.

use egui::{Context, Id, Role};

use super::{Part, Side, collapse_key, collapsed_to};
use crate::collapse::CollapsibleChain;
use crate::contract::{Size as SheetSize, Variant as SheetVariant};
use crate::focus::Autofocus;
use crate::overlay::Shown;
use crate::owned::options::{Interactive, Options, Refused, Resolved};
use crate::owned::tooltip::Tooltip;
use crate::owned::{Enablement, OnResponse, Tip, tipped};
use crate::relation::NamedBy;
use crate::sheet::Key as SheetKey;
use crate::{Angle, Builder, Current, Icon, Key, NodeHandle, NodeUi as _, TurningIcon, icons, tw};

/// What runs when a control of the sidebar is pressed.
type Act<A> = Box<dyn FnOnce(&mut A, &Context)>;

/// What fills an action's dropdown menu.
type Items<'s, 'f, A> = Box<dyn for<'m> FnOnce(&mut crate::owned::menu::Menu<'m, 'f, A>) + 's>;

/// Whether a collapsible group is open, and what a press on its label asks.
type Fold<A> = (Shown, Box<dyn FnOnce(&mut A, bool)>);

/// A builder of what a part holds.
type Body<'s, 'f, A> = Box<dyn for<'x> FnOnce(&mut Builder<'x, 'f, A>) + 's>;

/// The nodes a sidebar's controls name inside their item or group.
#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Action,
    Badge,
    Label,
    LabelText,
    Content,
}

/// A list's node: a menu or a sub-menu.
#[track_caller]
pub(super) fn list<'f, A: 'static, K: Key>(
    b: &mut Builder<'_, 'f, A>,
    key: K,
    part: Part,
    body: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let keys: Vec<SheetKey> = collapse_key(b).into_iter().collect();
    let classes = b.part(part, &keys, tw().sense_hover());
    b.div_with_key(key, classes, body).role(Role::List);
}

/// An item's node: a menu's or a sub-menu's. Its badge and action follow
/// its hover, as shadcn's `group/menu-item` and `peer/menu-button` do.
#[track_caller]
pub(super) fn item<'f, A: 'static, K: Key>(
    b: &mut Builder<'_, 'f, A>,
    key: K,
    part: Part,
    body: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let own = tw().sense_hover().group();
    // Collapsed to icons, a button sits against the sidebar's outer edge,
    // as a left one does in shadcn's: mirrored on the right, where shadcn's
    // sits off the column's center by its border or its ring's overhang.
    let own = match collapsed_to(b) {
        Some(Side::Left) => own.flex(),
        Some(Side::Right) => own.flex().justify_end(),
        None => own,
    };
    let classes = b.part(part, &[], own);
    b.div_with_key(key, classes, body).role(Role::ListItem);
}

/// The shape of a [menu skeleton](super::Ext::sidebar_menu_skeleton).
// Exhaustive: shadcn's `showIcon` is on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skeleton {
    /// A bar of text.
    Text,
    /// An icon's square before the bar of text: shadcn's `showIcon`.
    IconAndText,
}

#[track_caller]
pub(super) fn skeleton<A: 'static, K: Key>(b: &mut Builder<'_, '_, A>, key: K, skeleton: Skeleton) {
    let share = 50 + (b.slot(&key).id.value() % 40) as u32;
    let classes = b.part(Part::MenuSkeleton, &[], tw().w_full());
    b.div_with_key(key, classes, |b| {
        if skeleton == Skeleton::IconAndText {
            let icon = b.part(Part::MenuSkeletonIcon, &[], tw());
            b.div(icon, |_| {});
        }
        let text = b.part(
            Part::MenuSkeletonText,
            &[],
            tw().flex_1().max_w_frac(share as f32, 100.0),
        );
        b.div(text, |_| {});
    });
}

/// The pressable node `node` of a sidebar control, which runs `act` when it
/// is clicked or activated with Space or Enter.
fn pressed<'f, A: 'static>(
    node: NodeHandle<'_, 'f, A>,
    (tooltip, autofocus): (Tip, Autofocus),
    on_response: OnResponse<A>,
    act: impl FnOnce(&mut A, &Context) + 'static,
) {
    node.open_focus(autofocus.open_focus())
        .draw(move |app, ui| {
            let response = tipped(ui, ui.node_response(), &tooltip);
            autofocus.apply(ui.ctx(), &response);
            if response.clicked() || crate::nav::take_activation(ui, response.id) {
                act(app, ui.ctx());
            }
            on_response.run(app, &response);
        });
}

/// The tooltip a menu button shows: a refusal's reason, and while its
/// sidebar at `icons` is collapsed to its icons, its tooltip, or else its
/// `label`, on the side away from the sidebar's edge. shadcn shows a menu
/// button's tooltip only then.
fn shown_tip(tooltip: Tip, refused: Refused, icons: Option<Side>, label: &str) -> Tip {
    match (refused, icons) {
        (Refused::Yes, _) => tooltip,
        (Refused::No, None) => None,
        (Refused::No, Some(side)) => {
            let away = match side {
                Side::Left => crate::overlay::Side::Right,
                Side::Right => crate::overlay::Side::Left,
            };
            let tooltip = tooltip.unwrap_or_else(|| Tooltip::undescribed(label.to_owned()));
            Some(tooltip.on(away))
        }
    }
}

/// A [menu button](MenuButton)'s height: shadcn's `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ButtonSize {
    /// `h-8`, `text-sm`.
    #[default]
    Default,
    /// `h-7`, `text-xs`.
    Small,
    /// `h-12`, `text-sm`: room for two lines, such as a name and an email.
    Large,
}

impl ButtonSize {
    fn key(self) -> SheetKey {
        SheetKey::Size(SheetSize(match self {
            Self::Default => "default",
            Self::Small => "sm",
            Self::Large => "lg",
        }))
    }
}

/// A [sub-menu link](SubButton)'s text size: shadcn's `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SubButtonSize {
    /// `text-sm`.
    #[default]
    Medium,
    /// `text-xs`.
    Small,
}

impl SubButtonSize {
    fn key(self) -> SheetKey {
        SheetKey::Size(SheetSize(match self {
            Self::Medium => "md",
            Self::Small => "sm",
        }))
    }
}

/// What an [`Action`] does when pressed.
enum Does<'s, 'f, A> {
    Run(Act<A>),
    Open(Items<'s, 'f, A>),
}

/// Whether an action shows while its item is not hovered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reveal {
    Always,
    OnHover,
}

/// A button at the end of a menu item, showing `icon`: shadcn's
/// `SidebarMenuAction`. Give it to [`MenuButton::action`].
pub struct Action<'s, 'f, A> {
    icon: Icon,
    name: String,
    reveal: Reveal,
    does: Does<'s, 'f, A>,
}

impl<'s, 'f, A: 'static> Action<'s, 'f, A> {
    /// An action named `name` for assistive technology, which runs `act`
    /// when pressed.
    pub fn new(icon: Icon, name: impl Into<String>, act: impl FnOnce(&mut A) + 'static) -> Self {
        Self {
            icon,
            name: name.into(),
            reveal: Reveal::Always,
            does: Does::Run(Box::new(move |app, _| act(app))),
        }
    }

    /// An action named `name` that opens a dropdown menu, which `items`
    /// fills, as shadcn's demos put a `DropdownMenu` behind one.
    pub fn menu(
        icon: Icon,
        name: impl Into<String>,
        items: impl for<'m> FnOnce(&mut crate::owned::menu::Menu<'m, 'f, A>) + 's,
    ) -> Self {
        Self {
            icon,
            name: name.into(),
            reveal: Reveal::Always,
            does: Does::Open(Box::new(items)),
        }
    }

    /// Shows the action only while its item is hovered, holds the focus,
    /// or the action's menu is open: shadcn's `showOnHover`. Where input is
    /// by touch, which hovers nothing, the action is always shown.
    pub fn show_on_hover(mut self) -> Self {
        self.reveal = Reveal::OnHover;
        self
    }
}

/// A menu item's button being declared. Start one with
/// [`sidebar_menu_button`](super::Ext::sidebar_menu_button) and finish it
/// with [`on_click`](Self::on_click).
///
/// Assistive technology sees a `Role::Button`, or a `Role::Link` once it
/// has a [`link`](Self::link); an active one is announced as current. Its
/// label is cut short with an ellipsis where the sidebar is too narrow. Its
/// [badge](Self::badge) and [action](Self::action) are built after it in
/// its item, and take its size and its mark.
///
/// Its tooltip shows only while its sidebar is collapsed to its icons, as
/// shadcn's does, on the side away from the sidebar's edge; a button given
/// none shows its label then. A
/// [refusal](crate::owned::options::Interactive::refused)'s reason shows
/// whenever it is pointed at.
///
/// ```html
/// <button data-slot="sidebar-menu-button" data-size="default" data-active="true" class="peer/menu-button flex w-full items-center gap-2 overflow-hidden rounded-md p-2 text-left text-sm h-8 hover:bg-sidebar-accent data-active:bg-sidebar-accent data-active:font-medium">…</button>
/// ```
#[must_use = "a menu button is not added until you call `.on_click(..)`"]
pub struct MenuButton<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    label: String,
    icon: Option<Icon>,
    size: ButtonSize,
    outline: bool,
    active: bool,
    url: Option<String>,
    badge: Option<String>,
    action: Option<Action<'s, 'f, A>>,
    content: Option<Body<'s, 'f, A>>,
    opts: Options,
    on_response: OnResponse<A>,
}

impl<A, K> crate::owned::options::sealed::HasOptions for MenuButton<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for MenuButton<'_, '_, '_, A, K> {}

impl<A, K> Interactive for MenuButton<'_, '_, '_, A, K> {}

impl<A, K> crate::owned::options::sealed::HasResponses for MenuButton<'_, '_, '_, A, K> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key> MenuButton<'s, 'b, 'f, A, K> {
    pub(super) fn new(b: &'s mut Builder<'b, 'f, A>, key: K, label: String) -> Self {
        Self {
            b,
            key,
            label,
            icon: None,
            size: ButtonSize::default(),
            outline: false,
            active: false,
            url: None,
            badge: None,
            action: None,
            content: None,
            opts: Options::new(),
            on_response: OnResponse::default(),
        }
    }

    /// Draws `icon` before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The button's height. [`ButtonSize::Default`] unless set.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Draws the button with a 1 pt outline on the page's background:
    /// shadcn's `outline` variant.
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Whether the button is the one for what is on screen: drawn filled and
    /// medium, and announced as current. shadcn's `isActive`.
    pub fn is_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Makes the button a link to `url`, as shadcn's demos render one as an
    /// `<a href>`: assistive technology sees a `Role::Link` to it. Following
    /// it is still [`on_click`](Self::on_click)'s.
    pub fn link(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Shows `count` at the end of the item: shadcn's `SidebarMenuBadge`.
    pub fn badge(mut self, count: impl Into<String>) -> Self {
        self.badge = Some(count.into());
        self
    }

    /// A button at the end of the item, which the button leaves room for:
    /// shadcn's `SidebarMenuAction`.
    pub fn action(mut self, action: Action<'s, 'f, A>) -> Self {
        self.action = Some(action);
        self
    }

    /// Builds `body` in the button in place of its icon and label, such as
    /// a logo beside two lines of text; the label still names the button.
    pub fn content(mut self, body: impl for<'x> FnOnce(&mut Builder<'x, 'f, A>) + 's) -> Self {
        self.content = Some(Box::new(body));
        self
    }

    /// Adds the button, which runs `act` when it is clicked or activated
    /// with Space or Enter, and its badge and action.
    #[track_caller]
    pub fn on_click(self, act: impl FnOnce(&mut A) + 'static) {
        self.on_click_with(move |app, _| act(app));
    }

    /// [`on_click`](Self::on_click), with `act` given the egui context too,
    /// for an effect the context performs.
    #[track_caller]
    pub fn on_click_with(self, act: impl FnOnce(&mut A, &Context) + 'static) {
        let Self {
            b,
            key,
            label,
            icon,
            size,
            outline,
            active,
            url,
            badge,
            action,
            content,
            opts,
            on_response,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            refused,
            autofocus,
        } = opts.resolve(b, slot.id);
        let variant = SheetVariant(if outline { "outline" } else { "default" });
        let mut keys = vec![SheetKey::Variant(variant), size.key()];
        if active {
            keys.push(SheetKey::Aria(crate::Aria::Selected));
        }
        if action.is_some() {
            keys.push(SheetKey::Attr("action", "true"));
        }
        if enablement == Enablement::Disabled {
            keys.push(SheetKey::Aria(crate::Aria::Disabled));
        }
        let collapsed = collapse_key(b);
        keys.extend(collapsed);
        let tooltip = shown_tip(tooltip, refused, collapsed_to(b), &label);
        let own = enablement.apply(tw().sense_click());
        // shadcn's large button drops its padding collapsed to icons, which
        // fits a logo but sets an icon off the others' center: only a
        // button with its own content drops it here.
        let own = match (collapsed, &content, size) {
            (Some(_), None, ButtonSize::Large) => own.shrink_0().p(2.0),
            (Some(_), _, _) => own.shrink_0(),
            (None, _, _) => own,
        };
        let classes = b.part(Part::MenuButton, &keys, own.merge(caller));
        let node = b.div_in(&slot, classes, |b| match content {
            Some(content) => content(b),
            None => {
                if let Some(icon) = icon {
                    b.icon(tw(), icon);
                }
                // shadcn's label shrinks to nothing beside the icon; a
                // truncated text here would still draw its ellipsis.
                let text = tw().truncate().min_w_0();
                let text = if collapsed.is_some() {
                    text.hidden()
                } else {
                    text
                };
                b.text(text, label.clone());
            }
        });
        let is_link = url.is_some();
        let node = match url {
            Some(url) => node.link(url),
            None => node.role(Role::Button),
        }
        .named(name.unwrap_or(label));
        let node = match (active, is_link) {
            (false, _) => node,
            (true, true) => node.current(Current::Page),
            (true, false) => node.current(Current::Item),
        };
        pressed(node, (tooltip, autofocus), on_response, act);
        let peer = [
            Some(size.key()),
            active.then_some(SheetKey::Aria(crate::Aria::Selected)),
            collapsed,
        ];
        if let Some(count) = badge {
            let keys: Vec<SheetKey> = peer.iter().flatten().copied().collect();
            let classes = b.part(Part::MenuBadge, &keys, tw());
            b.div_with_key(Node::Badge, classes, |b| b.text(tw(), count));
        }
        if let Some(action) = action {
            add_action(b, slot.id, &peer, action);
        }
    }
}

/// Builds `action` after the button `button`, in its item, with the
/// button's `peer` keys.
#[track_caller]
fn add_action<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    button: Id,
    peer: &[Option<SheetKey>],
    action: Action<'_, 'f, A>,
) {
    let Action {
        icon,
        name,
        reveal,
        does,
    } = action;
    let slot = b.slot(&Node::Action);
    let shell = b.shell();
    let focused = shell.focus_within(button) || shell.focus_within(slot.id);
    // No pointer hovers a touch screen: there the action is always shown,
    // as Tailwind's `hover:` is only where a pointer hovers.
    let touch = crate::overlay_input::touch_was_last(b.ctx())
        || b.ctx().input(|input| input.has_touch_screen());
    let mut keys: Vec<SheetKey> = peer.iter().flatten().copied().collect();
    if reveal == Reveal::OnHover && !focused && !touch {
        keys.push(SheetKey::Attr("show-on-hover", "true"));
    }
    match does {
        Does::Run(act) => {
            let classes = b.part(Part::MenuAction, &keys, tw().sense_click());
            let node = b
                .div_in(&slot, classes, |b| b.icon(tw(), icon))
                .role(Role::Button)
                .named(name);
            pressed(node, (None, Autofocus::Never), OnResponse::default(), act);
        }
        Does::Open(items) => {
            let open = b.menu_open(Node::Action);
            if open {
                keys.push(SheetKey::Aria(crate::Aria::Expanded));
            }
            let part: crate::owned::button::PartOf<'_, 'f, A> = Box::new(move |b, said, own| {
                let keys: Vec<SheetKey> = keys.iter().chain(said).copied().collect();
                // A dropdown's trigger is `relative`, as a button is,
                // and a call site's classes win over the sheet's: the
                // action keeps the sheet's `absolute`.
                b.part(Part::MenuAction, &keys, own.merge(tw().absolute()))
            });
            b.dropdown_menu(Node::Action, crate::owned::button::Face::icon(icon, name))
                .drawn_as(part)
                .items(items);
        }
    }
}

/// A group's title, unset: [`GroupChain::label`] sets it.
pub struct Unlabeled;

/// A group's title, set, and whether it folds the group.
pub struct Labeled<A> {
    text: String,
    fold: Option<Fold<A>>,
}

/// A button in a group's top corner.
struct GroupAction<A> {
    icon: Icon,
    name: String,
    act: Act<A>,
}

/// A sidebar group being declared. Start one with
/// [`sidebar_group`](super::Ext::sidebar_group) and finish it with
/// [`add`](Self::add).
///
/// Assistive technology sees a `Role::Group`, named by
/// [`named`](crate::owned::options::Configure::named) or else by its label.
/// A [collapsible](Self::collapsible) group's label is a button that opens
/// and closes it, with a chevron that turns as it does.
///
/// ```html
/// <div data-slot="sidebar-group" class="relative flex w-full min-w-0 flex-col p-2">
///   <div data-slot="sidebar-group-label" class="flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-medium text-sidebar-foreground/70">Platform</div>
///   <div data-slot="sidebar-group-content" class="w-full text-sm">…</div>
/// </div>
/// ```
#[must_use = "a sidebar group is not added until you call `.add()`"]
pub struct GroupChain<'s, 'b, 'f, A, K, B, L> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    body: B,
    label: L,
    action: Option<GroupAction<A>>,
    opts: Options,
}

impl<A, K, B, L> crate::owned::options::sealed::HasOptions for GroupChain<'_, '_, '_, A, K, B, L> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K, B, L> crate::owned::options::Configure for GroupChain<'_, '_, '_, A, K, B, L> {}

impl<'s, 'b, 'f, A: 'static, K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)>
    GroupChain<'s, 'b, 'f, A, K, B, Unlabeled>
{
    pub(super) fn new(b: &'s mut Builder<'b, 'f, A>, key: K, body: B) -> Self {
        Self {
            b,
            key,
            body,
            label: Unlabeled,
            action: None,
            opts: Options::new(),
        }
    }

    /// The group's title, above what it holds: shadcn's
    /// `SidebarGroupLabel`.
    pub fn label(self, text: impl Into<String>) -> GroupChain<'s, 'b, 'f, A, K, B, Labeled<A>> {
        let Self {
            b,
            key,
            body,
            action,
            opts,
            ..
        } = self;
        GroupChain {
            b,
            key,
            body,
            label: Labeled {
                text: text.into(),
                fold: None,
            },
            action,
            opts,
        }
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)>
    GroupChain<'s, 'b, 'f, A, K, B, Labeled<A>>
{
    /// Folds the group under its label, which becomes a button: open as
    /// `shown` says, and `on_change` is given the state a press asks for.
    /// shadcn's group in a `Collapsible`, its label the trigger.
    pub fn collapsible(
        mut self,
        shown: Shown,
        on_change: impl FnOnce(&mut A, bool) + 'static,
    ) -> Self {
        self.label.fold = Some((shown, Box::new(on_change)));
        self
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key, B: FnOnce(&mut Builder<'_, 'f, A>), L: Title<A>>
    GroupChain<'s, 'b, 'f, A, K, B, L>
{
    /// A button in the group's top corner, showing `icon`, named `name` for
    /// assistive technology, which runs `act` when pressed: shadcn's
    /// `SidebarGroupAction`.
    pub fn action(
        mut self,
        icon: Icon,
        name: impl Into<String>,
        act: impl FnOnce(&mut A) + 'static,
    ) -> Self {
        self.action = Some(GroupAction {
            icon,
            name: name.into(),
            act: Box::new(move |app, _| act(app)),
        });
        self
    }

    /// Adds the group.
    #[track_caller]
    pub fn add(self) {
        let Self {
            b,
            key,
            body,
            label,
            action,
            opts,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, slot.id);
        let classes = b.part(Part::Group, &[], tw().sense_hover().merge(classes));
        let mut named_by = None;
        let mut folded_name = None;
        let node = b.div_in(&slot, classes, |b| {
            let content = |b: &mut Builder<'_, 'f, A>| {
                let classes = b.part(Part::GroupContent, &[], tw());
                b.div(classes, body);
            };
            match label.title() {
                None => content(b),
                Some((text, None)) => {
                    let keys: Vec<SheetKey> = collapse_key(b).into_iter().collect();
                    let classes = b.part(Part::GroupLabel, &keys, tw().focusable_none());
                    b.div_with_key(Node::Label, classes, |b| {
                        named_by = Some(b.keyed_text(Node::LabelText, tw(), text).id());
                    });
                    content(b);
                }
                Some((text, Some(fold))) => {
                    folded_name = Some(text.clone());
                    folding(b, text, fold, content);
                }
            }
            if let Some(GroupAction { icon, name, act }) = action {
                let slot = b.slot(&Node::Action);
                let keys: Vec<SheetKey> = collapse_key(b).into_iter().collect();
                let classes = b.part(Part::GroupAction, &keys, tw().sense_click());
                let node = b
                    .div_in(&slot, classes, |b| b.icon(tw(), icon))
                    .role(Role::Button)
                    .named(name);
                pressed(node, (None, Autofocus::Never), OnResponse::default(), act);
            }
        });
        node.role(Role::Group)
            .tip_whole(tooltip)
            .named_else_by(name.or(folded_name), named_by.map(NamedBy::Text));
    }
}

/// A group's label as the group needs it.
pub trait Title<A> {
    /// The text, and the fold if the label opens and closes the group.
    #[doc(hidden)]
    fn title(self) -> Option<(String, Option<Fold<A>>)>;
}

impl<A> Title<A> for Unlabeled {
    fn title(self) -> Option<(String, Option<Fold<A>>)> {
        None
    }
}

impl<A> Title<A> for Labeled<A> {
    fn title(self) -> Option<(String, Option<Fold<A>>)> {
        Some((self.text, self.fold))
    }
}

/// A collapsible group's label, a button with a turning chevron, and the
/// region `content` builds under it.
fn folding<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    text: String,
    (shown, on_change): Fold<A>,
    content: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let open = shown.is_open();
    let region = b.id_of(Node::Content);
    let slot = b.internal_slot(&Node::Content);
    CollapsibleChain::new(b.reborrow(), slot, shown).children_with_header(
        |b, progress| {
            let slot = b.slot(&Node::Label);
            let keys: Vec<SheetKey> = crate::owned::expanded_key(open)
                .into_iter()
                .chain(collapse_key(b))
                .collect();
            let classes = b.part(Part::GroupLabel, &keys, tw().sense_click());
            let chevron = TurningIcon::new(Icon::new(icons::CHEVRON_DOWN), Angle::degrees(180.0))
                .at(progress);
            let node = b
                .div_in(&slot, classes, |b| {
                    b.text(tw(), text.clone());
                    b.icon(tw().ml_auto(), chevron);
                })
                .role(Role::Button)
                .named(text)
                .expanded(open)
                .controls(region);
            pressed(
                node,
                (None, Autofocus::Never),
                OnResponse::default(),
                move |app, _| on_change(app, !open),
            );
        },
        content,
    );
}

/// A sub-menu item's link being declared. Start one with
/// [`sidebar_menu_sub_button`](super::Ext::sidebar_menu_sub_button) and
/// finish it with [`on_click`](Self::on_click).
///
/// Assistive technology sees a `Role::Link`, as shadcn renders an `<a>`; an
/// active one is announced as the current page.
///
/// ```html
/// <a data-slot="sidebar-menu-sub-button" data-size="md" data-active="false" class="flex h-7 min-w-0 -translate-x-px items-center gap-2 overflow-hidden rounded-md px-2 text-sm text-sidebar-foreground">…</a>
/// ```
#[must_use = "a sub-menu link is not added until you call `.on_click(..)`"]
pub struct SubButton<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    label: String,
    icon: Option<Icon>,
    size: SubButtonSize,
    active: bool,
    url: Option<String>,
    opts: Options,
    on_response: OnResponse<A>,
}

impl<A, K> crate::owned::options::sealed::HasOptions for SubButton<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for SubButton<'_, '_, '_, A, K> {}

impl<A, K> Interactive for SubButton<'_, '_, '_, A, K> {}

impl<A, K> crate::owned::options::sealed::HasResponses for SubButton<'_, '_, '_, A, K> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key> SubButton<'s, 'b, 'f, A, K> {
    pub(super) fn new(b: &'s mut Builder<'b, 'f, A>, key: K, label: String) -> Self {
        Self {
            b,
            key,
            label,
            icon: None,
            size: SubButtonSize::default(),
            active: false,
            url: None,
            opts: Options::new(),
            on_response: OnResponse::default(),
        }
    }

    /// Draws `icon` before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The link's text size. [`SubButtonSize::Medium`] unless set.
    pub fn size(mut self, size: SubButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the link is to what is on screen: drawn filled and announced
    /// as the current page. shadcn's `isActive`.
    pub fn is_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The URL the link is to, which assistive technology is told.
    /// Following it is still [`on_click`](Self::on_click)'s.
    pub fn link(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Adds the link, which runs `act` when it is clicked or activated with
    /// Space or Enter.
    #[track_caller]
    pub fn on_click(self, act: impl FnOnce(&mut A) + 'static) {
        self.on_click_with(move |app, _| act(app));
    }

    /// [`on_click`](Self::on_click), with `act` given the egui context too.
    #[track_caller]
    pub fn on_click_with(self, act: impl FnOnce(&mut A, &Context) + 'static) {
        let Self {
            b,
            key,
            label,
            icon,
            size,
            active,
            url,
            opts,
            on_response,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(b, slot.id);
        let mut keys = vec![size.key()];
        if active {
            keys.push(SheetKey::Aria(crate::Aria::Selected));
        }
        if enablement == Enablement::Disabled {
            keys.push(SheetKey::Aria(crate::Aria::Disabled));
        }
        keys.extend(collapse_key(b));
        let own = enablement.apply(tw().sense_click());
        let classes = b.part(Part::MenuSubButton, &keys, own.merge(caller));
        let node = b.div_in(&slot, classes, |b| {
            if let Some(icon) = icon {
                b.icon(tw(), icon);
            }
            b.text(tw().truncate().min_w_0(), label.clone());
        });
        let node = match url {
            Some(url) => node.link(url),
            None => node.role(Role::Link),
        }
        .named(name.unwrap_or(label));
        let node = if active {
            node.current(Current::Page)
        } else {
            node
        };
        pressed(node, (tooltip, autofocus), on_response, act);
    }
}
