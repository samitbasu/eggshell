//! The button group: shadcn's `ButtonGroup`, its members' outlines merged
//! into one, driven through the real layout, event and draw path.

use eggshell_ui::owned::button_group;
use eggshell_ui::owned::separator::Orientation;
use eggshell_ui::prelude::*;
use eggshell_ui::testing::{Driver, Target};

use eggshell_ui::owned::button::{Face, variant};
use eggshell_ui::theme::size;
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use eggshell_ui::{Builder, SharedLook, TextStyle, tw};
use eggshell_ui::{Icon, icons};
use egui::{Rect, Role, Theme, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support;

const WORDS: [&str; 3] = ["Archive", "Report", "Snooze"];

#[derive(Default)]
struct App {
    clicks: Vec<&'static str>,
}

fn members(b: &mut Builder<'_, '_, App>) {
    for word in WORDS {
        b.button(word, word)
            .variant(variant::OUTLINE)
            .on_click(move |app: &mut App| app.clicks.push(word));
    }
}

fn row(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("mail", Orientation::Horizontal, members)
            .named("Mail")
            .add();
    });
}

fn stack(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("mail", Orientation::Vertical, members)
            .named("Mail")
            .add();
    });
}

fn driver(view: support::View<App>, style: ShadcnStyle) -> Driver<App> {
    let tokens = Shadcn::new(style).tokens(Theme::Light);
    let mut d = support::driver(
        vec2(500.0, 300.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        view,
    )
    .look(&SharedLook::new(Shadcn::new(style).themed()))
    .theme(Theme::Light)
    .build();
    d.frames(6);
    d
}

/// Each member's placed node: its rect, corner radii and border widths.
fn placed(d: &Driver<App>) -> Vec<(Rect, egui::CornerRadius, eggshell_ui::Sides<f32>)> {
    WORDS
        .iter()
        .map(|word| {
            let rect = d.rect(member(d, word));
            let node = d
                .frame()
                .nodes()
                .find(|node| node.rect() == rect && node.id().is_some())
                .unwrap_or_else(|| panic!("{word} is placed"));
            (node.rect(), node.paint().radius, node.border())
        })
        .collect()
}

fn member(d: &Driver<App>, word: &'static str) -> Target {
    d.path("mail").at(word).into()
}

const STYLES: [ShadcnStyle; 3] = [ShadcnStyle::Vega, ShadcnStyle::Nova, ShadcnStyle::Rhea];

#[test]
fn a_row_keeps_only_its_outer_corners_and_draws_each_touching_border_once() {
    for style in STYLES {
        let d = driver(row, style);
        let [first, middle, last] = placed(&d)[..] else {
            unreachable!()
        };
        assert!(
            first.1.nw > 0 && first.1.sw > 0,
            "{style:?}: precondition: the members are rounded, {:?}",
            first.1
        );
        assert_eq!(
            (first.1.ne, first.1.se),
            (0, 0),
            "{style:?}: first's trailing"
        );
        assert_eq!(middle.1, egui::CornerRadius::ZERO, "{style:?}: middle");
        assert_eq!((last.1.nw, last.1.sw), (0, 0), "{style:?}: last's leading");
        assert!(last.1.ne > 0 && last.1.se > 0, "{style:?}: last's trailing");
        assert!(
            first.2.left > 0.0,
            "{style:?}: the first keeps its left border"
        );
        for (at, member) in [middle, last].iter().enumerate() {
            assert_eq!(
                member.2.left,
                0.0,
                "{style:?}: member {} has no left border",
                at + 1
            );
        }
        assert_eq!(first.0.right(), middle.0.left(), "{style:?}: members touch");
        assert_eq!(middle.0.right(), last.0.left(), "{style:?}: members touch");
    }
}

#[test]
fn a_stack_keeps_only_its_outer_corners_and_draws_each_touching_border_once() {
    for style in STYLES {
        let d = driver(stack, style);
        let [first, middle, last] = placed(&d)[..] else {
            unreachable!()
        };
        assert!(first.1.nw > 0 && first.1.ne > 0, "{style:?}: precondition");
        assert_eq!(
            (first.1.sw, first.1.se),
            (0, 0),
            "{style:?}: first's bottom"
        );
        assert_eq!(middle.1, egui::CornerRadius::ZERO, "{style:?}: middle");
        assert_eq!((last.1.nw, last.1.ne), (0, 0), "{style:?}: last's top");
        assert!(last.1.sw > 0 && last.1.se > 0, "{style:?}: last's bottom");
        assert!(first.2.top > 0.0);
        assert_eq!((middle.2.top, last.2.top), (0.0, 0.0), "{style:?}");
        assert_eq!(first.0.bottom(), middle.0.top(), "{style:?}: members touch");
        assert_eq!(
            first.0.width(),
            last.0.width(),
            "{style:?}: members share a width"
        );
    }
}

#[test]
fn a_focused_members_ring_is_painted_over_its_neighbours() {
    let mut d = driver(row, ShadcnStyle::Vega);
    d.tab_to(member(&d, "Report")).frames(4);
    let [_, report, snooze] = placed(&d)[..] else {
        unreachable!()
    };
    let shapes = support::shapes(&d);
    let ring = shapes
        .iter()
        .rposition(|shape| {
            matches!(shape, egui::Shape::Rect(r)
                if support::same(r.rect, report.0) && r.stroke_kind == egui::StrokeKind::Outside && r.stroke.width > 0.0)
        })
        .expect("the focused member wears a ring");
    let neighbour = shapes
        .iter()
        .rposition(|shape| {
            matches!(shape, egui::Shape::Rect(r)
                if support::same(r.rect, snooze.0) && r.stroke_kind == egui::StrokeKind::Inside)
        })
        .expect("precondition: the neighbour paints a box");
    assert!(
        ring > neighbour,
        "the ring is painted after the neighbour's box"
    );
}

#[test]
fn the_group_is_a_named_group_holding_its_buttons() {
    let d = driver(row, ShadcnStyle::Vega);
    let group = d.harness().get_by_role_and_label(Role::Group, "Mail");
    let buttons: Vec<_> = group
        .query_all_by_role(Role::Button)
        .map(|child| child.accesskit_node().label().unwrap_or_default())
        .collect();
    assert_eq!(buttons, WORDS);
}

fn labelled(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("url", Orientation::Horizontal, |b| {
            button_group::text(b, "Protocol");
            members(b);
        })
        .add();
    });
}

#[test]
fn a_group_with_no_name_is_labelled_by_its_text() {
    let d = driver(labelled, ShadcnStyle::Vega);
    let group = d
        .harness()
        .query_all_by_role(Role::Group)
        .next()
        .expect("the group");
    let labels: Vec<_> = group
        .accesskit_node()
        .labelled_by()
        .map(|label| label.value())
        .collect();
    assert_eq!(labels, [Some("Protocol".to_owned())]);
}

fn focused(d: &Driver<App>) -> Option<&'static str> {
    WORDS.into_iter().find(|word| {
        d.harness()
            .get_by_role_and_label(Role::Button, word)
            .accesskit_node()
            .is_focused()
    })
}

/// The members without the group, as plain buttons side by side.
fn loose(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.div_with_key("mail", tw().flex(), members);
    });
}

/// Where focus is after `keys`, starting on the first member.
fn after(view: support::View<App>, keys: &[egui::Key]) -> Option<&'static str> {
    let mut d = driver(view, ShadcnStyle::Vega);
    d.tab_to(member(&d, "Archive")).frames(2);
    for key in keys {
        d.press(*key).frames(2);
    }
    focused(&d)
}

#[test]
fn tab_moves_through_the_members_one_by_one() {
    use egui::Key::Tab;
    assert_eq!(after(row, &[]), Some("Archive"));
    assert_eq!(after(row, &[Tab]), Some("Report"));
    assert_eq!(after(row, &[Tab, Tab]), Some("Snooze"));
    assert_eq!(after(row, &[Tab, Tab, Tab]), None, "Tab leaves the group");
}

#[test]
fn the_group_adds_no_arrow_keys() {
    use egui::Key::{ArrowLeft, ArrowRight, Tab};
    for keys in [
        &[ArrowRight][..],
        &[Tab, ArrowLeft],
        &[Tab, Tab, ArrowRight],
    ] {
        assert_eq!(after(row, keys), after(loose, keys), "{keys:?}");
    }
}

fn separated(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().gap(8.0).p(4.0), |b| {
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            b.button_group(format!("{orientation:?}"), orientation, |b| {
                b.button("one", "One").on_click(|_: &mut App| {});
                button_group::separator(b);
                b.button("two", "Two")
                    .refused("Not now")
                    .on_click(|_: &mut App| {});
            })
            .add();
        }
    });
}

#[test]
fn a_separator_runs_across_its_groups_direction_and_members_keep_their_refusal() {
    let d = driver(separated, ShadcnStyle::Vega);
    let lines: Vec<Rect> = d
        .frame()
        .nodes()
        .filter(|node| node.kind() == Some(eggshell_ui::NodeKind::Div))
        .filter(|node| {
            node.paint().background.is_some()
                && node.rect().width().min(node.rect().height()) <= 1.0
        })
        .map(|node| node.rect())
        .collect();
    assert_eq!(
        lines.len(),
        2,
        "precondition: a line in each group, {lines:?}"
    );
    assert!(
        lines[0].height() > lines[0].width(),
        "down a row: {:?}",
        lines[0]
    );
    assert!(
        lines[1].width() > lines[1].height(),
        "across a stack: {:?}",
        lines[1]
    );
    let refused = d
        .harness()
        .query_all_by_role(Role::Button)
        .filter(|node| node.accesskit_node().label().as_deref() == Some("Two"))
        .all(|node| node.accesskit_node().is_disabled());
    assert!(refused, "a refused member stays refused in its group");
}

fn painted(d: &Driver<App>, text: &str) -> bool {
    support::shapes(d).iter().any(|shape| match shape {
        egui::Shape::Text(shape) => shape.galley.text() == text,
        _ => false,
    })
}

/// Icon toggles with separators between them, as a toolbar holds them.
fn toolbar(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("tools", Orientation::Horizontal, |b| {
            b.toggle("bold", Face::icon(Icon::new(icons::PLUS), "Bold"), false)
                .variant(variant::OUTLINE)
                .size(size::ICON)
                .tooltip("Bold text")
                .on_change(|_: &mut App, _| {});
            button_group::separator(b);
            b.toggle("wrap", Face::icon(Icon::new(icons::MINUS), "Wrap"), false)
                .variant(variant::OUTLINE)
                .size(size::ICON)
                .tooltip("Wrap lines")
                .refused("Not in a table")
                .on_change(|_: &mut App, _| {});
        })
        .named("Tools")
        .add();
    });
}

#[test]
fn grouped_toggles_keep_their_tooltips_and_refusals() {
    let mut d = driver(toolbar, ShadcnStyle::Vega);
    d.hover(Target::suffix("/\"bold\""));
    support::rest_for_tooltip(&mut d);
    assert!(painted(&d, "Bold text"), "a member keeps its tooltip");
    d.hover(Target::suffix("/\"wrap\""));
    support::rest_for_tooltip(&mut d);
    assert!(
        painted(&d, "Not in a table"),
        "a refused member shows its reason"
    );
    assert!(
        !painted(&d, "Wrap lines"),
        "the reason replaces its tooltip"
    );
    let wrap = d.harness().get_by_label("Wrap");
    assert!(wrap.accesskit_node().is_disabled());
}

/// A split button: an action, then a caret that opens a dropdown menu.
fn split(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("split", Orientation::Horizontal, |b| {
            b.button("follow", "Follow")
                .variant(variant::OUTLINE)
                .on_click(|app: &mut App| app.clicks.push("Follow"));
            b.dropdown_menu("more", Face::icon(Icon::new(icons::CHEVRON_DOWN), "More"))
                .variant(variant::OUTLINE)
                .with_options(eggshell_ui::owned::button::Options::new().size(size::ICON))
                .items(|m| {
                    m.item("mute", "Mute")
                        .on_click(|app: &mut App| app.clicks.push("Mute"));
                });
        })
        .add();
    });
}

/// The bordered box drawn exactly over the node at `target`.
fn box_of(
    d: &Driver<App>,
    target: impl Into<Target>,
) -> (Rect, egui::CornerRadius, eggshell_ui::Sides<f32>) {
    let rect = d.rect(target);
    let node = d
        .frame()
        .nodes()
        .find(|node| node.rect() == rect && node.id().is_some())
        .expect("a placed node");
    (node.rect(), node.paint().radius, node.border())
}

#[test]
fn a_split_buttons_caret_closes_the_outline_and_opens_its_menu() {
    let mut d = driver(split, ShadcnStyle::Vega);
    let action = box_of(&d, Target::suffix("/\"follow\""));
    let caret = box_of(&d, Target::suffix("/\"more\""));
    assert_eq!(
        (action.1.ne, action.1.se),
        (0, 0),
        "the action's trailing corners are square"
    );
    assert!(action.1.nw > 0, "precondition: the action is rounded");
    assert_eq!(
        (caret.1.nw, caret.1.sw),
        (0, 0),
        "the caret's leading corners are square"
    );
    assert_eq!(
        (caret.1.ne, caret.1.se),
        (action.1.nw, action.1.sw),
        "the caret closes the outline"
    );
    assert_eq!(caret.2.left, 0.0, "the touching border draws once");
    assert_eq!(action.0.right(), caret.0.left(), "they touch");
    d.click(Target::role(Role::Button, "More")).frames(4);
    assert!(painted(&d, "Mute"), "the caret opens its menu");
}

fn small(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("mail", Orientation::Horizontal, |b| {
            for word in WORDS {
                b.button(word, word)
                    .variant(variant::OUTLINE)
                    .size(size::SM)
                    .on_click(|_: &mut App| {});
            }
        })
        .add();
    });
}

#[test]
fn small_members_take_the_groups_radius_as_shadcns_do() {
    let d = driver(small, ShadcnStyle::Nova);
    let [first, _, last] = placed(&d)[..] else {
        unreachable!()
    };
    let lg = Shadcn::new(ShadcnStyle::Nova)
        .tokens(Theme::Light)
        .radius
        .lg();
    assert_eq!(
        f32::from(first.1.nw),
        lg,
        "in-data-[slot=button-group]:rounded-lg"
    );
    assert_eq!(
        (first.1.nw, first.1.sw),
        (last.1.ne, last.1.se),
        "both ends alike"
    );
}

fn url(b: &mut Builder<'_, '_, App>, _: &App) {
    b.div(tw().flex().p(4.0), |b| {
        b.button_group("url", Orientation::Horizontal, |b| {
            button_group::text(b, "https://");
            b.text_field("host", "example.com")
                .named("Host")
                .on_change(|_: &mut App, _| {});
            b.button("go", "Go")
                .variant(variant::OUTLINE)
                .on_click(|_: &mut App| {});
        })
        .add();
    });
}

#[test]
fn a_field_between_members_leaves_its_left_side_to_its_neighbour() {
    let d = driver(url, ShadcnStyle::Vega);
    let field = d.rect(Target::suffix("/\"host\""));
    let strokes: Vec<egui::epaint::RectShape> = support::shapes(&d)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(r) if r.stroke.width > 0.0 && r.stroke.color.a() > 0 => {
                Some(r.clone())
            }
            _ => None,
        })
        .filter(|r| {
            r.rect.y_range() == field.y_range()
                && r.rect.center().x > field.left()
                && r.rect.center().x < field.right()
        })
        .collect();
    let [frame] = &strokes[..] else {
        panic!("one frame stroked over the field: {strokes:?}")
    };
    assert!(
        frame.rect.left() < field.left(),
        "its left side is open: {:?}",
        frame.rect
    );
    assert!(
        (frame.rect.right() - field.right()).abs() < 0.5,
        "its right side is the one border it shares with the button: {:?}",
        frame.rect
    );
    assert_eq!(
        frame.corner_radius,
        egui::CornerRadius::ZERO,
        "its corners are square"
    );
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.55
}

/// The corners the border drawn around `member`'s box is stroked with: the
/// stroke that reaches the box's far side.
fn stroked_corners(d: &Driver<App>, member: Rect, far: egui::Direction) -> egui::CornerRadius {
    let reaches = |r: &egui::epaint::RectShape| match far {
        egui::Direction::LeftToRight => {
            near(r.rect.right(), member.right())
                && near(r.rect.top(), member.top())
                && near(r.rect.bottom(), member.bottom())
        }
        _ => {
            near(r.rect.bottom(), member.bottom())
                && near(r.rect.left(), member.left())
                && near(r.rect.right(), member.right())
        }
    };
    support::shapes(d)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(r)
                if r.stroke.width > 0.0 && r.stroke.color.a() > 0 && reaches(r) =>
            {
                Some(r.corner_radius)
            }
            _ => None,
        })
        .next_back()
        .unwrap_or_else(|| panic!("a border is stroked around {member:?}"))
}

#[test]
fn the_last_members_border_is_drawn_round_at_the_groups_end() {
    for style in STYLES {
        let d = driver(row, style);
        let last = placed(&d)[2];
        assert!(
            last.1.ne > 0,
            "{style:?}: precondition: the box is rounded, {:?}",
            last.1
        );
        let drawn = stroked_corners(&d, last.0, egui::Direction::LeftToRight);
        assert!(
            drawn.ne > 0 && drawn.se > 0,
            "{style:?}: the right end is drawn round: {drawn:?}"
        );
        assert_eq!(
            (drawn.nw, drawn.sw),
            (0, 0),
            "{style:?}: the inner corners are square"
        );

        let d = driver(stack, style);
        let last = placed(&d)[2];
        let drawn = stroked_corners(&d, last.0, egui::Direction::TopDown);
        assert!(
            drawn.sw > 0 && drawn.se > 0,
            "{style:?}: the bottom end is drawn round: {drawn:?}"
        );
        assert_eq!(
            (drawn.nw, drawn.ne),
            (0, 0),
            "{style:?}: the inner corners are square"
        );
    }
}
