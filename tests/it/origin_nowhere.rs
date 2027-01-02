//! The focus origin once focus has left a text field for nowhere (#849): Esc
//! or a press that takes no focus ends the field's turn, so the app's own
//! command for an editing chord runs, while an open menu, a command button
//! and a closing menu still keep the field the origin (#845).

use eggshell_ui::owned::menubar::MenuBar;
use eggshell_ui::owned::text_field::Field;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Focused, Target};
use eggshell_ui::{Builder, Chord, Command, Commands};
use egui::{Key, Modifiers, Role, vec2};

use eggshell_examples::common;

use crate::support;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Part {
    Page,
    Bar,
    Edit,
    Field,
    Canvas,
    Button,
    Palette,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Cmd {
    Undo,
    Search,
}

#[derive(Default)]
struct App {
    text: String,
    undos: usize,
    palette: bool,
}

const UNDO: Chord = Chord::new(Modifiers::COMMAND, Key::Z).expect("not reserved");
const SEARCH: Chord = Chord::new(Modifiers::COMMAND, Key::K).expect("not reserved");

fn commands() -> Commands<App> {
    Commands::new()
        .add(
            Cmd::Undo,
            Command::new("Undo", |app: &mut App| app.undos += 1).shortcut(UNDO),
        )
        .add(
            Cmd::Search,
            Command::new("Search", |app: &mut App| app.palette = true).shortcut(SEARCH),
        )
}

fn menus() -> MenuBar<Part, Cmd> {
    MenuBar::new().menu(Part::Edit, "Edit", |m| {
        m.command(Cmd::Undo);
    })
}

fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    let table = commands();
    b.commands(&table, app);
    b.div_with_key(
        Part::Page,
        tw().flex().flex_col().items_start().gap(4.0).p(4.0),
        |s| {
            s.app_menubar(Part::Bar).in_window().show(&menus());
            s.text_field_with(Part::Field, Field::singleline(&app.text).named("Text"))
                .classes(tw().w_px(240.0))
                .on_change(|app: &mut App, text| app.text = text);
            s.div_with_key(
                Part::Canvas,
                tw().w_px(200.0).h_px(80.0).bg(egui::Color32::LIGHT_GRAY),
                |_| {},
            );
            s.button(Part::Button, "Undo").command(Cmd::Undo);
        },
    );
    b.command_dialog(Part::Palette)
        .shown(app.palette)
        .on_dismiss(|app: &mut App| app.palette = false)
        .named("Command palette")
        .items(|items| items.command_group("Actions", &table, app));
}

/// Types `hello` into the field, which keeps the focus.
fn typed() -> Driver<App> {
    let mut d = support::driver(
        vec2(640.0, 480.0),
        common::base_text(egui::Theme::Light),
        App::default(),
        view,
    )
    .build();
    d.frames(4);
    d.click(d.path(Part::Page).at(Part::Field)).settle();
    d.type_text("hello").settle();
    assert_eq!(d.app().text, "hello", "precondition: typed into the field");
    assert!(in_field(&d), "precondition: the field has focus");
    d
}

fn in_field(d: &Driver<App>) -> bool {
    matches!(
        d.focused(),
        Some(Focused::Widget { within: Some(within) }) if within.ends_with("/Field")
    )
}

fn origin_is_the_field(d: &Driver<App>) -> bool {
    d.shell()
        .focus_origin()
        .is_some_and(|origin| origin.is_text() && origin.path().ends_with("/Field"))
}

fn undo_in_the_menu(d: &mut Driver<App>) {
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    d.click(Target::role(Role::MenuItem, "Undo")).settle();
}

/// Asserts that focus is nowhere and no field is the origin.
fn let_go(d: &Driver<App>) {
    assert_eq!(d.focused(), None, "precondition: focus is nowhere");
    assert!(
        d.shell().focus_origin().is_none(),
        "no origin once the field let go: {:?}",
        d.shell().focus_origin()
    );
}

#[test]
fn escape_out_of_a_field_then_the_chord_runs_the_apps_undo() {
    let mut d = typed();
    d.press(Key::Escape).settle();
    let_go(&d);
    d.press(UNDO).settle();
    assert_eq!(d.app().undos, 1, "the app's Undo ran");
    assert_eq!(d.app().text, "hello", "the field took nothing back");
}

#[test]
fn enter_in_a_field_lets_it_go_as_escape_does() {
    let mut d = typed();
    d.press(Key::Enter).settle();
    let_go(&d);
    d.press(UNDO).settle();
    assert_eq!(d.app().undos, 1, "the app's Undo ran");
}

#[test]
fn escape_out_of_a_field_then_the_menus_undo_is_the_apps() {
    let mut d = typed();
    d.press(Key::Escape).settle();
    let_go(&d);
    undo_in_the_menu(&mut d);
    assert_eq!(d.app().undos, 1, "the app's Undo ran");
    assert_eq!(d.app().text, "hello", "the field took nothing back");
}

#[test]
fn escape_out_of_a_field_then_the_system_bars_undo_is_the_apps() {
    let mut d = typed();
    d.press(Key::Escape).settle();
    let_go(&d);
    d.choose_in_system_bar(Cmd::Undo).settle();
    assert_eq!(d.app().undos, 1, "the app's Undo ran");
    assert_eq!(d.app().text, "hello", "the field took nothing back");
}

#[test]
fn a_press_on_a_canvas_then_the_menu_and_the_chord_run_the_apps_undo() {
    let mut d = typed();
    d.click(d.path(Part::Page).at(Part::Canvas)).settle();
    let_go(&d);
    undo_in_the_menu(&mut d);
    assert_eq!(d.app().undos, 1, "the menu ran the app's Undo");
    d.press(UNDO).settle();
    assert_eq!(d.app().undos, 2, "the chord ran the app's Undo");
    assert_eq!(d.app().text, "hello", "the field took nothing back");
}

#[test]
fn with_the_field_focused_every_path_undoes_in_the_field() {
    for path in ["chord", "menu", "system bar", "button", "palette"] {
        let mut d = typed();
        match path {
            "chord" => {
                d.press(UNDO).settle();
            }
            "menu" => undo_in_the_menu(&mut d),
            "system bar" => {
                d.choose_in_system_bar(Cmd::Undo).settle();
            }
            "palette" => {
                d.press(SEARCH).settle();
                assert!(
                    d.exists(Target::role(Role::Dialog, "Command palette")),
                    "precondition: the palette is open"
                );
                d.type_text("Undo").settle();
                d.press(Key::Enter).settle();
                assert!(
                    !d.app().palette,
                    "precondition: the pick closed the palette"
                );
            }
            _ => {
                d.click(d.path(Part::Page).at(Part::Button));
                d.frames(8).settle();
            }
        }
        assert_eq!(d.app().undos, 0, "{path}: the app's Undo did not run");
        assert_eq!(d.app().text, "", "{path}: the field took the typing back");
    }
}

#[test]
fn the_field_stays_the_origin_after_a_command_button() {
    let mut d = typed();
    d.click(d.path(Part::Page).at(Part::Button));
    d.frames(8).settle();
    assert!(
        origin_is_the_field(&d),
        "the button kept the field: {:?}",
        d.shell().focus_origin()
    );
}

#[test]
fn a_menu_closed_by_escape_or_its_trigger_hands_the_field_back() {
    for close in ["escape", "trigger"] {
        let mut d = typed();
        d.click(Target::role(Role::MenuItem, "Edit")).settle();
        assert!(
            d.exists(Target::role(Role::MenuItem, "Undo")),
            "{close}: precondition: the menu is open"
        );
        assert!(origin_is_the_field(&d), "{close}: the open menu keeps it");
        match close {
            "escape" => {
                d.press(Key::Escape).settle();
            }
            _ => {
                d.click(Target::role(Role::MenuItem, "Edit")).settle();
            }
        }
        assert!(
            origin_is_the_field(&d),
            "{close}: the field is still the origin: {:?}",
            d.shell().focus_origin()
        );
        undo_in_the_menu(&mut d);
        assert_eq!(d.app().undos, 0, "{close}: the app's Undo did not run");
        assert_eq!(d.app().text, "", "{close}: the field took the typing back");
    }
}
