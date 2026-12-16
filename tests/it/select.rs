//! The owned select on overlays, through the real path: kittest's pointer and
//! key events, build, layout, draw and the judgement of the frame's input.

use core::time::Duration;
use eggshell_ui::prelude::*;

use eggshell_ui::overlay::Modal;
use eggshell_ui::owned::select::Position;
use eggshell_ui::owned::{Enablement, choice::Choice};
use eggshell_ui::testing::{After, Driver, Target};
use eggshell_ui::{Builder, TextSpec, TextStyle, Weight, tw};
use egui::{Color32, FontFamily, Key, Role, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, focused_path};

const SCREEN: egui::Vec2 = vec2(400.0, 400.0);

const PICK: &str = r#"/"Page"/"Top"/"pick""#;
const LIST: &str = r#"/"Page"/"Top"/("pick", List)"#;
const OTHER: &str = r#"/"Page"/"Top"/"other""#;
const DIALOG: &str = r#"/"Page"/"dialog""#;
const MANY: &str = r#"/"Page"/"many""#;
const MANY_LIST: &str = r#"/"Page"/("many", List)"#;

const CONTINENTS: [(usize, &str); 4] = [
    (0, "Europe"),
    (1, "North America"),
    (2, "Asia Pacific"),
    (3, "Africa"),
];

#[derive(Default)]
struct App {
    position: Position,
    pick: usize,
    many: usize,
    high: usize,
    mid: usize,
    clicks: u32,
    dialog: bool,
    inner: usize,
    changes: Vec<usize>,
}

fn base_text() -> TextStyle {
    TextStyle::new(
        TextSpec {
            size: 14.0,
            line_height: 20.0,
            family: FontFamily::Proportional,
            weight: Weight::Normal,
        },
        Color32::BLACK,
    )
}

fn continents() -> impl Iterator<Item = Choice<usize>> {
    CONTINENTS.into_iter().map(|(value, label)| {
        let choice = Choice::new(value, label);
        if value == 1 {
            choice.enablement(Enablement::Disabled)
        } else {
            choice
        }
    })
}

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key(
        "Page",
        tw().flex()
            .flex_col()
            .items_start()
            .gap(2.0)
            .p(2.0)
            .w_full()
            .h_full(),
        |s| {
            s.div_with_key("Top", tw().flex().gap(2.0), |s| {
                s.select("pick", app.pick, continents())
                    .position(app.position)
                    .named("Pick")
                    .classes(tw().w_px(160.0))
                    .on_change(|app: &mut App, value| {
                        app.pick = value;
                        app.changes.push(value);
                    });
                s.button("other", "Other")
                    .on_click(|app: &mut App| app.clicks += 1);
                s.select(
                    "high",
                    app.high,
                    (0..50).map(|n| (n, format!("Option {n}"))),
                )
                .position(app.position)
                .named("High")
                .classes(tw().w_px(120.0))
                .on_change(|app: &mut App, value| app.high = value);
            });
            s.button("dialog", "Dialog")
                .on_click(|app: &mut App| app.dialog = true);
            s.div(tw().h_px(110.0), |_| {});
            s.select("mid", app.mid, continents())
                .position(app.position)
                .named("Mid")
                .classes(tw().w_px(160.0))
                .on_change(|app: &mut App, value| app.mid = value);
            s.div(tw().grow(), |_| {});
            s.select(
                "many",
                app.many,
                (0..50).map(|n| (n, format!("Option {n}"))),
            )
            .position(app.position)
            .named("Many")
            .classes(tw().w_px(160.0))
            .on_change(|app: &mut App, value| app.many = value);
        },
    );
    if app.dialog {
        b.overlay("dialog")
            .modal(Modal::Center)
            .role(Role::Dialog)
            .named("Dialog")
            .on_dismiss(|app: &mut App| app.dialog = false)
            .children(|s| {
                s.div_with_key(
                    "Box",
                    tw().flex()
                        .flex_col()
                        .gap(2.0)
                        .p(4.0)
                        .w_px(240.0)
                        .bg(Color32::WHITE)
                        .border(1.0)
                        .border_color(Color32::GRAY),
                    |s| {
                        s.select("inner", app.inner, continents())
                            .named("Inner")
                            .on_change(|app: &mut App, value| app.inner = value);
                    },
                );
            });
    }
}

fn harness() -> Driver<App> {
    harness_at(Position::ItemAligned)
}

fn harness_at(position: Position) -> Driver<App> {
    let app = App {
        position,
        ..App::default()
    };
    let mut d = support::driver(SCREEN, base_text(), app, view).build();
    d.frames(4);
    d
}

fn has(d: &Driver<App>, path: &str) -> bool {
    support::nodes(d)
        .iter()
        .any(|(candidate, _)| candidate == path)
}

fn open(d: &Driver<App>) -> bool {
    has(d, &format!("{LIST}/Box"))
}

fn row(list: &str, index: usize) -> String {
    format!("{list}/Box/Group/Option({index})")
}

fn tall_row(index: usize) -> String {
    format!("{MANY_LIST}/Box/Rows/Group/Option({index})")
}

fn tab_to(d: &mut Driver<App>, path: &str) {
    for _ in 0..12 {
        if focused_path(d).as_deref() == Some(path) {
            return;
        }
        d.press(Key::Tab).frames(4);
    }
    panic!("could not tab to {path}");
}

/// The rows, among `0..count` of `list`, drawn in the item's highlight colours.
fn highlighted(d: &Driver<App>, list: &str, count: usize) -> Vec<usize> {
    let hover = d.shell().look().tokens.accent;
    (0..count)
        .filter(|&index| support::fill_of(d, &row(list, index)) == Some(hover))
        .collect()
}

#[test]
fn the_rows_are_eggshell_nodes_with_the_option_role() {
    let mut d = harness();
    d.click(Target::suffix(PICK)).frames(5);
    assert!(open(&d), "precondition: a click opens the list");
    for (index, (_, label)) in CONTINENTS.into_iter().enumerate() {
        let node = d
            .harness()
            .get_by_role_and_label(Role::ListBoxOption, label);
        assert!(
            d.rect(Target::suffix(&row(LIST, index)))
                .contains_rect(node.rect()),
            "{label} is the node at its path"
        );
    }
    let list = d.harness().get_by_role_and_label(Role::ListBox, "Pick");
    assert!(
        list.rect()
            .contains_rect(d.rect(Target::suffix(&row(LIST, 0))))
    );
    let chosen = d
        .harness()
        .get_by_role_and_label(Role::ListBoxOption, "Europe")
        .accesskit_node();
    assert_eq!(
        (chosen.is_selected(), chosen.toggled()),
        (Some(true), None),
        "the chosen option is selected, not checked"
    );
}

#[test]
fn the_trigger_says_whether_its_list_is_open() {
    let mut d = harness();
    let trigger = |d: &Driver<App>| {
        let node = d.harness().get_by_role_and_label(Role::ComboBox, "Pick");
        let data = node.accesskit_node().data().clone();
        (data.is_expanded(), data.has_popup())
    };
    assert_eq!(
        trigger(&d),
        (Some(false), Some(egui::accesskit::HasPopup::Listbox))
    );
    d.click(Target::suffix(PICK)).frames(5);
    assert_eq!(
        trigger(&d),
        (Some(true), Some(egui::accesskit::HasPopup::Listbox))
    );
}

#[test]
fn the_list_opens_with_the_chosen_option_highlighted() {
    let mut d = harness();
    d.app_mut().pick = 2;
    d.frames(5);
    d.click(Target::suffix(PICK)).frames(5);
    assert!(open(&d), "precondition");
    assert_eq!(highlighted(&d, LIST, 4), [2]);
}

#[test]
fn arrow_up_opens_the_list_as_down_does() {
    let mut d = harness();
    tab_to(&mut d, PICK);
    d.press(Key::ArrowUp).frames(4);
    assert!(open(&d));
    assert_eq!(
        focused_path(&d).as_deref(),
        Some(PICK),
        "focus stays on the trigger"
    );
}

#[test]
fn a_list_opened_with_the_pointer_is_chosen_with_the_keyboard() {
    let mut d = harness();
    d.click(Target::suffix(PICK)).frames(5);
    assert!(open(&d), "precondition");
    assert_eq!(focused_path(&d), None, "precondition: nothing focused");
    d.press(Key::ArrowDown).frames(4);
    assert_eq!(
        focused_path(&d),
        None,
        "the arrow moved the highlight, not egui's focus"
    );
    d.press(Key::Enter).frames(4);
    assert_eq!(d.app().changes, [2], "the disabled option is skipped");
    assert!(!open(&d));
}

#[test]
fn only_one_option_looks_highlighted_whether_the_pointer_or_the_keys_moved_it() {
    let mut d = harness();
    d.click(Target::suffix(PICK)).frames(5);
    let target = d.rect(Target::suffix(&row(LIST, 3))).center();
    d.hover(target).frames(5);
    assert_eq!(highlighted(&d, LIST, 4), [3], "the pointer moved it");
    d.press(Key::ArrowUp).frames(4);
    assert_eq!(
        highlighted(&d, LIST, 4),
        [2],
        "the keys moved it, though the pointer is still over option 3"
    );
}

#[test]
fn choosing_with_the_pointer_leaves_focus_on_the_trigger() {
    let mut d = harness();
    tab_to(&mut d, PICK);
    d.press(Key::Enter).frames(4);
    assert!(open(&d), "precondition");
    d.pointer_down(Target::suffix(&row(LIST, 2))).frames(11);
    assert_eq!(
        focused_path(&d).as_deref(),
        Some(PICK),
        "held through the press"
    );
    d.pointer_up(Target::suffix(&row(LIST, 2))).frames(11);
    assert_eq!(d.app().changes, [2]);
    assert_eq!(focused_path(&d).as_deref(), Some(PICK));
}

#[test]
fn the_arrows_stop_at_the_ends_of_the_list() {
    let mut d = harness();
    tab_to(&mut d, PICK);
    d.press(Key::Enter).frames(4);
    d.press(Key::End).frames(4);
    d.press(Key::ArrowDown).frames(4);
    assert_eq!(highlighted(&d, LIST, 4), [3]);
    d.press(Key::Home).frames(4);
    d.press(Key::ArrowUp).frames(4);
    assert_eq!(highlighted(&d, LIST, 4), [0]);
}

#[test]
fn a_disabled_option_cannot_be_clicked() {
    let mut d = harness();
    d.click(Target::suffix(PICK)).frames(5);
    d.click(Target::suffix(&row(LIST, 1))).frames(5);
    assert!(d.app().changes.is_empty());
    assert!(open(&d), "the list stays open");
}

#[test]
fn the_press_that_closes_the_list_is_swallowed() {
    let mut d = harness();
    d.click(Target::suffix(PICK)).frames(5);
    let other = d.rect(Target::suffix(OTHER));
    assert!(
        !d.rect(Target::suffix(LIST)).intersects(other),
        "precondition: the button is clear of the list"
    );
    d.click(Target::suffix(OTHER)).frames(5);
    assert!(!open(&d), "the press closed the list");
    assert_eq!(d.app().clicks, 0, "and the button never saw it");
    d.click(Target::suffix(OTHER)).frames(5);
    assert_eq!(d.app().clicks, 1, "control: a press now reaches it");
}

#[test]
fn the_list_is_as_wide_as_its_options_and_is_no_scroll_container_when_it_fits() {
    let mut d = harness_at(Position::Popper);
    d.click(Target::suffix(PICK)).frames(5);
    assert!(
        !has(&d, &format!("{LIST}/Box/Rows")),
        "a list that fits is not a scroll container"
    );
    let trigger = d.rect(Target::suffix(PICK));
    let list = d.rect(Target::suffix(LIST));
    assert_eq!(list.width(), trigger.width(), "the trigger is the wider");
    assert_eq!(list.min.y, trigger.max.y + 4.0, "four points below it");
}

mod tall {
    use super::*;

    fn opened() -> Driver<App> {
        let mut d = harness_at(Position::Popper);
        d.click(Target::suffix(MANY)).frames(5);
        d
    }

    fn visible(d: &Driver<App>, index: usize) -> bool {
        let rows = d.rect(Target::suffix(&format!("{MANY_LIST}/Box/Rows")));
        rows.contains_rect(d.rect(Target::suffix(&tall_row(index))))
    }

    #[test]
    fn a_long_list_near_the_window_bottom_flips_clamps_and_scrolls() {
        let d = opened();
        let (trigger, list) = (
            d.rect(Target::suffix(MANY)),
            d.rect(Target::suffix(MANY_LIST)),
        );
        let wanted = 50.0 * d.rect(Target::suffix(&tall_row(1))).height();
        assert!(
            wanted > SCREEN.y,
            "precondition: the options want more than the window"
        );
        assert!(list.max.y <= trigger.min.y, "above the trigger: {list:?}");
        assert!(
            list.min.y >= 0.0 && list.height() < wanted,
            "clamped into the room: {list:?}"
        );
        assert!(visible(&d, 0), "the chosen option is in view");
        assert!(!visible(&d, 49), "the end of the list is scrolled off");
    }

    #[test]
    fn the_highlight_scrolls_into_view_as_the_keys_move_it() {
        let mut d = opened();
        d.press(Key::Escape).frames(4);
        super::tab_to(&mut d, MANY);
        d.press(Key::Enter).frames(4);
        assert!(has(&d, MANY_LIST), "precondition: open");
        d.press(Key::End).frames(4);
        assert!(visible(&d, 49), "End shows the last option");
        assert!(!visible(&d, 0));
        let hover = d.shell().look().tokens.accent;
        assert_eq!(
            support::fill_of(&d, &tall_row(49)),
            Some(hover),
            "and it is the highlighted one"
        );
        d.press(Key::Home).frames(4);
        assert!(visible(&d, 0));
        for _ in 0..40 {
            d.press(Key::ArrowDown);
        }
        d.frames(4);
        assert!(visible(&d, 40), "the highlight stays in view");
        d.press(Key::Enter).frames(4);
        assert_eq!(d.app().many, 40);
        assert!(!has(&d, MANY_LIST));
    }

    #[test]
    fn the_chosen_option_far_down_the_list_is_in_view_when_it_opens() {
        let mut d = harness();
        d.app_mut().many = 45;
        d.frames(5);
        d.click(Target::suffix(MANY)).frames(5);
        assert!(visible(&d, 45));
    }
}

/// The list laid over its trigger, as Radix's `position="item-aligned"`:
/// shadcn's geometry, measured in Chrome, with eggshell's own insets.
mod item_aligned {
    use super::*;

    const MID: &str = r#"/"Page"/"mid""#;
    const MID_LIST: &str = r#"/"Page"/("mid", List)"#;
    const HIGH: &str = r#"/"Page"/"Top"/"high""#;
    const HIGH_LIST: &str = r#"/"Page"/"Top"/("high", List)"#;

    /// The rect of the one node whose path is under `under` and ends in `end`.
    fn ending(d: &Driver<App>, under: &str, end: &str) -> Option<egui::Rect> {
        let found: Vec<_> = support::nodes(d)
            .into_iter()
            .filter(|(path, _)| path.contains(under) && path.ends_with(end))
            .collect();
        assert!(found.len() <= 1, "one {end} under {under}: {found:?}");
        found.first().map(|(_, rect)| *rect)
    }

    fn value(d: &Driver<App>, trigger: &str) -> egui::Rect {
        ending(d, trigger, "select-value").expect("the trigger's value")
    }

    fn aligned_text(d: &Driver<App>, list: &str) -> egui::Rect {
        ending(d, list, "select-item-text").expect("the aligned item's text")
    }

    fn up(d: &Driver<App>, list: &str) -> Option<egui::Rect> {
        ending(d, list, "select-scroll-up-button")
    }

    fn down(d: &Driver<App>, list: &str) -> Option<egui::Rect> {
        ending(d, list, "select-scroll-down-button")
    }

    #[track_caller]
    fn close(a: f32, b: f32, what: &str) {
        assert!((a - b).abs() < 0.5, "{what}: {a} against {b}");
    }

    #[test]
    fn the_chosen_label_opens_over_the_trigger_value() {
        let mut d = harness();
        d.app_mut().mid = 2;
        d.frames(4);
        let trigger = d.rect(Target::suffix(MID));
        let shown = value(&d, MID);
        d.click(Target::suffix(MID)).frames(5);
        assert!(has(&d, MID_LIST), "precondition: open");
        let text = aligned_text(&d, MID_LIST);
        close(
            text.left(),
            shown.left(),
            "the label's left edge on the value's",
        );
        close(text.center().y, shown.center().y, "and level with it");
        let list = d.rect(Target::suffix(MID_LIST));
        let row = d.rect(Target::suffix(&row(MID_LIST, 2)));
        close(
            row.center().y,
            trigger.center().y,
            "the item's middle on the trigger's",
        );
        close(
            list.left(),
            trigger.left() + (shown.left() - trigger.left()) - (text.left() - list.left()),
            "the list shifted by the difference of the insets",
        );
        close(
            list.right(),
            trigger.right(),
            "and as wide as the rest of the trigger",
        );
        assert_eq!(
            highlighted(&d, MID_LIST, 4),
            [2],
            "the chosen option is highlighted"
        );
    }

    #[test]
    fn with_nothing_chosen_the_first_enabled_option_takes_the_place() {
        let mut d = harness();
        d.app_mut().mid = 9;
        d.frames(4);
        let shown = value(&d, MID);
        d.click(Target::suffix(MID)).frames(5);
        let row = d.rect(Target::suffix(&row(MID_LIST, 0)));
        assert!(
            row.contains_rect(aligned_text(&d, MID_LIST)),
            "the first option's text"
        );
        close(
            aligned_text(&d, MID_LIST).center().y,
            shown.center().y,
            "over the value",
        );
    }

    #[test]
    fn a_disabled_chosen_option_is_aligned_and_the_first_enabled_is_highlighted() {
        let mut d = harness();
        d.app_mut().mid = 1;
        d.frames(4);
        let shown = value(&d, MID);
        d.click(Target::suffix(MID)).frames(5);
        let row = d.rect(Target::suffix(&row(MID_LIST, 1)));
        assert!(
            row.contains_rect(aligned_text(&d, MID_LIST)),
            "the disabled option's text"
        );
        close(row.center().y, shown.center().y, "over the value");
        assert_eq!(highlighted(&d, MID_LIST, 4), [0]);
    }

    #[test]
    fn near_the_bottom_the_list_keeps_five_rows_inside_the_margin() {
        let mut d = harness();
        d.click(Target::suffix(MANY)).frames(5);
        let list = d.rect(Target::suffix(MANY_LIST));
        let row = d.rect(Target::suffix(&tall_row(0)));
        close(
            list.bottom(),
            SCREEN.y - 10.0,
            "pinned 10 points above the window's bottom",
        );
        close(list.height(), 5.0 * row.height(), "five rows tall");
        let trigger = d.rect(Target::suffix(MANY));
        assert!(
            row.center().y < trigger.center().y,
            "the item moved up off the trigger"
        );
        assert!(up(&d, MANY_LIST).is_none(), "nothing above to scroll to");
        let down = down(&d, MANY_LIST).expect("a down button");
        close(down.bottom(), list.bottom(), "at the list's bottom");
    }

    #[test]
    fn a_long_list_opens_scrolled_with_the_chosen_row_over_the_trigger() {
        let mut d = harness();
        d.app_mut().many = 45;
        d.frames(4);
        d.click(Target::suffix(MANY)).frames(5);
        let trigger = d.rect(Target::suffix(MANY));
        let row = d.rect(Target::suffix(&tall_row(45)));
        close(
            row.center().y,
            trigger.center().y,
            "the chosen row's middle on the trigger's",
        );
        let list = d.rect(Target::suffix(MANY_LIST));
        close(list.top(), 10.0, "the list reaches the top margin");
        let up = up(&d, MANY_LIST).expect("an up button over the scrolled-past rows");
        assert!(up.bottom() <= row.top(), "the row is clear of it");
    }

    #[test]
    fn near_the_top_a_long_list_opens_scrolled_with_the_row_under_the_up_button() {
        let mut d = harness();
        d.app_mut().high = 2;
        d.frames(4);
        d.click(Target::suffix(HIGH)).frames(5);
        let list = d.rect(Target::suffix(HIGH_LIST));
        close(list.top(), 10.0, "pinned 10 points below the window's top");
        let up = up(&d, HIGH_LIST).expect("an up button");
        close(up.top(), list.top(), "at the list's top");
        let row = d.rect(Target::suffix(&format!(
            "{HIGH_LIST}/Box/Rows/Group/Option(2)"
        )));
        close(
            row.top(),
            up.bottom(),
            "the chosen row just under the up button",
        );
        assert!(down(&d, HIGH_LIST).is_some(), "and more below");
    }

    #[test]
    fn resting_on_a_scroll_button_scrolls_the_list_a_row_at_a_time() {
        let mut d = harness();
        d.click(Target::suffix(MANY)).frames(5);
        let first = d.rect(Target::suffix(&tall_row(0)));
        let button = down(&d, MANY_LIST).expect("precondition: a down button");
        d.hover(button.center()).frames(3);
        let moved = d.rect(Target::suffix(&tall_row(0)));
        assert!(
            moved.top() < first.top(),
            "scrolled down: {first:?} to {moved:?}"
        );
        let rows = (first.top() - moved.top()) / first.height();
        close(rows, rows.round(), "by whole rows");
        assert!(up(&d, MANY_LIST).is_some(), "and now it can scroll back up");
    }

    #[test]
    fn a_popper_list_gets_the_scroll_buttons_too() {
        let mut d = harness_at(Position::Popper);
        d.click(Target::suffix(MANY)).frames(5);
        assert!(up(&d, MANY_LIST).is_none());
        assert!(down(&d, MANY_LIST).is_some());
    }

    #[test]
    fn a_list_with_no_enabled_option_opens_below_the_trigger() {
        fn none_enabled(b: &mut Builder<'_, '_, App>, app: &App) {
            b.div(tw().p(8.0), |s| {
                let off = (0..3).map(|n| {
                    Choice::new(n, format!("Option {n}")).enablement(Enablement::Disabled)
                });
                s.select("pick", app.pick, off)
                    .named("Pick")
                    .on_change(|app: &mut App, value| app.pick = value);
            });
        }
        let mut d = support::driver(SCREEN, base_text(), App::default(), none_enabled).build();
        d.frames(4);
        d.click(Target::suffix(r#"/"pick""#)).frames(5);
        let trigger = d.rect(Target::suffix(r#"/"pick""#));
        let list = d.rect(Target::suffix(r#"/("pick", List)"#));
        assert!(
            list.top() >= trigger.bottom(),
            "below: {list:?} {trigger:?}"
        );
    }
}

mod dialog {
    use super::*;

    fn opened() -> Driver<App> {
        let mut d = harness();
        d.click(Target::suffix(DIALOG)).frames(5);
        assert!(d.app().dialog, "precondition");
        d
    }

    const INNER: &str = r#"/"dialog"/"Box"/"inner""#;
    const INNER_LIST: &str = r#"/"dialog"/"Box"/("inner", List)"#;

    #[test]
    fn a_select_in_a_dialog_opens_above_the_trap_and_chooses() {
        let mut d = opened();
        d.click(Target::suffix(INNER)).frames(5);
        assert!(has(&d, &row(INNER_LIST, 0)), "the list is open");
        d.click(Target::suffix(&row(INNER_LIST, 2))).frames(5);
        assert_eq!(d.app().inner, 2);
        assert!(d.app().dialog, "choosing leaves the dialog open");
        assert!(!has(&d, &row(INNER_LIST, 0)), "the list closed");
    }

    #[test]
    fn escape_closes_the_list_first_and_then_the_dialog() {
        let mut d = opened();
        d.click(Target::suffix(INNER)).frames(5);
        assert!(has(&d, &row(INNER_LIST, 0)), "precondition: open");
        d.press(Key::Escape).frames(4);
        assert!(!has(&d, &row(INNER_LIST, 0)));
        assert!(d.app().dialog, "the dialog stays");
        d.press(Key::Escape).frames(4);
        assert!(!d.app().dialog);
    }

    #[test]
    fn the_keyboard_drives_a_select_in_the_dialog() {
        let mut d = opened();
        tab_to(&mut d, INNER);
        d.press(Key::Enter).frames(4);
        assert!(has(&d, &row(INNER_LIST, 0)), "precondition: open");
        d.press(Key::ArrowDown).frames(4);
        d.press(Key::Enter).frames(4);
        assert_eq!(d.app().inner, 2);
        assert_eq!(focused_path(&d).as_deref(), Some(INNER));
    }
}

#[test]
fn clicking_the_trigger_again_closes_the_list() {
    let mut d = harness();
    d.click(Target::suffix(PICK)).frames(5);
    assert!(open(&d), "precondition");
    d.click(Target::suffix(PICK)).frames(5);
    assert!(!open(&d), "the second click closes it");
    d.click(Target::suffix(PICK)).frames(5);
    assert!(open(&d), "and a third opens it again");
}

/// Two frames laid out in one context each pass, as the examples' shell does
/// with its theme bar and its page: the bar declares no overlay.
mod beside_another_frame {
    use super::*;
    use eggshell_ui::LayoutState;

    /// kittest's own step, a quarter of a second, and its 4 settling steps.
    const STEP: Duration = Duration::from_millis(250);

    fn harness() -> Driver<App> {
        let mut bar = LayoutState::new(&eggshell_ui::SharedLook::new(support::shadcn()))
            .with_base_text(base_text());
        let mut d = Driver::whole_frame(App::default(), move |ui, app, page| {
            let area = ui.max_rect();
            bar.build(ui.ctx(), |b| b.div(tw().h_px(10.0), |_| {}))
                .layout(egui::Rect::from_min_size(
                    area.min,
                    vec2(area.width(), 10.0),
                ))
                .draw(app, ui);
            page.build(ui.ctx(), |b| view(b, &*app))
                .layout(area)
                .draw(app, ui)
        })
        .size(SCREEN)
        .base_text(base_text())
        .look(&eggshell_ui::SharedLook::new(support::shadcn()))
        .step(STEP)
        .after(After::Frames(0))
        .settle_within(STEP * 4)
        .build();
        d.frames(4);
        d
    }

    #[test]
    fn the_highlight_survives_the_other_frames_judgement() {
        let mut d = harness();
        d.harness()
            .get_by_role_and_label(Role::ComboBox, "Pick")
            .click();
        d.frames(6);
        assert!(
            d.harness()
                .query_by_role_and_label(Role::ListBoxOption, "Asia Pacific")
                .is_some(),
            "precondition: the list is open"
        );
        d.press(Key::ArrowDown).frames(5);
        d.press(Key::Enter).frames(5);
        assert_eq!(d.app().changes, [2]);
    }
}

#[test]
fn the_list_pops_in_with_the_looks_menu_motion_and_leaves_the_same_way() {
    use eggshell_ui::testing::{Motion, record};

    let step = Duration::from_millis(20);
    let app = App {
        position: Position::Popper,
        ..App::default()
    };
    let mut d = support::driver(SCREEN, base_text(), app, view)
        .step(step)
        .settle_within(step * 4)
        .build();
    d.frames(4);
    record(d.ctx());
    let motion = d.shell().look().motion.menu;
    assert!(
        !motion.enter.is_zero(),
        "precondition: the shadcn preset moves menus"
    );
    let moved = |d: &Driver<App>| {
        let node = support::last_drawn(d.ctx(), LIST)?;
        Some((node.painted_rect != node.layout_rect, node.motion))
    };

    d.click(Target::suffix(PICK)).frames(1);
    assert_eq!(
        moved(&d),
        Some((true, Motion::Presents)),
        "scaled and nudged while it enters"
    );
    d.frames(20);
    assert_eq!(moved(&d).map(|moved| moved.0), Some(false), "settled");

    d.press(Key::Escape).frames(2);
    assert_eq!(
        moved(&d).map(|moved| moved.0),
        Some(true),
        "scaled and nudged while it leaves"
    );
    d.frames(20);
    assert!(
        support::nodes(&d)
            .iter()
            .all(|(path, _)| !path.starts_with(LIST)),
        "gone once the exit has run"
    );
}

#[test]
fn an_item_aligned_list_opens_and_closes_without_motion() {
    use eggshell_ui::testing::{Motion, record};

    let step = Duration::from_millis(20);
    let mut d = support::driver(SCREEN, base_text(), App::default(), view)
        .step(step)
        .settle_within(step * 4)
        .build();
    d.frames(4);
    record(d.ctx());
    let moved = |d: &Driver<App>| {
        let node = support::last_drawn(d.ctx(), LIST)?;
        Some((node.painted_rect != node.layout_rect, node.motion))
    };
    d.click(Target::suffix(PICK)).frames(2);
    assert_eq!(moved(&d), Some((false, Motion::Snaps)), "in place at once");
    d.press(Key::Escape).frames(2);
    assert!(
        support::nodes(&d)
            .iter()
            .all(|(path, _)| !path.starts_with(LIST)),
        "gone at once"
    );
}

#[test]
fn a_highlighted_look_never_shows_on_a_node_that_is_not_an_item() {
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        let red = |p: eggshell_ui::Paint| p.bg(Color32::RED);
        b.div(tw().flex().gap(4.0), |b| {
            b.div_with_key("hovers", tw().size_px(40.0).hover(red), |_| {});
            b.div_with_key("highlights", tw().size_px(40.0).highlighted(red), |_| {});
        });
    }
    let mut d = support::driver(SCREEN, base_text(), (), view).build();
    d.frames(2);
    for (key, look) in [("hovers", Some(Color32::RED)), ("highlights", None)] {
        let path = support::nodes(&d)
            .into_iter()
            .map(|(path, _)| path)
            .find(|path| path.ends_with(&format!("\"{key}\"")))
            .expect("the box");
        d.hover(Target::suffix(&path)).frames(3);
        assert_eq!(support::fill_of(&d, &path), look, "{key}");
    }
}

/// The nodes under `node` that a screen reader counts: every one but egui's
/// containers, whose children it reads in their place.
fn counted(
    node: egui_kittest::kittest::AccessKitNode<'_>,
) -> Vec<egui_kittest::kittest::AccessKitNode<'_>> {
    node.children()
        .flat_map(|child| match child.role() {
            Role::GenericContainer => counted(child),
            _ => vec![child],
        })
        .collect()
}

/// The examples' style select as a screen reader finds it: a combobox
/// named "Style" whose value is the chosen style, and, open, a listbox of
/// one option per style and nothing else, each named by its style. No
/// option is checked: VoiceOver reads a checked option's state ("Text") in
/// place of its name. Only the highlighted one, the chosen style as the
/// list opens, is selected; the others have no selected state, so that
/// VoiceOver's cursor cannot select, and so choose, them.
#[test]
fn the_style_selects_trigger_and_options_are_named_and_its_list_holds_nothing_else() {
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        eggshell_examples::common::style_select(b, "style");
    }
    let mut d = support::driver(SCREEN, base_text(), (), view).build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    let chosen = eggshell_examples::common::style_of(d.ctx()).name();
    let trigger = d
        .harness()
        .get_by_role_and_label(Role::ComboBox, "Style")
        .accesskit_node();
    assert_eq!(trigger.value().as_deref(), Some(chosen));
    d.click(Target::suffix(r#"/"style""#)).frames(6);
    let list = d
        .harness()
        .get_by_role_and_label(Role::ListBox, "Style")
        .accesskit_node();
    let options: Vec<_> = counted(list)
        .into_iter()
        .map(|option| {
            (
                option.role(),
                option.label(),
                option.toggled(),
                option.is_selected(),
            )
        })
        .collect();
    let expected: Vec<_> = eggshell_ui::theme::ShadcnStyle::ALL
        .iter()
        .map(|style| {
            (
                Role::ListBoxOption,
                Some(style.name().to_owned()),
                None,
                (style.name() == chosen).then_some(true),
            )
        })
        .collect();
    assert!(
        expected.len() > 1,
        "precondition: the select has several styles"
    );
    assert_eq!(options, expected);
}

#[derive(Default)]
struct Unset {
    region: Option<usize>,
}

fn unset_view(b: &mut Builder<'_, '_, Unset>, app: &Unset) {
    b.div_with_key("Page", tw().flex().p(2.0), |s| {
        s.select("region", app.region, CONTINENTS)
            .placeholder("Pick a continent")
            .named("Region")
            .classes(tw().w_px(160.0))
            .on_change(|app: &mut Unset, value| app.region = value);
    });
}

#[test]
fn a_select_with_nothing_chosen_shows_its_placeholder_until_an_option_is_chosen() {
    let mut d = support::driver(SCREEN, base_text(), Unset::default(), unset_view).build();
    d.frames(4);
    let trigger = |d: &Driver<Unset>| {
        let node = d.harness().get_by_role_and_label(Role::ComboBox, "Region");
        let data = node.accesskit_node().data().clone();
        (
            data.value().map(str::to_owned),
            data.placeholder().map(str::to_owned),
        )
    };
    assert_eq!(
        trigger(&d),
        (Some(String::new()), Some("Pick a continent".to_owned()))
    );
    let at = d.rect(Target::suffix(r#"/"Page"/"region""#));
    let muted = d.shell().look().tokens.muted_foreground;
    assert_eq!(support::text_color(&d, at, "Pick a continent"), muted);
    d.click(Target::suffix(r#"/"Page"/"region""#)).frames(5);
    d.click(Target::suffix(
        r#"/"Page"/("region", List)/Box/Group/Option(2)"#,
    ))
    .frames(5);
    assert_eq!(d.app().region, Some(2));
    assert_eq!(trigger(&d).0.as_deref(), Some("Asia Pacific"));
    assert_ne!(support::text_color(&d, at, "Asia Pacific"), muted);
}
