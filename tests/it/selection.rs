//! Selectable text (issue #39) through the real path: pointer drags and
//! `Event::Copy` dispatched by kittest into egui's label selection.

use eggshell_ui::WindowFocus;
use eggshell_ui::contract::{Highlight, Selection};
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Color32, Event, OutputCommand, Pos2, Rect, pos2, vec2};

use crate::support::{self, press_and_release};

const FIRST: &str = "Alpha bravo charlie";
const SECOND: &str = "Delta echo foxtrot";

#[derive(Default)]
struct App {
    row_clicks: u32,
    select: Select,
}

#[derive(Clone, Copy, Default)]
enum Select {
    #[default]
    Auto,
    Text,
    None,
}

/// ```html
/// <div class="flex flex-col gap-4 p-4">
///   <p>Alpha bravo charlie</p>
///   <p>Delta echo foxtrot</p>
///   <button>Clickable row</button>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    let mode = |classes: eggshell_ui::Tw| match app.select {
        Select::Auto => classes,
        Select::Text => classes.select_text(),
        Select::None => classes.select_none(),
    };
    b.div(tw().flex().flex_col().gap(4.0).p(4.0), |b| {
        b.div_with_key("first", mode(tw()), |b| b.text(tw(), FIRST))
            .draw(|_, _| {});
        b.div_with_key("second", mode(tw()), |b| b.text(tw(), SECOND))
            .draw(|_, _| {});
        b.text_with_key("row", mode(tw().sense_click()), "Clickable row")
            .clickable()
            .on_click(|app| {
                app.row_clicks += 1;
            });
    });
}

fn base() -> TextStyle {
    let tokens = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
        .tokens(egui::Theme::Light);
    TextStyle::new(tokens.text_role(), tokens.foreground)
}

fn harness(select: Select) -> Driver<App> {
    let mut d = support::driver(
        vec2(300.0, 200.0),
        base(),
        App {
            select,
            ..App::default()
        },
        view,
    )
    .build();
    d.frames(6);
    d
}

fn text_of(d: &Driver<App>, node: &str) -> Rect {
    d.rect(Target::suffix(&format!("/\"{node}\"/<text>")))
}

fn copied(d: &mut Driver<App>) -> Option<String> {
    d.event(Event::Copy);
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

fn inside(rect: Rect, x: f32) -> Pos2 {
    pos2(rect.min.x + x, rect.center().y)
}

#[test]
fn dragging_across_a_paragraph_selects_and_copies_it() {
    let mut d = harness(Select::Auto);
    let rect = text_of(&d, "first");
    assert!(
        rect.width() > 60.0,
        "the paragraph is wide enough to drag in"
    );
    d.drag(inside(rect, 1.0), inside(rect, rect.width() - 1.0));
    assert_eq!(copied(&mut d).as_deref(), Some(FIRST));
}

#[test]
fn dragging_from_one_paragraph_to_the_next_copies_both() {
    let mut d = harness(Select::Auto);
    let (first, second) = (text_of(&d, "first"), text_of(&d, "second"));
    assert!(first.max.y < second.min.y, "the paragraphs are stacked");
    d.drag(inside(first, 1.0), inside(second, second.width() - 1.0));
    let copied = copied(&mut d).expect("something was copied");
    assert!(
        copied.contains(FIRST) && copied.contains(SECOND),
        "{copied:?}"
    );
}

#[test]
fn a_click_on_text_inside_a_clickable_row_activates_it_and_selects_nothing() {
    let mut d = harness(Select::Auto);
    let row = d.rect(Target::suffix("/\"row\""));
    assert!(row.width() > 20.0);
    d.drag(inside(row, 1.0), inside(row, row.width() - 1.0));
    press_and_release(&mut d, row.center());
    assert_eq!(d.app().row_clicks, 1);
    assert_eq!(copied(&mut d), None);
}

#[test]
fn select_none_text_cannot_be_selected() {
    let mut d = harness(Select::None);
    let rect = text_of(&d, "first");
    d.drag(inside(rect, 1.0), inside(rect, rect.width() - 1.0));
    assert_eq!(copied(&mut d), None);
}

#[test]
fn select_text_makes_a_clickable_row_selectable() {
    let mut d = harness(Select::Text);
    let row = d.rect(Target::suffix("/\"row\""));
    d.drag(inside(row, 1.0), inside(row, row.width() - 1.0));
    assert_eq!(copied(&mut d).as_deref(), Some("Clickable row"));
}

#[test]
fn selecting_does_not_change_layout() {
    let rects = |select: Select| {
        let d = harness(select);
        support::nodes(&d)
    };
    let selectable = rects(Select::Text);
    assert_eq!(selectable, rects(Select::None));
    assert!(!selectable.is_empty());
}

#[test]
fn a_live_selection_does_not_move_anything() {
    let mut d = harness(Select::Auto);
    let before = support::nodes(&d);
    let rect = text_of(&d, "first");
    d.drag(inside(rect, 1.0), inside(rect, rect.width() - 1.0));
    assert!(copied(&mut d).is_some(), "there is a selection");
    assert_eq!(support::nodes(&d), before);
}

#[test]
fn a_click_on_select_text_in_a_clickable_row_still_activates_it() {
    let mut d = harness(Select::Text);
    let at = d.painted().expect("Clickable row").rect().center();
    assert!(
        d.rect(Target::suffix("/\"row\"")).contains(at),
        "precondition: the text lies over the row"
    );
    press_and_release(&mut d, at);
    d.frames(2);
    assert_eq!(d.app().row_clicks, 1);
}

/// Text in nodes that sense only the pointer's hover: a card with a hover
/// look, and a span with a tooltip.
mod hover_only {
    use super::*;
    use egui::Color32;

    const CARD: &str = "Golf hotel india";
    const TIPPED: &str = "Juliet kilo lima";
    const LIT: Color32 = Color32::RED;

    /// ```html
    /// <div class="flex flex-col gap-4 p-4">
    ///   <div id="card" class="p-2 bg-gray hover:bg-red"><p>Golf hotel india</p></div>
    ///   <span id="tipped" title="A tip">Juliet kilo lima</span>
    /// </div>
    /// ```
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.div(tw().flex().flex_col().items_start().gap(4.0).p(4.0), |b| {
            b.div_with_key(
                "card",
                tw().p(8.0).bg(Color32::GRAY).hover(|p| p.bg(LIT)),
                |b| b.text(tw(), CARD),
            );
            b.text_with_key("tipped", tw(), TIPPED).tooltip("A tip");
        });
    }

    fn harness() -> Driver<()> {
        let mut d = support::driver(vec2(300.0, 200.0), base(), (), view).build();
        d.frames(6);
        d
    }

    fn copied(d: &mut Driver<()>) -> Option<String> {
        d.event(Event::Copy);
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

    fn card_text(d: &Driver<()>) -> Rect {
        d.painted().expect(CARD).rect()
    }

    #[test]
    fn text_in_a_node_with_a_hover_look_selects() {
        let mut d = harness();
        let rect = card_text(&d);
        d.drag(inside(rect, 1.0), inside(rect, rect.width() - 1.0));
        assert_eq!(copied(&mut d).as_deref(), Some(CARD));
    }

    #[test]
    fn the_node_stays_hovered_while_the_pointer_is_over_its_text() {
        let mut d = harness();
        assert_ne!(support::fill_of(&d, "/\"card\""), Some(LIT), "precondition");
        let at = card_text(&d).center();
        assert!(
            d.rect(Target::suffix("/\"card\"")).contains(at),
            "precondition: the text lies in the card"
        );
        d.hover(at).frames(4);
        assert_eq!(support::fill_of(&d, "/\"card\""), Some(LIT));
    }

    #[test]
    fn a_tooltip_on_selectable_text_opens_over_it() {
        let mut d = harness();
        let text = d.painted().expect(TIPPED).rect();
        d.hover(text.center());
        support::rest_for_tooltip(&mut d);
        assert!(
            support::nodes(&d)
                .iter()
                .any(|(path, _)| path.contains("Tooltip(")),
            "the tooltip opened"
        );
        d.drag(inside(text, 1.0), inside(text, text.width() - 1.0));
        assert_eq!(copied(&mut d).as_deref(), Some(TIPPED));
    }
}

const FOCUSED: Color32 = Color32::from_rgb(10, 120, 240);
const UNFOCUSED: Color32 = Color32::from_rgb(200, 200, 200);
const SELECTED_TEXT: Color32 = Color32::from_rgb(250, 20, 20);

/// The paragraphs, in a look whose selection looks differ by the window's
/// focus: own-coloured text on `FOCUSED` while focused, `SELECTED_TEXT` on
/// `UNFOCUSED` while not. The first paragraph's text is dragged across.
fn selected_first(focused_text: Option<Color32>) -> (Driver<App>, Rect) {
    let look = support::shadcn_with(move |look| {
        look.selection = Selection::new(Highlight::new(UNFOCUSED, Some(SELECTED_TEXT)));
        look.selection.focused = Highlight::new(FOCUSED, focused_text);
    });
    let mut d = support::driver(vec2(300.0, 200.0), base(), App::default(), view)
        .look(&eggshell_ui::SharedLook::new(look))
        .build();
    d.frames(6);
    let rect = text_of(&d, "first");
    d.drag(inside(rect, 1.0), inside(rect, rect.width() - 1.0));
    d.frames(2);
    (d, rect)
}

#[test]
fn selected_text_takes_the_focused_look_then_the_unfocused_one_when_the_window_blurs() {
    let (mut d, rect) = selected_first(None);
    assert!(support::selection_painted(
        &d,
        rect.expand(1.0),
        FIRST,
        FOCUSED
    ));
    assert!(!support::selection_painted(
        &d,
        rect.expand(1.0),
        FIRST,
        UNFOCUSED
    ));

    d.window_focus(WindowFocus::Blurred);
    d.frames(2);
    assert!(support::selection_painted(
        &d,
        rect.expand(1.0),
        FIRST,
        UNFOCUSED
    ));
    assert_eq!(
        support::text_color(&d, rect.expand(1.0), FIRST),
        SELECTED_TEXT
    );

    d.window_focus(WindowFocus::Focused);
    d.frames(2);
    assert!(support::selection_painted(
        &d,
        rect.expand(1.0),
        FIRST,
        FOCUSED
    ));
}

#[test]
fn selected_text_without_a_color_of_its_own_keeps_the_texts() {
    let own = base().color;
    assert_ne!(own, SELECTED_TEXT, "precondition: the colours differ");
    let (d, rect) = selected_first(None);
    assert!(
        support::selection_painted(&d, rect.expand(1.0), FIRST, FOCUSED),
        "precondition: the text is selected"
    );
    assert_eq!(support::text_color(&d, rect.expand(1.0), FIRST), own);

    let (d, rect) = selected_first(Some(SELECTED_TEXT));
    assert_eq!(
        support::text_color(&d, rect.expand(1.0), FIRST),
        SELECTED_TEXT
    );
}
