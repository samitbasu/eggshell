//! What the arrow keys do at the first and last item of an overlay: a menu
//! and a listbox go around unless `wrap` stops them, and a `wrap` where
//! there are no ends is reported.

use eggshell_ui::overlay::{Anchor, Focus, Nav, Placement, Wrap};
use eggshell_ui::testing::Driver;
use eggshell_ui::{Builder, Problem, TextSpec, TextStyle, Weight, tw};
use egui::{Color32, FontFamily, Key, Role, vec2};

use crate::support::{self, focused_path};

#[derive(Clone, Copy, Debug, Hash)]
enum Part {
    Page,
    Trigger,
    List,
    Box,
    Item(u8),
}

const ITEMS: u8 = 3;

struct App {
    nav: Nav,
    wrap: Option<Wrap>,
    open: bool,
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

fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key(Part::Page, tw().flex().flex_col().p(2.0), |s| {
        s.button(Part::Trigger, "Trigger")
            .on_click(|app: &mut App| app.open = true);
        if !app.open {
            return;
        }
        let trigger = s.id_of(Part::Trigger);
        let (role, item_role, focus) = if app.nav == Nav::Listbox {
            (Role::ListBox, Role::ListBoxOption, Focus::Stay)
        } else {
            (Role::Menu, Role::MenuItem, Focus::Enter)
        };
        s.overlay(Part::List)
            .anchor(Anchor::Node(trigger))
            .placement(Placement::below())
            .focus(focus)
            .nav(app.nav)
            .when_some(app.wrap, |chain, wrap| chain.wrap(wrap))
            .role(role)
            .named("Items")
            .on_dismiss(|app: &mut App| app.open = false)
            .children(|s| {
                s.div_with_key(Part::Box, tw().flex().flex_col().gap(1.0), |s| {
                    for index in 0..ITEMS {
                        s.div_with_key(
                            Part::Item(index),
                            tw().w_px(110.0)
                                .h_px(24.0)
                                .sense_click()
                                .hover(|p| p.bg(Color32::LIGHT_BLUE)),
                            |s| s.text(tw(), "Item"),
                        )
                        .role(item_role)
                        .named("Item")
                        .clickable()
                        .on_click(|_: &mut App| {});
                    }
                });
            });
    });
}

fn path(index: u8) -> String {
    format!("/Page/List/Box/Item({index})")
}

/// Opens the overlay from the keyboard, so that a menu takes the focus.
fn open(nav: Nav, wrap: Option<Wrap>) -> Driver<App> {
    let app = App {
        nav,
        wrap,
        open: false,
    };
    let mut d = support::driver(vec2(300.0, 300.0), base_text(), app, view).build();
    d.frames(4);
    support::drive_past_bar(&mut d);
    for _ in 0..8 {
        if focused_path(&d).as_deref() == Some("/Page/Trigger") {
            break;
        }
        d.press(Key::Tab).frames(3);
    }
    assert_eq!(
        focused_path(&d).as_deref(),
        Some("/Page/Trigger"),
        "precondition"
    );
    d.press(Key::Enter).frames(4);
    assert!(d.app().open, "precondition: open");
    d
}

/// The item the arrow keys are on: the focused one in a menu, the
/// highlighted one in a listbox.
fn current(d: &Driver<App>) -> Option<u8> {
    if d.app().nav == Nav::Listbox {
        let lit: Vec<u8> = (0..ITEMS)
            .filter(|&index| support::fill_of(d, &path(index)) == Some(Color32::LIGHT_BLUE))
            .collect();
        assert!(lit.len() <= 1, "one highlight at most: {lit:?}");
        lit.first().copied()
    } else {
        (0..ITEMS).find(|&index| focused_path(d) == Some(path(index)))
    }
}

/// Puts the arrow keys on the first item.
fn on_first(d: &mut Driver<App>) {
    if d.app().nav == Nav::Listbox {
        d.press(Key::ArrowDown).frames(3);
    }
    assert_eq!(current(d), Some(0), "precondition: on the first item");
}

/// The items Up from the first and Down from the last go to.
fn past_the_ends(nav: Nav, wrap: Option<Wrap>) -> (Option<u8>, Option<u8>) {
    let mut d = open(nav, wrap);
    on_first(&mut d);
    d.press(Key::ArrowUp).frames(3);
    let up = current(&d);
    d.press(Key::End).frames(3);
    assert_eq!(
        current(&d),
        Some(ITEMS - 1),
        "precondition: on the last item"
    );
    d.press(Key::ArrowDown).frames(3);
    (up, current(&d))
}

#[test]
fn a_menu_goes_around_unless_told() {
    assert_eq!(past_the_ends(Nav::Menu, None), (Some(ITEMS - 1), Some(0)));
}

#[test]
fn a_listbox_goes_around_unless_told() {
    assert_eq!(
        past_the_ends(Nav::Listbox, None),
        (Some(ITEMS - 1), Some(0))
    );
}

#[test]
fn a_menu_told_to_stop_stays_on_its_ends() {
    assert_eq!(
        past_the_ends(Nav::Menu, Some(Wrap::Stop)),
        (Some(0), Some(ITEMS - 1))
    );
}

#[test]
fn a_listbox_told_to_stop_stays_on_its_ends() {
    assert_eq!(
        past_the_ends(Nav::Listbox, Some(Wrap::Stop)),
        (Some(0), Some(ITEMS - 1))
    );
}

#[test]
fn a_wrap_on_an_overlay_grid_is_reported() {
    let mut d = open(Nav::Grid, Some(Wrap::Stop));
    d.expect_reported(Problem::WrapWithoutEnds);
}

#[test]
fn a_wrap_on_an_overlay_with_no_nav_is_reported() {
    let mut d = open(Nav::None, Some(Wrap::Around));
    d.expect_reported(Problem::WrapWithoutEnds);
}

mod on_the_page {
    use super::*;

    /// Which mistake the group's declaration makes.
    #[derive(Clone, Copy)]
    enum Group {
        Grid,
        WrapBeforeNav,
    }

    fn view(b: &mut Builder<'_, '_, Group>, group: &Group) {
        let node = b.div_with_key("swatches", tw().flex().gap(2.0), |b| {
            for name in ["Red", "Green"] {
                b.div_with_key(name, tw().sense_click().px(8.0), |b| b.text(tw(), name))
                    .role(Role::GridCell)
                    .named(name);
            }
        });
        match group {
            Group::Grid => node.nav(Nav::Grid).wrap(Wrap::Stop),
            Group::WrapBeforeNav => node.wrap(Wrap::Stop).nav(Nav::Row),
        };
    }

    fn reported(group: Group) {
        let mut d = support::driver(vec2(300.0, 100.0), base_text(), group, view).build();
        d.frames(2);
        d.expect_reported(Problem::WrapWithoutEnds);
    }

    #[test]
    fn a_wrap_on_a_grid_is_reported() {
        reported(Group::Grid);
    }

    #[test]
    fn a_wrap_before_the_nav_is_reported() {
        reported(Group::WrapBeforeNav);
    }
}
