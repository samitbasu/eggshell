//! A menu bar declared once, from the ids of the application's commands: the
//! in-window bar's menus, and with the `native-menubar` feature the system
//! menu bar on macOS.

use egui::{Id, Key as EguiKey, KeyboardShortcut};

use crate::entries::{Arg, Entry};
use crate::key::child_id_ref;
use crate::owned::{Enablement, Mark};
use crate::{Command, CommandState, Entries, Key};

/// A menu bar's menus, declared from the ids of the application's
/// [`Commands`](crate::Commands): each item takes its title, shortcut,
/// enablement and check or dot from the table, as
/// [`Menu::command`](crate::owned::menu::Menu::command) does.
///
/// Show it with [`Chain::show`](super::Chain::show) as the in-window bar or,
/// with the `native-menubar` feature, with `AppChain::show` as the system
/// menu bar on macOS
/// and the in-window bar elsewhere. Menus and submenus are keyed by `M`, the
/// commands by their ids, of type `C`; an item is keyed by its command's id,
/// so a command appears at most once in a menu. An [`entry`](Items::entry)
/// is keyed by its command and its argument.
///
/// ```
/// use eggshell_ui::owned::menubar::MenuBar;
///
/// #[derive(Clone, Hash, Debug)]
/// enum Part { File, Edit, Export }
/// #[derive(Clone, Hash, Debug)]
/// enum Cmd { New, Save, Pdf, Png, Settings, Undo, Copy }
///
/// let bar: MenuBar<Part, Cmd> = MenuBar::new()
///     .menu(Part::File, "File", |m| {
///         m.command(Cmd::New);
///         m.submenu(Part::Export, "Export", |m| {
///             m.command(Cmd::Pdf);
///             m.command(Cmd::Png);
///         });
///         m.separator();
///         m.command(Cmd::Save);
///         m.settings(Cmd::Settings);
///     })
///     .menu(Part::Edit, "Edit", |m| {
///         m.command(Cmd::Undo);
///         m.separator();
///         m.command(Cmd::Copy);
///     });
/// ```
#[derive(Clone, Debug)]
pub struct MenuBar<M, C> {
    menus: Vec<Menu<M, C>>,
}

#[derive(Clone, Debug)]
struct Menu<M, C> {
    key: M,
    title: String,
    items: Vec<Item<M, C>>,
}

#[derive(Clone, Debug)]
enum Item<M, C> {
    Command(C),
    Settings(C),
    Separator,
    Label(String),
    Entry(Entry),
    Submenu(Menu<M, C>),
}

impl<M, C> Default for MenuBar<M, C> {
    fn default() -> Self {
        Self { menus: Vec::new() }
    }
}

impl<M: Key + Clone, C: Key + Clone> MenuBar<M, C> {
    /// A bar with no menus.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a menu under `key`, its trigger saying `title`, holding what
    /// `items` adds.
    pub fn menu(
        mut self,
        key: M,
        title: impl Into<String>,
        items: impl FnOnce(&mut Items<M, C>),
    ) -> Self {
        self.menus.push(Menu::new(key, title.into(), items));
        self
    }

    pub(super) fn add_in_window<A: 'static>(&self, bar: &mut super::Bar<'_, '_, '_, A>) {
        for menu in &self.menus {
            bar.menu(menu.key.clone(), menu.title.clone())
                .items(|m| add_items(m, &menu.items));
        }
    }

    /// The bar with its keys hashed, for the system menu bar.
    pub(crate) fn shape(&self) -> Shape {
        Shape {
            menus: self.menus.iter().map(Menu::shape).collect(),
        }
    }
}

impl<M: Key + Clone, C: Key + Clone> Menu<M, C> {
    fn new(key: M, title: String, items: impl FnOnce(&mut Items<M, C>)) -> Self {
        let mut adding = Items { items: Vec::new() };
        items(&mut adding);
        Self {
            key,
            title,
            items: adding.items,
        }
    }

    fn shape(&self) -> ShapeMenu {
        ShapeMenu {
            title: self.title.clone(),
            items: self.items.iter().map(Item::shape).collect(),
        }
    }
}

impl<M: Key + Clone, C: Key + Clone> Item<M, C> {
    fn shape(&self) -> ShapeItem {
        let command = |id: &C, settings| ShapeItem::Command {
            id: child_id_ref(Id::NULL, id),
            readable: format!("{id:?}"),
            settings,
        };
        match self {
            Self::Command(id) => command(id, false),
            Self::Settings(id) => command(id, true),
            Self::Separator => ShapeItem::Separator,
            Self::Label(text) => ShapeItem::Label(text.clone()),
            Self::Entry(entry) => ShapeItem::Entry(entry.clone()),
            Self::Submenu(menu) => ShapeItem::Submenu(menu.shape()),
        }
    }
}

fn add_items<A: 'static, M: Key + Clone, C: Key + Clone>(
    m: &mut crate::owned::menu::Menu<'_, '_, A>,
    items: &[Item<M, C>],
) {
    for item in items {
        match item {
            Item::Command(id) | Item::Settings(id) => m.command(id.clone()).add(),
            Item::Separator => m.separator(),
            Item::Label(text) => m.label(text.clone()),
            Item::Entry(entry) => m.declared_entry(entry.clone()),
            Item::Submenu(menu) => {
                m.submenu(menu.key.clone(), menu.title.clone(), |m| {
                    add_items(m, &menu.items);
                });
            }
        }
    }
}

/// The items of a menu of a [`MenuBar`], which a menu's `items` body adds.
pub struct Items<M, C> {
    items: Vec<Item<M, C>>,
}

impl<M: Key + Clone, C: Key + Clone> Items<M, C> {
    /// An item for the command `id`. A command the table makes
    /// [`checked`](Command::checked) is a check item and a
    /// [`chosen`](Command::chosen) one a radio item, in both bars.
    pub fn command(&mut self, id: C) {
        self.items.push(Item::Command(id));
    }

    /// The item for the application's settings, the command `id`. In the
    /// in-window bar it is an item here, like [`command`](Self::command); on
    /// macOS, in the system menu bar, it is the app menu's settings item
    /// instead, after About. Its title is the command's ("Settings…" by
    /// macOS's convention) and its shortcut the command's (`Cmd+,` by the
    /// same).
    pub fn settings(&mut self, id: C) {
        self.items.push(Item::Settings(id));
    }

    /// A line between groups of items.
    pub fn separator(&mut self) {
        self.items.push(Item::Separator);
    }

    /// A heading over a group of items. It takes no input.
    pub fn label(&mut self, text: impl Into<String>) {
        self.items.push(Item::Label(text.into()));
    }

    /// An item saying `title` that runs the handler of `entries` with
    /// `arg`: an entry of a list the application keeps, such as File ▸ Open
    /// Recent. The handler is the table's, added with
    /// [`Commands::add_entries`](crate::Commands::add_entries); with no live
    /// table holding it, the item is disabled.
    ///
    /// The item is keyed by `entries` and `arg`, so `arg` is best an id that
    /// stays with its entry, not a place in the list: a click made just
    /// before the list changed then runs on the entry clicked, or on
    /// nothing if it is gone. An entry appears at most once in a menu, and
    /// may appear in several.
    ///
    /// ```
    /// use eggshell_ui::Entries;
    /// use eggshell_ui::owned::Mark;
    /// use eggshell_ui::owned::menubar::MenuBar;
    ///
    /// #[derive(Clone, Hash, Debug)]
    /// enum Part { File, Recent }
    /// #[derive(Clone, Hash, Debug)]
    /// enum Cmd { OpenRecent }
    /// #[derive(Clone, Copy, Hash, Debug)]
    /// struct RecentId(u32);
    ///
    /// const OPEN_RECENT: Entries<Cmd, RecentId> = Entries::new(Cmd::OpenRecent);
    ///
    /// let recent = [(RecentId(7), "notes.txt", "10:42"), (RecentId(3), "plan.md", "Yesterday")];
    /// let bar: MenuBar<Part, Cmd> = MenuBar::new().menu(Part::File, "File", |m| {
    ///     m.submenu(Part::Recent, "Open Recent", |m| {
    ///         for (id, name, opened) in recent {
    ///             m.entry(OPEN_RECENT, id, name).detail(opened);
    ///         }
    ///     });
    /// });
    /// ```
    pub fn entry<T: Key + Clone + Send + Sync>(
        &mut self,
        entries: Entries<C, T>,
        arg: T,
        title: impl Into<String>,
    ) -> DeclaredEntry<'_> {
        self.items
            .push(Item::Entry(Entry::new(&entries, arg, title.into())));
        DeclaredEntry {
            entry: match self.items.last_mut() {
                Some(Item::Entry(entry)) => Some(entry),
                _ => None,
            },
        }
    }

    /// An item that opens a submenu under `key`, saying `title`, holding
    /// what `items` adds.
    pub fn submenu(&mut self, key: M, title: impl Into<String>, items: impl FnOnce(&mut Self)) {
        self.items
            .push(Item::Submenu(Menu::new(key, title.into(), items)));
    }
}

/// An [`entry`](Items::entry) just added, to say more of it.
pub struct DeclaredEntry<'i> {
    entry: Option<&'i mut Entry>,
}

impl DeclaredEntry<'_> {
    fn with(mut self, change: impl FnOnce(&mut Entry)) -> Self {
        if let Some(entry) = self.entry.as_deref_mut() {
            change(entry);
        }
        self
    }

    /// Text after the title, such as when the entry was opened: at the end
    /// of the item, where a shortcut goes, in the in-window bar; after the
    /// title and a dash on macOS, whose menu items have no second text.
    /// Assistive technology hears it as the item's description.
    pub fn detail(self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.with(|entry| entry.detail = Some(text))
    }

    /// Whether the item takes input. An entry is enabled unless this says
    /// otherwise.
    pub fn enablement(self, enablement: impl Into<Enablement>) -> Self {
        let enablement = enablement.into();
        self.with(|entry| entry.enablement = enablement)
    }

    /// Makes the item a check item, with a check mark where `mark` is on.
    pub fn checked(self, mark: Mark) -> Self {
        self.with(|entry| entry.mark = Some(mark))
    }
}

/// A [`MenuBar`] with its command ids hashed, as the tables know them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shape {
    pub(crate) menus: Vec<ShapeMenu>,
}

#[derive(Clone, Debug)]
pub(crate) struct ShapeMenu {
    pub(crate) title: String,
    pub(crate) items: Vec<ShapeItem>,
}

#[derive(Clone, Debug)]
pub(crate) enum ShapeItem {
    Command {
        id: Id,
        readable: String,
        settings: bool,
    },
    Separator,
    Label(String),
    Entry(Entry),
    Submenu(ShapeMenu),
}

/// A bar's menus as the application has them now: what the macOS system
/// menu bar shows, the settings item taken out to the app menu.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Model {
    pub(crate) menus: Vec<ModelMenu>,
    /// The settings item, for the app menu.
    pub(crate) settings: Option<ModelCommand>,
}

impl Model {
    /// What a change of needs a new system menu: the menus, the items'
    /// kinds and order, which entries there are, and the fixed text. Titles
    /// (an entry's detail too), enablement, marks and shortcuts are updated
    /// in place.
    pub(crate) fn structure(&self) -> u64 {
        use std::hash::{Hash as _, Hasher as _};
        fn hash_items(items: &[ModelItem], hasher: &mut impl std::hash::Hasher) {
            for item in items {
                match item {
                    ModelItem::Command(command) => {
                        (0u8, command.target, command.state == CommandState::Plain).hash(hasher);
                    }
                    ModelItem::Separator => 1u8.hash(hasher),
                    ModelItem::Label(text) => (2u8, text).hash(hasher),
                    ModelItem::Submenu(menu) => {
                        (3u8, &menu.title, menu.items.len()).hash(hasher);
                        hash_items(&menu.items, hasher);
                    }
                }
            }
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.settings
            .as_ref()
            .map(|settings| (settings.target, settings.state == CommandState::Plain))
            .hash(&mut hasher);
        for menu in &self.menus {
            (&menu.title, menu.items.len()).hash(&mut hasher);
            hash_items(&menu.items, &mut hasher);
        }
        hasher.finish()
    }

    /// Every command item, the settings item first.
    pub(crate) fn commands(&self) -> Vec<&ModelCommand> {
        fn walk<'m>(items: &'m [ModelItem], out: &mut Vec<&'m ModelCommand>) {
            for item in items {
                match item {
                    ModelItem::Command(command) => out.push(command),
                    ModelItem::Submenu(menu) => walk(&menu.items, out),
                    ModelItem::Separator | ModelItem::Label(_) => {}
                }
            }
        }
        let mut out: Vec<&ModelCommand> = self.settings.iter().collect();
        for menu in &self.menus {
            walk(&menu.items, &mut out);
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModelMenu {
    pub(crate) title: String,
    pub(crate) items: Vec<ModelItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ModelItem {
    Command(ModelCommand),
    Separator,
    Label(String),
    Submenu(ModelMenu),
}

/// What an item of the system menu bar runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Target {
    /// The command of this id.
    Command(Id),
    /// The handler of the entries of the command `family`, with the
    /// argument of the entry `key`.
    Entry { family: Id, key: Id },
}

impl Target {
    /// The id of the command the item is for.
    pub(crate) fn command(self) -> Id {
        match self {
            Self::Command(id) | Self::Entry { family: id, .. } => id,
        }
    }
}

/// A command's item, or an entry's: from the table, or, for an id no live
/// table declares, disabled and saying the id.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModelCommand {
    pub(crate) target: Target,
    pub(crate) title: String,
    pub(crate) shortcut: Option<KeyboardShortcut>,
    pub(crate) enabled: bool,
    pub(crate) state: CommandState,
    pub(crate) known: bool,
}

impl Shape {
    /// The settings command's id, if the bar declares one.
    pub(crate) fn settings(&self) -> Option<Id> {
        fn find(items: &[ShapeItem]) -> Option<Id> {
            items.iter().find_map(|item| match item {
                ShapeItem::Command {
                    id, settings: true, ..
                } => Some(*id),
                ShapeItem::Submenu(menu) => find(&menu.items),
                _ => None,
            })
        }
        self.menus.iter().find_map(|menu| find(&menu.items))
    }

    /// The entry `key` of the entries of `family`, if the bar has it.
    pub(crate) fn entry(&self, family: Id, key: Id) -> Option<&Entry> {
        fn find(items: &[ShapeItem], family: Id, key: Id) -> Option<&Entry> {
            items.iter().find_map(|item| match item {
                ShapeItem::Entry(entry) if entry.family == family && entry.key == key => {
                    Some(entry)
                }
                ShapeItem::Submenu(menu) => find(&menu.items, family, key),
                _ => None,
            })
        }
        self.menus
            .iter()
            .find_map(|menu| find(&menu.items, family, key))
    }

    /// The model of the bar: each command looked up with `find` and read
    /// from `app`, each entry's handler with `handled`.
    pub(crate) fn model<'c, A: 'c>(
        &self,
        (find, handled): (
            impl Fn(Id) -> Option<&'c Command<A>>,
            impl Fn(Id, &Arg) -> bool,
        ),
        (app, enabled): (&A, Enabled<'_, A>),
    ) -> Model {
        let lookup = Lookup {
            command: &|id, readable: &str| command(&find, (app, enabled), id, readable),
            entry: &|entry: &Entry| model_entry(entry, handled(entry.family, &entry.arg)),
        };
        let mut settings = None;
        let menus = self
            .menus
            .iter()
            .map(|menu| model_menu(menu, &lookup, &mut settings))
            .collect();
        Model { menus, settings }
    }
}

/// How the model step reads each item that runs something.
struct Lookup<'l> {
    command: &'l dyn Fn(Id, &str) -> ModelCommand,
    entry: &'l dyn Fn(&Entry) -> ModelCommand,
}

/// An entry's item, enabled only while a live table has its handler.
fn model_entry(entry: &Entry, handled: bool) -> ModelCommand {
    ModelCommand {
        target: Target::Entry {
            family: entry.family,
            key: entry.key,
        },
        title: entry.system_title(),
        shortcut: None,
        enabled: handled && entry.enablement == Enablement::Enabled,
        state: entry
            .mark
            .map_or(CommandState::Plain, CommandState::Checked),
        known: handled,
    }
}

/// Whether a command is enabled now, as the live tables have it.
pub(crate) type Enabled<'e, A> = &'e dyn Fn(&Command<A>) -> bool;

fn command<'c, A: 'c>(
    find: &impl Fn(Id) -> Option<&'c Command<A>>,
    (app, enabled): (&A, Enabled<'_, A>),
    id: Id,
    readable: &str,
) -> ModelCommand {
    match find(id) {
        Some(command) => ModelCommand {
            target: Target::Command(id),
            title: command.title().to_owned(),
            shortcut: command.get_shortcut(),
            enabled: enabled(command),
            state: command.state(app),
            known: true,
        },
        None => ModelCommand {
            target: Target::Command(id),
            title: readable.to_owned(),
            shortcut: None,
            enabled: false,
            state: CommandState::Plain,
            known: false,
        },
    }
}

fn model_menu(
    menu: &ShapeMenu,
    lookup: &Lookup<'_>,
    settings: &mut Option<ModelCommand>,
) -> ModelMenu {
    let command = lookup.command;
    let mut items = Vec::new();
    for item in &menu.items {
        match item {
            ShapeItem::Command {
                id,
                readable,
                settings: true,
            } => {
                if settings.is_none() {
                    *settings = Some(command(*id, readable));
                }
            }
            ShapeItem::Command { id, readable, .. } => {
                items.push(ModelItem::Command(command(*id, readable)));
            }
            ShapeItem::Separator => items.push(ModelItem::Separator),
            ShapeItem::Label(text) => items.push(ModelItem::Label(text.clone())),
            ShapeItem::Entry(entry) => items.push(ModelItem::Command((lookup.entry)(entry))),
            ShapeItem::Submenu(menu) => {
                items.push(ModelItem::Submenu(model_menu(menu, lookup, settings)));
            }
        }
    }
    tidy_separators(&mut items);
    ModelMenu {
        title: menu.title.clone(),
        items,
    }
}

/// Drops the separators that taking the settings item out left at an end
/// or beside another.
fn tidy_separators(items: &mut Vec<ModelItem>) {
    let mut kept: Vec<ModelItem> = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        let separator = item == ModelItem::Separator;
        let after_separator = kept.last().is_none_or(|last| *last == ModelItem::Separator);
        if !(separator && after_separator) {
            kept.push(item);
        }
    }
    if kept.last() == Some(&ModelItem::Separator) {
        kept.pop();
    }
    *items = kept;
}

/// An item of the macOS app menu that the library runs itself, rather than
/// AppKit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stock {
    /// Asks the root window to close, so eframe's own close path runs (the
    /// app's `on_exit`, its saved state), where AppKit's `terminate:` would end
    /// the process at once.
    Quit,
}

impl Stock {
    const ALL: [Self; 1] = [Self::Quit];

    /// The item's id in the system menu bar.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Quit => "eggshell-quit",
        }
    }

    /// The item with the id `id`, if it is one of these.
    pub(crate) fn of(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stock| stock.id() == id)
    }

    /// The item's key equivalent.
    pub(crate) fn chord(self) -> KeyboardShortcut {
        match self {
            Self::Quit => KeyboardShortcut::new(egui::Modifiers::COMMAND, EguiKey::Q),
        }
    }

    /// Does what a click on the item does.
    pub(crate) fn run(self, ctx: &egui::Context) {
        match self {
            Self::Quit => {
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close)
            }
        }
    }
}

/// The stock macOS item that keeps `chord`, if one does: Quit, Hide, Hide
/// Others and Minimize, and Settings when `settings_elsewhere` (the bar has a
/// settings item, and it is another command's).
pub(crate) fn system_chord(
    chord: KeyboardShortcut,
    settings_elsewhere: bool,
) -> Option<&'static str> {
    let KeyboardShortcut {
        modifiers,
        logical_key,
    } = chord;
    let command = modifiers.command || modifiers.mac_cmd;
    if !command || modifiers.ctrl || modifiers.shift {
        return None;
    }
    match (logical_key, modifiers.alt) {
        (EguiKey::Q, false) => Some("Quit"),
        (EguiKey::H, false) => Some("Hide"),
        (EguiKey::H, true) => Some("Hide Others"),
        (EguiKey::M, false) => Some("Minimize"),
        (EguiKey::Comma, false) if settings_elsewhere => Some("Settings"),
        _ => None,
    }
}

/// `chord` as muda's accelerator text, with `Cmd` for the command key; `None`
/// for a key muda has no name for, whose chord then stays with the library's
/// own dispatcher.
pub(crate) fn accelerator(chord: KeyboardShortcut) -> Option<String> {
    let KeyboardShortcut {
        modifiers,
        logical_key,
    } = chord;
    let key = accelerator_key(logical_key)?;
    let mut text = String::new();
    for (held, name) in [
        (modifiers.command || modifiers.mac_cmd, "Cmd+"),
        (modifiers.ctrl, "Control+"),
        (modifiers.alt, "Alt+"),
        (modifiers.shift, "Shift+"),
    ] {
        if held {
            text.push_str(name);
        }
    }
    text.push_str(key);
    Some(text)
}

fn accelerator_key(key: EguiKey) -> Option<&'static str> {
    use EguiKey as K;
    let named = match key {
        K::Comma => "Comma",
        K::Period => "Period",
        K::Minus => "Minus",
        K::Equals => "Equal",
        K::Semicolon => "Semicolon",
        K::Slash => "Slash",
        K::Backslash => "Backslash",
        K::OpenBracket => "BracketLeft",
        K::CloseBracket => "BracketRight",
        K::Backtick => "Backquote",
        K::Quote => "Quote",
        K::ArrowUp => "ArrowUp",
        K::ArrowDown => "ArrowDown",
        K::ArrowLeft => "ArrowLeft",
        K::ArrowRight => "ArrowRight",
        K::Home => "Home",
        K::End => "End",
        K::PageUp => "PageUp",
        K::PageDown => "PageDown",
        K::Tab => "Tab",
        K::Space => "Space",
        K::Enter => "Enter",
        K::Backspace => "Backspace",
        K::Delete => "Delete",
        K::Escape => "Escape",
        K::Insert => "Insert",
        _ => {
            let name = key.name();
            let mut chars = name.chars();
            let single =
                chars.next().is_some_and(|c| c.is_ascii_alphanumeric()) && chars.next().is_none();
            let function = name
                .strip_prefix('F')
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|n| (1..=24).contains(&n));
            return (single || function).then_some(name);
        }
    };
    Some(named)
}

#[cfg(test)]
mod tests {
    use egui::{ModifierNames, Modifiers};

    use super::*;
    use crate::owned::Mark;
    use crate::{Chord, Commands, EntryCommand, TextEdit};

    #[derive(Clone, Hash, Debug)]
    enum Part {
        File,
        Edit,
        View,
        Export,
    }

    #[derive(Clone, Copy, Hash, Debug)]
    enum Cmd {
        New,
        Save,
        Pdf,
        Settings,
        Undo,
        Copy,
        Grid,
        Compact,
        Missing,
        Open,
    }

    #[derive(Clone, Copy, Hash, Debug)]
    struct Doc(u32);

    const OPEN: Entries<Cmd, Doc> = Entries::new(Cmd::Open);

    #[derive(Default)]
    struct App {
        grid: bool,
        saved: bool,
        opened: Option<u32>,
    }

    fn chord(modifiers: Modifiers, key: EguiKey) -> Chord {
        Chord::new(modifiers, key).unwrap_or_else(|| unreachable!())
    }

    fn table() -> Commands<App> {
        Commands::new()
            .add(
                Cmd::New,
                Command::new("New", |_| {}).shortcut(chord(Modifiers::COMMAND, EguiKey::N)),
            )
            .add(
                Cmd::Save,
                Command::new("Save", |app: &mut App| app.saved = true)
                    .shortcut(chord(Modifiers::COMMAND, EguiKey::S))
                    .enabled(|app| !app.saved),
            )
            .add(Cmd::Pdf, Command::new("PDF", |_| {}))
            .add(
                Cmd::Settings,
                Command::new("Settings…", |_| {})
                    .shortcut(chord(Modifiers::COMMAND, EguiKey::Comma)),
            )
            .add(Cmd::Undo, Command::text_edit(TextEdit::Undo))
            .add(Cmd::Copy, Command::text_edit(TextEdit::Copy))
            .add(
                Cmd::Grid,
                Command::new("Show Grid", |app: &mut App| app.grid = !app.grid)
                    .checked(|app| Mark::from(app.grid)),
            )
            .add(
                Cmd::Compact,
                Command::new("Compact", |_| {}).chosen(|_| Mark::On),
            )
            .add_entries(
                OPEN,
                EntryCommand::new(|app: &mut App, Doc(n)| app.opened = Some(n)),
            )
    }

    fn bar() -> MenuBar<Part, Cmd> {
        MenuBar::new()
            .menu(Part::File, "File", |m| {
                m.command(Cmd::New);
                m.submenu(Part::Export, "Export", |m| m.command(Cmd::Pdf));
                m.separator();
                m.command(Cmd::Save);
                m.separator();
                m.settings(Cmd::Settings);
            })
            .menu(Part::Edit, "Edit", |m| {
                m.command(Cmd::Undo);
                m.separator();
                m.command(Cmd::Copy);
            })
            .menu(Part::View, "View", |m| {
                m.command(Cmd::Grid);
                m.label("Density");
                m.command(Cmd::Compact);
                m.command(Cmd::Missing);
            })
    }

    fn model(app: &App) -> Model {
        let table = table();
        model_of(&bar(), &table, app)
    }

    fn model_of(bar: &MenuBar<Part, Cmd>, table: &Commands<App>, app: &App) -> Model {
        let handled = |family, arg: &Arg| {
            table
                .find_entries(family)
                .is_some_and(|handler| handler.takes(arg))
        };
        bar.shape().model(
            (|id| table.find(id), handled),
            (app, &|command| command.enabled_by_app(app)),
        )
    }

    fn id(cmd: Cmd) -> Id {
        child_id_ref(Id::NULL, &cmd)
    }

    fn commands(items: &[ModelItem]) -> Vec<&ModelCommand> {
        items
            .iter()
            .flat_map(|item| match item {
                ModelItem::Command(command) => vec![command],
                ModelItem::Submenu(menu) => commands(&menu.items),
                _ => Vec::new(),
            })
            .collect()
    }

    fn find(model: &Model, cmd: Cmd) -> ModelCommand {
        model
            .menus
            .iter()
            .flat_map(|menu| commands(&menu.items))
            .find(|command| command.target == Target::Command(id(cmd)))
            .cloned()
            .unwrap_or_else(|| panic!("no item for {cmd:?}"))
    }

    #[test]
    fn titles_ids_and_shortcuts_come_from_the_table() {
        let model = model(&App::default());
        let titles: Vec<&str> = model.menus.iter().map(|menu| menu.title.as_str()).collect();
        assert_eq!(titles, ["File", "Edit", "View"]);
        let save = find(&model, Cmd::Save);
        assert_eq!(save.title, "Save");
        assert_eq!(
            save.shortcut,
            Some(KeyboardShortcut::new(Modifiers::COMMAND, EguiKey::S))
        );
        let undo = find(&model, Cmd::Undo);
        assert_eq!(undo.title, "Undo");
        let copy = find(&model, Cmd::Copy);
        assert_eq!(copy.title, "Copy");
        assert_eq!(copy.shortcut, Some(TextEdit::Copy.chord().into()));
    }

    #[test]
    fn shortcut_text_is_the_platforms() {
        let model = model(&App::default());
        let save = find(&model, Cmd::Save)
            .shortcut
            .unwrap_or_else(|| unreachable!());
        assert_eq!(save.format(&ModifierNames::SYMBOLS, true), "⌘S");
        assert_eq!(save.format(&ModifierNames::NAMES, false), "Ctrl+S");
        let redo = KeyboardShortcut::from(TextEdit::Redo.chord());
        assert_eq!(redo.format(&ModifierNames::SYMBOLS, true), "⇧⌘Z");
    }

    #[test]
    fn enablement_and_marks_follow_the_app() {
        let model_before = model(&App::default());
        assert!(find(&model_before, Cmd::Save).enabled);
        assert_eq!(
            find(&model_before, Cmd::Grid).state,
            CommandState::Checked(Mark::Off)
        );
        assert_eq!(
            find(&model_before, Cmd::Compact).state,
            CommandState::Chosen(Mark::On)
        );
        assert_eq!(find(&model_before, Cmd::New).state, CommandState::Plain);
        let app = App {
            grid: true,
            saved: true,
            opened: None,
        };
        let model_after = model(&app);
        assert!(!find(&model_after, Cmd::Save).enabled);
        assert_eq!(
            find(&model_after, Cmd::Grid).state,
            CommandState::Checked(Mark::On)
        );
    }

    #[test]
    fn an_unknown_id_is_a_disabled_item_saying_the_id() {
        let model = model(&App::default());
        let missing = find(&model, Cmd::Missing);
        assert!(!missing.enabled && !missing.known);
        assert_eq!(missing.title, "Missing");
        assert_eq!(missing.shortcut, None);
    }

    #[test]
    fn separators_labels_and_submenus_keep_their_places() {
        let model = model(&App::default());
        let file = &model.menus[0].items;
        assert!(
            matches!(&file[0], ModelItem::Command(c) if c.target == Target::Command(id(Cmd::New)))
        );
        assert!(
            matches!(&file[1], ModelItem::Submenu(menu) if menu.title == "Export"
                && matches!(&menu.items[..], [ModelItem::Command(c)] if c.target == Target::Command(id(Cmd::Pdf))))
        );
        assert_eq!(file[2], ModelItem::Separator);
        assert!(
            matches!(&file[3], ModelItem::Command(c) if c.target == Target::Command(id(Cmd::Save)))
        );
        assert_eq!(
            file.len(),
            4,
            "the settings item and the separator before it are out: {file:?}"
        );
        assert_eq!(
            model.menus[2].items[1],
            ModelItem::Label("Density".to_owned())
        );
    }

    #[test]
    fn on_macos_settings_moves_to_the_app_menu() {
        let model = model(&App::default());
        let settings = model.settings.clone().unwrap_or_else(|| unreachable!());
        assert_eq!(settings.target, Target::Command(id(Cmd::Settings)));
        assert_eq!(settings.title, "Settings…");
        let file = &model.menus[0].items;
        assert_eq!(file.len(), 4, "{file:?}");
        assert!(
            matches!(file.last(), Some(ModelItem::Command(c)) if c.target == Target::Command(id(Cmd::Save)))
        );
        assert_eq!(bar().shape().settings(), Some(id(Cmd::Settings)));
    }

    #[test]
    fn separators_left_by_settings_are_dropped() {
        let mut items = vec![
            ModelItem::Separator,
            ModelItem::Label("a".to_owned()),
            ModelItem::Separator,
            ModelItem::Separator,
            ModelItem::Label("b".to_owned()),
            ModelItem::Separator,
        ];
        tidy_separators(&mut items);
        assert_eq!(
            items,
            [
                ModelItem::Label("a".to_owned()),
                ModelItem::Separator,
                ModelItem::Label("b".to_owned()),
            ]
        );
    }

    #[test]
    fn the_stock_macos_menus_keep_their_chords() {
        let cmd = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        let cmd_alt = |key| KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::ALT, key);
        assert_eq!(system_chord(cmd(EguiKey::Q), false), Some("Quit"));
        assert_eq!(system_chord(cmd(EguiKey::H), false), Some("Hide"));
        assert_eq!(
            system_chord(cmd_alt(EguiKey::H), false),
            Some("Hide Others")
        );
        assert_eq!(system_chord(cmd(EguiKey::M), false), Some("Minimize"));
        assert_eq!(
            system_chord(KeyboardShortcut::new(Modifiers::MAC_CMD, EguiKey::Q), false),
            Some("Quit")
        );
        assert_eq!(system_chord(cmd(EguiKey::Comma), true), Some("Settings"));
        assert_eq!(system_chord(cmd(EguiKey::Comma), false), None);
        assert_eq!(system_chord(cmd(EguiKey::S), false), None);
        assert_eq!(system_chord(cmd_alt(EguiKey::Q), false), None);
        assert_eq!(
            system_chord(KeyboardShortcut::new(Modifiers::CTRL, EguiKey::Q), false),
            None
        );
        assert_eq!(
            system_chord(
                KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, EguiKey::Q),
                false
            ),
            None
        );
    }

    #[test]
    fn quit_is_the_librarys_and_asks_the_root_window_to_close() {
        let quit = Stock::of(Stock::Quit.id());
        assert_eq!(quit, Some(Stock::Quit));
        assert_eq!(Stock::of("eggshell-other"), None);
        assert_eq!(accelerator(Stock::Quit.chord()).as_deref(), Some("Cmd+Q"));
        assert_eq!(system_chord(Stock::Quit.chord(), false), Some("Quit"));
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| Stock::Quit.run(ui.ctx()));
        output.textures_delta.clear();
        let root = output.viewport_output.get(&egui::ViewportId::ROOT);
        assert!(
            root.is_some_and(|root| root.commands.contains(&egui::ViewportCommand::Close)),
            "{:?}",
            root.map(|root| &root.commands)
        );
    }

    /// A file in the File menu's Recent submenu: its id, name and detail.
    type Recent<'r> = (u32, &'r str, Option<&'r str>);

    fn recent_bar(
        recent: &[Recent<'_>],
        extra: impl Fn(&mut Items<Part, Cmd>),
    ) -> MenuBar<Part, Cmd> {
        MenuBar::new().menu(Part::File, "File", |m| {
            m.command(Cmd::New);
            m.submenu(Part::Export, "Recent", |m| {
                for &(n, name, detail) in recent {
                    let entry = m.entry(OPEN, Doc(n), name);
                    if let Some(detail) = detail {
                        entry.detail(detail);
                    }
                }
                extra(m);
            });
        })
    }

    fn recent_model(recent: &[Recent<'_>], extra: impl Fn(&mut Items<Part, Cmd>)) -> Model {
        model_of(&recent_bar(recent, extra), &table(), &App::default())
    }

    fn submenu_items(model: &Model) -> &[ModelItem] {
        match &model.menus[0].items[1] {
            ModelItem::Submenu(menu) => &menu.items,
            other => panic!("not the Recent submenu: {other:?}"),
        }
    }

    fn entry_target(n: u32) -> Target {
        Target::Entry {
            family: id(Cmd::Open),
            key: OPEN.key(&Doc(n)),
        }
    }

    fn entry_item(model: &Model, n: u32) -> ModelCommand {
        model
            .commands()
            .into_iter()
            .find(|command| command.target == entry_target(n))
            .cloned()
            .unwrap_or_else(|| panic!("no entry {n}"))
    }

    #[test]
    fn entries_keep_their_titles_details_and_places() {
        let model = recent_model(
            &[(7, "notes.txt", Some("10:42")), (3, "plan.md", None)],
            |_| {},
        );
        let items = submenu_items(&model);
        let targets: Vec<Target> = items
            .iter()
            .filter_map(|item| match item {
                ModelItem::Command(command) => Some(command.target),
                _ => None,
            })
            .collect();
        assert_eq!(targets, [entry_target(7), entry_target(3)]);
        let notes = entry_item(&model, 7);
        assert_eq!(notes.title, "notes.txt — 10:42");
        assert_eq!(notes.shortcut, None);
        assert!(notes.enabled && notes.known);
        assert_eq!(notes.state, CommandState::Plain);
        assert_eq!(entry_item(&model, 3).title, "plan.md");
    }

    #[test]
    fn an_entrys_enablement_and_check_mark_are_its_own() {
        let model = recent_model(&[], |m| {
            m.entry(OPEN, Doc(1), "off").enablement(false);
            m.entry(OPEN, Doc(2), "checked").checked(Mark::On);
        });
        let off = entry_item(&model, 1);
        assert!(!off.enabled && off.known);
        let checked = entry_item(&model, 2);
        assert!(checked.enabled);
        assert_eq!(checked.state, CommandState::Checked(Mark::On));
    }

    #[test]
    fn an_entry_whose_handler_no_table_has_is_disabled() {
        const STRAY: Entries<Cmd, Doc> = Entries::new(Cmd::Missing);
        const WRONG_TYPE: Entries<Cmd, u64> = Entries::new(Cmd::Open);
        let model = recent_model(&[], |m| {
            m.entry(STRAY, Doc(1), "stray");
            m.entry(WRONG_TYPE, 1, "wrong type");
        });
        let items = submenu_items(&model);
        assert_eq!(items.len(), 2, "{items:?}");
        for item in items {
            let ModelItem::Command(command) = item else {
                panic!("not an entry: {item:?}");
            };
            assert!(!command.enabled && !command.known, "{command:?}");
        }
    }

    #[test]
    fn an_entry_runs_its_handler_with_its_argument() {
        let bar = recent_bar(&[(7, "notes.txt", None)], |_| {});
        let shape = bar.shape();
        let entry = shape
            .entry(id(Cmd::Open), OPEN.key(&Doc(7)))
            .unwrap_or_else(|| panic!("the entry is in the bar"));
        assert!(shape.entry(id(Cmd::Open), OPEN.key(&Doc(8))).is_none());
        let table = table();
        let handler = table
            .find_entries(entry.family)
            .unwrap_or_else(|| panic!("the table has the handler"));
        assert!(handler.takes(&entry.arg));
        let mut app = App::default();
        handler.run(&mut app, &entry.arg);
        assert_eq!(app.opened, Some(7));
    }

    #[test]
    fn a_new_list_of_entries_is_a_new_structure_and_new_text_is_not() {
        let structure = |recent: &[Recent<'_>]| recent_model(recent, |_| {}).structure();
        let base = structure(&[(1, "a", Some("10:00")), (2, "b", None)]);
        assert_eq!(
            base,
            structure(&[(1, "a renamed", Some("10:05")), (2, "b", Some("now"))]),
            "titles and details are patched"
        );
        for changed in [
            structure(&[(1, "a", Some("10:00"))]),
            structure(&[(1, "a", Some("10:00")), (2, "b", None), (3, "c", None)]),
            structure(&[(2, "b", None), (1, "a", Some("10:00"))]),
            structure(&[(1, "a", Some("10:00")), (4, "b", None)]),
        ] {
            assert_ne!(base, changed);
        }
        let marked = |enablement: bool, mark: Option<Mark>| {
            recent_model(&[], |m| {
                let entry = m.entry(OPEN, Doc(1), "a").enablement(enablement);
                if let Some(mark) = mark {
                    entry.checked(mark);
                }
            })
            .structure()
        };
        assert_eq!(marked(true, Some(Mark::Off)), marked(false, Some(Mark::On)));
        assert_eq!(marked(true, None), marked(false, None));
        assert_ne!(marked(true, None), marked(true, Some(Mark::Off)));
    }

    #[test]
    fn accelerator_text() {
        let text = |modifiers, key| accelerator(KeyboardShortcut::new(modifiers, key));
        assert_eq!(
            text(Modifiers::COMMAND, EguiKey::S).as_deref(),
            Some("Cmd+S")
        );
        assert_eq!(
            text(Modifiers::COMMAND | Modifiers::SHIFT, EguiKey::Z).as_deref(),
            Some("Cmd+Shift+Z")
        );
        assert_eq!(
            text(Modifiers::COMMAND | Modifiers::ALT, EguiKey::Num1).as_deref(),
            Some("Cmd+Alt+1")
        );
        assert_eq!(
            text(Modifiers::CTRL, EguiKey::F5).as_deref(),
            Some("Control+F5")
        );
        assert_eq!(
            text(Modifiers::COMMAND, EguiKey::Comma).as_deref(),
            Some("Cmd+Comma")
        );
        assert_eq!(
            text(Modifiers::COMMAND, EguiKey::OpenBracket).as_deref(),
            Some("Cmd+BracketLeft")
        );
        assert_eq!(
            text(Modifiers::NONE, EguiKey::ArrowUp).as_deref(),
            Some("ArrowUp")
        );
        assert_eq!(text(Modifiers::NONE, EguiKey::F24).as_deref(), Some("F24"));
        assert_eq!(text(Modifiers::NONE, EguiKey::F25), None);
        assert_eq!(text(Modifiers::COMMAND, EguiKey::Plus), None);
        assert_eq!(text(Modifiers::COMMAND, EguiKey::Questionmark), None);
    }
}
