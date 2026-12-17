//! The tree through the real path: build, layout, draw, pointer and key
//! events, and the accessibility tree.

use eggshell_ui::overlay::Shown;
use eggshell_ui::prelude::*;
use eggshell_ui::scroll::Axis;
use eggshell_ui::{Builder, tw};
use egui::accesskit::Role;
use egui::{Key, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, Rig};
use core::time::Duration;
use eggshell_ui::testing::{Animation, Driver, Target};

use eggshell_examples::common;

const SRC: &str = r#"/"files"/"src"/Row"#;
const MAIN: &str = r#"/"files"/"src"/Group/"src/main.rs""#;
const LIB: &str = r#"/"files"/"src"/Group/"src/lib.rs""#;
const TESTS: &str = r#"/"files"/"tests"/Row"#;
const IT: &str = r#"/"files"/"tests"/Group/"tests/it.rs""#;
const CARGO: &str = r#"/"files"/"Cargo.toml""#;

struct App {
    open: [Shown; 2],
    selected: Option<&'static str>,
    changes: Vec<(&'static str, Shown)>,
    /// The tree is in a scroll area that scrolls both ways.
    scrolled: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            open: [Shown::Open, Shown::Closed],
            selected: None,
            changes: Vec::new(),
            scrolled: false,
        }
    }
}

const FOLDERS: [(&str, &[&str]); 2] = [
    ("src", &["src/main.rs", "src/lib.rs"]),
    ("tests", &["tests/it.rs"]),
];

fn tree<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    b.tree("files").named("Files").children(|t| {
        for (at, (folder, files)) in FOLDERS.into_iter().enumerate() {
            t.folder(folder, folder, app.open[at])
                .selected(app.selected == Some(folder))
                .on_select(move |app: &mut App| app.selected = Some(folder))
                .on_change(move |app: &mut App, shown| {
                    app.changes.push((folder, shown));
                    app.open[at] = shown;
                })
                .children(|t| {
                    for &file in files {
                        t.file(file, file.rsplit('/').next().unwrap())
                            .selected(app.selected == Some(file))
                            .on_select(move |app: &mut App| app.selected = Some(file))
                            .add();
                    }
                });
        }
        t.file("Cargo.toml", "Cargo.toml")
            .selected(app.selected == Some("Cargo.toml"))
            .on_select(|app: &mut App| app.selected = Some("Cargo.toml"))
            .add();
    });
}

/// ```html
/// <div class="w-[260px]"> <FileTree>…</FileTree> </div>
/// ```
/// or, scrolled, the tree in a 160 x 100 scroll area, with room around it.
fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    if app.scrolled {
        b.scroll("area", tw().w_px(160.0).h_px(100.0))
            .axis(Axis::Both)
            .children(|b| {
                b.div(
                    tw().w_px(600.0).pt_px(200.0).pb_px(400.0).pl_px(200.0),
                    |b| {
                        b.div(tw().w_px(260.0).shrink_0(), |b| tree(b, app));
                    },
                );
            });
    } else {
        b.div(tw().w_px(260.0), |b| tree(b, app));
    }
}

fn harness_of(app: App) -> Harness<'static, Rig<App>> {
    let mut harness = support::harness_stepped(
        vec2(700.0, 400.0),
        0.01,
        common::base_text(egui::Theme::Light),
        app,
        view,
    );
    harness.run_steps(4);
    harness
}

fn press(harness: &mut Harness<'_, Rig<App>>, key: Key) {
    harness.key_press(key);
    harness.run_steps(3);
}

fn focused(harness: &Harness<'_, Rig<App>>) -> Option<String> {
    support::focused_path(harness)
}

/// Tabs into the tree, onto its Tab stop.
fn tab_in(harness: &mut Harness<'_, Rig<App>>) {
    support::past_bar(harness);
    press(harness, Key::Tab);
}

fn item<'h>(harness: &'h Harness<'_, Rig<App>>, name: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::TreeItem, name)
}

/// The nodes inside `node` as assistive technology finds them, past the
/// unnamed containers the platform adapters leave out.
fn members(
    node: egui_kittest::kittest::AccessKitNode<'_>,
) -> Vec<egui_kittest::kittest::AccessKitNode<'_>> {
    node.children()
        .flat_map(|child| match child.role() {
            Role::GenericContainer if child.label().is_none() => members(child),
            Role::TextRun | Role::Label => Vec::new(),
            _ => vec![child],
        })
        .collect()
}

#[test]
fn the_rows_are_tree_items_of_a_tree_with_their_level_place_and_state() {
    let harness = harness_of(App {
        selected: Some("src/lib.rs"),
        ..App::default()
    });
    let tree = harness.get_by_role_and_label(Role::Tree, "Files");
    assert_eq!(
        tree.accesskit_node().data().size_of_set(),
        Some(3),
        "three rows at the top"
    );
    assert_eq!(
        support::outline(tree.accesskit_node()),
        "TreeItem \"src\"\n  Group\n    TreeItem \"main.rs\"\n    TreeItem \"lib.rs\"\n\
         TreeItem \"tests\"\nTreeItem \"Cargo.toml\"\n",
        "the top rows are the tree's, and src's are in a group inside its row"
    );

    let src = item(&harness, "src");
    let data = src.accesskit_node();
    assert_eq!(data.data().is_expanded(), Some(true));
    assert_eq!(
        (data.data().level(), data.data().position_in_set()),
        (Some(0), Some(0))
    );
    assert_eq!(
        item(&harness, "tests")
            .accesskit_node()
            .data()
            .is_expanded(),
        Some(false)
    );
    let cargo = item(&harness, "Cargo.toml");
    assert_eq!(
        cargo.accesskit_node().data().is_expanded(),
        None,
        "a file has no expanded state"
    );
    assert_eq!(cargo.accesskit_node().data().position_in_set(), Some(2));

    let group = members(data)
        .into_iter()
        .find(|node| node.role() == Role::Group)
        .expect("src's rows are in a group inside its row");
    assert_eq!(group.data().size_of_set(), Some(2));
    let inside = members(group);
    let names: Vec<String> = inside
        .iter()
        .map(|node| node.label().unwrap_or_default())
        .collect();
    assert_eq!(names, ["main.rs", "lib.rs"]);
    let lib = inside[1];
    assert_eq!(lib.role(), Role::TreeItem);
    assert_eq!(
        (lib.data().level(), lib.data().position_in_set()),
        (Some(1), Some(1))
    );
    assert_eq!(lib.data().is_selected(), Some(true), "the selected row");
    assert_eq!(
        item(&harness, "main.rs")
            .accesskit_node()
            .data()
            .is_selected(),
        None,
        "the others are not announced as selectable, so VoiceOver's cursor clicks none"
    );
    assert!(
        harness
            .query_by_role_and_label(Role::TreeItem, "it.rs")
            .is_none(),
        "a closed folder's rows are not built"
    );
}

#[test]
fn macos_and_windows_get_an_outline_of_rows_each_at_its_place() {
    let harness = harness_of(App {
        selected: Some("src/lib.rs"),
        ..App::default()
    });
    let tree = harness.get_by_role_and_label(Role::Tree, "Files");
    assert_eq!(
        support::platforms::platform_outline(tree.accesskit_node()),
        "\
AXRow:AXOutlineRow title=\"src\" | TreeItem name=\"src\" 1/3
  AXGroup:AXApplicationGroup | Group
    AXRow:AXOutlineRow title=\"main.rs\" | TreeItem name=\"main.rs\" 1/2
    AXRow:AXOutlineRow title=\"lib.rs\" | TreeItem name=\"lib.rs\" selected=true 2/2
AXRow:AXOutlineRow title=\"tests\" | TreeItem name=\"tests\" 2/3
AXRow:AXOutlineRow title=\"Cargo.toml\" | TreeItem name=\"Cargo.toml\" 3/3
"
    );
    for name in ["src", "main.rs", "Cargo.toml"] {
        let requests =
            support::platforms::voiceover_reaches(&item(&harness, name).accesskit_node());
        assert!(
            requests
                .iter()
                .all(|r| r.action != egui::accesskit::Action::Click),
            "VoiceOver's cursor on {name} clicks nothing, which would open or select it"
        );
    }
}

#[test]
fn a_click_selects_a_row_and_opens_or_closes_a_folder() {
    let mut harness = harness_of(App::default());
    support::click_node(&mut harness, LIB);
    harness.run_steps(3);
    assert_eq!(harness.state().app.selected, Some("src/lib.rs"));
    assert!(
        harness.state().app.changes.is_empty(),
        "a file opens nothing"
    );
    support::click_node(&mut harness, TESTS);
    harness.run_steps(3);
    assert_eq!(harness.state().app.selected, Some("tests"));
    assert_eq!(harness.state().app.changes, [("tests", Shown::Open)]);
    assert!(
        support::rect_of(&harness, IT).height() > 0.0,
        "tests' row is shown"
    );
}

#[test]
fn the_tree_is_one_tab_stop_on_its_selected_row() {
    let mut harness = harness_of(App::default());
    tab_in(&mut harness);
    assert_eq!(
        focused(&harness).as_deref(),
        Some(SRC),
        "with none selected, the first row"
    );
    press(&mut harness, Key::Tab);
    assert!(
        !focused(&harness).is_some_and(|path| path.starts_with(r#"/"files""#)),
        "then out of the tree"
    );

    let mut harness = harness_of(App {
        selected: Some("src/lib.rs"),
        ..App::default()
    });
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some(LIB), "the selected row");
}

#[test]
fn up_and_down_move_over_the_rows_shown_and_stop_at_the_ends() {
    let mut harness = harness_of(App::default());
    tab_in(&mut harness);
    let mut seen = vec![focused(&harness)];
    for _ in 0..5 {
        press(&mut harness, Key::ArrowDown);
        seen.push(focused(&harness));
    }
    let seen: Vec<_> = seen.iter().map(|p| p.as_deref()).collect();
    assert_eq!(
        seen,
        [
            Some(SRC),
            Some(MAIN),
            Some(LIB),
            Some(TESTS),
            Some(CARGO),
            Some(CARGO)
        ],
        "the closed folder's rows are passed by, and Down stops at the last"
    );
    press(&mut harness, Key::ArrowUp);
    assert_eq!(focused(&harness).as_deref(), Some(TESTS));
    press(&mut harness, Key::Home);
    assert_eq!(focused(&harness).as_deref(), Some(SRC));
    press(&mut harness, Key::ArrowUp);
    assert_eq!(
        focused(&harness).as_deref(),
        Some(SRC),
        "Up stops at the first"
    );
    press(&mut harness, Key::End);
    assert_eq!(focused(&harness).as_deref(), Some(CARGO));
    assert_eq!(harness.state().app.selected, None, "moving selects nothing");
}

#[test]
fn right_opens_a_closed_folder_then_moves_to_its_first_row() {
    let mut harness = harness_of(App::default());
    tab_in(&mut harness);
    press(&mut harness, Key::End);
    press(&mut harness, Key::ArrowUp);
    assert_eq!(focused(&harness).as_deref(), Some(TESTS), "precondition");
    press(&mut harness, Key::ArrowRight);
    assert_eq!(harness.state().app.changes, [("tests", Shown::Open)]);
    assert_eq!(focused(&harness).as_deref(), Some(TESTS), "the focus stays");
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused(&harness).as_deref(), Some(IT));
    press(&mut harness, Key::ArrowRight);
    assert_eq!(
        focused(&harness).as_deref(),
        Some(IT),
        "a file has nothing to open"
    );
    assert_eq!(harness.state().app.changes.len(), 1);
}

#[test]
fn left_moves_to_the_folder_then_closes_it() {
    let mut harness = harness_of(App {
        selected: Some("src/lib.rs"),
        ..App::default()
    });
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some(LIB), "precondition");
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(
        focused(&harness).as_deref(),
        Some(SRC),
        "to the row's folder"
    );
    assert!(harness.state().app.changes.is_empty());
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(harness.state().app.changes, [("src", Shown::Closed)]);
    assert_eq!(focused(&harness).as_deref(), Some(SRC));
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(
        focused(&harness).as_deref(),
        Some(SRC),
        "a top row has no folder"
    );
    assert_eq!(harness.state().app.changes.len(), 1);
    press(&mut harness, Key::ArrowDown);
    assert_eq!(
        focused(&harness).as_deref(),
        Some(TESTS),
        "src's rows are gone"
    );
}

#[test]
fn enter_and_space_click_the_focused_row() {
    let mut harness = harness_of(App::default());
    tab_in(&mut harness);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().app.changes, [("src", Shown::Closed)]);
    assert_eq!(harness.state().app.selected, Some("src"));
    press(&mut harness, Key::End);
    press(&mut harness, Key::Space);
    assert_eq!(harness.state().app.selected, Some("Cargo.toml"));
}

#[test]
fn no_arrow_on_a_row_scrolls_the_area_it_is_in() {
    let mut harness = harness_of(App {
        scrolled: true,
        ..App::default()
    });
    let area = support::id_of(&harness, r#"/"area""#);
    let shell = support::shell(&harness);
    shell.scroll_by(area, vec2(200.0, 200.0));
    harness.run_steps(3);
    let at = |harness: &Harness<'_, Rig<App>>| {
        support::shell(harness)
            .viewport(area)
            .expect("laid out")
            .offset()
    };
    assert_eq!(
        at(&harness),
        vec2(200.0, 200.0),
        "precondition: scrolled to the tree"
    );
    let in_area = |path: &str| format!(r#"/"area"{path}"#);
    tab_in(&mut harness);
    assert_eq!(focused(&harness), Some(in_area(SRC)), "precondition");
    let before = at(&harness);
    for key in [Key::ArrowUp, Key::Home] {
        press(&mut harness, key);
        assert_eq!(
            focused(&harness),
            Some(in_area(SRC)),
            "{key:?} moves nowhere"
        );
        assert_eq!(at(&harness), before, "{key:?} does not scroll");
    }
    press(&mut harness, Key::ArrowDown);
    assert_eq!(focused(&harness), Some(in_area(MAIN)), "precondition");
    let before = at(&harness);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(
        focused(&harness),
        Some(in_area(MAIN)),
        "Right on a file moves nowhere"
    );
    assert_eq!(at(&harness), before, "Right does not scroll");
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(
        focused(&harness),
        Some(in_area(SRC)),
        "the focus follows into view"
    );
    let before = at(&harness);
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(harness.state().app.changes, [("src", Shown::Closed)]);
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(
        focused(&harness),
        Some(in_area(SRC)),
        "a top row has no folder"
    );
    assert_eq!(at(&harness), before, "Left on a top row does not scroll");
    press(&mut harness, Key::End);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused(&harness), Some(in_area(CARGO)));
    let before = at(&harness);
    press(&mut harness, Key::ArrowDown);
    assert_eq!(at(&harness), before, "Down at the last row does not scroll");
}

/// A driver whose motion runs, as in an application, 10 ms a frame.
fn moving() -> Driver<App> {
    let mut d = support::driver(
        vec2(700.0, 400.0),
        common::base_text(egui::Theme::Light),
        App::default(),
        view,
    )
    .step(Duration::from_millis(10))
    .settle_within(Duration::from_millis(30))
    .build();
    d.frames(4);
    d
}

/// The turn of `folder`'s chevron, in degrees clockwise from pointing
/// right, read off the icon's quad.
fn chevron_degrees(d: &Driver<App>, folder: &str) -> f32 {
    let row = d.rect(Target::suffix(&format!(r#"/"{folder}"/Row"#)));
    let icons: Vec<_> = support::textured(d)
        .into_iter()
        .filter(|mesh| row.contains(mesh.calc_bounds().center()))
        .collect();
    assert_eq!(icons.len(), 2, "the row draws its chevron and its folder");
    let chevron = icons
        .into_iter()
        .min_by(|a, b| {
            a.calc_bounds()
                .center()
                .x
                .total_cmp(&b.calc_bounds().center().x)
        })
        .expect("the chevron, first in the row");
    support::turn(chevron).round() % 360.0
}

/// The chevron's turns, a frame (10 ms) apart, until it rests.
fn turning(d: &mut Driver<App>, folder: &str) -> Vec<f32> {
    let mut turns = vec![chevron_degrees(d, folder)];
    for _ in 0..30 {
        d.frames(1);
        turns.push(chevron_degrees(d, folder));
    }
    turns
}

#[test]
fn a_folders_chevron_turns_over_150_ms_as_it_opens_and_back_as_it_closes() {
    let mut d = moving();
    let row = || Target::suffix(r#"/"tests"/Row"#);
    assert_eq!(chevron_degrees(&d, "tests"), 0.0, "closed, it points right");
    d.click(row());
    let opening = turning(&mut d, "tests");
    assert!(
        opening.windows(2).all(|pair| pair[0] <= pair[1]),
        "it only turns down: {opening:?}"
    );
    assert!(
        opening
            .iter()
            .filter(|&&turn| 5.0 < turn && turn < 85.0)
            .count()
            >= 5,
        "it is part-way for several frames: {opening:?}"
    );
    let near = |degrees: f32| opening.iter().any(|&turn| (turn - degrees).abs() <= 1.0);
    assert!(
        near(41.0) && near(83.0),
        "50 and 100 ms in, it is where Chrome turns AI Elements' chevron \
         (41.2 and 82.9 degrees, 150 ms along Tailwind's default curve): {opening:?}"
    );
    assert_eq!(opening[20], 90.0, "and rests within 150 ms: {opening:?}");
    assert_eq!(opening.last(), Some(&90.0), "open, it points down");
    d.click(row());
    let closing = turning(&mut d, "tests");
    assert!(
        closing.windows(2).all(|pair| pair[0] >= pair[1]),
        "it only turns back: {closing:?}"
    );
    assert!(
        closing.iter().any(|&turn| 5.0 < turn && turn < 85.0),
        "it passes through the middle: {closing:?}"
    );
    assert_eq!(closing.last(), Some(&0.0), "closed, it points right again");
}

#[test]
fn under_reduced_motion_a_folders_chevron_snaps() {
    let mut d = moving();
    d.set_animation(Animation::Reduced);
    d.ctx().global_style_mut(|style| style.animation_time = 0.0);
    d.click(Target::suffix(r#"/"tests"/Row"#)).frames(2);
    assert_eq!(chevron_degrees(&d, "tests"), 90.0);
}
