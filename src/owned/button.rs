//! The owned button: a node that senses clicks, with a text child.

use std::fmt::Debug;

use egui::{Context, Role};

use super::Mark;
use super::options::{self, Interactive, Resolved};
use super::{Enablement, OnResponse, described};
use crate::Aria;
use crate::actions::Action;
use crate::builder::Slot;
use crate::contract::{Size, Variant};
use crate::sheet::Key;
use crate::sheet::Part as _;
use crate::{Builder, Icon, tw};

/// TODO(prose): a button's anatomy for the [`Sheet`](crate::sheet::Sheet): its box. shadcn styles
/// the icons inside it from the box (`[&_svg]:size-4`), so an icon is not a
/// part of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the button's box.
    Root,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "button.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "button",
        }
    }
}

/// shadcn's button variants, by shadcn's names. A button that names none is
/// [`DEFAULT`](variant::DEFAULT).
pub mod variant {
    use crate::contract::Variant;

    /// `default`: filled with the primary colour.
    pub const DEFAULT: Variant = Variant::DEFAULT;
    /// `secondary`: filled with the secondary colour.
    pub const SECONDARY: Variant = Variant("secondary");
    /// `outline`: bordered, on the background.
    pub const OUTLINE: Variant = Variant("outline");
    /// `ghost`: no fill until the pointer is over it.
    pub const GHOST: Variant = Variant("ghost");
    /// `destructive`: in the destructive colour.
    pub const DESTRUCTIVE: Variant = Variant("destructive");
    /// `link`: primary-coloured text, underlined under the pointer.
    pub const LINK: Variant = Variant("link");
}

/// Writes the button's recorded exceptions over its generated look: Nova's
/// `sm` text is `text-[0.8rem]` (`style-nova.css` 182), which keeps
/// `text-sm`'s line height as a ratio of the size.
#[cfg(feature = "style-nova")]
pub(crate) fn write_exceptions(sheet: &mut crate::sheet::Sheet, style: crate::theme::ShadcnStyle) {
    use crate::rule::k;
    use crate::sheet::when;
    use crate::theme::{ShadcnStyle, size};
    sheet.rule_when(Part::Root, when().size(size::SM), |t| {
        if style == ShadcnStyle::Nova {
            let size = k::text.base.size().scale(0.8);
            let line_height = size.mul(k::text.sm.line_height()).div(k::text.sm.size());
            t.text_px(size).leading_px(line_height)
        } else {
            t
        }
    });
}

/// Whether pressing a button shifts it down, as web buttons commonly do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Shifts,
    Stays,
}

/// What a button shows: a label, or only an icon.
///
/// A `&str` or `String` is a label, read by its text. [`Face::icon`] is an
/// icon-only face, which assistive technology reads by the name it takes.
/// [`Face::Empty`] shows nothing, for a button whose content is all
/// [`children`](Chain::children), and is named too. The button's
/// [`named`](crate::owned::options::Configure::named) overrides any of these.
///
/// ```
/// use eggshell_ui::owned::button::Face;
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::Icon;
///
/// fn view(b: &mut Builder<'_, '_, ()>, close: Icon) {
///     b.button("save", "Save").icon(close.clone()).add();
///     b.button("close", Face::icon(close, "Close")).add();
///     b.button("card", Face::Empty("Open the card".into()))
///         .children(|_| {})
///         .add();
/// }
/// ```
///
/// An icon alone has no name, so an icon-only face is made with
/// [`Face::icon`], which takes one; an icon is not a face by itself:
///
/// ```compile_fail
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::Icon;
///
/// fn view(b: &mut Builder<'_, '_, ()>, close: Icon) {
///     b.button("x", close).add();
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Face {
    /// Text, with no icon unless [`icon`](Chain::icon) adds one.
    Label(String),
    /// An icon and no text, and the accessible name: made with
    /// [`Face::icon`].
    Icon(Icon, String),
    /// Nothing: the content is the button's [`children`](Chain::children).
    /// Holds the accessible name.
    Empty(String),
}

impl Face {
    /// An icon and no text, named `name` for assistive technology: the
    /// icon alone has no name.
    pub fn icon(icon: Icon, name: impl Into<String>) -> Self {
        Self::Icon(icon, name.into())
    }

    /// What assistive technology reads, unless the button is
    /// [`named`](crate::owned::options::Configure::named).
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Label(name) | Self::Icon(_, name) | Self::Empty(name) => name,
        }
    }
}

impl From<&str> for Face {
    fn from(label: &str) -> Self {
        Self::Label(label.to_owned())
    }
}

impl From<String> for Face {
    fn from(label: String) -> Self {
        Self::Label(label)
    }
}

/// A button drawn from the [`Look`](crate::Look): one of its variants, with
/// an icon, a label or both. Start one with [`Builder::button`] and finish it
/// with [`on_click`](Self::on_click), or [`add`](Self::add) for a button that
/// does nothing.
///
/// A button without a visible label has nothing for assistive technology to
/// read but its name: an icon-only or empty [`Face`] holds one, and
/// [`named`](crate::owned::options::Configure::named) overrides it. In debug builds, a button whose name
/// is empty is reported as [`Unnamed`](crate::Problem::Unnamed).
///
/// Its shared options come from [`Configure`](crate::owned::options::Configure), [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond), through the [`prelude`](crate::prelude). A
/// [`command`](Self::command)'s button is disabled while its command is,
/// whatever its [`enablement`](crate::owned::options::Interactive::enablement) or
/// [`refused`](crate::owned::options::Interactive::refused) say.
///
/// TODO(prose)
///
/// ```
/// use eggshell_ui::prelude::*;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.dropdown_menu("crumbs", "···").named("The levels between").items(|_| {});
///     b.button("role", "Viewer").named("Role").add();
/// }
/// ```
#[must_use = "a button is not added until you call `.on_click(..)` or `.add()`"]
pub struct Chain<'a, 'f, A> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    label: String,
    name: String,
    toggle: Option<Mark>,
    role: Role,
    opts: Options,
    on_response: OnResponse<A>,
    children: Option<Children<'a, 'f, A>>,
    action: Option<Action>,
    closes: Closes,
    /// The key of an open popup's trigger, while its popup is open.
    expanded: Option<Key>,
    drawn_as: Option<PartOf<'a, 'f, A>>,
    /// The group assistive technology puts the button in, which no layout
    /// node draws: a toggle group's.
    group: Option<crate::members::VirtualGroup>,
}

/// The classes of another widget's sheet part that a button's box is drawn
/// as, for the ARIA keys it says and its own classes.
pub(crate) type PartOf<'a, 'f, A> =
    Box<dyn FnOnce(&mut Builder<'_, 'f, A>, &[Key], crate::Tw) -> crate::Tw + 'a>;

/// [`PartOf`] for `part`.
#[cfg(feature = "menubar")]
pub(crate) fn part_of<'a, 'f, A: 'static, P: crate::sheet::Part>(part: P) -> PartOf<'a, 'f, A> {
    Box::new(move |b, keys, own| b.part(part, keys, own))
}

/// What pressing a button does to the overlay it is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Closes {
    Nothing,
    Overlay,
}

type Children<'a, 'f, A> = Box<dyn for<'s> FnOnce(&mut Builder<'s, 'f, A>) + 'a>;

/// The settings of a button or toggle that do not depend on its key or its
/// face, as a plain value that can be built once and applied to many buttons
/// with [`with_options`](Chain::with_options).
///
/// A setting that was never set leaves the button's own (or the look's) in
/// place. When two sets of options meet in [`merge`](Self::merge), a setting
/// the second one has set wins, and classes merge as [`Tw::merge`](crate::Tw::merge) does.
///
/// It has the options of [`Configure`](crate::owned::options::Configure) and [`Interactive`] as a chain does.
///
/// ```
/// use eggshell_ui::owned::button::Options;
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::contract::Size;
///
/// fn verb() -> Options {
///     Options::new().size(Size::DEFAULT).tooltip("Does the thing")
/// }
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.button("save", "Save").with_options(verb()).add();
///     b.button("send", "Send").with_options(verb()).tooltip("Sends it now").add();
/// }
/// ```
#[derive(Clone)]
pub struct Options {
    common: options::Options,
    icon: Option<Icon>,
    variant: Option<Variant>,
    size: Option<Size>,
    press: Option<Press>,
}

impl Default for Options {
    fn default() -> Self {
        Self::new()
    }
}

impl Options {
    /// Options that set nothing.
    pub fn new() -> Self {
        Self {
            common: options::Options::new(),
            icon: None,
            variant: None,
            size: None,
            press: None,
        }
    }

    /// `self` with every setting `other` has set taking `other`'s value, and
    /// the classes of both merged, `other`'s winning ([`Tw::merge`](crate::Tw::merge)).
    pub fn merge(self, other: Self) -> Self {
        Self {
            common: self.common.merge(other.common),
            icon: other.icon.or(self.icon),
            variant: other.variant.or(self.variant),
            size: other.size.or(self.size),
            press: other.press.or(self.press),
        }
    }

    /// Puts `icon` before the label, tinted by the button's text colour in
    /// each state and sized by the look's glyph size for the button's size.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Draws the button as the look's variant `variant`. A toggle takes the
    /// variant's off and on looks from its own part's rules.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Draws the button at the look's size `size`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Marks a button that opens a popup, which stays put when pressed.
    pub fn opens_popup(mut self) -> Self {
        self.press = Some(Press::Stays);
        self
    }

    /// Disabled while the options refuse the button.
    pub(super) fn refusal(&self) -> Enablement {
        self.common.refusal()
    }

    /// The enablement the options set, enabled unless they set one.
    pub(super) fn own_enablement(&self) -> Enablement {
        self.common.own_enablement()
    }

    /// The name assistive technology reads for a button showing `face`.
    pub(crate) fn name_or<'s>(&'s self, face: &'s Face) -> &'s str {
        self.common.name().unwrap_or_else(|| face.name())
    }
}

impl crate::owned::options::sealed::HasOptions for Options {
    fn options(&mut self) -> &mut options::Options {
        &mut self.common
    }
}

impl crate::owned::options::Configure for Options {}

impl Interactive for Options {}

impl<'a, 'f, A: 'static> Chain<'a, 'f, A> {
    pub(super) fn new<K: crate::Key>(b: Builder<'a, 'f, A>, key: K, face: Face) -> Self {
        let name = face.name().to_owned();
        let (label, icon) = match face {
            Face::Label(label) => (label, None),
            Face::Icon(icon, _) => (String::new(), Some(icon)),
            Face::Empty(_) => (String::new(), None),
        };
        Self {
            slot: b.slot(&key),
            b,
            label,
            name,
            toggle: None,
            role: Role::Button,
            opts: Options {
                icon,
                ..Options::new()
            },
            on_response: OnResponse::default(),
            children: None,
            action: None,
            closes: Closes::Nothing,
            expanded: None,
            drawn_as: None,
            group: None,
        }
    }

    /// Puts the button in `group` for assistive technology, a group that
    /// no layout node draws: a toggle group's members, wherever they sit.
    /// The button is an option of the group, read with its name first when
    /// it has one.
    pub(super) fn in_virtual_group(mut self, group: crate::members::VirtualGroup) -> Self {
        self.group = Some(group);
        self
    }

    /// Draws the box as another widget's part, which takes no variant or
    /// size: a menu bar's trigger.
    pub(super) fn drawn_as(mut self, part: PartOf<'a, 'f, A>) -> Self {
        self.drawn_as = Some(part);
        self
    }

    /// Says whether the popup the button opens is open, for the sheet's
    /// `aria-expanded:` rules and its containers' `has-aria-expanded`.
    pub(super) fn expanded(mut self, open: bool) -> Self {
        self.expanded = super::expanded_key(open);
        self
    }

    /// Makes the button a toggle that shows `mark`.
    pub(super) fn marked(mut self, mark: Mark) -> Self {
        self.toggle = Some(mark);
        self
    }

    /// Asks for focus as `autofocus` says.
    #[cfg(feature = "dialog")]
    pub(crate) fn autofocus(mut self, autofocus: crate::focus::Autofocus) -> Self {
        self.opts.common.set_autofocus(autofocus);
        self
    }

    /// Reports the button to assistive technology as `role`.
    pub(super) fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// Makes this the button Return presses: the default of the nearest
    /// overlay root around the focus, or of the window when it is not in an
    /// overlay. Return does nothing to a button that is disabled, and is left
    /// to a focused multi-line text field or button. If a root has several
    /// default buttons, the first declared is the one.
    pub fn default_action(mut self) -> Self {
        self.action = Some(Action::Default);
        self
    }

    /// Makes this the button Esc presses: the cancel button of the topmost
    /// overlay that takes Esc, or of the window when no overlay does. The
    /// button's handler runs in place of the overlay's
    /// [`on_dismiss`](crate::overlay::OverlayChain::on_dismiss) (a press on a
    /// modal's scrim still calls that). Esc does nothing to an overlay whose
    /// cancel button is disabled. If a root has several cancel buttons, the
    /// first declared is the one.
    pub fn cancel_action(mut self) -> Self {
        self.action = Some(Action::Cancel);
        self
    }

    /// Makes pressing the button dismiss the overlay it is in, after its own
    /// handler has run: the overlay's
    /// [`on_dismiss`](crate::overlay::OverlayChain::on_dismiss) is called, as
    /// for a press outside or Esc, so the code that closes the overlay is
    /// written once. The overlay is dismissed whatever its
    /// [`DismissOn`](crate::overlay::DismissOn) says. A dialog's close
    /// button, or a cancel button with no handler of its own:
    ///
    /// ```
    /// use eggshell_ui::overlay::{Modal, Shown};
    /// use eggshell_ui::{Builder, tw};
    ///
    /// struct App { open: Shown }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     b.overlay("dialog")
    ///         .modal(Modal::Center)
    ///         .shown(app.open)
    ///         .on_dismiss(|app: &mut App| app.open = Shown::Closed)
    ///         .children(|s| {
    ///             s.div(tw().p(6.0), |s| {
    ///                 s.button("cancel", "Cancel").cancel_action().dismisses().add();
    ///             });
    ///         });
    /// }
    /// ```
    ///
    /// Outside an overlay it does nothing more than its handler.
    pub fn dismisses(mut self) -> Self {
        self.closes = Closes::Overlay;
        self
    }

    /// Applies shared `options`: what they set overrides what the chain has
    /// so far, and what is set after them overrides them.
    pub fn with_options(mut self, options: Options) -> Self {
        self.opts = self.opts.merge(options);
        self
    }

    /// Puts `icon` before the label, tinted by the button's text colour in
    /// each state and sized by the look's glyph size for the button's size.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.opts = self.opts.icon(icon);
        self
    }

    /// Draws the button as the look's variant `variant`. A toggle takes the
    /// variant's off and on looks from its own part's rules.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.opts = self.opts.variant(variant);
        self
    }

    /// Draws the button at the look's size `size`.
    pub fn size(mut self, size: Size) -> Self {
        self.opts = self.opts.size(size);
        self
    }

    /// Marks a button that opens a popup, which stays put when pressed.
    pub fn opens_popup(mut self) -> Self {
        self.opts = self.opts.opens_popup();
        self
    }

    /// Builds `body`'s nodes inside the button, after its icon and label, as
    /// React's `children` do. The button is `relative`, so an absolute child
    /// is placed against its border box; a flow child follows the face in the
    /// button's row. Children move with the press, are clipped wherever the
    /// button is (the button itself does not clip them, as in CSS), fade with
    /// it when disabled and take no clicks. Their keys are scoped
    /// under the button's key. Colours that depend on the button's state are
    /// the closure's to choose.
    ///
    /// `body` may borrow application data and locals, and runs when the
    /// button is added.
    ///
    /// ```
    /// use eggshell_ui::owned::button::Face;
    /// use eggshell_ui::{Builder, Icon, tw};
    ///
    /// struct App { active: bool }
    ///
    /// fn tool(b: &mut Builder<'_, '_, App>, app: &App, icon: Icon) {
    ///     let active = app.active;
    ///     b.button("tool", Face::icon(icon, "Tool"))
    ///         .children(|s| {
    ///             if active {
    ///                 s.div(
    ///                     tw().absolute().inset_x(0.0).mx_auto().bottom(1.0)
    ///                         .w_px(12.0).h_px(2.0).rounded_full().bg(egui::Color32::BLUE),
    ///                     |_| {},
    ///                 );
    ///             }
    ///         })
    ///         .add();
    /// }
    /// ```
    pub fn children(mut self, body: impl for<'s> FnOnce(&mut Builder<'s, 'f, A>) + 'a) -> Self {
        self.children = Some(Box::new(body));
        self
    }

    /// Adds the button as the command `id` names in the
    /// [`Commands`](crate::Commands) declared on the builder: it is disabled
    /// while the command is, and clicking it runs the command, as a menu item
    /// for it does (see [`Menu::command`](crate::owned::menu::Menu::command)). The
    /// label is the button's own. Pressing it leaves the
    /// [focus origin](crate::Shell::focus_origin) as it was, so it acts on
    /// the text field or node that had focus.
    ///
    /// If no live table declares `id`, the button is added disabled and is
    /// reported as [`UnknownCommand`](crate::Problem::UnknownCommand).
    #[track_caller]
    pub fn command<K: crate::Key>(mut self, id: K) {
        let Some(bound) = self.b.command(&id) else {
            crate::report::report(
                self.b.ctx(),
                crate::Problem::UnknownCommand,
                Some(self.slot.id),
                || {
                    format!(
                        "button {} for {id:?}: no live command table declares it; it is disabled",
                        self.slot.readable()
                    )
                },
            );
            self.opts.common.set_enablement(Enablement::Disabled);
            self.add();
            return;
        };
        if bound.enablement == Enablement::Disabled {
            self.opts.common.set_enablement(Enablement::Disabled);
        }
        let (id, command, shell) = (bound.id, bound.command, self.b.shell());
        let own = std::mem::take(&mut self.on_response);
        let keeper = shell.clone();
        self.on_response.set(move |app, response| {
            crate::origin::keep_on_press(keeper.ctx(), &keeper.kept, response);
            own.run(app, response);
        });
        self.on_click(move |app| command.activate(id, app, &shell));
    }

    /// Adds a button that does nothing when it is clicked: a placeholder, or
    /// one that is disabled.
    #[track_caller]
    pub fn add(self) {
        self.on_click(|_| {});
    }

    /// Adds the button. `on_click` runs when it is clicked or activated with
    /// Space or Enter.
    #[track_caller]
    pub fn on_click(self, on_click: impl FnOnce(&mut A) + 'static) {
        self.on_click_with(move |app, _| on_click(app));
    }

    /// Adds the button. `on_click` gets the application and the egui context,
    /// for an effect the context performs, such as copying text.
    #[track_caller]
    pub fn on_click_with(self, on_click: impl FnOnce(&mut A, &Context) + 'static) {
        let Self {
            mut b,
            slot,
            label,
            name: face_name,
            toggle,
            role,
            opts:
                Options {
                    common,
                    icon,
                    variant,
                    size,
                    press,
                },
            on_response,
            children,
            action,
            closes,
            expanded,
            drawn_as,
            group,
        } = self;
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            autofocus,
            ..
        } = common.resolve(&mut b, slot.id);
        let name = name.unwrap_or(face_name);
        let size = b.size_of(size);
        let press = press.unwrap_or(Press::Shifts);
        #[cfg(debug_assertions)]
        if name.is_empty() {
            crate::report::report(b.ctx(), crate::Problem::Unnamed, Some(slot.id), || {
                format!(
                    "the button {} has no label and no name: assistive technology cannot read it",
                    slot.readable()
                )
            });
        }
        let disabled = enablement == Enablement::Disabled;
        let (classes, selected, toggled) = match toggle {
            None => {
                let mut said = Vec::new();
                if disabled {
                    said.push(Key::Aria(Aria::Disabled));
                }
                if press == Press::Stays {
                    said.push(Key::Aria(Aria::HasPopup));
                }
                said.extend(expanded);
                if b.within_part() == Some(super::button_group::Part::Root.slot()) {
                    said.push(Key::Attr("within", "button-group"));
                }
                let own = enablement.apply(tw().relative().sense_click());
                let classes = match drawn_as {
                    Some(part) => part(&mut b, &said, own.merge(caller)),
                    None => {
                        let keys: Vec<Key> = [
                            Key::Variant(variant.unwrap_or(Variant::DEFAULT)),
                            Key::Size(size),
                        ]
                        .into_iter()
                        .chain(said)
                        .collect();
                        b.part(Part::Root, &keys, own.merge(caller))
                    }
                };
                (classes, None, false)
            }
            Some(mark) => {
                let mut keys = vec![
                    Key::Variant(variant.unwrap_or(Variant::DEFAULT)),
                    Key::Size(size),
                ];
                if mark == Mark::On {
                    keys.push(Key::Aria(Aria::Pressed));
                }
                if disabled {
                    keys.push(Key::Aria(Aria::Disabled));
                }
                let own = enablement.apply(tw().relative().sense_click());
                let classes = b.part(super::toggle::Part::Root, &keys, own.merge(caller));
                (classes, Some(mark), true)
            }
        };
        let labeled = !label.is_empty();
        let node = b.div_in(&slot, classes, |b| {
            if let Some(icon) = icon {
                let classes = if labeled && !toggled {
                    tw().attr("icon", "inline-start")
                } else {
                    tw()
                };
                b.icon(classes, icon);
            }
            if labeled {
                b.text(tw(), label);
            }
            if let Some(children) = children {
                children(b);
            }
        });
        let node = node.announces(role).open_focus(autofocus.open_focus());
        let node = match action {
            Some(action) => node.action(action),
            None => node,
        };
        let option_of = group.as_ref().map(|group| group.id);
        let node = match group {
            Some(group) => node.in_virtual_group(group),
            None => node,
        };
        node.draw(move |app, ui| {
            let response = described(ui, role, selected, &name, &tooltip);
            if let Some(group) = option_of {
                super::option_of(&response, group);
            }
            autofocus.apply(ui.ctx(), &response);
            if response.clicked() || crate::nav::take_activation(ui, response.id) {
                on_click(app, ui.ctx());
                if closes == Closes::Overlay
                    && let Some(shell) = crate::shell::shell_or_report(ui, "a dismissing button")
                {
                    crate::actions::note_closer(ui.ctx(), &shell.kept, response.id);
                }
            }
            on_response.run(app, &response);
        });
    }
}

impl<A> crate::owned::options::sealed::HasOptions for Chain<'_, '_, A> {
    fn options(&mut self) -> &mut options::Options {
        &mut self.opts.common
    }
}

impl<A> crate::owned::options::Configure for Chain<'_, '_, A> {}

impl<A> Interactive for Chain<'_, '_, A> {}

impl<A> crate::owned::options::sealed::HasResponses for Chain<'_, '_, A> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A button showing `face`: a label, or an [`Icon`](crate::Icon) alone.
    /// Assistive technology sees a `Role::Button`.
    pub fn button<K: crate::Key>(&mut self, key: K, face: impl Into<Face>) -> Chain<'_, 'f, A> {
        Chain::new(self.reborrow(), key, face.into())
    }
}
