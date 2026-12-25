//! TODO(prose): the dialog surface, its header and footer, the sheet and the
//! popover. Each ends a core overlay chain: placement, the scrim, dismissal,
//! focus, motion and the Esc and Return rules stay core's.
//!
//! ```
//! use eggshell_ui::overlay::{Modal, Shown};
//! use eggshell_ui::Builder;
//! use eggshell_ui::prelude::*;
//! use eggshell_ui::owned::dialog::Dialog;
//!
//! struct App { edit: Shown, name: String }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     b.overlay("edit")
//!         .modal(Modal::Center)
//!         .shown(app.edit)
//!         .on_dismiss(|app: &mut App| app.edit = Shown::Closed)
//!         .dialog(
//!             Dialog::new("Edit profile").description("Make changes to your profile here."),
//!             |d| {
//!                 d.body(|s| {
//!                     s.text(eggshell_ui::tw(), "Fields go here");
//!                 });
//!                 d.footer(|f| {
//!                     f.cancel("Cancel", |button| button.add())
//!                         .default("Save changes", |button| {
//!                             button.on_click(|app: &mut App| app.edit = Shown::Closed)
//!                         })
//!                 });
//!             },
//!         );
//! }
//! ```

mod parts;

pub use parts::{AlertDialogPart, Part, PopoverPart, SheetPart};

use crate::contract::{Size, Variant};
use crate::focus::Autofocus;
use crate::key::child_id;
use crate::overlay::{Anchored, DismissOn, Modal, Modally, OverlayChain, Side};
use crate::owned::button::{self, Face};
use crate::owned::options::{Configure, Options, Resolved};
use crate::owned::tipped;
use crate::relation::NamedBy;
use crate::sheet::Key as SheetKey;
use crate::theme::size;
use crate::{Builder, Icon, NodeUi as _, Tw, icons, tw};
use egui::Role;

/// The keys of a dialog's parts, under the overlay's key: tests and
/// [`focus_on_open`](crate::NodeHandle::focus_on_open) name them.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[non_exhaustive]
pub enum Node {
    /// The box: the dialog, the sheet or the popover.
    Box,
    /// The title and the description.
    Header,
    /// The title, which names the dialog.
    Title,
    /// What [`Content::body`] builds.
    Body,
    /// The footer's buttons.
    Footer,
    /// The footer's leading button.
    Leading,
    /// The footer's cancel button.
    Cancel,
    /// The footer's default button.
    Default,
    /// The close button (×).
    Close,
}

/// Whether a dialog has a close button (×).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CloseButton {
    Shown,
    Hidden,
}

/// TODO(prose): what a dialog says of itself: its title, which names the
/// overlay, an optional description, which describes it, and classes merged
/// over the style's box.
///
/// Of the shared options it has only [`Configure`]'s, in scope through the
/// [`prelude`](crate::prelude): [`named`](Configure::named) names the
/// overlay in place of the title, and the classes and the tooltip are the
/// box's.
#[derive(Clone)]
#[must_use]
pub struct Dialog {
    title: String,
    description: Option<String>,
    opts: Options,
    close: CloseButton,
}

impl crate::owned::options::sealed::HasOptions for Dialog {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl crate::owned::options::Configure for Dialog {}

impl Dialog {
    /// A dialog titled `title`, which is also its accessible name.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            opts: Options::new(),
            close: CloseButton::Shown,
        }
    }

    /// The sentence under the title, which is also the overlay's accessible
    /// description.
    pub fn description(self, description: impl Into<String>) -> Self {
        Self {
            description: Some(description.into()),
            ..self
        }
    }

    /// Without the close button (×). An alert dialog never has one.
    pub fn without_close(self) -> Self {
        Self {
            close: CloseButton::Hidden,
            ..self
        }
    }
}

type Body<'c, 'f, A> = Box<dyn for<'s> FnOnce(&mut Builder<'s, 'f, A>) + 'c>;
type Then<'c, 'f, A> = Box<dyn for<'s> FnOnce(button::Chain<'s, 'f, A>) + 'c>;

/// What the dialog holds besides its header: given to the closure of
/// [`Ext::dialog`], and built in a fixed order once it returns.
pub struct Content<'c, 'f, A> {
    body: Option<Body<'c, 'f, A>>,
    footer: Option<Footer<'c, 'f, A>>,
}

impl<'c, 'f, A> Content<'c, 'f, A> {
    /// The dialog's body: an ordinary builder body between the header and
    /// the footer. A second call replaces the first.
    pub fn body(&mut self, body: impl for<'s> FnOnce(&mut Builder<'s, 'f, A>) + 'c) {
        self.body = Some(Box::new(body));
    }

    /// The dialog's footer buttons. A second call replaces the first.
    pub fn footer(&mut self, buttons: impl FnOnce(Footer<'c, 'f, A>) -> Footer<'c, 'f, A>) {
        self.footer = Some(buttons(Footer::empty()));
    }
}

struct Button<'c, 'f, A> {
    face: Face,
    then: Then<'c, 'f, A>,
}

impl<'c, 'f, A> Button<'c, 'f, A> {
    fn new(
        face: impl Into<Face>,
        then: impl for<'s> FnOnce(button::Chain<'s, 'f, A>) + 'c,
    ) -> Option<Self> {
        Some(Self {
            face: face.into(),
            then: Box::new(then),
        })
    }
}

/// TODO(prose): a dialog's footer: a leading button, a cancel button and a
/// default button, each optional. They are built in that order on every
/// platform, the default last, so Tab order follows what is on screen.
///
/// Each closure gets the core button with the style's variant and its action
/// already applied, and adds it (`.add()`, `.on_click(..)`). Setting a slot
/// again replaces it.
#[must_use = "the footer is built from what its closure returns"]
pub struct Footer<'c, 'f, A> {
    leading: Option<Button<'c, 'f, A>>,
    cancel: Option<Button<'c, 'f, A>>,
    default: Option<Button<'c, 'f, A>>,
}

impl<'c, 'f, A> Footer<'c, 'f, A> {
    fn empty() -> Self {
        Self {
            leading: None,
            cancel: None,
            default: None,
        }
    }

    /// The button Esc presses: the look's cancel variant,
    /// [`cancel_action`](button::Chain::cancel_action) and
    /// [`dismisses`](button::Chain::dismisses). One added with no handler of
    /// its own runs the overlay's `on_dismiss`.
    pub fn cancel(
        self,
        face: impl Into<Face>,
        then: impl for<'s> FnOnce(button::Chain<'s, 'f, A>) + 'c,
    ) -> Self {
        Self {
            cancel: Button::new(face, then),
            ..self
        }
    }

    /// The button Return presses: the look's default variant and
    /// [`default_action`](button::Chain::default_action). Always last.
    pub fn default(
        self,
        face: impl Into<Face>,
        then: impl for<'s> FnOnce(button::Chain<'s, 'f, A>) + 'c,
    ) -> Self {
        Self {
            default: Button::new(face, then),
            ..self
        }
    }

    /// A button at the far start, with neither action: "Delete", or "Don't
    /// save".
    pub fn leading(
        self,
        face: impl Into<Face>,
        then: impl for<'s> FnOnce(button::Chain<'s, 'f, A>) + 'c,
    ) -> Self {
        Self {
            leading: Button::new(face, then),
            ..self
        }
    }
}

/// Which kind of dialog is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Dialog,
    Alert,
}

/// The dialog surface, ending a modal overlay chain.
pub trait Ext<'c, 'f, A> {
    /// TODO(prose): builds the overlay as a dialog ([`Modal::Center`]) or a
    /// sheet ([`Modal::Edge`]): the style's box, a header with the title and
    /// description, `content`'s body and footer, and a close button (×)
    /// built last, so that first focus never lands on it. Sets
    /// [`Role::Dialog`], the name and the description.
    fn dialog(self, dialog: Dialog, content: impl FnOnce(&mut Content<'c, 'f, A>));

    /// TODO(prose): a confirmation that must be answered: as
    /// [`dialog`](Self::dialog), with [`Role::AlertDialog`], no close
    /// button, and [`DismissOn::EscOnly`], which overrides an earlier
    /// `dismiss_on`. It opens on its cancel button, as Radix's does, unless
    /// a control is marked `focus_on_open`.
    fn alert_dialog(self, dialog: Dialog, content: impl FnOnce(&mut Content<'c, 'f, A>));
}

impl<'c, 'f, A: 'static, M> Ext<'c, 'f, A> for OverlayChain<'_, 'f, A, Modally, M> {
    fn dialog(self, dialog: Dialog, content: impl FnOnce(&mut Content<'c, 'f, A>)) {
        surface(self.role(Role::Dialog), Kind::Dialog, dialog, content);
    }

    fn alert_dialog(self, dialog: Dialog, content: impl FnOnce(&mut Content<'c, 'f, A>)) {
        let chain = self.role(Role::AlertDialog).dismiss_on(DismissOn::EscOnly);
        surface(chain, Kind::Alert, dialog.without_close(), content);
    }
}

fn surface<'c, 'f, A: 'static, M>(
    chain: OverlayChain<'_, 'f, A, Modally, M>,
    kind: Kind,
    dialog: Dialog,
    content: impl FnOnce(&mut Content<'c, 'f, A>),
) {
    let modal = chain.presentation();
    let chain = match dialog.opts.name() {
        Some(name) => chain.named(name.to_owned()),
        None => {
            let title = title_id(chain.id());
            chain.named_by(NamedBy::Text(title))
        }
    };
    let chain = match &dialog.description {
        Some(description) => chain.description(description.clone()),
        None => chain,
    };
    let mut parts = Content {
        body: None,
        footer: None,
    };
    content(&mut parts);
    chain.children(move |s| {
        let shape = Shape::of(modal, kind);
        let trigger = s.id_of(Node::Box);
        let Resolved {
            classes, tooltip, ..
        } = dialog.opts.clone().resolve(s, trigger);
        let classes = shape.part(s, Slot::Content, tw().relative().merge(classes));
        let slot = s.internal_slot(&Node::Box);
        s.div_in(&slot, classes, |s| {
            s.scope_with(&slot, |s| header(s, shape, &dialog));
            if let Some(body) = parts.body {
                let body_slot = s.internal_slot_in(&slot, &Node::Body);
                s.div_in(&body_slot, shape.body_classes(), body);
            }
            s.scope_with(&slot, |s| {
                if let Some(footer) = parts.footer {
                    buttons(s, shape, footer);
                }
                if dialog.close == CloseButton::Shown {
                    // shadcn's close is the button itself; here a box in the
                    // close's place holds it, as the button says `relative`
                    // over what its caller gives it.
                    let place = shape.part(s, Slot::Close, tw());
                    s.div(place, |s| {
                        s.button(Node::Close, Face::icon(Icon::new(icons::CLOSE), "Close"))
                            .variant(CLOSE)
                            .size(CLOSE_SIZE)
                            .dismisses()
                            .add();
                    });
                }
            });
        })
        .senses_for(&tooltip)
        // A dialog opens with the focus inside it, so its tooltip is the
        // pointer's alone, not its whole box's.
        .draw(move |_, ui| {
            tipped(ui, ui.node_response(), &tooltip);
        });
    });
}

/// The shape of the box: a centred dialog, or a sheet docked to a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Centered(Kind),
    Sheet(Side),
}

/// `AlertDialogCancel`'s button, `variant="outline"` (alert-dialog.tsx:155).
const CANCEL: Variant = button::variant::OUTLINE;
/// `AlertDialogAction`'s button, `variant="default"` (alert-dialog.tsx:137).
const DEFAULT: Variant = button::variant::DEFAULT;
/// The dialog's and the sheet's ×, `variant="ghost"` (dialog.tsx:69, sheet.tsx:73).
const CLOSE: Variant = button::variant::GHOST;
/// The ×'s size, `size="icon-sm"` (dialog.tsx:69, sheet.tsx:73).
const CLOSE_SIZE: Size = size::ICON_SM;

/// Tailwind spacing units, from shadcn's `dialog.tsx` and `sheet.tsx`.
mod units {
    pub(super) const DIALOG_GAP: f32 = 4.0;
    pub(super) const SHEET_PADDING: f32 = 4.0;
}

impl Shape {
    fn of(modal: Modal, kind: Kind) -> Self {
        match modal {
            Modal::Center => Self::Centered(kind),
            Modal::Edge(side) => Self::Sheet(side),
        }
    }

    fn body_classes(self) -> Tw {
        let body = tw().flex().flex_col().gap(units::DIALOG_GAP);
        match self {
            Self::Centered(_) => body,
            Self::Sheet(_) => body.flex_1().min_h_0().px(units::SHEET_PADDING),
        }
    }
}

/// A part of the surface, as each of shadcn's components names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Content,
    Close,
    Header,
    Footer,
    Title,
    Description,
}

impl Shape {
    /// The classes of `slot` as the shadcn component that draws this shape
    /// names it, with `defaults`, the surface's own look, under the sheet,
    /// and `own` over it: a centred dialog is shadcn's dialog, an alert
    /// dialog its alert dialog, and an edge's its sheet, which says its side.
    fn part<A>(self, b: &mut Builder<'_, '_, A>, slot: Slot, own: Tw) -> Tw {
        match self {
            Self::Centered(Kind::Alert) if slot != Slot::Close => {
                let part = match slot {
                    Slot::Header => AlertDialogPart::Header,
                    Slot::Footer => AlertDialogPart::Footer,
                    Slot::Title => AlertDialogPart::Title,
                    Slot::Description => AlertDialogPart::Description,
                    Slot::Content | Slot::Close => AlertDialogPart::Content,
                };
                b.part(part, &[], own)
            }
            Self::Centered(_) => {
                let part = match slot {
                    Slot::Content => Part::Content,
                    Slot::Close => Part::Close,
                    Slot::Header => Part::Header,
                    Slot::Footer => Part::Footer,
                    Slot::Title => Part::Title,
                    Slot::Description => Part::Description,
                };
                b.part(part, &[], own)
            }
            Self::Sheet(side) => {
                let part = match slot {
                    Slot::Content => SheetPart::Content,
                    Slot::Close => SheetPart::Close,
                    Slot::Header => SheetPart::Header,
                    Slot::Footer => SheetPart::Footer,
                    Slot::Title => SheetPart::Title,
                    Slot::Description => SheetPart::Description,
                };
                let side = match side {
                    Side::Top => "top",
                    Side::Bottom => "bottom",
                    Side::Left => "left",
                    Side::Right => "right",
                };
                b.part(part, &[SheetKey::Attr("side", side)], own)
            }
        }
    }
}

/// The id of the title [`header`] builds in the box of the overlay
/// `overlay`.
fn title_id(overlay: egui::Id) -> egui::Id {
    let header = child_id(child_id(overlay, Node::Box), Node::Header);
    child_id(header, Node::Title)
}

fn header<A>(s: &mut Builder<'_, '_, A>, shape: Shape, dialog: &Dialog) {
    let classes = shape.part(s, Slot::Header, tw());
    let title = shape.part(s, Slot::Title, tw());
    let description = shape.part(s, Slot::Description, tw());
    s.div_with_key(Node::Header, classes, |s| {
        s.keyed_text(Node::Title, title, dialog.title.as_str());
        if let Some(text) = &dialog.description {
            s.text(description, text.as_str());
        }
    });
}

fn buttons<'f, A: 'static>(s: &mut Builder<'_, 'f, A>, shape: Shape, footer: Footer<'_, 'f, A>) {
    let Footer {
        leading,
        cancel,
        default,
    } = footer;
    let classes = shape.part(s, Slot::Footer, tw());
    s.div_with_key(Node::Footer, classes, |s| {
        if let Some(Button { face, then }) = leading {
            let push = match shape {
                Shape::Centered(_) => tw().mr_auto(),
                Shape::Sheet(_) => tw(),
            };
            then(s.button(Node::Leading, face).classes(push));
        }
        if let Some(Button { face, then }) = cancel {
            let button = s
                .button(Node::Cancel, face)
                .variant(CANCEL)
                .cancel_action()
                .dismisses();
            then(match shape {
                Shape::Centered(Kind::Alert) => button.autofocus(Autofocus::OnOverlayOpenByDefault),
                _ => button,
            });
        }
        if let Some(Button { face, then }) = default {
            then(
                s.button(Node::Default, face)
                    .variant(DEFAULT)
                    .default_action(),
            );
        }
    });
}

/// The popover surface, ending an anchored overlay chain.
pub trait PopoverExt<'f, A> {
    /// TODO(prose): builds the overlay's content in the style's popover box
    /// (shadcn's `PopoverContent`). Sets no role: name the overlay by what it
    /// holds.
    fn popover(self, body: impl FnOnce(&mut Builder<'_, 'f, A>));
}

impl<'f, A, M> PopoverExt<'f, A> for OverlayChain<'_, 'f, A, Anchored, M> {
    fn popover(self, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        self.children(|s| {
            let classes = s.part(PopoverPart::Content, &[], tw().flex().flex_col());
            let slot = s.internal_slot(&Node::Box);
            s.div_in(&slot, classes, body);
        });
    }
}
