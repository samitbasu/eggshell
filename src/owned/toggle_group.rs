//! The owned toggle group: toggles of which exactly one is on.

use std::fmt::{self, Debug};
use std::hash::Hash;
use std::rc::Rc;

use egui::Id;

use super::toggle::{self};
use super::{button, button::Face};
use crate::key::child_id;
use crate::{Builder, Key};

type OnChange<A, T> = Rc<dyn Fn(&mut A, &egui::Context, T)>;

/// A set of toggles of which exactly one is on, as Radix's Group of
/// `type="single"`: radio semantics with toggle looks, with icons, labels or
/// any [`children`](super::button::Chain::children) as the members' content.
///
/// A group is a plain value: its key, the application's current value and
/// the options and handler the members share. A member is on exactly when the
/// current value is its own, and the current value is read from the
/// application each frame, so a write from elsewhere shows up. Members are
/// placed with [`Builder::toggle_item`], anywhere below the builder, with
/// other nodes between them; the group is borrowed, so nested closures can
/// place members from it.
///
/// Pressing a member calls the group's `on_change` with the member's value.
/// Pressing the member that is already on keeps it on and does not call
/// `on_change`.
///
/// A member's key is the group's key with the member's value, so two members
/// with the same value in one scope are a duplicate path, a bug that a debug
/// build reports as [`Problem::DuplicateKey`](crate::Problem::DuplicateKey). This is why `T` must be `Hash` here although `segmented`
/// does not need it: a segmented control places all its cells in one call, so
/// a cell's position is a stable identity, whereas members of a group are
/// placed one at a time and may be shown conditionally, and keying them by
/// position would hand a hidden member's identity (focus, animation) to the
/// next one. Members are reported to assistive technology as radio
/// buttons.
///
/// ```
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::owned::{button, toggle_group::Group};
/// use eggshell_ui::{Builder, tw};
///
/// #[derive(Clone, Copy, Debug, Hash, PartialEq)]
/// enum Tool { Select, Pan, Zoom }
/// struct App { tool: Tool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     let tools = Group::new("tools", app.tool)
///         .with_options(button::Options::new().classes(tw().w_px(80.0)))
///         .on_change(|app: &mut App, tool| app.tool = tool);
///     b.div(tw().flex().gap(2.0), |b| {
///         b.toggle_item(&tools, Tool::Select, "Select").add();
///         b.div(tw().flex(), |b| {
///             b.toggle_item(&tools, Tool::Pan, "Pan").add();
///         });
///         b.toggle_item(&tools, Tool::Zoom, "Zoom").tooltip("Z").add();
///     });
/// }
/// ```
pub struct Group<A, T> {
    id: Id,
    label: Rc<str>,
    current: T,
    name: Option<String>,
    options: button::Options,
    // Shared by reference count: each member's click closure is `'static` and
    // outlives the borrow of the group, and the handler is not `Clone`.
    on_change: Option<OnChange<A, T>>,
}

impl<A: 'static, T: Copy + PartialEq + Hash + Debug + 'static> Group<A, T> {
    /// A group named `key` whose `current` member is on.
    pub fn new<K: Key>(key: K, current: T) -> Self {
        Self {
            id: child_id(Id::NULL, &key),
            label: format!("{key:?}").into(),
            current,
            name: None,
            options: button::Options::new(),
            on_change: None,
        }
    }

    /// Names the group for assistive technology, as a label beside it
    /// would: each member is then read with the group's name first
    /// ("Tools, Pan"), as the options of a named segmented control or radio
    /// group are. Without a name the members are read by their own. A form
    /// row's label around the group names it in place of this name.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Options every member starts from; a member's own settings override
    /// them. Merged over earlier options, the later winning.
    pub fn with_options(mut self, options: button::Options) -> Self {
        self.options = self.options.merge(options);
        self
    }

    /// Runs `on_change` with a member's value when it is pressed and was not
    /// on.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut A, T) + 'static) -> Self {
        self.on_change_with(move |app, _, value| on_change(app, value))
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(
        mut self,
        on_change: impl Fn(&mut A, &egui::Context, T) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    pub(super) fn item<'a, 'f>(
        &self,
        b: Builder<'a, 'f, A>,
        value: T,
        face: Face,
    ) -> toggle::ItemChain<'a, 'f, A, T> {
        let key = MemberKey {
            group: self.id,
            label: self.label.clone(),
            value,
        };
        toggle::Chain::new(b, key, face, self.current)
            .with_options(self.options.clone())
            .member(Member {
                value,
                on_change: self.on_change.clone(),
                group: crate::members::VirtualGroup {
                    id: self.id.with("eggshell-toggle-group"),
                    role: egui::Role::RadioGroup,
                    name: self.name.clone(),
                },
            })
    }
}

/// What a [`toggle::ItemChain`] knows of its group: its own value, the
/// group's handler, and the group assistive technology finds it in.
pub struct Member<A, T> {
    pub(super) value: T,
    pub(super) on_change: Option<OnChange<A, T>>,
    pub(super) group: crate::members::VirtualGroup,
}

#[derive(Hash)]
struct MemberKey<T> {
    group: Id,
    label: Rc<str>,
    value: T,
}

impl<T: Debug> Debug for MemberKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={:?}", self.label, self.value)
    }
}
