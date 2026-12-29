//! The system menu bar on macOS, through muda: built from a bar's model when
//! its structure changes, and brought up to date item by item every frame.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash as _, Hasher as _};
use std::sync::{Arc, Mutex, Once};

use egui::Id;
use muda::accelerator::Accelerator;
use muda::{
    CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};

use super::declared::{Model, ModelCommand, ModelItem, ModelMenu, Shape, Stock, accelerator};
use crate::commands::{Declared, find_live};
use crate::overlay_input::Typing;
use crate::{CommandState, Problem, Shell};

/// The ids of the items clicked (or whose key equivalent was pressed) since
/// the last draw. muda calls the handler on the main thread, between passes.
static CLICKED: Mutex<Vec<MenuId>> = Mutex::new(Vec::new());
static HANDLER: Once = Once::new();

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

struct Bar {
    // Dropping the menu takes it off the screen.
    _menu: Menu,
    structure: u64,
    items: Vec<Synced>,
    ids: HashMap<MenuId, Id>,
}

enum Native {
    Plain(MenuItem),
    Check(CheckMenuItem),
}

struct Synced {
    id: Id,
    item: Native,
    title: String,
    enabled: bool,
    accelerator: Option<String>,
}

/// Runs the items clicked since the last draw, through the live tables, and
/// brings the bar up to date with `shape` as `app` has it now.
pub(super) fn dispatch<A>(
    shell: &Shell,
    typing: Typing,
    shape: &Shape,
    tables: (&[Declared<A>], &[usize]),
    app: &mut A,
) {
    // muda panics off the main thread. An eframe app draws on it; a test
    // harness may draw on a worker thread, where the system bar is left out.
    if objc2::MainThreadMarker::new().is_none() {
        return;
    }
    let ctx = shell.ctx();
    HANDLER.call_once(|| {
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            crate::sync::lock(&CLICKED).push(event.id);
            ctx.request_repaint();
        })));
    });
    let clicked = std::mem::take(&mut *crate::sync::lock(&CLICKED));
    for stock in clicked
        .iter()
        .filter_map(|clicked| Stock::of(clicked.as_ref()))
    {
        stock.run(ctx);
    }
    let ids: Vec<Id> = BAR.with_borrow(|bar| {
        bar.as_ref().map_or_else(Vec::new, |bar| {
            clicked
                .iter()
                .filter_map(|clicked| bar.ids.get(clicked).copied())
                .collect()
        })
    });
    for id in ids {
        if let Some(command) = find_live(shell, tables, id).cloned()
            && command.is_enabled(app)
        {
            command.activate(app, shell, typing);
        }
    }
    let model = shape.model(|id| find_live(shell, tables, id), app);
    report_unknown(ctx, &model);
    BAR.with_borrow_mut(|bar| {
        let structure = structure(&model);
        match bar {
            Some(bar) if bar.structure == structure => {}
            _ => *bar = Some(build(&model, structure)),
        }
        if let Some(bar) = bar {
            update(bar, &model);
        }
    });
}

fn report_unknown(ctx: &egui::Context, model: &Model) {
    for command in commands(model) {
        if !command.known {
            crate::report::report(ctx, Problem::UnknownCommand, Some(command.id), || {
                format!(
                    "menu bar item for {}: no live command table declares it; it is disabled",
                    command.title
                )
            });
        }
    }
}

/// Every command item of the model, the settings item first.
fn commands(model: &Model) -> Vec<&ModelCommand> {
    fn walk<'m>(items: &'m [ModelItem], out: &mut Vec<&'m ModelCommand>) {
        for item in items {
            match item {
                ModelItem::Command(command) => out.push(command),
                ModelItem::Submenu(menu) => walk(&menu.items, out),
                ModelItem::Separator | ModelItem::Label(_) => {}
            }
        }
    }
    let mut out: Vec<&ModelCommand> = model.settings.iter().collect();
    for menu in &model.menus {
        walk(&menu.items, &mut out);
    }
    out
}

/// What a change of needs a new menu: the menus, the items' kinds and
/// order, and the fixed text. Command titles, enablement, marks and
/// shortcuts are updated in place.
fn structure(model: &Model) -> u64 {
    fn hash_items(items: &[ModelItem], hasher: &mut impl std::hash::Hasher) {
        for item in items {
            match item {
                ModelItem::Command(command) => {
                    (0u8, command.id, command.state == CommandState::Plain).hash(hasher);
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
    model
        .settings
        .as_ref()
        .map(|settings| (settings.id, settings.state == CommandState::Plain))
        .hash(&mut hasher);
    for menu in &model.menus {
        (&menu.title, menu.items.len()).hash(&mut hasher);
        hash_items(&menu.items, &mut hasher);
    }
    hasher.finish()
}

fn append(menu: &Submenu, item: &dyn IsMenuItem) {
    if let Err(error) = menu.append(item) {
        log::warn!(target: "eggshell::menubar", "the system menu bar refused an item: {error}");
    }
}

fn build(model: &Model, structure: u64) -> Bar {
    let mut built = Built::default();
    let menu = Menu::new();
    let app = Submenu::new("App", true);
    append(&app, &PredefinedMenuItem::about(None, None));
    if let Some(settings) = &model.settings {
        append(&app, &PredefinedMenuItem::separator());
        built.command(&app, settings);
    }
    for item in [
        PredefinedMenuItem::separator(),
        PredefinedMenuItem::services(None),
        PredefinedMenuItem::separator(),
        PredefinedMenuItem::hide(None),
        PredefinedMenuItem::hide_others(None),
        PredefinedMenuItem::show_all(None),
    ] {
        append(&app, &item);
    }
    append(&app, &PredefinedMenuItem::separator());
    append(&app, &stock(Stock::Quit, &format!("Quit {}", app_name())));
    let window = Submenu::new("Window", true);
    append(&window, &PredefinedMenuItem::minimize(None));
    append(&window, &PredefinedMenuItem::zoom(None));
    let mut menus = vec![app];
    menus.extend(model.menus.iter().map(|menu| built.submenu(menu)));
    menus.push(window);
    for submenu in &menus {
        if let Err(error) = menu.append(submenu) {
            log::warn!(target: "eggshell::menubar", "the system menu bar refused a menu: {error}");
        }
    }
    if let Some(window) = menus.last() {
        window.set_as_windows_menu_for_nsapp();
    }
    menu.init_for_nsapp();
    Bar {
        _menu: menu,
        structure,
        items: built.items,
        ids: built.ids,
    }
}

fn stock(stock: Stock, title: &str) -> MenuItem {
    let accelerator = accelerator(stock.chord()).and_then(|text| text.parse::<Accelerator>().ok());
    MenuItem::with_id(MenuId::new(stock.id()), title, true, accelerator)
}

/// The application's name as macOS shows it in the app menu: its
/// executable's.
fn app_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.file_stem()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

#[derive(Default)]
struct Built {
    items: Vec<Synced>,
    ids: HashMap<MenuId, Id>,
}

impl Built {
    fn submenu(&mut self, menu: &ModelMenu) -> Submenu {
        let submenu = Submenu::new(&menu.title, true);
        for item in &menu.items {
            match item {
                ModelItem::Command(command) => self.command(&submenu, command),
                ModelItem::Separator => append(&submenu, &PredefinedMenuItem::separator()),
                ModelItem::Label(text) => append(&submenu, &MenuItem::new(text, false, None)),
                ModelItem::Submenu(menu) => {
                    let inner = self.submenu(menu);
                    append(&submenu, &inner);
                }
            }
        }
        submenu
    }

    /// Adds the item, set as the first update will set it.
    fn command(&mut self, menu: &Submenu, command: &ModelCommand) {
        let id = MenuId::new(format!(
            "eggshell-{}-{}",
            command.id.value(),
            self.items.len()
        ));
        let item = match command.state {
            CommandState::Plain => {
                let item = MenuItem::with_id(id.clone(), "", false, None);
                append(menu, &item);
                Native::Plain(item)
            }
            CommandState::Checked(_) | CommandState::Chosen(_) => {
                let item = CheckMenuItem::with_id(id.clone(), "", false, false, None);
                append(menu, &item);
                Native::Check(item)
            }
        };
        self.ids.insert(id, command.id);
        self.items.push(Synced {
            id: command.id,
            item,
            title: String::new(),
            enabled: false,
            accelerator: None,
        });
    }
}

/// Changes only what differs from what the bar shows.
fn update(bar: &mut Bar, model: &Model) {
    for (synced, command) in bar.items.iter_mut().zip(commands(model)) {
        if synced.id != command.id {
            continue;
        }
        if synced.title != command.title {
            match &synced.item {
                Native::Plain(item) => item.set_text(&command.title),
                Native::Check(item) => item.set_text(&command.title),
            }
            synced.title.clone_from(&command.title);
        }
        if synced.enabled != command.enabled {
            match &synced.item {
                Native::Plain(item) => item.set_enabled(command.enabled),
                Native::Check(item) => item.set_enabled(command.enabled),
            }
            synced.enabled = command.enabled;
        }
        let accelerator_text = command.shortcut.and_then(accelerator);
        if synced.accelerator != accelerator_text {
            let parsed = accelerator_text
                .as_deref()
                .and_then(|text| text.parse::<Accelerator>().ok());
            let set = match &synced.item {
                Native::Plain(item) => item.set_accelerator(parsed),
                Native::Check(item) => item.set_accelerator(parsed),
            };
            if let Err(error) = set {
                log::warn!(target: "eggshell::menubar", "the system menu bar refused a shortcut: {error}");
            }
            synced.accelerator = accelerator_text;
        }
        if let (Native::Check(item), CommandState::Checked(mark) | CommandState::Chosen(mark)) =
            (&synced.item, command.state)
        {
            // muda flips a check item itself when it is clicked.
            let checked = mark == crate::owned::Mark::On;
            if item.is_checked() != checked {
                item.set_checked(checked);
            }
        }
    }
}
