//! The application's menu bar (the `native-menubar` feature): File, Edit and
//! View declared once from the command table, as a `MenuBar`.
//!
//! On macOS the menus are in the system menu bar, after the app menu (About,
//! Settings…, Services, Hide, Quit) and before Window. Elsewhere, and on
//! macOS when run with `--in-window`, they are the in-window menu bar.
//!
//! Edit's items are the text field's own edits (`Command::text_edit`): type
//! in the field, select some text and use Edit's Cut, Copy, Paste, Select
//! All, Undo and Redo, from the menu or with their shortcuts. A menu item
//! gives the field its focus back and the field makes the edit.
//!
//! File's Settings… (Cmd+,) opens the settings dialog; on macOS it is in the
//! app menu instead. Show Grid is a checked command and the densities chosen
//! ones.
//!
//! File ▸ Open Recent lists the files New and Save made, most recent first,
//! each an entry of one handler with the file's id as its argument; opening
//! one moves it to the top. Clear Menu empties the list.

use eggshell_examples::common;

use eggshell_ui::overlay::{Modal, Shown};
use eggshell_ui::owned::Mark;
use eggshell_ui::owned::dialog::Dialog;
use eggshell_ui::owned::menubar::MenuBar;
use eggshell_ui::owned::text_field::Field;
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, Chord, Command, Commands, Entries, EntryCommand, TextEdit};
use egui::{Key, Modifiers};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Part {
    Page,
    Bar,
    File,
    Edit,
    View,
    OpenRecent,
    Export,
    Field,
    Log,
    Settings,
    Cmd(Cmd),
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Cmd {
    New,
    Save,
    OpenRecent,
    ClearRecent,
    Pdf,
    Png,
    Settings,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Grid,
    Compact,
    Comfortable,
}

/// Which menu bar the example shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bar {
    /// The system menu bar on macOS, the in-window bar elsewhere.
    #[default]
    Platform,
    /// The in-window bar everywhere.
    InWindow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// A file of the Open Recent list, by an id that stays with it as the list
/// changes.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct RecentId(pub u32);

pub const OPEN_RECENT: Entries<Cmd, RecentId> = Entries::new(Cmd::OpenRecent);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    pub id: RecentId,
    pub name: String,
    pub opened: String,
}

/// How many files Open Recent keeps.
const RECENT_KEPT: usize = 8;

pub struct State {
    pub bar: Bar,
    pub text: String,
    pub grid: bool,
    pub density: Density,
    pub settings: Shown,
    pub last: String,
    /// The Open Recent list, most recent first.
    pub recent: Vec<Recent>,
    /// How many files New and Save have made, which names the next.
    pub made: u32,
}

impl Default for State {
    fn default() -> Self {
        let recent = [
            (1, "notes.txt", "Today 10:42"),
            (2, "plan.md", "Yesterday"),
            (3, "budget.csv", "Monday"),
        ]
        .map(|(id, name, opened)| Recent {
            id: RecentId(id),
            name: name.to_owned(),
            opened: opened.to_owned(),
        });
        let made = recent.iter().map(|recent| recent.id.0).max().unwrap_or(0);
        Self {
            bar: Bar::default(),
            text: String::new(),
            grid: false,
            density: Density::default(),
            settings: Shown::default(),
            last: "nothing yet".to_owned(),
            made,
            recent: recent.into(),
        }
    }
}

impl State {
    /// Puts a new file at the top of Open Recent, `verb` saying how it was
    /// made.
    fn make(&mut self, verb: &str) {
        self.made += 1;
        let name = format!("Untitled {}.txt", self.made);
        self.last = format!("{verb} {name}");
        self.recent.insert(
            0,
            Recent {
                id: RecentId(self.made),
                name,
                opened: "Just now".to_owned(),
            },
        );
        self.recent.truncate(RECENT_KEPT);
    }

    /// Opens the file `id`, which moves it to the top of Open Recent.
    pub fn open_recent(&mut self, id: RecentId) {
        let Some(at) = self.recent.iter().position(|recent| recent.id == id) else {
            return;
        };
        let mut recent = self.recent.remove(at);
        self.last = format!("Opened {}", recent.name);
        recent.opened = "Just now".to_owned();
        self.recent.insert(0, recent);
    }
}

const COMMAND_ALT: Modifiers = Modifiers {
    alt: true,
    ..Modifiers::COMMAND
};

const NEW: Chord = Chord::new(Modifiers::COMMAND, Key::N).expect("not reserved");
const SAVE: Chord = Chord::new(Modifiers::COMMAND, Key::S).expect("not reserved");
const SETTINGS: Chord = Chord::new(Modifiers::COMMAND, Key::Comma).expect("not reserved");
const GRID: Chord = Chord::new(COMMAND_ALT, Key::G).expect("not reserved");
const COMPACT: Chord = Chord::new(COMMAND_ALT, Key::Num1).expect("not reserved");
const COMFORTABLE: Chord = Chord::new(COMMAND_ALT, Key::Num2).expect("not reserved");

pub fn commands() -> Commands<State> {
    Commands::new()
        .add(
            Cmd::New,
            Command::new("New", |state: &mut State| state.make("New")).shortcut(NEW),
        )
        .add(
            Cmd::Save,
            Command::new("Save", |state: &mut State| state.make("Saved")).shortcut(SAVE),
        )
        .add_entries(
            OPEN_RECENT,
            EntryCommand::new(|state: &mut State, id| state.open_recent(id)),
        )
        .add(
            Cmd::ClearRecent,
            Command::new("Clear Menu", |state: &mut State| state.recent.clear())
                .enabled(|state| !state.recent.is_empty()),
        )
        .add(
            Cmd::Pdf,
            Command::new("PDF", |state: &mut State| state.last = "PDF".to_owned()),
        )
        .add(
            Cmd::Png,
            Command::new("PNG", |state: &mut State| state.last = "PNG".to_owned()),
        )
        .add(
            Cmd::Settings,
            Command::new("Settings…", |state: &mut State| {
                state.settings = Shown::Open
            })
            .shortcut(SETTINGS),
        )
        .add(Cmd::Undo, Command::text_edit(TextEdit::Undo))
        .add(Cmd::Redo, Command::text_edit(TextEdit::Redo))
        .add(Cmd::Cut, Command::text_edit(TextEdit::Cut))
        .add(Cmd::Copy, Command::text_edit(TextEdit::Copy))
        .add(Cmd::Paste, Command::text_edit(TextEdit::Paste))
        .add(Cmd::SelectAll, Command::text_edit(TextEdit::SelectAll))
        .add(
            Cmd::Grid,
            Command::new("Show Grid", |state: &mut State| state.grid = !state.grid)
                .checked(|state| Mark::from(state.grid))
                .shortcut(GRID),
        )
        .add(
            Cmd::Compact,
            Command::new("Compact", |state: &mut State| {
                state.density = Density::Compact;
            })
            .chosen(|state| Mark::from(state.density == Density::Compact))
            .shortcut(COMPACT),
        )
        .add(
            Cmd::Comfortable,
            Command::new("Comfortable", |state: &mut State| {
                state.density = Density::Comfortable;
            })
            .chosen(|state| Mark::from(state.density == Density::Comfortable))
            .shortcut(COMFORTABLE),
        )
}

pub fn menus(state: &State) -> MenuBar<Part, Cmd> {
    MenuBar::new()
        .menu(Part::File, "File", |m| {
            m.command(Cmd::New);
            m.submenu(Part::OpenRecent, "Open Recent", |m| {
                for recent in &state.recent {
                    m.entry(OPEN_RECENT, recent.id, &recent.name)
                        .detail(&recent.opened);
                }
                if !state.recent.is_empty() {
                    m.separator();
                }
                m.command(Cmd::ClearRecent);
            });
            m.submenu(Part::Export, "Export", |m| {
                m.command(Cmd::Pdf);
                m.command(Cmd::Png);
            });
            m.separator();
            m.command(Cmd::Save);
            m.separator();
            m.settings(Cmd::Settings);
        })
        .menu(Part::Edit, "Edit", |m| {
            m.command(Cmd::Undo);
            m.command(Cmd::Redo);
            m.separator();
            m.command(Cmd::Cut);
            m.command(Cmd::Copy);
            m.command(Cmd::Paste);
            m.command(Cmd::SelectAll);
        })
        .menu(Part::View, "View", |m| {
            m.command(Cmd::Grid);
            m.separator();
            m.label("Density");
            m.command(Cmd::Compact);
            m.command(Cmd::Comfortable);
        })
}

/// ```html
/// <div class="flex flex-col items-start gap-4 p-4">
///   <Menubar>…File, Edit, View…</Menubar>
///   <Input class="w-[320px]" />
///   <p>Last: …</p>
/// </div>
/// ```
pub fn view<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State) {
    b.commands(&commands(), state);
    b.div_with_key(
        Part::Page,
        tw().flex().flex_col().items_start().gap(4.0).p(4.0),
        |s| {
            match state.bar {
                Bar::Platform => s.app_menubar(Part::Bar).show(&menus(state)),
                Bar::InWindow => s.app_menubar(Part::Bar).in_window().show(&menus(state)),
            }
            s.text_field_with(
                Part::Field,
                Field::singleline(&state.text)
                    .named("Text")
                    .placeholder("Type, then try the Edit menu"),
            )
            .classes(tw().w_px(320.0))
            .on_change(|state: &mut State, text| state.text = text);
            let last = &state.last;
            let grid = if state.grid { "on" } else { "off" };
            s.text_with_key(
                Part::Log,
                tw(),
                format!("Last: {last}; grid {grid}; {:?}", state.density),
            );
        },
    );
    settings(b, state);
}

fn settings(b: &mut Builder<'_, '_, State>, state: &State) {
    b.overlay(Part::Settings)
        .modal(Modal::Center)
        .shown(state.settings)
        .on_dismiss(|state: &mut State| state.settings = Shown::Closed)
        .dialog(
            Dialog::new("Settings").description("The application's settings would be here."),
            |d| {
                d.footer(|f| {
                    f.default("Done", |button| {
                        button.on_click(|state: &mut State| state.settings = Shown::Closed);
                    })
                });
            },
        );
}

fn main() -> eframe::Result {
    let bar = if std::env::args().any(|arg| arg == "--in-window") {
        Bar::InWindow
    } else {
        Bar::Platform
    };
    let result = common::run(
        "app_menubar",
        State {
            bar,
            ..State::default()
        },
        view,
    );
    // An AppKit `terminate:` exits inside the event loop, so this line shows
    // only when Quit went through eframe's close.
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("app_menubar: closed through eframe");
    result
}
