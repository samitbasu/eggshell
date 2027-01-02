//! A menu is as wide as its widest item: its title, the item's gap and what
//! trails it (a shortcut, a detail or a submenu's chevron), so every title
//! keeps at least the gap before its trail, in every style. So does a
//! command list's row, whose title wraps instead.

use eggshell_ui::owned::{command, menu, menubar};
use eggshell_ui::prelude::*;
use eggshell_ui::sheet::Part;
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use eggshell_ui::{
    Builder, Commands, Entries, EntryCommand, Look, SharedLook, TextSpec, TextStyle, Weight, tw,
};
use egui::{Color32, FontFamily, Rect, vec2};

use crate::support;

const RECENT: Entries<&str, u8> = Entries::new("recent");

const LONG_TITLE: &str = "Save a Copy…";
const LONG_KEYS: &str = "Ctrl+Shift+S";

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

fn view<'f>(b: &mut Builder<'_, 'f, ()>, app: &'f ()) {
    b.commands(
        &Commands::new().add_entries(RECENT, EntryCommand::new(|_: &mut (), _| {})),
        app,
    );
    b.div(tw().flex().gap(8.0).p(8.0).items_start(), |b| {
        b.dropdown_menu("file", "File").items(|m| {
            m.item("new", "New").shortcut("Ctrl+N").on_click(|_| {});
            m.item("copy", LONG_TITLE)
                .shortcut(LONG_KEYS)
                .on_click(|_| {});
        });
        b.dropdown_menu("open", "Open").items(|m| {
            m.item("new", "New").shortcut("Ctrl+N").on_click(|_| {});
            m.entry(RECENT, 0, "quarterly-report.txt")
                .detail("Yesterday 10:42")
                .add();
        });
        b.dropdown_menu("more", "More").items(|m| {
            m.item("new", "New").shortcut("Ctrl+N").on_click(|_| {});
            m.submenu("export", "Export to a Long Format", |m| {
                m.item("pdf", "PDF").on_click(|_| {});
            });
        });
        b.menubar("bar").menus(|bar| {
            bar.menu("edit", "Edit").items(|m| {
                m.item("new", "New").shortcut("Ctrl+N").on_click(|_| {});
                m.item("copy", LONG_TITLE)
                    .shortcut(LONG_KEYS)
                    .on_click(|_| {});
            });
        });
        b.command_list("list")
            .named("Actions")
            .classes(tw().w_px(160.0))
            .items(|items| {
                items
                    .item("copy", "Save a Copy of Everything")
                    .shortcut(LONG_KEYS)
                    .on_click(|_| {});
            });
    });
}

fn opened(style: ShadcnStyle, trigger: &str) -> Driver<()> {
    let look = SharedLook::new(Shadcn::new(style).themed());
    let mut d = support::driver(vec2(900.0, 400.0), base_text(), (), view)
        .look(&look)
        .build();
    d.frames(4);
    if !trigger.is_empty() {
        d.click(Target::suffix(trigger)).frames(6);
    }
    d
}

/// The rects of the nodes right under the node at `item`, left to right.
fn children(d: &Driver<()>, item: &str) -> Vec<Rect> {
    let prefix = format!("{item}/");
    let mut rects: Vec<Rect> = support::nodes(d)
        .into_iter()
        .filter(|(path, _)| {
            path.strip_prefix(&prefix)
                .is_some_and(|rest| !rest.contains('/'))
        })
        .map(|(_, rect)| rect)
        .collect();
    rects.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
    rects
}

/// The gap between an item's title (its first child) and its trail (its
/// last), and their widths together.
fn title_to_trail(d: &Driver<()>, item: &str) -> (f32, f32) {
    let rects = children(d, item);
    let [title, .., trail] = rects.as_slice() else {
        panic!("{item} has a title and a trail: {rects:?}");
    };
    (trail.min.x - title.max.x, title.width() + trail.width())
}

fn gap_of(look: &Look, part: impl Part) -> f32 {
    support::part(look, part)
        .taffy_style_at(look.tokens.spacing)
        .gap
        .width
        .into_raw()
        .value()
}

/// `widest` has a long title and trail, the widest of `items`' (so it sets
/// the menu's width), and keeps at least `gap` between them.
fn keeps_the_gap(d: &Driver<()>, (items, widest): (&[&str], &str), gap: f32, what: &str) {
    let (shown, width) = title_to_trail(d, widest);
    assert!(
        width > 120.0,
        "precondition, {what}: {widest} has a long title and trail"
    );
    for item in items {
        assert!(
            title_to_trail(d, item).1 <= width,
            "precondition, {what}: {widest} is the widest item"
        );
    }
    assert!(gap > 0.0, "precondition, {what}: the look has a gap");
    assert!(
        shown >= gap - 0.01,
        "{what}: {shown} between the title and its trail, less than the look's gap {gap}"
    );
}

fn look_of(style: ShadcnStyle) -> Look {
    (*Shadcn::new(style).themed().light).clone()
}

#[test]
fn a_dropdown_menus_widest_item_keeps_the_gap_before_its_shortcut_detail_or_chevron() {
    for &style in ShadcnStyle::ALL {
        let gap = gap_of(&look_of(style), menu::Part::Item);
        let d = opened(style, r#"/"file""#);
        keeps_the_gap(
            &d,
            (&[r#"/"file"/"new""#], r#"/"file"/"copy""#),
            gap,
            &format!("{style:?} shortcut"),
        );
        let d = opened(style, r#"/"open""#);
        let recent = support::nodes(&d)
            .into_iter()
            .map(|(path, _)| path)
            .find(|path| path.starts_with(r#"/"open"/("#) && !path.contains("/<"))
            .expect("the entry's item");
        keeps_the_gap(
            &d,
            (&[r#"/"open"/"new""#], &recent),
            gap,
            &format!("{style:?} detail"),
        );
        let d = opened(style, r#"/"more""#);
        let gap = gap_of(&look_of(style), menu::Part::SubTrigger);
        keeps_the_gap(
            &d,
            (&[r#"/"more"/"new""#], r#"/"more"/"export""#),
            gap,
            &format!("{style:?} chevron"),
        );
    }
}

#[test]
fn a_menubars_menu_keeps_the_gap_before_a_long_shortcut() {
    for &style in ShadcnStyle::ALL {
        let gap = gap_of(&look_of(style), menubar::Part::Item);
        let d = opened(style, r#"/"bar"/"edit""#);
        keeps_the_gap(
            &d,
            (&[r#"/"bar"/"edit"/"new""#], r#"/"bar"/"edit"/"copy""#),
            gap,
            &format!("{style:?} menubar"),
        );
    }
}

#[test]
fn a_command_lists_row_keeps_the_gap_before_its_shortcut() {
    for &style in ShadcnStyle::ALL {
        let gap = gap_of(&look_of(style), command::Part::Item);
        let d = opened(style, "");
        let row = support::nodes(&d)
            .into_iter()
            .map(|(path, _)| path)
            .find(|path| path.ends_with(r#"Row(Id::NULL.with(0).with(("&str", "copy")))"#))
            .expect("the list's row");
        let rects = children(&d, &row);
        let (title, trail) = (rects[0], rects[rects.len() - 1]);
        assert!(
            title.height() > trail.height(),
            "precondition, {style:?}: the title is too long for its row and wraps"
        );
        assert!(
            trail.min.x - title.max.x >= gap - 0.01,
            "{style:?}: {} between the title and its shortcut, less than the look's gap {gap}",
            trail.min.x - title.max.x
        );
    }
}
