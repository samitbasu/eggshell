//! Exploring an open list chooses nothing (#530): not the arrows, and not
//! VoiceOver's cursor, which focuses each item it reaches and, in a list,
//! selects it, a selection AccessKit passes on as a click. Only Enter,
//! Space, a click or VoiceOver's press (VO-Space) choose.

#[path = "../../examples/command_palette.rs"]
#[allow(dead_code)]
mod palette_example;

use eggshell_ui::Builder;
use eggshell_ui::owned::command::Ext as _;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};
use egui::accesskit::{ActionRequest, Role};
use egui::{Event, Key, KeyboardShortcut, Modifiers, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, platforms};

const OPTIONS: [(u8, &str); 4] = [(0, "Zero"), (1, "One"), (2, "Two"), (3, "Three")];

#[derive(Default)]
struct App {
    pick: u8,
    fruit: Option<u8>,
    chosen: Vec<u8>,
    ran: Vec<&'static str>,
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div(tw().flex().flex_col().items_start().gap(2.0).p(2.0), |b| {
        b.select("pick", app.pick, OPTIONS)
            .named("Pick")
            .on_change(|app: &mut App, value| {
                app.pick = value;
                app.chosen.push(value);
            });
        b.combobox(
            "fruit",
            app.fruit,
            OPTIONS.map(|(value, label)| (value, label.to_owned())),
        )
        .named("Fruit")
        .on_change(|app: &mut App, value| {
            app.fruit = Some(value);
            app.chosen.push(value);
        });
        b.dropdown_menu("menu", "Menu").items(|m| {
            m.item("plain", "Plain")
                .on_click(|app: &mut App| app.ran.push("Plain"));
            m.radio_item("radio", "Radio", false)
                .on_click(|app: &mut App| app.ran.push("Radio"));
            m.checkbox_item("check", "Check", false)
                .on_change(|app: &mut App, _| app.ran.push("Check"));
        });
    });
}

fn driver() -> Driver<App> {
    let mut d = support::driver(
        vec2(500.0, 500.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        App::default(),
        view,
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    d
}

/// The accessibility id of the node of `role` named `name`.
fn node_id(d: &Driver<App>, role: Role, name: &str) -> egui::accesskit::NodeId {
    d.harness()
        .get_by_role_and_label(role, name)
        .accesskit_node()
        .locate()
        .0
}

/// What VoiceOver asks of the app as its cursor reaches each node of
/// `role` in turn.
fn reaching_each(d: &Driver<App>, role: Role) -> Vec<ActionRequest> {
    let requests: Vec<_> = d
        .harness()
        .query_all_by_role(role)
        .flat_map(|node| platforms::voiceover_reaches(&node.accesskit_node()))
        .collect();
    requests
}

fn send(d: &mut Driver<App>, requests: Vec<ActionRequest>) {
    for request in requests {
        d.event(Event::AccessKitActionRequest(request)).frames(3);
    }
}

/// Opens the select from the keyboard, as a screen reader user does: the
/// focus on its trigger, then Space.
fn open_select(d: &mut Driver<App>) {
    d.focus(Target::suffix(r#""pick""#)).frames(2);
    d.press(Key::Space).frames(6);
    assert!(
        d.harness()
            .query_by_role_and_label(Role::ListBox, "Pick")
            .is_some(),
        "precondition: the select's list is open"
    );
}

fn select_is_open(d: &Driver<App>) -> bool {
    d.harness()
        .query_by_role_and_label(Role::ListBox, "Pick")
        .is_some()
}

#[test]
fn the_arrows_in_an_open_select_move_the_highlight_and_choose_nothing() {
    let mut d = driver();
    open_select(&mut d);
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowUp, Key::End] {
        d.press(key).frames(3);
    }
    assert!(d.app().chosen.is_empty(), "{:?}", d.app().chosen);
    assert!(select_is_open(&d));
    let trigger = d
        .harness()
        .get_by_role_and_label(Role::ComboBox, "Pick")
        .accesskit_node();
    let active = trigger.active_descendant().and_then(|node| node.label());
    assert_eq!(active.as_deref(), Some("Three"), "the highlight moved");
}

/// The highlighted option is the one selected, so VoiceOver, following the
/// highlight the arrows move, finds it selected already and asks nothing;
/// and no other option is selectable, so its cursor selects none.
#[test]
fn voiceovers_cursor_in_an_open_select_chooses_nothing() {
    let mut d = driver();
    open_select(&mut d);
    for key in [Key::ArrowDown, Key::ArrowDown] {
        d.press(key).frames(3);
        let requests = reaching_each(&d, Role::ListBoxOption);
        send(&mut d, requests);
    }
    assert!(d.app().chosen.is_empty(), "{:?}", d.app().chosen);
    assert!(select_is_open(&d));
    let selected: Vec<_> = d
        .harness()
        .query_all_by_role(Role::ListBoxOption)
        .map(|node| {
            (
                node.accesskit_node().label(),
                node.accesskit_node().is_selected(),
            )
        })
        .collect();
    assert_eq!(
        selected,
        [
            (Some("Zero".to_owned()), None),
            (Some("One".to_owned()), None),
            (Some("Two".to_owned()), Some(true)),
            (Some("Three".to_owned()), None),
        ],
        "only the highlighted option is selected"
    );
}

/// VO-Space over an option chooses it, the list closes, and the focus is
/// back on the trigger, the same node as before, so VoiceOver keeps its
/// place.
#[test]
fn voiceovers_press_on_an_option_chooses_it_and_returns_to_the_same_trigger() {
    let mut d = driver();
    let trigger = node_id(&d, Role::ComboBox, "Pick");
    open_select(&mut d);
    let press = platforms::voiceover_presses(
        &d.harness()
            .get_by_role_and_label(Role::ListBoxOption, "Three")
            .accesskit_node(),
    )
    .expect("precondition: the option is clickable");
    send(&mut d, vec![press]);
    d.frames(8);
    assert_eq!(d.app().chosen, [3]);
    assert!(!select_is_open(&d));
    assert_eq!(node_id(&d, Role::ComboBox, "Pick"), trigger);
    let focused = d.ctx().memory(|memory| memory.focused());
    assert_eq!(focused.map(|id| id.accesskit_id()), Some(trigger));
}

#[test]
fn voiceovers_cursor_in_an_open_combobox_chooses_nothing() {
    let mut d = driver();
    d.click(Target::suffix("Chevron)")).frames(8);
    assert!(
        d.harness().query_all_by_role(Role::ListBoxOption).count() == OPTIONS.len(),
        "precondition: the combobox's list is open"
    );
    for key in [Key::ArrowDown, Key::ArrowDown] {
        d.press(key).frames(3);
        let requests = reaching_each(&d, Role::ListBoxOption);
        send(&mut d, requests);
    }
    assert!(d.app().chosen.is_empty(), "{:?}", d.app().chosen);
    assert_eq!(
        d.harness().query_all_by_role(Role::ListBoxOption).count(),
        OPTIONS.len(),
        "the list stays open"
    );
}

#[test]
fn voiceovers_cursor_in_an_open_menu_runs_nothing() {
    let mut d = driver();
    d.click(Target::suffix(r#""menu""#)).frames(8);
    let items = [Role::MenuItem, Role::MenuItemRadio, Role::MenuItemCheckBox];
    assert_eq!(
        items
            .iter()
            .map(|&role| d.harness().query_all_by_role(role).count())
            .sum::<usize>(),
        3,
        "precondition: the menu is open"
    );
    for _ in 0..2 {
        d.press(Key::ArrowDown).frames(3);
        for role in items {
            let requests = reaching_each(&d, role);
            send(&mut d, requests);
        }
    }
    assert!(d.app().ran.is_empty(), "{:?}", d.app().ran);
    assert!(
        d.harness()
            .query_by_role_and_label(Role::Menu, "Menu")
            .is_some(),
        "the menu stays open"
    );
}

#[test]
fn voiceovers_cursor_in_the_command_palette_runs_nothing() {
    let mut harness = support::harness(
        vec2(800.0, 700.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        palette_example::State::default(),
        palette_example::view,
    );
    harness.run_steps(4);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::K);
    harness.run_steps(20);
    assert!(
        harness.state().app.palette,
        "precondition: the palette is open"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::CheckBox, "Show grid")
            .is_some(),
        "precondition: the cursor passes the setting the palette can run"
    );
    let before = harness.state().app.grid;
    for _ in 0..3 {
        harness.key_press(Key::ArrowDown);
        harness.run_steps(4);
        let requests: Vec<_> = [Role::ListBoxOption, Role::CheckBox]
            .into_iter()
            .flat_map(|role| harness.query_all_by_role(role))
            .flat_map(|node| platforms::voiceover_reaches(&node.accesskit_node()))
            .collect();
        for request in requests {
            harness.event(Event::AccessKitActionRequest(request));
            harness.run_steps(3);
        }
    }
    assert!(harness.state().app.palette, "the palette stays open");
    assert_eq!(harness.state().app.grid, before, "no command ran");
}

fn palette_driver() -> Driver<palette_example::State> {
    let mut d = support::driver(
        vec2(800.0, 700.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        palette_example::State::default(),
        palette_example::view,
    )
    .build();
    d.frames(4);
    d.press(KeyboardShortcut::new(Modifiers::COMMAND, Key::K))
        .frames(20);
    assert!(d.app().palette, "precondition: the palette is open");
    d
}

/// VoiceOver's cursor on the checked setting, highlighted or not, runs
/// nothing; its press runs it, as Enter does.
#[test]
fn voiceovers_cursor_on_a_palette_setting_runs_nothing_and_its_press_runs_it() {
    let mut d = palette_driver();
    let grid = |d: &Driver<palette_example::State>| {
        d.harness()
            .get_by_role_and_label(Role::CheckBox, "Show grid")
            .accesskit_node()
            .locate()
            .0
    };
    let reach = |d: &Driver<palette_example::State>| {
        let node = d
            .harness()
            .get_by_role_and_label(Role::CheckBox, "Show grid");
        platforms::voiceover_reaches(&node.accesskit_node())
    };
    assert!(reach(&d).is_empty(), "not highlighted: nothing to select");
    d.type_text("show").frames(6);
    let highlighted = d
        .harness()
        .get_by_role_and_label(Role::ComboBox, "Command palette")
        .accesskit_node()
        .active_descendant()
        .map(|node| node.locate().0);
    assert_eq!(
        highlighted,
        Some(grid(&d)),
        "precondition: the setting is highlighted"
    );
    assert!(reach(&d).is_empty(), "highlighted: already selected");
    assert!(!d.app().grid, "nothing ran");
    let press = platforms::voiceover_presses(
        &d.harness()
            .get_by_role_and_label(Role::CheckBox, "Show grid")
            .accesskit_node(),
    )
    .expect("the setting can be pressed");
    d.event(Event::AccessKitActionRequest(press)).frames(6);
    assert!(d.app().grid, "VO-Space runs it");
}

/// Choosing a style changes the whole page's look, and the trigger keeps its
/// accessibility node and the focus through it: the change remounts
/// nothing, so VoiceOver stays where it was.
#[test]
fn a_choice_from_the_style_select_keeps_its_trigger_and_focus() {
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        eggshell_examples::common::style_select(b, "style");
    }
    let mut d = support::prepared_driver(
        vec2(400.0, 400.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        (),
        view,
        |_, _| {},
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    let trigger = d
        .harness()
        .get_by_role_and_label(Role::ComboBox, "Style")
        .accesskit_node()
        .locate()
        .0;
    let before = eggshell_examples::common::style_of(d.ctx());
    d.focus(Target::suffix(r#""style""#)).frames(2);
    d.press(Key::Space).frames(6);
    let other = eggshell_ui::theme::ShadcnStyle::ALL
        .iter()
        .find(|&&style| style != before)
        .expect("precondition: there is another style")
        .name();
    let press = platforms::voiceover_presses(
        &d.harness()
            .get_by_role_and_label(Role::ListBoxOption, other)
            .accesskit_node(),
    )
    .expect("precondition: the option is clickable");
    d.event(Event::AccessKitActionRequest(press)).frames(8);
    assert_eq!(
        eggshell_examples::common::style_of(d.ctx()).name(),
        other,
        "precondition: the press chose the other style"
    );
    let after = d
        .harness()
        .get_by_role_and_label(Role::ComboBox, "Style")
        .accesskit_node()
        .locate()
        .0;
    assert_eq!(after, trigger);
    let focused = d.ctx().memory(|memory| memory.focused());
    assert_eq!(focused.map(|id| id.accesskit_id()), Some(trigger));
}

/// VO-Space on the combobox opens its list, as a press on its chevron does
/// and as Down does.
#[test]
fn voiceovers_press_on_the_combobox_opens_its_list() {
    let mut d = support::driver(
        vec2(800.0, 700.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        palette_example::State::default(),
        palette_example::view,
    )
    .build();
    d.frames(4);
    let reached = platforms::voiceover_reaches(
        &d.harness()
            .get_by_role_and_label(Role::ComboBox, "Framework")
            .accesskit_node(),
    );
    for request in reached {
        d.event(Event::AccessKitActionRequest(request)).frames(3);
    }
    assert!(
        d.harness().query_by_role(Role::ListBox).is_none(),
        "precondition: reaching it opens nothing"
    );
    let press = platforms::voiceover_presses(
        &d.harness()
            .get_by_role_and_label(Role::ComboBox, "Framework")
            .accesskit_node(),
    )
    .expect("the combobox can be pressed");
    d.event(Event::AccessKitActionRequest(press)).frames(8);
    assert!(
        d.harness().query_by_role(Role::ListBox).is_some(),
        "VO-Space opens the list"
    );
}

/// VO-Space on the autosuggest shows the suggestions Esc put away, as
/// typing does.
#[test]
fn voiceovers_press_on_the_autosuggest_shows_its_suggestions_again() {
    let mut d = support::driver(
        vec2(800.0, 700.0),
        eggshell_examples::common::base_text(egui::Theme::Light),
        palette_example::State::default(),
        palette_example::view,
    )
    .build();
    d.frames(4);
    d.click(Target::role(Role::ComboBox, "City")).frames(3);
    d.type_text("b").frames(6);
    let shown = |d: &Driver<palette_example::State>| {
        d.harness()
            .query_by_role_and_label(Role::ListBoxOption, "Bern")
            .is_some()
    };
    assert!(shown(&d), "precondition: typing shows them");
    d.press(Key::Escape).frames(6);
    assert!(!shown(&d), "precondition: Esc puts them away");
    let press = platforms::voiceover_presses(
        &d.harness()
            .get_by_role_and_label(Role::ComboBox, "City")
            .accesskit_node(),
    )
    .expect("the autosuggest can be pressed");
    d.event(Event::AccessKitActionRequest(press)).frames(8);
    assert!(shown(&d), "VO-Space shows them again");
    assert_eq!(d.app().city, "b", "and changes nothing");
}
