//! The `app_menubar` example (`owned::menubar::MenuBar`, `AppExt::app_menubar`)
//! through the real path: the declared bar in the window, its text edits
//! reaching the field that had focus, its settings item, and the chords the
//! macOS menus keep.

use std::sync::Arc;

use eggshell_ui::overlay::Shown;
use eggshell_ui::owned::menubar::MenuBar;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, FakeClipboard, Focused, Target};
use eggshell_ui::{Builder, Chord, Command, Commands, Problem};
use egui::{Key, Modifiers, Role, vec2};

use eggshell_examples::common;

use crate::support;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/app_menubar.rs"]
mod example;

use example::{Bar, Part, State};

fn driver(bar: Bar) -> (Driver<State>, FakeClipboard) {
    let fake = FakeClipboard::default();
    let state = State {
        bar,
        ..State::default()
    };
    let mut d = support::driver(
        vec2(640.0, 480.0),
        common::base_text(egui::Theme::Light),
        state,
        example::view,
    )
    .build();
    d.layout().set_clipboard(Some(Arc::new(fake.clone())));
    d.frames(4);
    (d, fake)
}

fn field(d: &Driver<State>) -> eggshell_ui::testing::Path {
    d.path(Part::Page).at(Part::Field)
}

fn in_field(d: &Driver<State>) -> bool {
    matches!(
        d.focused(),
        Some(Focused::Widget { within: Some(within) }) if within.ends_with("/Field")
    )
}

/// Opens `menu` on the bar and activates its item `item`.
fn choose(d: &mut Driver<State>, menu: &str, item: &str) {
    d.click(Target::role(Role::MenuItem, menu)).settle();
    d.click(Target::role(Role::MenuItem, item)).settle();
}

fn typed(text: &str) -> (Driver<State>, FakeClipboard) {
    let (mut d, fake) = driver(Bar::InWindow);
    let at = field(&d);
    d.click(at).settle();
    d.type_text(text).settle();
    assert_eq!(d.app().text, text, "precondition: typed into the field");
    (d, fake)
}

#[test]
fn the_forced_bar_is_in_the_window_on_every_platform() {
    let (d, _) = driver(Bar::InWindow);
    assert!(d.exists(Target::role(Role::MenuBar, "Menu bar")));
    for menu in ["File", "Edit", "View"] {
        assert!(d.exists(Target::role(Role::MenuItem, menu)), "{menu}");
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_platform_bar_is_in_the_window_off_macos() {
    let (d, _) = driver(Bar::Platform);
    assert!(d.exists(Target::role(Role::MenuBar, "Menu bar")));
    assert!(d.exists(Target::role(Role::MenuItem, "Edit")));
}

#[cfg(target_os = "macos")]
#[test]
fn the_platform_bar_adds_nothing_to_the_window_on_macos() {
    let (d, _) = driver(Bar::Platform);
    assert!(!d.exists(Target::role(Role::MenuBar, "Menu bar")));
}

#[test]
fn select_all_and_cut_from_the_menu_reach_the_field_that_had_focus() {
    let (mut d, _) = typed("hello");
    choose(&mut d, "Edit", "Select All");
    assert!(
        in_field(&d),
        "the field has its focus back: {:?}",
        d.focused()
    );
    choose(&mut d, "Edit", "Cut");
    assert_eq!(d.app().text, "");
    assert!(in_field(&d));
}

#[test]
fn copy_from_the_menu_copies_the_selection_the_field_had() {
    let (mut d, _) = typed("hello");
    d.select_all().settle();
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    let item = d.rect(Target::role(Role::MenuItem, "Copy")).center();
    d.harness_mut().hover_at(item);
    d.harness_mut().event(egui::Event::PointerButton {
        pos: item,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    d.harness_mut().step();
    d.harness_mut().event(egui::Event::PointerButton {
        pos: item,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    let mut copied = Vec::new();
    for _ in 0..8 {
        d.harness_mut().step();
        copied.extend(
            d.harness()
                .output()
                .platform_output
                .commands
                .iter()
                .filter_map(|command| match command {
                    egui::OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                }),
        );
    }
    assert_eq!(copied, ["hello"]);
    assert_eq!(d.app().text, "hello");
}

#[test]
fn paste_from_the_menu_puts_the_clipboards_text_in_the_field() {
    let (mut d, fake) = typed("ab");
    fake.set_text("cd");
    choose(&mut d, "Edit", "Paste");
    assert_eq!(d.app().text, "abcd");
}

#[test]
fn undo_and_redo_from_the_menu_are_the_fields() {
    let (mut d, _) = typed("ab");
    choose(&mut d, "Edit", "Undo");
    assert_eq!(d.app().text, "");
    choose(&mut d, "Edit", "Redo");
    assert_eq!(d.app().text, "ab");
}

#[test]
fn the_chords_still_reach_the_field_once() {
    let (mut d, _) = typed("abc");
    d.select_all().settle();
    d.type_text("z").settle();
    assert_eq!(d.app().text, "z", "Cmd+A selected the text once");
    d.event(egui::Event::Paste("yz".to_owned())).settle();
    assert_eq!(d.app().text, "zyz", "Cmd+V pasted once");
}

#[test]
fn an_edit_with_no_field_to_go_to_changes_nothing() {
    let (mut d, _) = driver(Bar::InWindow);
    choose(&mut d, "Edit", "Select All");
    choose(&mut d, "Edit", "Cut");
    assert_eq!(d.app().text, "");
    assert!(!in_field(&d));
}

#[test]
fn settings_is_an_item_where_the_app_put_it_and_runs_its_command() {
    let (mut d, _) = driver(Bar::InWindow);
    d.click(Target::role(Role::MenuItem, "File")).settle();
    d.click(Target::role(Role::MenuItem, "Settings…"))
        .frames(20);
    assert_eq!(d.app().settings, Shown::Open);
    assert!(d.exists(Target::role(Role::Dialog, "Settings")));
}

#[test]
fn a_checked_command_is_a_check_item_and_a_chosen_one_a_radio_item() {
    let (mut d, _) = driver(Bar::InWindow);
    d.click(Target::role(Role::MenuItem, "View")).settle();
    assert!(d.exists(Target::role(Role::MenuItemCheckBox, "Show Grid")));
    assert!(d.exists(Target::role(Role::MenuItemRadio, "Compact")));
    d.click(Target::role(Role::MenuItemCheckBox, "Show Grid"))
        .settle();
    assert!(d.app().grid);
}

#[derive(Clone, Copy, Hash, Debug)]
enum K {
    Bar,
    File,
    Quit,
    Prefs,
    Other,
}

const QUIT: Chord = Chord::new(Modifiers::COMMAND, Key::Q).expect("not reserved");
const COMMA: Chord = Chord::new(Modifiers::COMMAND, Key::Comma).expect("not reserved");

fn reserved_table() -> Commands<()> {
    Commands::new()
        .add(K::Quit, Command::new("Leave", |_| {}).shortcut(QUIT))
        .add(K::Prefs, Command::new("Settings…", |_| {}))
        .add(K::Other, Command::new("Other", |_| {}).shortcut(COMMA))
}

fn reserved_bar() -> MenuBar<K, K> {
    MenuBar::new().menu(K::File, "File", |m| {
        m.command(K::Quit);
        m.settings(K::Prefs);
    })
}

fn app_bar<'f>(b: &mut Builder<'_, 'f, ()>, app: &'f ()) {
    b.commands(&reserved_table(), app);
    b.app_menubar(K::Bar).show(&reserved_bar());
}

fn in_window_bar<'f>(b: &mut Builder<'_, 'f, ()>, app: &'f ()) {
    b.commands(&reserved_table(), app);
    b.menubar(K::Bar).show(&reserved_bar());
}

#[test]
fn a_chord_the_macos_menus_keep_is_reported_where_the_app_bar_shows() {
    let mut d = support::driver(
        vec2(320.0, 200.0),
        common::base_text(egui::Theme::Light),
        (),
        app_bar,
    )
    .build();
    d.frames(2);
    let reports: Vec<String> = d
        .reports()
        .into_iter()
        .filter(|report| report.problem == Problem::SystemChord)
        .map(|report| report.message)
        .collect();
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(
        reports
            .iter()
            .any(|m| m.contains("Quit") && m.contains("⌘Q")),
        "{reports:?}"
    );
    assert!(
        reports
            .iter()
            .any(|m| m.contains("Other") && m.contains("Settings")),
        "{reports:?}"
    );
    d.expect_reported(Problem::SystemChord);
}

#[test]
fn the_in_window_bar_alone_reserves_nothing() {
    let mut d = support::driver(
        vec2(320.0, 200.0),
        common::base_text(egui::Theme::Light),
        (),
        in_window_bar,
    )
    .build();
    d.frames(2);
    assert!(d.exists(Target::role(Role::MenuBar, "Menu bar")));
}

#[test]
fn a_press_that_takes_no_focus_ends_the_fields_turn() {
    let (mut d, _) = typed("hello");
    d.select_all().settle();
    d.click(d.path(Part::Page).at(Part::Log)).settle();
    assert!(
        d.shell().focus_origin().is_none(),
        "no text field is the target: {:?}",
        d.shell().focus_origin()
    );
    choose(&mut d, "Edit", "Cut");
    assert_eq!(d.app().text, "hello");
    assert!(!in_field(&d));
}

#[test]
fn focus_moved_to_another_widget_ends_the_fields_turn() {
    let (mut d, _) = typed("hello");
    d.select_all().settle();
    d.press(Key::Tab).settle();
    assert!(
        !in_field(&d),
        "precondition: Tab left the field: {:?}",
        d.focused()
    );
    choose(&mut d, "Edit", "Cut");
    assert_eq!(d.app().text, "hello");
    assert!(!in_field(&d));
}
