//! A menu bar declared once, from the ids of the application's commands: the
//! in-window bar's menus, and with the `native-menubar` feature the system
//! menu bar on macOS.

use egui::{Id, Key as EguiKey, KeyboardShortcut};

use crate::key::child_id_ref;
use crate::{Command, CommandState, Key};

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
/// so a command appears at most once in a menu.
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

    /// An item that opens a submenu under `key`, saying `title`, holding
    /// what `items` adds.
    pub fn submenu(&mut self, key: M, title: impl Into<String>, items: impl FnOnce(&mut Self)) {
        self.items
            .push(Item::Submenu(Menu::new(key, title.into(), items)));
    }
}

/// A [`MenuBar`] with its command ids hashed, as the tables know them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Shape {
    pub(crate) menus: Vec<ShapeMenu>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ShapeMenu {
    pub(crate) title: String,
    pub(crate) items: Vec<ShapeItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ShapeItem {
    Command {
        id: Id,
        readable: String,
        settings: bool,
    },
    Separator,
    Label(String),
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

/// A command's item: from the table, or, for an id no live table declares,
/// disabled and saying the id.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModelCommand {
    pub(crate) id: Id,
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

    /// The model of the bar: each command looked up with `find` and read
    /// from `app`.
    pub(crate) fn model<'c, A: 'c>(
        &self,
        find: impl Fn(Id) -> Option<&'c Command<A>>,
        (app, enabled): (&A, Enabled<'_, A>),
    ) -> Model {
        let lookup = |id, readable: &str| command(&find, (app, enabled), id, readable);
        let mut settings = None;
        let menus = self
            .menus
            .iter()
            .map(|menu| model_menu(menu, &lookup, &mut settings))
            .collect();
        Model { menus, settings }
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
            id,
            title: command.title().to_owned(),
            shortcut: command.get_shortcut(),
            enabled: enabled(command),
            state: command.state(app),
            known: true,
        },
        None => ModelCommand {
            id,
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
    command: &dyn Fn(Id, &str) -> ModelCommand,
    settings: &mut Option<ModelCommand>,
) -> ModelMenu {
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
            ShapeItem::Submenu(menu) => {
                items.push(ModelItem::Submenu(model_menu(menu, command, settings)));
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
    use crate::{Chord, Commands, TextEdit};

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
    }

    #[derive(Default)]
    struct App {
        grid: bool,
        saved: bool,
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
        bar().shape().model(
            |id| table.find(id),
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
            .find(|command| command.id == id(cmd))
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
        assert!(matches!(&file[0], ModelItem::Command(c) if c.id == id(Cmd::New)));
        assert!(
            matches!(&file[1], ModelItem::Submenu(menu) if menu.title == "Export"
                && matches!(&menu.items[..], [ModelItem::Command(c)] if c.id == id(Cmd::Pdf)))
        );
        assert_eq!(file[2], ModelItem::Separator);
        assert!(matches!(&file[3], ModelItem::Command(c) if c.id == id(Cmd::Save)));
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
        assert_eq!(settings.id, id(Cmd::Settings));
        assert_eq!(settings.title, "Settings…");
        let file = &model.menus[0].items;
        assert_eq!(file.len(), 4, "{file:?}");
        assert!(matches!(file.last(), Some(ModelItem::Command(c)) if c.id == id(Cmd::Save)));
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
