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

use eggshell_examples::common;

use eggshell_ui::overlay::{Modal, Shown};
use eggshell_ui::owned::Mark;
use eggshell_ui::owned::dialog::Dialog;
use eggshell_ui::owned::menubar::MenuBar;
use eggshell_ui::owned::text_field::Field;
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, Chord, Command, Commands, TextEdit};
use egui::{Key, Modifiers};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Part {
    Page,
    Bar,
    File,
    Edit,
    View,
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

#[derive(Default)]
pub struct State {
    pub bar: Bar,
    pub text: String,
    pub grid: bool,
    pub density: Density,
    pub settings: Shown,
    pub last: Option<&'static str>,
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
            Command::new("New", |state: &mut State| state.last = Some("New")).shortcut(NEW),
        )
        .add(
            Cmd::Save,
            Command::new("Save", |state: &mut State| state.last = Some("Save")).shortcut(SAVE),
        )
        .add(
            Cmd::Pdf,
            Command::new("PDF", |state: &mut State| state.last = Some("PDF")),
        )
        .add(
            Cmd::Png,
            Command::new("PNG", |state: &mut State| state.last = Some("PNG")),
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

pub fn menus() -> MenuBar<Part, Cmd> {
    MenuBar::new()
        .menu(Part::File, "File", |m| {
            m.command(Cmd::New);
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
                Bar::Platform => s.app_menubar(Part::Bar).show(&menus()),
                Bar::InWindow => s.app_menubar(Part::Bar).in_window().show(&menus()),
            }
            s.text_field_with(
                Part::Field,
                Field::singleline(&state.text)
                    .named("Text")
                    .placeholder("Type, then try the Edit menu"),
            )
            .classes(tw().w_px(320.0))
            .on_change(|state: &mut State, text| state.text = text);
            let last = state.last.unwrap_or("nothing yet");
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
