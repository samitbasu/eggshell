//! The menu a secondary click on selectable text opens: Copy and Select all,
//! the word under the pointer selected first, and an app's own context menu
//! taking the click instead.

use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{
    Event, Key, KeyboardShortcut, Modifiers, OutputCommand, PointerButton, Pos2, Rect, Role, pos2,
    vec2,
};

use egui_kittest::kittest::Queryable as _;

use crate::support;

const FIRST: &str = "Alpha bravo charlie";
const SECOND: &str = "Delta echo foxtrot";
const OWNED: &str = "Golf hotel india";

#[derive(Default)]
struct App {
    app_menu: u32,
}

/// ```html
/// <div class="flex flex-col gap-4 p-4">
///   <p>Alpha bravo charlie</p>
///   <p>Delta echo foxtrot</p>
///   <div oncontextmenu="…"><p class="select-text">Golf hotel india</p></div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().flex_col().items_start().gap(4.0).p(4.0), |b| {
        b.div_id("first", tw(), |b| b.text(tw(), FIRST));
        b.div_id("second", tw(), |b| b.text(tw(), SECOND));
        b.div_id("owned", tw(), |b| b.text(tw().select_text(), OWNED))
            .context_menu(|m| {
                m.item("mine", "Mine")
                    .on_click(|app: &mut App| app.app_menu += 1);
            });
    });
}

fn base() -> TextStyle {
    let tokens = eggshell_ui::theme::Tokens::light(eggshell_ui::theme::ShadcnStyle::Vega);
    TextStyle::new(tokens.text_role(), tokens.foreground)
}

fn harness() -> Driver<App> {
    let mut d = support::driver(vec2(320.0, 240.0), base(), App::default(), view).build();
    d.frames(6);
    d
}

fn text(d: &Driver<App>, text: &str) -> Rect {
    d.painted().expect(text).rect()
}

/// A point on the `nth` character of `text`, which is painted at `rect`.
fn on_char(rect: Rect, text: &str, nth: usize) -> Pos2 {
    let width = rect.width() / text.chars().count() as f32;
    pos2(rect.min.x + width * (nth as f32 + 0.5), rect.center().y)
}

fn right_click(d: &mut Driver<App>, at: Pos2) {
    d.click_with(at, PointerButton::Secondary, Modifiers::NONE);
    d.frames(4);
}

fn items(d: &Driver<App>, name: &str) -> usize {
    d.harness()
        .query_all_by_role_and_label(Role::MenuItem, name)
        .count()
}

fn copied(d: &Driver<App>) -> Option<String> {
    d.harness()
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
}

/// Clicks the menu's Copy, and returns what the next frames copied.
fn copy_from_menu(d: &mut Driver<App>) -> Option<String> {
    d.click(Target::role(Role::MenuItem, "Copy"));
    let mut found = copied(d);
    for _ in 0..3 {
        if found.is_some() {
            break;
        }
        d.frames(1);
        found = copied(d);
    }
    found
}

fn ctrl_c(d: &mut Driver<App>) -> Option<String> {
    d.event(Event::Copy);
    copied(d)
}

#[test]
fn a_secondary_click_on_a_word_selects_it_and_opens_the_menu() {
    let mut d = harness();
    assert_eq!(items(&d, "Copy"), 0, "precondition: no menu is open");
    let rect = text(&d, FIRST);
    right_click(&mut d, on_char(rect, FIRST, 8));
    assert_eq!(items(&d, "Copy"), 1);
    assert_eq!(items(&d, "Select all"), 1);
    assert_eq!(copy_from_menu(&mut d).as_deref(), Some("bravo"));
}

#[test]
fn the_menu_closes_after_copy_and_the_selection_stays() {
    let mut d = harness();
    let rect = text(&d, FIRST);
    right_click(&mut d, on_char(rect, FIRST, 2));
    assert!(copy_from_menu(&mut d).is_some());
    d.frames(4);
    assert_eq!(items(&d, "Copy"), 0, "the menu closed");
    assert_eq!(ctrl_c(&mut d).as_deref(), Some("Alpha"));
}

#[test]
fn a_secondary_click_inside_the_selection_keeps_it() {
    let mut d = harness();
    let (first, second) = (text(&d, FIRST), text(&d, SECOND));
    d.drag(
        on_char(first, FIRST, 0) - vec2(first.width() / 40.0, 0.0),
        pos2(second.max.x - 1.0, second.center().y),
    );
    let both = ctrl_c(&mut d).expect("the drag selected");
    assert!(both.contains(FIRST) && both.contains(SECOND), "{both:?}");
    right_click(&mut d, on_char(first, FIRST, 8));
    assert_eq!(copy_from_menu(&mut d), Some(both));
}

#[test]
fn select_all_selects_every_text_of_the_page() {
    let mut d = harness();
    let rect = text(&d, SECOND);
    right_click(&mut d, on_char(rect, SECOND, 1));
    d.click(Target::role(Role::MenuItem, "Select all"));
    d.frames(4);
    assert_eq!(items(&d, "Copy"), 0, "the menu closed");
    let all = ctrl_c(&mut d).expect("everything is selected");
    for text in [FIRST, SECOND, OWNED] {
        assert!(all.contains(text), "{all:?} holds {text:?}");
    }
}

#[test]
fn an_apps_own_context_menu_takes_the_click_on_its_text() {
    let mut d = harness();
    let rect = text(&d, OWNED);
    assert!(
        d.rect(Target::suffix("/\"owned\"")).contains(rect.center()),
        "precondition: the text lies in the node with the menu"
    );
    right_click(&mut d, on_char(rect, OWNED, 7));
    assert_eq!(items(&d, "Mine"), 1, "the app's menu opened");
    assert_eq!(items(&d, "Copy"), 0, "the text menu did not");
    assert_eq!(ctrl_c(&mut d), None, "nothing was selected");
}

#[test]
fn shift_f10_opens_the_menu_at_the_selection_and_escape_keeps_it() {
    let mut d = harness();
    let rect = text(&d, FIRST);
    d.drag(on_char(rect, FIRST, 0), on_char(rect, FIRST, 4));
    assert!(ctrl_c(&mut d).is_some(), "precondition: a selection");
    d.press(KeyboardShortcut::new(Modifiers::SHIFT, Key::F10));
    d.frames(4);
    assert_eq!(items(&d, "Copy"), 1, "Shift+F10 opened the menu");
    d.press(Key::Escape);
    d.frames(4);
    assert_eq!(items(&d, "Copy"), 0, "Escape closed it");
    assert!(ctrl_c(&mut d).is_some(), "the selection stayed");
}

#[test]
fn the_menu_key_opens_the_menu() {
    let mut d = harness();
    let rect = text(&d, FIRST);
    d.drag(on_char(rect, FIRST, 0), on_char(rect, FIRST, 4));
    d.press(Key::Menu);
    d.frames(4);
    assert_eq!(items(&d, "Copy"), 1);
}

#[test]
fn the_menu_is_announced_as_a_menu() {
    let mut d = harness();
    let rect = text(&d, FIRST);
    right_click(&mut d, on_char(rect, FIRST, 8));
    assert_eq!(d.harness().query_all_by_role(Role::Menu).count(), 1);
}
