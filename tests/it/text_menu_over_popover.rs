//! The text menu opened on the text of a popover anchored in a scroll
//! container: the arrow keys and Home and End move focus among its items,
//! never to the page behind it, and the popover stays open under it. A
//! dropdown menu opened over the popover takes the keys the same way.
//! Found by the overlay fuzzer (#637).

use eggshell_ui::overlay::{Anchor, Distance, Placement};
use eggshell_ui::prelude::*;
use eggshell_ui::scroll::Axis;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Key, KeyboardShortcut, Modifiers, PointerButton, Role, vec2};

use crate::support;

const POPOVER_TEXT: &str = "A popover with a button.";

#[derive(Default)]
struct App {
    popover: bool,
}

/// ```html
/// <div class="flex flex-col gap-3 p-3">
///   <DropdownMenu>Menu: Cut, Paste</DropdownMenu>
///   <div class="w-[220px] h-[90px] overflow-y-auto">
///     <p class="h-6">Row 0</p>
///     <Popover><PopoverTrigger>Anchor</PopoverTrigger>
///       <PopoverContent><p>A popover with a button.</p><button>Choose</button></PopoverContent>
///     </Popover>
///     <p class="h-6">Row 2</p> … <p class="h-6">Row 9</p>
///   </div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key("page", tw().flex().flex_col().gap(3.0).p(3.0), |s| {
        s.dropdown_menu("menu", "Menu").items(|m| {
            m.item("cut", "Cut").on_click(|_| {});
            m.item("paste", "Paste").on_click(|_| {});
        });
        s.scroll("scroller", tw().w_px(220.0).h_px(90.0))
            .axis(Axis::Y)
            .children(|s| {
                s.text(tw().h_px(24.0), "Row 0");
                s.button("anchor", "Anchor")
                    .on_click(|app: &mut App| app.popover = !app.popover);
                if app.popover {
                    let anchor = s.id_of("anchor");
                    s.overlay("popover")
                        .anchor(Anchor::Node(anchor))
                        .placement(Placement::below().gap(Distance::new(4.0)))
                        .role(Role::Dialog)
                        .named("Popover")
                        .on_dismiss(|app: &mut App| app.popover = false)
                        .popover(|s| {
                            s.text(tw(), POPOVER_TEXT);
                            s.button("choose", "Choose").on_click(|_| {});
                        });
                }
                for row in 2..10 {
                    s.text(tw().h_px(24.0), format!("Row {row}"));
                }
            });
    });
}

fn driver() -> Driver<App> {
    let tokens = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
        .tokens(egui::Theme::Light);
    let base = TextStyle::new(tokens.text_role(), tokens.foreground);
    let mut d = support::driver(vec2(400.0, 360.0), base, App::default(), view).build();
    d.frames(4);
    d
}

/// The popover open, then the text menu opened on its text with the
/// pointer: nothing is focused until a key.
fn text_menu_over_popover() -> Driver<App> {
    let mut d = driver();
    d.click(Target::suffix("/\"anchor\""));
    d.frames(4);
    assert!(d.app().popover, "precondition: the popover is open");
    let text = d.painted().expect(POPOVER_TEXT).rect();
    assert!(
        d.rect(Target::suffix("/\"scroller\""))
            .contains(text.center()),
        "precondition: the press lands in the scroll container, whose keys it would take"
    );
    d.click_with(text.center(), PointerButton::Secondary, Modifiers::NONE);
    d.frames(4);
    assert!(d.app().popover, "the secondary click left the popover open");
    assert!(
        d.frame().text_menu().is_some(),
        "precondition: the text menu is open"
    );
    assert_eq!(focused(&d), None, "precondition: no item has focus");
    d
}

/// The key of the node that has keyboard focus, on the page or in the text
/// menu: the last step of its path.
fn focused(d: &Driver<App>) -> Option<String> {
    let id = d.ctx().memory(|memory| memory.focused())?;
    let frames = std::iter::once(d.frame()).chain(d.frame().text_menu());
    let path = frames
        .filter_map(|frame| frame.node(id))
        .map(|node| node.path().to_owned())
        .next()
        .unwrap_or_else(|| format!("{id:?}"));
    Some(path.rsplit('/').next().unwrap_or_default().to_owned())
}

/// Focus is on a widget of the text menu's own overlay.
fn focus_in_text_menu(d: &Driver<App>) -> bool {
    let Some(menu) = d.frame().text_menu() else {
        return false;
    };
    let shell = menu.shell();
    menu.overlays()
        .iter()
        .any(|overlay| shell.focus_within(overlay.id()))
}

#[test]
fn keys_in_a_text_menu_over_a_scroll_popover_stay_in_the_menu() {
    for (key, item) in [
        (Key::ArrowDown, "\"copy\""),
        (Key::ArrowUp, "\"select-all\""),
        (Key::Home, "\"copy\""),
        (Key::End, "\"select-all\""),
    ] {
        let mut d = text_menu_over_popover();
        let anchor = d.rect(Target::suffix("/\"anchor\""));
        d.press(key);
        d.frames(2);
        assert_eq!(focused(&d).as_deref(), Some(item), "{key:?}");
        assert_eq!(
            d.rect(Target::suffix("/\"anchor\"")),
            anchor,
            "{key:?} scrolled the container under the menu"
        );
        assert!(
            focus_in_text_menu(&d),
            "{key:?} left focus in the text menu"
        );
        assert!(d.app().popover, "{key:?} left the popover open");
    }
}

#[test]
fn tab_in_a_text_menu_over_a_scroll_popover_moves_nothing() {
    let mut d = text_menu_over_popover();
    d.press(Key::ArrowDown);
    d.frames(2);
    assert_eq!(focused(&d).as_deref(), Some("\"copy\""), "precondition");
    for keys in [
        KeyboardShortcut::new(Modifiers::NONE, Key::Tab),
        KeyboardShortcut::new(Modifiers::SHIFT, Key::Tab),
    ] {
        d.press(keys);
        d.frames(2);
        assert!(d.frame().text_menu().is_some(), "{keys:?} closed the menu");
        assert_eq!(
            focused(&d).as_deref(),
            Some("\"copy\""),
            "{keys:?} moved focus"
        );
    }
}

#[test]
fn escape_closes_a_text_menu_over_a_scroll_popover_and_leaves_the_popover() {
    let mut d = text_menu_over_popover();
    d.press(Key::ArrowDown);
    d.press(Key::Escape);
    d.frames(4);
    assert!(d.frame().text_menu().is_none(), "Escape closed the menu");
    assert!(d.app().popover, "the popover is still open");
}

#[test]
fn keys_in_a_dropdown_menu_over_a_scroll_popover_stay_in_the_menu() {
    for (key, item) in [
        (Key::ArrowDown, "\"cut\""),
        (Key::ArrowUp, "\"paste\""),
        (Key::Home, "\"cut\""),
        (Key::End, "\"paste\""),
    ] {
        let mut d = driver();
        d.click(Target::suffix("/\"anchor\""));
        d.frames(4);
        assert!(d.app().popover, "precondition: the popover is open");
        d.click(Target::role(Role::Button, "Menu"));
        d.frames(4);
        assert!(
            d.exists(Target::role(Role::MenuItem, "Cut")),
            "precondition: the menu is open"
        );
        d.press(key);
        d.frames(2);
        assert_eq!(focused(&d).as_deref(), Some(item), "{key:?}");
    }
}
