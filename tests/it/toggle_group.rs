//! `toggle_group::Group`: exclusive toggles placed anywhere below the group's builder,
//! driven through the real layout, event and draw path.

use eggshell_ui::prelude::*;
use eggshell_ui::theme::ShadcnStyle;
use std::sync::Arc;

use eggshell_ui::contract::{Size, Themed};
use eggshell_ui::owned::{
    button::{self, Face},
    toggle_group,
};
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{Shadcn, Tokens, size};
use eggshell_ui::{Builder, Look, Problem, TextStyle, tw};
use egui::{Rect, Role, Theme, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, box_at};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Part {
    Tools,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Tool {
    Select,
    Pan,
    Zoom,
    Pen,
}

const LABELS: [(Tool, &str); 4] = [
    (Tool::Select, "Select"),
    (Tool::Pan, "Pan"),
    (Tool::Zoom, "Zoom"),
    (Tool::Pen, "Pen"),
];

struct App {
    tool: Tool,
    changes: Vec<Tool>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            tool: Tool::Select,
            changes: Vec::new(),
        }
    }
}

fn group(app: &App) -> toggle_group::Group<App, Tool> {
    toggle_group::Group::new(Part::Tools, app.tool).on_change(|app: &mut App, tool| {
        app.changes.push(tool);
        app.tool = tool;
    })
}

/// ```html
/// <div class="flex">
///   <button>Select</button> <button>Pan</button>
///   <div class="rule"/>
///   <button>Zoom</button>
///   <div><div><button>Pen</button></div></div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    let tools = group(app);
    b.div(tw().flex().gap(4.0), |b| {
        b.toggle_item(&tools, Tool::Select, "Select").add();
        b.toggle_item(&tools, Tool::Pan, "Pan").add();
        b.div(tw().w_px(1.0).h_px(20.0), |_| {});
        b.toggle_item(&tools, Tool::Zoom, "Zoom").add();
        b.div(tw().flex(), |b| {
            b.div(tw().flex(), |b| {
                b.toggle_item(&tools, Tool::Pen, "Pen").add();
            });
        });
    });
}

fn harness_of(view: support::View<App>) -> Driver<App> {
    harness_with_look(view, support::shadcn())
}

fn harness_with_look(view: support::View<App>, look: Themed<Arc<Look>>) -> Driver<App> {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(500.0, 200.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        view,
    )
    .look(&eggshell_ui::SharedLook::new(look))
    .build();
    d.ctx().set_theme(Theme::Light);
    d.frames(6);
    d
}

fn member_rect(d: &Driver<App>, label: &str) -> Rect {
    d.rect(Target::role(Role::RadioButton, label))
}

fn click(d: &mut Driver<App>, label: &str) {
    d.click(Target::role(Role::RadioButton, label)).frames(4);
}

fn is_on(d: &Driver<App>, label: &str) -> bool {
    d.harness()
        .get_by_role_and_label(Role::RadioButton, label)
        .accesskit_node()
        .toggled()
        .map(|toggled| toggled == egui::accesskit::Toggled::True)
        .unwrap_or_else(|| panic!("{label} reports no on state"))
}

fn on_labels(d: &Driver<App>) -> Vec<&'static str> {
    LABELS
        .iter()
        .filter(|(_, label)| is_on(d, label))
        .map(|(_, label)| *label)
        .collect()
}

#[test]
fn exactly_the_member_with_the_current_value_is_on() {
    let mut d = harness_of(view);
    assert_eq!(on_labels(&d), ["Select"]);
    d.app_mut().tool = Tool::Zoom;
    d.frames(3);
    assert_eq!(on_labels(&d), ["Zoom"]);
}

#[test]
fn clicking_another_member_calls_on_change_once_and_moves_the_on_state() {
    let mut d = harness_of(view);
    click(&mut d, "Pan");
    assert_eq!(d.app().changes, [Tool::Pan]);
    assert_eq!(on_labels(&d), ["Pan"]);
}

#[test]
fn clicking_the_member_that_is_on_keeps_it_on_and_does_not_call_on_change() {
    let mut d = harness_of(view);
    assert!(is_on(&d, "Select"), "precondition");
    click(&mut d, "Select");
    assert!(d.app().changes.is_empty());
    assert_eq!(on_labels(&d), ["Select"]);
}

#[test]
fn members_after_other_nodes_and_nested_two_divs_deep_work() {
    let mut d = harness_of(view);
    let rule = support::nodes(&d)
        .into_iter()
        .find(|(_, rect)| rect.width() == 1.0)
        .expect("the rule")
        .1;
    let zoom = member_rect(&d, "Zoom");
    assert!(
        rule.right() <= zoom.left(),
        "precondition: a rule sits before Zoom"
    );
    click(&mut d, "Zoom");
    click(&mut d, "Pen");
    assert_eq!(d.app().changes, [Tool::Zoom, Tool::Pen]);
    assert_eq!(on_labels(&d), ["Pen"]);
}

#[test]
fn members_are_radio_buttons_in_the_accessibility_tree() {
    let mut d = harness_of(view);
    support::set_companion(&d, support::Companion::Alone);
    d.harness_mut().run();
    assert_eq!(
        d.harness().query_all_by_role(Role::RadioButton).count(),
        LABELS.len()
    );
}

fn options_view(b: &mut Builder<'_, '_, App>, app: &App) {
    let tools = group(app).with_options(
        button::Options::new()
            .size(size::ICON)
            .classes(tw().w_px(70.0)),
    );
    b.div(tw().flex().gap(4.0), |b| {
        b.toggle_item(&tools, Tool::Select, Face::Empty("Select".into()))
            .add();
        b.toggle_item(&tools, Tool::Pan, Face::Empty("Pan".into()))
            .size(Size::DEFAULT)
            .add();
        b.toggle_item(&tools, Tool::Zoom, Face::Empty("Zoom".into()))
            .with_options(button::Options::new().classes(tw().w_px(90.0)))
            .add();
    });
}

const TALL: f32 = 50.0;

#[test]
fn group_options_apply_to_every_member_and_a_members_own_override_it_alone() {
    let mut look = Shadcn::for_theme(Theme::Light, ShadcnStyle::Vega).build();
    look.sheet.as_app().rule_when(
        eggshell_ui::owned::toggle::Part::Root,
        eggshell_ui::sheet::When::always().size(Size::DEFAULT),
        |t| t.h_px(TALL),
    );
    let d = harness_with_look(options_view, Themed::both(Arc::new(look)));
    let select = member_rect(&d, "Select");
    let pan = member_rect(&d, "Pan");
    let zoom = member_rect(&d, "Zoom");
    assert_eq!(select.height(), 36.0, "the group's size");
    assert_eq!(zoom.height(), 36.0, "the group's size");
    assert_eq!(pan.height(), TALL, "the member's own size wins");
    assert_eq!(zoom.width(), 90.0, "the member's class over the group's");
    assert_eq!(select.width(), 70.0, "the group's class");
    assert_eq!(pan.width(), 70.0, "the group's class");
}

const CHECK: egui::Color32 = egui::Color32::from_rgb(20, 160, 60);

fn cards_view(b: &mut Builder<'_, '_, App>, app: &App) {
    let tools = group(app);
    b.div(tw().flex().gap(4.0), |b| {
        for (tool, label) in LABELS.into_iter().take(2) {
            let chosen = app.tool == tool;
            b.toggle_item(&tools, tool, Face::Empty(label.into()))
                .classes(tw().flex_col().h_px(60.0).w_px(100.0))
                .children(|s| {
                    s.text(tw(), label);
                    if chosen {
                        s.div_with_key("check", tw().w_px(8.0).h_px(8.0).bg(CHECK), |_| {});
                    }
                })
                .add();
        }
    });
}

#[test]
fn a_card_member_has_its_check_only_while_chosen() {
    let mut d = harness_of(cards_view);
    let paths = |d: &Driver<App>| {
        support::nodes(d)
            .into_iter()
            .filter(|(path, _)| path.ends_with("/\"check\""))
            .map(|(path, _)| path)
            .collect::<Vec<_>>()
    };
    let select = paths(&d);
    assert_eq!(select.len(), 1, "one check: {select:?}");
    assert!(
        select[0].contains("Select"),
        "on the chosen card: {select:?}"
    );
    let check = d.rect(Target::suffix(&select[0]));
    assert_eq!(box_at(&d, check).fill, CHECK);
    click(&mut d, "Pan");
    let pan = paths(&d);
    assert_eq!(pan.len(), 1, "one check: {pan:?}");
    assert!(pan[0].contains("Pan"), "moved to the new card: {pan:?}");
}

#[cfg(debug_assertions)]
#[test]
fn two_members_with_one_value_in_a_group_are_a_duplicate_path() {
    fn twice(b: &mut Builder<'_, '_, App>, app: &App) {
        let tools = group(app);
        b.toggle_item(&tools, Tool::Pan, "Pan").add();
        b.toggle_item(&tools, Tool::Pan, "Pan again").add();
    }
    let mut d = harness_of(twice);
    let report = d.expect_reported(Problem::DuplicateKey);
    assert!(
        report.message.contains("duplicate key path /Tools=Pan"),
        "{}",
        report.message
    );
}

#[test]
fn a_group_without_a_handler_builds_and_ignores_presses() {
    fn silent(b: &mut Builder<'_, '_, App>, app: &App) {
        let tools = toggle_group::Group::new(Part::Tools, app.tool);
        b.toggle_item(&tools, Tool::Select, "Select").add();
        b.toggle_item(&tools, Tool::Pan, "Pan").add();
    }
    let mut d = harness_of(silent);
    click(&mut d, "Pan");
    assert!(is_on(&d, "Select") && !is_on(&d, "Pan"));
}

#[test]
fn the_members_are_in_one_radio_group_wherever_they_sit() {
    let d = harness_of(view);
    let groups: Vec<_> = ["Select", "Pan", "Zoom", "Pen"]
        .into_iter()
        .map(|label| {
            let member = d.harness().get_by_role_and_label(Role::RadioButton, label);
            let group =
                std::iter::successors(member.accesskit_node().parent(), |node| node.parent())
                    .find(|node| node.role() != Role::GenericContainer)
                    .unwrap_or_else(|| panic!("{label} is in a node"));
            (group.role(), group.id())
        })
        .collect();
    assert_eq!(
        groups.first().map(|(role, _)| *role),
        Some(Role::RadioGroup)
    );
    assert!(
        groups.iter().all(|group| Some(group) == groups.first()),
        "one group: {groups:?}"
    );
}

/// The accessible name of the group of the member Select, and of the
/// members in it.
fn names(d: &Driver<App>) -> (Option<String>, Vec<String>) {
    fn members(
        node: egui_kittest::kittest::AccessKitNode<'_>,
    ) -> Vec<egui_kittest::kittest::AccessKitNode<'_>> {
        node.children()
            .flat_map(|child| match child.role() {
                Role::RadioButton => vec![child],
                _ => members(child),
            })
            .collect()
    }
    let select = d
        .harness()
        .get_by(|node| {
            node.role() == Role::RadioButton
                && node
                    .label()
                    .is_some_and(|label| label == "Select" || label.ends_with(", Select"))
        })
        .accesskit_node();
    let group = std::iter::successors(select.parent(), |node| node.parent())
        .find(|node| node.role() != Role::GenericContainer)
        .expect("precondition: Select is in a group");
    assert_eq!(group.role(), Role::RadioGroup, "precondition");
    let names = members(group)
        .into_iter()
        .filter_map(|member| member.label())
        .collect();
    (group.label(), names)
}

#[test]
fn an_unnamed_groups_members_are_read_by_their_own_names() {
    let d = harness_of(view);
    assert_eq!(
        names(&d),
        (
            None,
            ["Select", "Pan", "Zoom", "Pen"].map(str::to_owned).to_vec()
        )
    );
}

fn named_view(b: &mut Builder<'_, '_, App>, app: &App) {
    let tools = group(app).named("Tools");
    b.div(tw().flex().gap(4.0), |b| {
        b.toggle_item(&tools, Tool::Select, "Select").add();
        b.div(tw().flex(), |b| {
            b.toggle_item(&tools, Tool::Pan, "Pan").add();
        });
    });
}

#[test]
fn a_named_groups_members_say_its_name_first() {
    let mut d = harness_of(named_view);
    assert_eq!(
        names(&d),
        (
            Some("Tools".to_owned()),
            ["Tools, Select", "Tools, Pan"].map(str::to_owned).to_vec()
        )
    );
    d.click(Target::role(Role::RadioButton, "Pan")).frames(4);
    assert_eq!(
        d.app().changes,
        [Tool::Pan],
        "a member is still found by its own name"
    );
}

fn row_view(b: &mut Builder<'_, '_, App>, app: &App) {
    let tools = group(app).named("Tools");
    b.form_section("form").children(|b| {
        b.labeled("tool", "Tool", |b| {
            b.toggle_item(&tools, Tool::Select, "Select").add();
            b.toggle_item(&tools, Tool::Pan, "Pan").add();
        });
    });
}

/// A form row's label names the group, not its first member, and in place
/// of the group's own name, as it does a segmented control's: the members
/// say the row's label once.
#[test]
fn a_rows_label_names_the_group_in_place_of_its_name() {
    let d = harness_of(row_view);
    assert!(
        d.harness()
            .query_by_role_and_label(Role::Label, "Tool")
            .is_some(),
        "precondition: the row's label is in the tree"
    );
    assert_eq!(
        names(&d),
        (
            Some("Tool".to_owned()),
            ["Tool, Select", "Tool, Pan"].map(str::to_owned).to_vec()
        )
    );
}

#[derive(Default)]
struct Marks {
    on: Vec<Tool>,
    changes: Vec<Vec<Tool>>,
}

/// ```html
/// <div role="group" aria-label="Tools" class="flex">
///   <button aria-pressed>Select</button> <div><button aria-pressed>Pan</button></div>
///   <button aria-pressed>Zoom</button>
/// </div>
/// ```
fn multiple_view(b: &mut Builder<'_, '_, Marks>, marks: &Marks) {
    let tools = toggle_group::Group::multiple(Part::Tools, marks.on.iter().copied())
        .named("Tools")
        .on_change(|marks: &mut Marks, on: Vec<Tool>| {
            marks.changes.push(on.clone());
            marks.on = on;
        });
    b.div(tw().flex().gap(4.0), |b| {
        b.toggle_item(&tools, Tool::Select, "Select").add();
        b.div(tw().flex(), |b| {
            b.toggle_item(&tools, Tool::Pan, "Pan").add();
        });
        b.toggle_item(&tools, Tool::Zoom, "Zoom").add();
    });
}

/// The members of a multiple group: toggle buttons in one group, read with
/// its name first, each pressed or not.
fn pressed(d: &Driver<Marks>) -> (Role, Vec<(String, egui::accesskit::Toggled)>) {
    let select = d
        .harness()
        .get_by_role_and_label(Role::Button, "Tools, Select")
        .accesskit_node();
    let group = std::iter::successors(select.parent(), |node| node.parent())
        .find(|node| node.role() != Role::GenericContainer)
        .expect("precondition: Select is in a group");
    assert_eq!(group.label().as_deref(), Some("Tools"), "precondition");
    fn members(
        node: egui_kittest::kittest::AccessKitNode<'_>,
    ) -> Vec<(String, egui::accesskit::Toggled)> {
        node.children()
            .flat_map(|child| match child.role() {
                Role::Button => vec![(
                    child.label().unwrap_or_default(),
                    child.toggled().expect("a member has a pressed state"),
                )],
                _ => members(child),
            })
            .collect()
    }
    (group.role(), members(group))
}

#[test]
fn a_multiple_groups_members_toggle_on_their_own_and_report_the_whole_value() {
    use egui::accesskit::Toggled::{False, True};
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let mut d = support::driver(
        vec2(500.0, 200.0),
        TextStyle::new(tokens.text_role(), tokens.foreground),
        Marks::default(),
        multiple_view,
    )
    .build();
    d.frames(6);
    let state = |on: [bool; 3]| {
        let names = ["Tools, Select", "Tools, Pan", "Tools, Zoom"];
        let members = names
            .into_iter()
            .zip(on)
            .map(|(name, on)| (name.to_owned(), if on { True } else { False }))
            .collect();
        (Role::Group, members)
    };
    assert_eq!(pressed(&d), state([false, false, false]));

    d.click(Target::role(Role::Button, "Pan")).frames(4);
    d.click(Target::role(Role::Button, "Select")).frames(4);
    assert_eq!(pressed(&d), state([true, true, false]));
    d.click(Target::role(Role::Button, "Pan")).frames(4);
    assert_eq!(pressed(&d), state([true, false, false]));
    assert_eq!(
        d.app().changes,
        [
            vec![Tool::Pan],
            vec![Tool::Pan, Tool::Select],
            vec![Tool::Select]
        ],
        "each press reports the members that are on, in the order they came on"
    );
}
