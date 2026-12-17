//! The owned toggle group: toggles of which exactly one is on, or any
//! number.

use std::fmt::{self, Debug};
use std::hash::Hash;
use std::rc::Rc;

use egui::{Id, Role};

use super::options::{self};
use super::toggle::{self};
use super::{Mark, NoHandler, button, button::Face};
use crate::key::child_id_ref;
use crate::{Builder, Key};

type OnChange<A, V> = Rc<dyn Fn(&mut A, &egui::Context, V)>;

/// How many members of a [`Group`] may be on: [`Single`] or [`Multiple`],
/// as Radix's `type`.
pub trait Kind: sealed::Sealed + 'static {
    /// What the application holds as the group's value, and what
    /// `on_change` is given.
    type Value<T: Copy + PartialEq + 'static>: Clone + 'static;

    #[doc(hidden)]
    fn mark<T: Copy + PartialEq + 'static>(current: &Self::Value<T>, value: T) -> Mark;

    /// The value after `value`'s member is pressed, or `None` when the
    /// press changes nothing.
    #[doc(hidden)]
    fn pressed<T: Copy + PartialEq + 'static>(
        current: &Self::Value<T>,
        value: T,
    ) -> Option<Self::Value<T>>;

    #[doc(hidden)]
    const GROUP_ROLE: Role;
    #[doc(hidden)]
    const MEMBER_ROLE: Role;
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Single {}
    impl Sealed for super::Multiple {}
    impl Sealed for super::NoHandler {}
    impl Sealed for super::Handled {}
}

/// Whether a [`Group`] has its `on_change` yet: [`NoHandler`] or
/// [`Handled`]. Only a handled group places members: [`Group::new`] and
/// [`Group::multiple`] start with no `on_change`, so they place no members,
/// whose presses would change nothing.
///
/// ```compile_fail
/// use eggshell_ui::owned::toggle_group::Group;
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     let tools = Group::new("tools", 0_u8);
///     b.toggle_item(&tools, 0, "Select").add();
/// }
/// ```
pub trait Handling: sealed::Sealed + 'static {
    #[doc(hidden)]
    type Handler<A, V>;
}

/// The state of a [`Group`] after [`on_change`](Group::on_change): it
/// places members with [`Builder::toggle_item`].
#[derive(Debug)]
pub enum Handled {}

impl Handling for NoHandler {
    type Handler<A, V> = ();
}

impl Handling for Handled {
    type Handler<A, V> = OnChange<A, V>;
}

/// Exactly one member is on, as Radix's `type="single"`: the value is the
/// member's. Pressing the member that is on keeps it on. Assistive
/// technology sees a radio group of radio buttons.
#[derive(Clone, Copy, Debug)]
pub struct Single;

/// Any number of members are on, as Radix's `type="multiple"`: the value is
/// theirs, in the order they were turned on. Pressing a member turns it on
/// or off. Assistive technology sees a group of toggle buttons, each pressed
/// or not.
#[derive(Clone, Copy, Debug)]
pub struct Multiple;

impl Kind for Single {
    type Value<T: Copy + PartialEq + 'static> = T;

    fn mark<T: Copy + PartialEq + 'static>(current: &T, value: T) -> Mark {
        Mark::from(*current == value)
    }

    fn pressed<T: Copy + PartialEq + 'static>(current: &T, value: T) -> Option<T> {
        (*current != value).then_some(value)
    }

    const GROUP_ROLE: Role = Role::RadioGroup;
    const MEMBER_ROLE: Role = Role::RadioButton;
}

impl Kind for Multiple {
    type Value<T: Copy + PartialEq + 'static> = Vec<T>;

    fn mark<T: Copy + PartialEq + 'static>(current: &Vec<T>, value: T) -> Mark {
        Mark::from(current.contains(&value))
    }

    fn pressed<T: Copy + PartialEq + 'static>(current: &Vec<T>, value: T) -> Option<Vec<T>> {
        let mut next = current.clone();
        match next.iter().position(|&on| on == value) {
            Some(at) => {
                next.remove(at);
            }
            None => next.push(value),
        }
        Some(next)
    }

    const GROUP_ROLE: Role = Role::Group;
    const MEMBER_ROLE: Role = Role::Button;
}

/// A set of toggles of which exactly one is on ([`new`](Self::new)), or any
/// number ([`multiple`](Self::multiple)), as Radix's Toggle Group, with
/// icons, labels or any [`children`](super::button::Chain::children) as the
/// members' content.
///
/// A group is a plain value: its key, the application's current value and
/// the options and handler the members share. Whether a member is on is
/// read from the current value, which is read from the application each
/// frame, so a write from elsewhere shows up. Members are placed with
/// [`Builder::toggle_item`], anywhere below the builder, with other nodes
/// between them; the group is borrowed, so nested closures can place
/// members from it.
///
/// The group has no box of its own, so the classes and tooltip of
/// [`Configure`](crate::owned::options::Configure) are every member's, under the member's own, as
/// [`with_options`](Self::with_options) are; [`named`](crate::owned::options::Configure::named)
/// names the group.
///
/// Pressing a member calls the group's `on_change` with the new value: in a
/// single group the member's value, unless that member is already on, in
/// which case it stays on and `on_change` is not called; in a multiple
/// group the members that are on, with the pressed one turned on or off.
///
/// A member's key is the group's key with the member's value, so two members
/// with the same value in one scope are a duplicate path, a bug that a debug
/// build reports as [`Problem::DuplicateKey`](crate::Problem::DuplicateKey). This is why `T` must be `Hash` here although `segmented`
/// does not need it: a segmented control places all its cells in one call, so
/// a cell's position is a stable identity, whereas members of a group are
/// placed one at a time and may be shown conditionally, and keying them by
/// position would hand a hidden member's identity (focus, animation) to the
/// next one.
///
/// ```
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::owned::{button, toggle_group::Group};
/// use eggshell_ui::{Builder, tw};
///
/// #[derive(Clone, Copy, Debug, Hash, PartialEq)]
/// enum Tool { Select, Pan, Zoom }
/// #[derive(Clone, Copy, Debug, Hash, PartialEq)]
/// enum Mark { Bold, Italic }
/// struct App { tool: Tool, marks: Vec<Mark> }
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
///     let marks = Group::multiple("marks", app.marks.iter().copied())
///         .named("Text style")
///         .on_change(|app: &mut App, marks| app.marks = marks);
///     b.div(tw().flex().gap(1.0), |b| {
///         b.toggle_item(&marks, Mark::Bold, "Bold").add();
///         b.toggle_item(&marks, Mark::Italic, "Italic").add();
///     });
/// }
/// ```
pub struct Group<A, T: Copy + PartialEq + 'static, K: Kind = Single, H: Handling = Handled> {
    id: Id,
    label: Rc<str>,
    current: K::Value<T>,
    name: Option<String>,
    options: button::Options,
    // Shared by reference count: each member's click closure is `'static` and
    // outlives the borrow of the group, and the handler is not `Clone`.
    on_change: H::Handler<A, K::Value<T>>,
}

impl<A: 'static, T: Copy + PartialEq + Hash + Debug + 'static> Group<A, T, Single, NoHandler> {
    /// A group named `key` of which exactly the `current` member is on.
    pub fn new<K: Key>(key: K, current: T) -> Self {
        Self::of(key, current)
    }
}

impl<A: 'static, T: Copy + PartialEq + Hash + Debug + 'static> Group<A, T, Multiple, NoHandler> {
    /// A group named `key` whose members in `on` are on, any number of them.
    pub fn multiple<K: Key>(key: K, on: impl IntoIterator<Item = T>) -> Self {
        Self::of(key, on.into_iter().collect())
    }
}

impl<A: 'static, T: Copy + PartialEq + Hash + Debug + 'static, K: Kind> Group<A, T, K, NoHandler> {
    fn of<Q: Key>(key: Q, current: K::Value<T>) -> Self {
        Self {
            id: child_id_ref(Id::NULL, &key),
            label: format!("{key:?}").into(),
            current,
            name: None,
            options: button::Options::new(),
            on_change: (),
        }
    }

    /// Runs `on_change` with the group's new value when a press changes it.
    /// Only then does the group place members.
    #[track_caller]
    pub fn on_change(
        self,
        on_change: impl Fn(&mut A, K::Value<T>) + 'static,
    ) -> Group<A, T, K, Handled> {
        self.on_change_with(move |app, _, value| on_change(app, value))
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(
        self,
        on_change: impl Fn(&mut A, &egui::Context, K::Value<T>) + 'static,
    ) -> Group<A, T, K, Handled> {
        let Self {
            id,
            label,
            current,
            name,
            options,
            on_change: (),
        } = self;
        Group {
            id,
            label,
            current,
            name,
            options,
            on_change: Rc::new(on_change),
        }
    }
}

impl<A, T: Copy + PartialEq + 'static, K: Kind, H: Handling> Group<A, T, K, H> {
    /// Options every member starts from; a member's own settings override
    /// them. Merged over earlier options, the later winning.
    pub fn with_options(mut self, options: button::Options) -> Self {
        self.options = self.options.merge(options);
        self
    }
}

impl<A: 'static, T: Copy + PartialEq + Hash + Debug + 'static, K: Kind> Group<A, T, K, Handled> {
    pub(super) fn item<'a, 'f>(
        &self,
        b: Builder<'a, 'f, A>,
        value: T,
        face: Face,
    ) -> toggle::ItemChain<'a, 'f, A, K::Value<T>> {
        let key = MemberKey {
            group: self.id,
            label: self.label.clone(),
            value,
        };
        super::two_valued::TwoValued::new(super::button::Chain::new(b, key, face), ())
            .with_options(self.options.clone())
            .member(Member {
                mark: K::mark(&self.current, value),
                next: K::pressed(&self.current, value),
                on_change: Rc::clone(&self.on_change),
                role: K::MEMBER_ROLE,
                group: crate::members::VirtualGroup {
                    id: self.id.with("eggshell-toggle-group"),
                    role: K::GROUP_ROLE,
                    name: self.name.clone(),
                },
            })
    }
}

impl<A, T: Copy + PartialEq + 'static, K: Kind, H: Handling>
    crate::owned::options::sealed::HasOptions for Group<A, T, K, H>
{
    /// The options every member starts from, as
    /// [`with_options`](Group::with_options) sets them.
    fn options(&mut self) -> &mut options::Options {
        self.options.options()
    }
}

impl<A, T: Copy + PartialEq + 'static, K: Kind, H: Handling> crate::owned::options::Configure
    for Group<A, T, K, H>
{
    /// Names the group for assistive technology, as a label beside it
    /// would: each member is then read with the group's name first
    /// ("Tools, Pan"), as the options of a named segmented control or radio
    /// group are. Without a name the members are read by their own. A form
    /// row's label around the group names it in place of this name.
    fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// What a [`toggle::ItemChain`] knows of its group: whether it is on, the
/// group's value after a press and the handler that takes it, and the group
/// assistive technology finds it in.
pub struct Member<A, V> {
    pub(super) mark: Mark,
    pub(super) next: Option<V>,
    pub(super) on_change: OnChange<A, V>,
    pub(super) role: Role,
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
