//! The owned button group: related controls in one shared outline, as
//! shadcn's `ButtonGroup`.

use egui::{Id, Role};

use super::options::{Options, Resolved};
use super::separator::Orientation;
use crate::key::child_id;
use crate::relation::NamedBy;
use crate::{Builder, Key, tw};

/// A button group's anatomy for the style's sheet.
///
/// Its rules see the group's and the separator's `data-[orientation=…]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// The group's box, which merges its members' outlines.
    Root,
    /// A muted cell of text in the group: shadcn's `ButtonGroupText`.
    Text,
    /// A line between members: shadcn's `ButtonGroupSeparator`.
    Separator,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "button-group.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "button-group",
            Self::Text => "button-group-text",
            Self::Separator => "button-group-separator",
        }
    }
}

/// The key a group's first [`text`] tells the group its id under.
const LABEL: &str = "eggshell-button-group-label";

impl<'b, 'f, A: 'static> Builder<'b, 'f, A> {
    /// A group of the controls `body` builds, side by side or stacked as
    /// `orientation` says, in one outline. Finish it with
    /// [`add`](Chain::add).
    pub fn button_group<K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)>(
        &mut self,
        key: K,
        orientation: Orientation,
        body: B,
    ) -> Chain<'_, 'b, 'f, A, K, B> {
        Chain {
            b: self,
            key,
            orientation,
            body,
            opts: Options::new(),
        }
    }
}

/// Related controls side by side, or stacked, in one shared outline, as
/// shadcn's `ButtonGroup`. Start one with [`Builder::button_group`] and
/// finish it with [`add`](Self::add).
///
/// The members are what the body builds: buttons, toggles, inputs, selects,
/// a dropdown menu's or a popover's trigger, [`text`] cells, [`separator`]s
/// and nested groups. The first member keeps its leading corners and the
/// last its trailing ones; the corners between them are square, and their
/// touching borders draw once. A nested group keeps its own outline and is
/// spaced from its siblings. Each member keeps its own options, such as a
/// tooltip or a refusal.
///
/// Assistive technology sees a `Role::Group`, named by
/// [`named`](crate::owned::options::Configure::named) or else by the group's
/// first [`text`]. Tab moves through its members one by one; the group adds
/// no arrow keys, which are [`toggle_group`](super::toggle_group)'s.
///
/// Its classes are the group box's, and its tooltip shows while the pointer
/// is anywhere over the group.
///
/// ```
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::owned::button::variant;
/// use eggshell_ui::owned::button_group;
/// use eggshell_ui::owned::separator::Orientation;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.button_group("history", Orientation::Horizontal, |b| {
///         b.button("undo", "Undo").variant(variant::OUTLINE).on_click(|_| {});
///         button_group::separator(b);
///         b.button("redo", "Redo").variant(variant::OUTLINE).on_click(|_| {});
///     })
///     .named("History")
///     .add();
/// }
/// ```
///
/// ```html
/// <div role="group" data-slot="button-group" data-orientation="horizontal" class="flex w-fit items-stretch [&>*:not(:first-child)]:rounded-l-none [&>*:not(:first-child)]:border-l-0 [&>*:not(:last-child)]:rounded-r-none">…</div>
/// ```
#[must_use = "a button group is not added until you call `.add()`"]
pub struct Chain<'s, 'b, 'f, A, K, B> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    orientation: Orientation,
    body: B,
    opts: Options,
}

impl<A, K, B> crate::owned::options::sealed::HasOptions for Chain<'_, '_, '_, A, K, B> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K, B> crate::owned::options::Configure for Chain<'_, '_, '_, A, K, B> {}

impl<'f, A: 'static, K: Key, B: FnOnce(&mut Builder<'_, 'f, A>)> Chain<'_, '_, 'f, A, K, B> {
    /// Adds the group.
    #[track_caller]
    pub fn add(self) {
        let Self {
            b,
            key,
            orientation,
            body,
            opts,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, slot.id);
        // A node shows its role to assistive technology only if it senses.
        let own = tw().sense_hover();
        let classes = b.part(Part::Root, &[orientation.key()], own.merge(classes));
        let label = child_id(slot.id, LABEL);
        let ctx = b.ctx().clone();
        ctx.data_mut(|data| data.remove::<Id>(label));
        let node = b.div_in(&slot, classes, body);
        let text = ctx.data_mut(|data| {
            let text = data.get_temp::<Id>(label);
            data.remove::<Id>(label);
            text
        });
        node.role(Role::Group)
            .tip_whole(tooltip)
            .named_else_by(name, text.map(NamedBy::Text));
    }
}

/// A line between the members of the group it is built in, running across
/// the group's direction: down in a row, across in a stack.
pub fn separator<A: 'static>(b: &mut Builder<'_, '_, A>) {
    let orientation = match b.flex() {
        Some(taffy::FlexDirection::Column | taffy::FlexDirection::ColumnReverse) => {
            Orientation::Horizontal
        }
        _ => Orientation::Vertical,
    };
    let classes = b.part(Part::Separator, &[orientation.key()], tw());
    b.div(classes, |_| {});
}

/// A muted cell of `text` in the group it is built in, as shadcn's
/// `ButtonGroupText`. The group's first text names it for assistive
/// technology unless the group is
/// [`named`](crate::owned::options::Configure::named).
pub fn text<A: 'static>(b: &mut Builder<'_, '_, A>, text: impl Into<String>) {
    text_with(b, text, |_| {});
}

/// [`text`] with what `body` builds after it in the cell, such as an icon.
pub fn text_with<'f, A: 'static>(
    b: &mut Builder<'_, 'f, A>,
    text: impl Into<String>,
    body: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let text = text.into();
    let label = b.id_of(LABEL);
    let classes = b.part(Part::Text, &[], tw());
    let key = ("eggshell-button-group-text", text.clone());
    let mut id = None;
    b.div(classes, |b| {
        id = Some(b.keyed_text(key, tw(), text).id());
        body(b);
    });
    if let Some(id) = id {
        b.ctx().data_mut(|data| {
            if data.get_temp::<Id>(label).is_none() {
                data.insert_temp(label, id);
            }
        });
    }
}
