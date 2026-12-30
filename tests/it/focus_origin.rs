//! `Shell::focus_origin`: what had focus when a command was activated, the
//! same from a shortcut, the system menu bar and the in-window bar, and the
//! field rule an in-window item follows, and the enablement the origin's
//! text field decides (#845).

use std::cell::RefCell;
use std::collections::HashMap;

use eggshell_ui::overlay::Nav;
use eggshell_ui::owned::menubar::MenuBar;
use eggshell_ui::owned::text_field::Field;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, FakeClipboard, Target};
use eggshell_ui::{Builder, Chord, Command, Commands, Shell, TextEdit};
use egui::{Id, Key, Modifiers, Role, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use eggshell_examples::common;

use crate::support;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Part {
    Page,
    Bar,
    Edit,
    Field,
    List,
    Row(u8),
    Canvas,
    Button,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Cmd {
    Copy,
    Where,
    Cut,
    Undo,
    SelectAll,
    Paste,
    Shout,
}

/// What a handler saw of the focus origin.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Seen {
    node: Id,
    path: String,
    text: bool,
}

#[derive(Default)]
struct App {
    /// Whether the app's bar is the platform's, so the system bar's model
    /// is made, rather than the in-window bar on every platform.
    system: bool,
    text: String,
    seen: Vec<Option<Seen>>,
    copied: usize,
    /// The ids the build gave the nodes, by key, as `b.id_of` has them.
    ids: RefCell<HashMap<Part, Id>>,
}

const WHERE: Chord = Chord::new(
    Modifiers {
        alt: true,
        ..Modifiers::COMMAND
    },
    Key::O,
)
.expect("not reserved");
const COPY: Chord = Chord::new(Modifiers::COMMAND, Key::C).expect("not reserved");

fn see(app: &mut App, shell: &Shell) {
    app.seen.push(shell.focus_origin().map(|origin| Seen {
        node: origin.node(),
        path: origin.path().to_owned(),
        text: origin.is_text(),
    }));
}

fn commands() -> Commands<App> {
    Commands::new()
        .add(
            Cmd::Copy,
            Command::new("Copy", |app: &mut App| app.copied += 1).shortcut(COPY),
        )
        .add(
            Cmd::Where,
            Command::with_shell("Where", see).shortcut(WHERE),
        )
        .add(Cmd::Cut, Command::text_edit(TextEdit::Cut))
        .add(Cmd::Undo, Command::text_edit(TextEdit::Undo))
        .add(Cmd::SelectAll, Command::text_edit(TextEdit::SelectAll))
        .add(Cmd::Paste, Command::text_edit(TextEdit::Paste))
        .add(
            Cmd::Shout,
            Command::new("Shout", |app: &mut App| app.text.make_ascii_uppercase())
                .enabled_with_shell(|_, shell| {
                    shell.focus_origin().is_some_and(|origin| origin.is_text())
                }),
        )
}

fn menus() -> MenuBar<Part, Cmd> {
    MenuBar::new().menu(Part::Edit, "Edit", |m| {
        m.command(Cmd::Copy);
        m.command(Cmd::Where);
        m.command(Cmd::Cut);
        m.command(Cmd::Undo);
        m.command(Cmd::SelectAll);
        m.command(Cmd::Paste);
        m.command(Cmd::Shout);
    })
}

fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    b.commands(&commands(), app);
    b.div_with_key(
        Part::Page,
        tw().flex().flex_col().items_start().gap(4.0).p(4.0),
        |s| {
            if app.system {
                s.app_menubar(Part::Bar).show(&menus());
            } else {
                s.app_menubar(Part::Bar).in_window().show(&menus());
            }
            app.ids
                .borrow_mut()
                .insert(Part::Field, s.id_of(Part::Field));
            s.text_field_with(Part::Field, Field::singleline(&app.text).named("Text"))
                .classes(tw().w_px(240.0))
                .on_change(|app: &mut App, text| app.text = text);
            s.div_with_key(Part::List, tw().flex().flex_row().gap(2.0), |s| {
                for row in 0..3 {
                    app.ids
                        .borrow_mut()
                        .insert(Part::Row(row), s.id_of(Part::Row(row)));
                    s.button(Part::Row(row), format!("Row {row}"))
                        .on_click(|_| {});
                }
            })
            .nav(Nav::Row);
            s.div_with_key(
                Part::Canvas,
                tw().w_px(200.0).h_px(80.0).bg(egui::Color32::LIGHT_GRAY),
                |_| {},
            );
            s.button(Part::Button, "Where").command(Cmd::Where);
        },
    );
}

fn driver() -> Driver<App> {
    driver_of(App::default())
}

fn driver_of(app: App) -> Driver<App> {
    let mut d = support::driver(
        vec2(640.0, 480.0),
        common::base_text(egui::Theme::Light),
        app,
        view,
    )
    .build();
    d.frames(4);
    d
}

fn id(d: &Driver<App>, part: Part) -> Id {
    d.app().ids.borrow()[&part]
}

/// Types `text` into the field, which keeps the focus.
fn typed(text: &str) -> Driver<App> {
    let mut d = driver();
    let field = d.path(Part::Page).at(Part::Field);
    d.click(field).settle();
    d.type_text(text).settle();
    assert_eq!(d.app().text, text, "precondition: typed into the field");
    d
}

/// The text egui copied in the last frame.
fn copied_now(d: &Driver<App>) -> Vec<String> {
    d.harness()
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The text egui copied over the next `frames` frames.
fn copied(d: &mut Driver<App>, frames: usize) -> Vec<String> {
    let mut copied = Vec::new();
    for _ in 0..frames {
        d.harness_mut().step();
        copied.extend(copied_now(d));
    }
    copied
}

/// Opens Edit and clicks Copy, frame by frame, and returns what egui copied.
fn copy_from_the_menu(d: &mut Driver<App>) -> Vec<String> {
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    let item = d.rect(Target::role(Role::MenuItem, "Copy")).center();
    d.harness_mut().hover_at(item);
    for pressed in [true, false] {
        d.harness_mut().event(egui::Event::PointerButton {
            pos: item,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        d.harness_mut().step();
    }
    copied(d, 8)
}

fn choose(d: &mut Driver<App>, menu: &str, item: &str) {
    d.click(Target::role(Role::MenuItem, menu)).settle();
    d.click(Target::role(Role::MenuItem, item)).settle();
}

/// The origin seen by the keyboard, the system bar and the in-window bar, in
/// that order, with nothing moved in between but what each path moves.
fn seen_on_every_path(d: &mut Driver<App>) -> Vec<Option<Seen>> {
    d.press(WHERE).settle();
    d.choose_in_system_bar(Cmd::Where).settle();
    choose(d, "Edit", "Where");
    std::mem::take(&mut d.app_mut().seen)
}

#[test]
fn a_handler_sees_the_field_on_every_path() {
    let mut d = typed("hello");
    let seen = seen_on_every_path(&mut d);
    assert_eq!(seen.len(), 3, "each path ran the command once: {seen:?}");
    let Some(first) = seen[0].clone() else {
        panic!("the keyboard saw no origin: {seen:?}");
    };
    assert!(first.text, "a text field had the keyboard: {first:?}");
    assert_eq!(first.node, id(&d, Part::Field), "{first:?}");
    assert!(first.path.ends_with("/Field"), "{first:?}");
    assert!(
        seen.iter().all(|seen| seen.as_ref() == Some(&first)),
        "every path saw the same: {seen:?}"
    );
}

#[test]
fn a_focused_row_reports_the_id_the_app_built_it_with() {
    let mut d = driver();
    let row = d.path(Part::Page).at(Part::List).at(Part::Row(1));
    d.tab_to(row);
    let seen = seen_on_every_path(&mut d);
    let expected = Some(Seen {
        node: id(&d, Part::Row(1)),
        path: d
            .frame()
            .nodes()
            .find(|node| node.id() == Some(id(&d, Part::Row(1))))
            .map(|node| node.path().to_owned())
            .unwrap_or_default(),
        text: false,
    });
    assert!(
        expected
            .as_ref()
            .is_some_and(|seen| seen.path.ends_with("Row(1)")),
        "precondition: the row is in the frame: {expected:?}"
    );
    assert_eq!(seen, vec![expected.clone(), expected.clone(), expected]);
}

#[test]
fn a_press_on_an_unfocusable_canvas_leaves_no_origin() {
    let mut d = typed("hello");
    d.click(d.path(Part::Page).at(Part::Canvas)).settle();
    assert!(d.shell().focus_origin().is_none());
    choose(&mut d, "Edit", "Where");
    assert_eq!(d.app().seen, vec![None]);
}

#[test]
fn a_command_button_keeps_the_field_as_the_origin() {
    let mut d = typed("hello");
    d.click(d.path(Part::Page).at(Part::Button)).settle();
    let seen = &d.app().seen;
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(
        seen[0]
            .as_ref()
            .is_some_and(|seen| seen.text && seen.node == id(&d, Part::Field)),
        "{seen:?}"
    );
}

#[test]
fn in_window_copy_reaches_the_field_focused_before_the_menu() {
    let mut d = typed("hello");
    d.select_all().settle();
    assert_eq!(copy_from_the_menu(&mut d), ["hello"], "the field copied");
    assert_eq!(d.app().copied, 0, "the app's Copy did not run");
}

#[test]
fn in_window_copy_runs_the_apps_command_with_no_field() {
    let mut d = typed("hello");
    d.select_all().settle();
    d.click(d.path(Part::Page).at(Part::Canvas)).settle();
    assert!(
        copy_from_the_menu(&mut d).is_empty(),
        "the field copied nothing"
    );
    assert_eq!(d.app().copied, 1, "the app's Copy ran");
}

#[test]
fn system_bar_copy_reaches_the_focused_field() {
    let mut d = typed("hello");
    d.select_all().settle();
    d.choose_in_system_bar(Cmd::Copy);
    let mut copies = copied_now(&d);
    copies.extend(copied(&mut d, 4));
    assert_eq!(copies, ["hello"], "the field copied");
    assert_eq!(d.app().copied, 0, "the app's Copy did not run");
}

/// Whether each item, by its title, is enabled in the in-window Edit menu,
/// which it opens.
fn in_window_enabled<const N: usize>(d: &mut Driver<App>, items: [&str; N]) -> [bool; N] {
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    items.map(|item| {
        !d.harness()
            .get_by_role_and_label(Role::MenuItem, item)
            .accesskit_node()
            .data()
            .is_disabled()
    })
}

/// Whether each command's item is enabled in the system bar's model.
fn system_enabled<const N: usize>(d: &Driver<App>, items: [Cmd; N]) -> [Option<bool>; N] {
    items.map(|item| d.system_bar_enabled(item))
}

/// A driver whose field has focus and holds `text`, with the system bar's
/// model made (`system`) or the in-window bar on every platform.
fn focused_with(system: bool, text: &str) -> Driver<App> {
    let mut d = driver_of(App {
        system,
        ..App::default()
    });
    d.click(d.path(Part::Page).at(Part::Field)).settle();
    if !text.is_empty() {
        d.type_text(text).settle();
    }
    assert_eq!(d.app().text, text, "precondition: the field holds the text");
    d
}

#[test]
fn cut_and_copy_are_enabled_only_while_the_field_has_a_selection() {
    let mut d = focused_with(false, "hello");
    assert_eq!(in_window_enabled(&mut d, ["Cut", "Copy"]), [false, false]);
    let mut d = focused_with(false, "hello");
    d.select_all().settle();
    assert_eq!(in_window_enabled(&mut d, ["Cut", "Copy"]), [true, true]);
}

#[test]
fn the_system_bar_greys_cut_and_copy_the_same() {
    let mut d = focused_with(true, "hello");
    assert_eq!(
        system_enabled(&d, [Cmd::Cut, Cmd::Copy]),
        [Some(false), Some(false)]
    );
    d.select_all().settle();
    assert_eq!(
        system_enabled(&d, [Cmd::Cut, Cmd::Copy]),
        [Some(true), Some(true)]
    );
}

#[test]
fn undo_is_enabled_once_the_field_has_an_edit_to_take_back() {
    let mut d = focused_with(false, "");
    assert_eq!(in_window_enabled(&mut d, ["Undo"]), [false]);
    let mut d = focused_with(false, "hello");
    assert_eq!(in_window_enabled(&mut d, ["Undo"]), [true]);
    let mut d = focused_with(true, "");
    assert_eq!(system_enabled(&d, [Cmd::Undo]), [Some(false)]);
    d.type_text("hello").settle();
    assert_eq!(system_enabled(&d, [Cmd::Undo]), [Some(true)]);
}

#[test]
fn select_all_is_disabled_in_an_empty_field() {
    let mut d = focused_with(false, "");
    assert_eq!(in_window_enabled(&mut d, ["Select All"]), [false]);
    let mut d = focused_with(false, "hello");
    assert_eq!(in_window_enabled(&mut d, ["Select All"]), [true]);
    let d = focused_with(true, "");
    assert_eq!(system_enabled(&d, [Cmd::SelectAll]), [Some(false)]);
}

#[test]
fn enabled_with_shell_reads_the_origin() {
    let mut d = focused_with(false, "hello");
    assert_eq!(in_window_enabled(&mut d, ["Shout"]), [true]);
    let mut d = focused_with(false, "hello");
    d.click(d.path(Part::Page).at(Part::Canvas)).settle();
    assert_eq!(in_window_enabled(&mut d, ["Shout", "Copy"]), [false, true]);
    let mut d = focused_with(true, "hello");
    assert_eq!(system_enabled(&d, [Cmd::Shout]), [Some(true)]);
    d.click(d.path(Part::Page).at(Part::Canvas)).settle();
    assert_eq!(system_enabled(&d, [Cmd::Shout]), [Some(false)]);
}

#[test]
fn paste_is_enabled_while_the_clipboard_holds_text() {
    let mut d = focused_with(true, "hello");
    let fake = FakeClipboard::default();
    d.layout()
        .set_clipboard(Some(std::sync::Arc::new(fake.clone())));
    d.frames(2);
    assert_eq!(system_enabled(&d, [Cmd::Paste]), [Some(false)]);
    fake.set_text("more");
    d.frames(2);
    assert_eq!(system_enabled(&d, [Cmd::Paste]), [Some(true)]);
    let mut d = focused_with(false, "hello");
    d.layout()
        .set_clipboard(Some(std::sync::Arc::new(FakeClipboard::default())));
    assert_eq!(in_window_enabled(&mut d, ["Paste"]), [false]);
}
