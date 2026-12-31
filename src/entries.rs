//! Entries: menu items made at run time from the application's data, such as
//! File ▸ Open Recent or a History menu, each running one handler of the
//! command table with its own argument.

use std::any::{Any, TypeId};
use std::marker::PhantomData;
use std::sync::Arc;

use egui::Id;

use crate::key::{Key, child_id_ref};
use crate::owned::{Enablement, Mark};

/// The entries of the command `C` whose argument is a `T`: one handler in the
/// [`Commands`](crate::Commands) table, added with
/// [`add_entries`](crate::Commands::add_entries), and any number of items in
/// menus, each added with `entry` and an argument
/// ([`Items::entry`](crate::owned::menubar::Items::entry),
/// [`Menu::entry`](crate::owned::menu::Menu::entry)). Activating an item runs
/// the handler with the item's argument.
///
/// Declare it once, as a `const`, and name that in both places: the handler
/// and the items then agree on `T`.
///
/// ```
/// use eggshell_ui::{Commands, Entries, EntryCommand};
///
/// #[derive(Clone, Copy, Debug, Hash)]
/// enum Cmd { OpenRecent }
/// #[derive(Clone, Copy, Debug, Hash)]
/// struct RecentId(u32);
///
/// const OPEN_RECENT: Entries<Cmd, RecentId> = Entries::new(Cmd::OpenRecent);
///
/// #[derive(Default)]
/// struct App { opened: Option<u32> }
///
/// let table: Commands<App> = Commands::new().add_entries(
///     OPEN_RECENT,
///     EntryCommand::new(|app: &mut App, RecentId(id)| app.opened = Some(id)),
/// );
/// ```
///
/// A handler and an item whose arguments differ do not compile:
///
/// ```compile_fail
/// use eggshell_ui::owned::menubar::MenuBar;
/// use eggshell_ui::Entries;
///
/// #[derive(Clone, Copy, Debug, Hash)]
/// enum Cmd { OpenRecent }
/// #[derive(Clone, Copy, Debug, Hash)]
/// struct RecentId(u32);
///
/// const OPEN_RECENT: Entries<Cmd, RecentId> = Entries::new(Cmd::OpenRecent);
///
/// let bar: MenuBar<Cmd, Cmd> = MenuBar::new().menu(Cmd::OpenRecent, "File", |m| {
///     m.entry(OPEN_RECENT, "notes.txt", "notes.txt");
/// });
/// ```
pub struct Entries<C, T> {
    id: C,
    arg: PhantomData<fn(T)>,
}

impl<C, T> Entries<C, T> {
    /// The entries of the command `id`.
    pub const fn new(id: C) -> Self {
        Self {
            id,
            arg: PhantomData,
        }
    }
}

impl<C: Key, T: Key + Clone + Send + Sync> Entries<C, T> {
    /// The id the table keeps the handler under.
    pub(crate) fn family(&self) -> Id {
        child_id_ref(Id::NULL, &self.id)
    }

    /// The command's key as its `Debug` writes it.
    pub(crate) fn readable(&self) -> String {
        format!("{:?}", self.id)
    }

    /// Which entry `arg` makes.
    pub(crate) fn key(&self, arg: &T) -> Id {
        child_id_ref(self.family(), arg)
    }

    /// The entry of `arg`, its argument kept for the handler.
    pub(crate) fn of(&self, arg: T) -> (Id, Id, Arg) {
        (self.family(), self.key(&arg), Arg(Arc::new(arg)))
    }
}

/// What the entries of one [`Entries`] run: `run` with the activated item's
/// argument. Add it to a table with
/// [`Commands::add_entries`](crate::Commands::add_entries).
pub struct EntryCommand<A, T> {
    run: fn(&mut A, T),
}

impl<A, T> EntryCommand<A, T> {
    /// Entries that run `run` with their argument.
    pub fn new(run: fn(&mut A, T)) -> Self {
        Self { run }
    }
}

/// An entry's argument, its type forgotten until the handler takes it back.
#[derive(Clone)]
pub(crate) struct Arg(Arc<dyn Any + Send + Sync>);

impl std::fmt::Debug for Arg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Arg")
    }
}

/// An [`EntryCommand`] as the table keeps it: the type of argument it takes,
/// and how it runs on one.
pub(crate) struct Handler<A> {
    takes: TypeId,
    run: Run<A>,
}

type Run<A> = Arc<dyn Fn(&mut A, &Arg) + Send + Sync>;

impl<A> Clone for Handler<A> {
    fn clone(&self) -> Self {
        Self {
            takes: self.takes,
            run: Arc::clone(&self.run),
        }
    }
}

impl<A: 'static> Handler<A> {
    pub(crate) fn new<T: Clone + 'static>(command: EntryCommand<A, T>) -> Self {
        let run = command.run;
        Self {
            takes: TypeId::of::<T>(),
            run: Arc::new(move |app, arg: &Arg| {
                if let Some(arg) = arg.0.downcast_ref::<T>() {
                    run(app, arg.clone());
                }
            }),
        }
    }
}

impl<A> Handler<A> {
    /// Whether the handler takes `arg`: two [`Entries`] of one command with
    /// different argument types share its id, and only one of them is the
    /// table's.
    pub(crate) fn takes(&self, arg: &Arg) -> bool {
        (*arg.0).type_id() == self.takes
    }

    pub(crate) fn run(&self, app: &mut A, arg: &Arg) {
        (self.run)(app, arg);
    }
}

/// An item of an [`Entries`] in a declared menu bar: its argument and what
/// it shows.
#[cfg_attr(not(feature = "menubar"), expect(dead_code))]
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) family: Id,
    pub(crate) key: Id,
    pub(crate) readable: String,
    pub(crate) arg: Arg,
    pub(crate) title: String,
    pub(crate) detail: Option<String>,
    pub(crate) enablement: Enablement,
    pub(crate) mark: Option<Mark>,
}

#[cfg_attr(not(feature = "menubar"), expect(dead_code))]
impl Entry {
    pub(crate) fn new<C: Key, T: Key + Clone + Send + Sync>(
        entries: &Entries<C, T>,
        arg: T,
        title: String,
    ) -> Self {
        let (family, key, arg) = entries.of(arg);
        Self {
            family,
            key,
            readable: entries.readable(),
            arg,
            title,
            detail: None,
            enablement: Enablement::Enabled,
            mark: None,
        }
    }

    /// The title the macOS system menu bar shows: NSMenuItem has no second
    /// text, so the detail follows the title.
    pub(crate) fn system_title(&self) -> String {
        match &self.detail {
            Some(detail) => format!("{} — {detail}", self.title),
            None => self.title.clone(),
        }
    }
}
