//! The `app_menubar` example (`owned::menubar::MenuBar`, `AppExt::app_menubar`)
//! through the real path: the declared bar in the window, its text edits
//! reaching the field that had focus, its settings item, and the chords the
//! macOS menus keep.

use std::sync::Arc;

use eggshell_ui::overlay::Shown;
use eggshell_ui::owned::menubar::MenuBar;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, FakeClipboard, Focused, Target};
use eggshell_ui::{Builder, Chord, ClipboardError, Command, Commands, Problem};
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use eggshell_examples::common;

use crate::support;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/app_menubar.rs"]
pub(crate) mod example;

use example::{Bar, Cmd, Part, State};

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
fn a_menu_paste_reads_the_clipboard_in_the_pass_of_the_click() {
    let (mut d, fake) = typed("ab");
    fake.set_text("cd");
    fake.hold_reads();
    assert_eq!(edit_enabled(&mut d, ["Paste"]), [true], "precondition");
    let at = d.rect(Target::role(Role::MenuItem, "Paste")).center();
    d.harness_mut().hover_at(at);
    d.harness_mut().step();
    d.harness_mut().event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    d.harness_mut().step();
    assert_eq!(fake.held_reads(), 0, "precondition: no read on the press");
    d.harness_mut().event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    d.harness_mut().step();
    assert_eq!(
        fake.held_reads(),
        1,
        "the release's pass asked for the read"
    );
    fake.answer_reads();
    d.settle();
    assert_eq!(d.app().text, "abcd");
}

#[test]
fn a_menu_paste_whose_read_answers_later_reaches_the_field_then() {
    let (mut d, fake) = typed("ab");
    fake.set_text("cd");
    fake.hold_reads();
    choose(&mut d, "Edit", "Paste");
    assert_eq!(d.app().text, "ab", "nothing until the read answers");
    fake.answer_reads();
    d.settle();
    assert_eq!(d.app().text, "abcd");
    assert!(in_field(&d), "the field has the focus back");
}

#[test]
fn a_menu_paste_whose_read_is_refused_pastes_nothing() {
    let (mut d, fake) = typed("ab");
    fake.set_text("cd");
    fake.hold_reads();
    choose(&mut d, "Edit", "Paste");
    fake.refuse(Some(ClipboardError::Failed("denied".into())));
    fake.answer_reads();
    d.settle();
    assert_eq!(d.app().text, "ab");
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
fn an_edit_with_no_field_to_go_to_is_disabled() {
    let (mut d, _) = driver(Bar::InWindow);
    assert_eq!(edit_enabled(&mut d, ["Select All", "Cut"]), [false, false]);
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

/// Whether each item of the Edit menu, by its title, is enabled: the menu is
/// opened with a click on its trigger, as a user does.
fn edit_enabled<const N: usize>(d: &mut Driver<State>, items: [&str; N]) -> [bool; N] {
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    items.map(|item| {
        !d.harness()
            .get_by_role_and_label(Role::MenuItem, item)
            .accesskit_node()
            .data()
            .is_disabled()
    })
}

/// Drags across the field's text, from its left edge to its right, to
/// select it.
fn drag_select(d: &mut Driver<State>) {
    let rect = d.rect(field(d));
    let (from, to) = (
        rect.left_center() + vec2(4.0, 0.0),
        rect.right_center() - vec2(4.0, 0.0),
    );
    d.harness_mut().hover_at(from);
    d.harness_mut().step();
    d.harness_mut().event(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    d.harness_mut().step();
    for step in 1..=8 {
        let at = from + (to - from) * (step as f32 / 8.0);
        d.harness_mut().event(egui::Event::PointerMoved(at));
        d.harness_mut().step();
    }
    d.harness_mut().event(egui::Event::PointerButton {
        pos: to,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    d.settle();
}

#[test]
fn copy_is_disabled_after_typing_with_nothing_selected() {
    let (mut d, _) = typed("hello");
    assert_eq!(
        edit_enabled(&mut d, ["Copy", "Cut", "Select All"]),
        [false, false, true]
    );
}

#[test]
fn copy_is_disabled_once_a_click_in_the_field_collapses_its_selection() {
    let (mut d, _) = typed("hello");
    d.select_all().settle();
    let at = field(&d);
    d.click(at).settle();
    assert!(in_field(&d), "precondition: the field kept the focus");
    assert_eq!(edit_enabled(&mut d, ["Copy", "Cut"]), [false, false]);
}

#[test]
fn copy_follows_a_drag_selection_and_its_collapse() {
    let (mut d, _) = typed("hello");
    drag_select(&mut d);
    let (mut selected, _) = (d, ());
    assert_eq!(
        edit_enabled(&mut selected, ["Copy"]),
        [true],
        "the drag selected"
    );
    let (mut d, _) = typed("hello");
    drag_select(&mut d);
    let at = field(&d);
    d.click(at).settle();
    assert_eq!(
        edit_enabled(&mut d, ["Copy"]),
        [false],
        "the click collapsed it"
    );
}

#[test]
fn with_no_field_the_text_edits_are_disabled_but_a_page_selection_copies() {
    let (mut d, _) = typed("hello");
    d.click(d.path(Part::Page).at(Part::Log)).settle();
    assert!(
        d.shell().focus_origin().is_none(),
        "precondition: no origin"
    );
    assert_eq!(
        edit_enabled(
            &mut d,
            ["Undo", "Redo", "Cut", "Copy", "Paste", "Select All"]
        ),
        [false; 6]
    );
}

#[test]
fn the_system_bars_copy_is_enabled_while_the_page_has_text_selected() {
    let (mut d, _) = driver(Bar::Platform);
    let at = field(&d);
    d.click(at).settle();
    d.type_text("hello").settle();
    d.click(d.path(Part::Page).at(Part::Log)).settle();
    assert!(
        d.shell().focus_origin().is_none(),
        "precondition: no origin"
    );
    assert_eq!(
        d.system_bar_enabled(Cmd::Copy),
        Some(false),
        "nothing selected"
    );
    d.select_all().settle();
    assert_eq!(
        d.system_bar_enabled(Cmd::Copy),
        Some(true),
        "the page's selected text is there to copy"
    );
    assert_eq!(d.system_bar_enabled(Cmd::Cut), Some(false));
}

/// The example as it runs, under the examples' theme bar, through a bare
/// harness: what a user of the web build clicks.
mod as_run {
    use egui::{Pos2, Role, vec2};
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    use super::example::{Bar, State};
    use eggshell_examples::common;

    fn center(h: &Harness<'_>, role: Role, label: &str) -> Pos2 {
        h.get_by_role_and_label(role, label).rect().center()
    }

    fn click(h: &mut Harness<'_>, at: Pos2) {
        h.hover_at(at);
        h.run_steps(3);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.step();
        }
        h.run_steps(6);
    }

    fn enabled(h: &Harness<'_>, item: &str) -> bool {
        !h.get_by_role_and_label(Role::MenuItem, item)
            .accesskit_node()
            .data()
            .is_disabled()
    }

    fn harness() -> Harness<'static> {
        let mut h =
            Harness::builder()
                .with_size(vec2(800.0, 600.0))
                .build_ui(common::Run::new().frame(
                    State {
                        bar: Bar::InWindow,
                        ..State::default()
                    },
                    super::example::view,
                ));
        h.run_steps(4);
        h
    }

    #[test]
    fn copy_is_disabled_after_typing_in_the_example_as_run() {
        let mut h = harness();
        let field = center(&h, Role::TextInput, "Text");
        click(&mut h, field);
        h.event(egui::Event::Text("hello".into()));
        h.run_steps(4);
        let edit = center(&h, Role::MenuItem, "Edit");
        click(&mut h, edit);
        assert!(!enabled(&h, "Copy"), "Copy with nothing selected");
        assert!(enabled(&h, "Select All"));
    }

    #[test]
    fn closing_the_menu_leaves_the_field_the_origin() {
        let mut h = harness();
        let field = center(&h, Role::TextInput, "Text");
        click(&mut h, field);
        h.event(egui::Event::Text("hello".into()));
        h.run_steps(4);
        let edit = center(&h, Role::MenuItem, "Edit");
        click(&mut h, edit);
        assert!(!enabled(&h, "Copy"), "precondition: nothing is selected");
        click(&mut h, edit);
        click(&mut h, edit);
        assert!(
            !enabled(&h, "Copy") && enabled(&h, "Select All"),
            "the field is still the origin: nothing to copy, text to select"
        );
    }
}

/// Opens Edit and clicks `item`, frame by frame, and returns what egui
/// copied.
fn copied_by(d: &mut Driver<State>, item: &str) -> Vec<String> {
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    let at = d.rect(Target::role(Role::MenuItem, item)).center();
    d.harness_mut().hover_at(at);
    let mut copied = Vec::new();
    for pressed in [true, false, false, false, false, false, false] {
        if pressed || copied.is_empty() {
            d.harness_mut().event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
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
    copied
}

#[test]
fn the_in_window_copy_copies_the_pages_selected_text() {
    let (mut d, _) = driver(Bar::InWindow);
    d.click(d.path(Part::Page).at(Part::Log)).settle();
    d.select_all().settle();
    assert!(
        d.shell().focus_origin().is_none(),
        "precondition: no origin"
    );
    assert_eq!(
        edit_enabled(&mut d, ["Copy"]),
        [true],
        "opening the menu kept the selection"
    );
    d.click(Target::role(Role::MenuItem, "Edit")).settle();
    let copied = copied_by(&mut d, "Copy");
    assert!(
        copied.iter().any(|text| text.contains("Last:")),
        "the page's text was copied: {copied:?}"
    );
}

#[test]
fn closing_the_menu_keeps_the_field_and_copy_follows_its_selection() {
    for close in ["trigger", "escape"] {
        let (mut d, _) = typed("hello");
        d.select_all().settle();
        assert_eq!(edit_enabled(&mut d, ["Copy"]), [true], "{close}: selected");
        match close {
            "trigger" => {
                d.click(Target::role(Role::MenuItem, "Edit")).settle();
            }
            _ => {
                d.press(Key::Escape).settle();
            }
        }
        assert!(
            d.shell()
                .focus_origin()
                .is_some_and(|origin| origin.is_text()),
            "{close}: the field is still the origin: {:?}",
            d.shell().focus_origin()
        );
        assert_eq!(
            edit_enabled(&mut d, ["Copy", "Cut"]),
            [true, true],
            "{close}: reopened"
        );
        let (mut d, _) = typed("hello");
        assert_eq!(
            edit_enabled(&mut d, ["Copy"]),
            [false],
            "{close}: nothing selected"
        );
        d.press(Key::Escape).settle();
        assert_eq!(
            edit_enabled(&mut d, ["Copy"]),
            [false],
            "{close}: still nothing"
        );
    }
}

#[test]
fn a_trigger_tabbed_to_is_the_origin() {
    let (mut d, _) = typed("hello");
    for _ in 0..12 {
        if matches!(d.focused(), Some(Focused::Node(path)) if path.ends_with("/Bar/Edit")) {
            break;
        }
        d.press(Key::Tab).settle();
    }
    assert!(
        matches!(d.focused(), Some(Focused::Node(path)) if path.ends_with("/Bar/Edit")),
        "precondition: Tab reached the trigger: {:?}",
        d.focused()
    );
    assert!(
        d.shell()
            .focus_origin()
            .is_some_and(|origin| !origin.is_text()),
        "the trigger Tab reached is the origin: {:?}",
        d.shell().focus_origin()
    );
    assert_eq!(edit_enabled(&mut d, ["Copy"]), [false]);
}

fn recent_names(d: &Driver<State>) -> Vec<String> {
    d.app()
        .recent
        .iter()
        .map(|recent| recent.name.clone())
        .collect()
}

fn open_recent(d: &mut Driver<State>) {
    d.click(Target::role(Role::MenuItem, "File")).settle();
    d.click(Target::role(Role::MenuItem, "Open Recent"))
        .settle();
}

#[test]
fn an_open_recent_entry_runs_its_handler_with_its_id() {
    let (mut d, _) = driver(Bar::InWindow);
    assert_eq!(recent_names(&d), ["notes.txt", "plan.md", "budget.csv"]);
    open_recent(&mut d);
    assert!(
        d.exists(Target::role(Role::MenuItem, "plan.md")),
        "precondition: the submenu lists the files"
    );
    d.click(Target::role(Role::MenuItem, "plan.md")).settle();
    assert_eq!(d.app().last, "Opened plan.md");
    assert_eq!(recent_names(&d), ["plan.md", "notes.txt", "budget.csv"]);
    assert!(
        !d.exists(Target::role(Role::MenuItem, "plan.md")),
        "the menu closed"
    );
}

#[test]
fn enter_on_an_entry_runs_it() {
    let (mut d, _) = driver(Bar::InWindow);
    open_recent(&mut d);
    let budget = d
        .harness()
        .get_by_role_and_label(Role::MenuItem, "budget.csv");
    budget.focus();
    d.frames(2);
    assert!(
        matches!(d.focused(), Some(Focused::Node(path)) if path.contains("OpenRecent")),
        "precondition: the entry has the focus: {:?}",
        d.focused()
    );
    d.press(Key::Enter).settle();
    assert_eq!(d.app().last, "Opened budget.csv");
}

#[test]
fn an_entry_says_its_detail_as_its_description() {
    let (mut d, _) = driver(Bar::InWindow);
    open_recent(&mut d);
    let notes = d
        .harness()
        .get_by_role_and_label(Role::MenuItem, "notes.txt");
    assert_eq!(
        notes.accesskit_node().description().as_deref(),
        Some("Today 10:42")
    );
}

#[test]
fn new_adds_an_entry_and_clear_menu_empties_the_list() {
    let (mut d, _) = driver(Bar::InWindow);
    choose(&mut d, "File", "New");
    assert_eq!(
        d.app().recent.first().map(|r| r.name.as_str()),
        Some("Untitled 4.txt")
    );
    open_recent(&mut d);
    assert!(d.exists(Target::role(Role::MenuItem, "Untitled 4.txt")));
    d.click(Target::role(Role::MenuItem, "Clear Menu")).settle();
    assert!(d.app().recent.is_empty());
}

#[test]
fn the_system_bar_runs_an_entry_with_its_id() {
    let (mut d, _) = driver(Bar::Platform);
    d.choose_entry_in_system_bar(example::OPEN_RECENT, example::RecentId(3))
        .settle();
    assert_eq!(d.app().last, "Opened budget.csv");
    assert_eq!(recent_names(&d), ["budget.csv", "notes.txt", "plan.md"]);
}

#[test]
fn the_system_bar_runs_nothing_for_an_entry_it_no_longer_has() {
    let (mut d, _) = driver(Bar::Platform);
    assert!(
        d.system_bar_entry(example::OPEN_RECENT, example::RecentId(9))
            .is_none(),
        "precondition: no file 9"
    );
    d.choose_entry_in_system_bar(example::OPEN_RECENT, example::RecentId(9))
        .settle();
    assert_eq!(d.app().last, "nothing yet");
    assert_eq!(recent_names(&d), ["notes.txt", "plan.md", "budget.csv"]);
}

#[test]
fn the_system_bar_shows_an_entry_with_its_detail_after_its_title() {
    let (d, _) = driver(Bar::Platform);
    let notes = d
        .system_bar_entry(example::OPEN_RECENT, example::RecentId(1))
        .unwrap_or_else(|| panic!("the system bar has notes.txt"));
    assert_eq!(notes.title, "notes.txt — Today 10:42");
    assert!(notes.enabled);
    assert_eq!(notes.checked, None);
}

#[test]
fn under_the_settings_dialog_the_page_entries_are_disabled_as_its_commands_are() {
    let (mut d, _) = driver(Bar::Platform);
    assert_eq!(d.system_bar_enabled(Cmd::New), Some(true));
    d.app_mut().settings = Shown::Open;
    d.frames(20);
    assert!(
        d.exists(Target::role(Role::Dialog, "Settings")),
        "precondition: the dialog is open"
    );
    let entry = d
        .system_bar_entry(example::OPEN_RECENT, example::RecentId(1))
        .map(|entry| entry.enabled);
    assert_eq!(entry, d.system_bar_enabled(Cmd::New));
    assert_eq!(entry, Some(false));
    d.choose_entry_in_system_bar(example::OPEN_RECENT, example::RecentId(2))
        .settle();
    assert_eq!(d.app().last, "nothing yet");
}

mod context_menu {
    use eggshell_ui::owned::{Enablement, Mark};
    use eggshell_ui::{Entries, EntryCommand};
    use egui::PointerButton;

    use super::*;

    #[derive(Clone, Copy, Debug, Hash)]
    enum Cmd {
        Open,
        Stray,
    }

    #[derive(Default)]
    struct App {
        opened: Vec<u32>,
    }

    const OPEN: Entries<Cmd, u32> = Entries::new(Cmd::Open);
    const STRAY: Entries<Cmd, u32> = Entries::new(Cmd::Stray);

    fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
        b.commands(
            &Commands::new().add_entries(
                OPEN,
                EntryCommand::new(|app: &mut App, n| app.opened.push(n)),
            ),
            app,
        );
        b.div_with_key("canvas", tw().w_px(200.0).h_px(100.0), |_| {})
            .context_menu(|m| {
                m.entry(OPEN, 1, "One").detail("first").add();
                m.entry(OPEN, 2, "Two")
                    .enablement(Enablement::Disabled)
                    .add();
                m.entry(OPEN, 3, "Three").checked(Mark::On).add();
                m.entry(STRAY, 4, "Stray").add();
            });
    }

    fn opened() -> Driver<App> {
        let mut d = support::driver(
            vec2(320.0, 240.0),
            common::base_text(egui::Theme::Light),
            App::default(),
            view,
        )
        .build();
        d.frames(2);
        let canvas = d.rect(Target::suffix(r#"/"canvas""#));
        d.click_with(
            canvas.min + vec2(20.0, 20.0),
            PointerButton::Secondary,
            Modifiers::NONE,
        )
        .frames(5);
        assert!(
            d.exists(Target::role(Role::MenuItem, "One")),
            "precondition: the context menu is open"
        );
        let stray = d.expect_reported(Problem::UnknownCommand);
        assert!(stray.message.contains("Stray"), "{}", stray.message);
        d
    }

    #[test]
    fn a_context_menu_entry_runs_the_tables_handler_with_its_argument() {
        let mut d = opened();
        d.click(Target::role(Role::MenuItem, "One")).settle();
        assert_eq!(d.app().opened, [1]);
    }

    #[test]
    fn a_disabled_entry_does_not_run() {
        let mut d = opened();
        d.click(Target::role(Role::MenuItem, "Two")).settle();
        assert!(d.app().opened.is_empty());
    }

    #[test]
    fn a_checked_entry_is_a_check_item() {
        let mut d = opened();
        assert!(d.exists(Target::role(Role::MenuItemCheckBox, "Three")));
        d.click(Target::role(Role::MenuItemCheckBox, "Three"))
            .settle();
        assert_eq!(d.app().opened, [3]);
    }

    #[test]
    fn an_entry_whose_handler_no_table_has_is_disabled() {
        let mut d = opened();
        d.click(Target::role(Role::MenuItem, "Stray")).settle();
        assert!(d.app().opened.is_empty());
    }
}
