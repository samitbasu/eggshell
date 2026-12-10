//! The extras' section header and disclosure button through the real path:
//! build, layout, draw, pointer and key events, and the accessibility tree.

use eggshell_ui::overlay::Shown;
use eggshell_ui::owned::Enablement;
use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, Problem, tw};
use egui::accesskit::Role as AccessRole;
use egui::{Key, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, Rig, rect_of};
use eggshell_ui::testing::{Animation, Target};

use eggshell_examples::common;

const TITLE: &str = "Environment";
const HEADER: &str = r#"/"env"/Header"#;
const REGION: &str = r#"/"env"/Region"#;

struct App {
    env: Shown,
    enablement: Enablement,
    changes: Vec<Shown>,
    pressed: u32,
    fold: Shown,
    folds: Vec<Shown>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            env: Shown::Closed,
            enablement: Enablement::Enabled,
            changes: Vec::new(),
            pressed: 0,
            fold: Shown::Closed,
            folds: Vec::new(),
        }
    }
}

/// ```html
/// <div class="flex w-[300px] flex-col">
///   <section> <button aria-expanded aria-controls>Environment ⌄</button>
///     <div role="region"> <p>Branch main</p> <button>Inside</button> </div> </section>
///   <div class="flex"> <button aria-expanded>›</button> src </div>
/// </div>
/// ```
fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
    b.div(tw().flex().flex_col().w_px(300.0), |b| {
        b.section("env", TITLE, app.env)
            .enablement(app.enablement)
            .on_change(|app: &mut App, shown| {
                app.changes.push(shown);
                app.env = shown;
            })
            .children(|b| {
                b.text(tw(), "Branch main");
                b.button("inside", "Inside")
                    .on_click(|app: &mut App| app.pressed += 1);
            });
        b.div(tw().flex().items_center().gap(2.0), |b| {
            b.disclosure("fold", app.fold)
                .named("src")
                .on_change(|app: &mut App, shown| {
                    app.folds.push(shown);
                    app.fold = shown;
                });
            b.text(tw(), "src");
        });
    });
}

fn harness_of(app: App) -> Harness<'static, Rig<App>> {
    let mut harness = support::harness_stepped(
        vec2(400.0, 400.0),
        0.01,
        common::base_text(egui::Theme::Light),
        app,
        view,
    );
    harness.run_steps(4);
    harness
}

fn harness() -> Harness<'static, Rig<App>> {
    harness_of(App::default())
}

fn header<'h>(harness: &'h Harness<'_, Rig<App>>) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(AccessRole::Button, TITLE)
}

fn expanded(harness: &Harness<'_, Rig<App>>) -> Option<bool> {
    header(harness).accesskit_node().data().is_expanded()
}

fn controlled(harness: &Harness<'_, Rig<App>>) -> Vec<(AccessRole, Option<String>)> {
    header(harness)
        .accesskit_node()
        .controls()
        .map(|node| (node.role(), node.label()))
        .collect()
}

fn region_height(harness: &Harness<'_, Rig<App>>) -> f32 {
    rect_of(harness, REGION).height()
}

#[test]
fn a_click_on_the_header_asks_to_open_and_then_to_close() {
    let mut harness = harness();
    assert_eq!(region_height(&harness), 0.0, "precondition: closed");
    header(&harness).click();
    harness.run_steps(40);
    assert_eq!(harness.state().app.changes, vec![Shown::Open]);
    assert!(region_height(&harness) > 20.0, "it opened");
    header(&harness).click();
    harness.run_steps(40);
    assert_eq!(
        harness.state().app.changes,
        vec![Shown::Open, Shown::Closed]
    );
    assert_eq!(region_height(&harness), 0.0, "it closed");
}

#[test]
fn enter_and_space_on_the_focused_header_toggle_it() {
    let mut harness = harness();
    support::past_bar(&mut harness);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert_eq!(
        support::focused_path(&harness).as_deref(),
        Some(HEADER),
        "precondition: the header is the first Tab stop"
    );
    harness.key_press(Key::Enter);
    harness.run_steps(40);
    harness.key_press(Key::Space);
    harness.run_steps(40);
    assert_eq!(
        harness.state().app.changes,
        vec![Shown::Open, Shown::Closed]
    );
}

#[test]
fn the_header_is_a_button_that_says_whether_the_section_is_open() {
    let mut harness = harness();
    assert_eq!(expanded(&harness), Some(false));
    harness.state_mut().app.env = Shown::Open;
    harness.run_steps(40);
    assert_eq!(expanded(&harness), Some(true));
}

#[test]
fn the_header_controls_the_region_only_while_the_region_is_built() {
    let mut harness = harness();
    assert!(controlled(&harness).is_empty(), "closed: no relation");
    assert!(
        harness.query_by_role(AccessRole::Region).is_none(),
        "closed: no region in the tree"
    );
    harness.state_mut().app.env = Shown::Open;
    harness.run_steps(40);
    assert_eq!(
        controlled(&harness),
        vec![(AccessRole::Region, Some(TITLE.to_owned()))]
    );
    assert!(
        harness.query_by_label("Inside").is_some(),
        "precondition: the content is in the tree"
    );
}

#[test]
fn tab_from_the_open_header_goes_into_its_content() {
    let mut harness = harness_of(App {
        env: Shown::Open,
        ..App::default()
    });
    support::past_bar(&mut harness);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert_eq!(support::focused_path(&harness).as_deref(), Some(HEADER));
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    let focused = support::focused_path(&harness).unwrap_or_default();
    assert!(focused.ends_with(r#""inside""#), "{focused}");
}

/// shadcn's accordion trigger shows `chevron-down` or `chevron-up` by
/// `aria-expanded`: the chevron swaps as the state does, while the height
/// moves, and never turns.
#[test]
fn the_chevron_points_down_closed_and_up_open_and_never_turns() {
    let mut d = support::driver(
        vec2(400.0, 400.0),
        common::base_text(egui::Theme::Light),
        App {
            env: Shown::Open,
            ..App::default()
        },
        view,
    )
    .step(std::time::Duration::from_millis(10))
    .build();
    d.frames(4);
    let region = |d: &eggshell_ui::testing::Driver<App>| d.rect(Target::suffix("/Region")).height();
    let chevron = |d: &eggshell_ui::testing::Driver<App>| {
        support::chevron_in(d, d.rect(Target::suffix("/Header")))
    };
    let natural = region(&d);
    assert!(natural > 20.0, "precondition: open");
    assert_eq!(chevron(&d), "chevron-up");
    for (shown, pointing) in [(Shown::Closed, "chevron-down"), (Shown::Open, "chevron-up")] {
        d.app_mut().env = shown;
        let mut between = 0;
        for _ in 0..40 {
            d.frames(1);
            let height = region(&d);
            assert_eq!(chevron(&d), pointing, "{shown:?} at height {height}");
            between += usize::from(height > 2.0 && height < natural - 2.0);
        }
        assert!(between > 5, "precondition: {shown:?} moved over frames");
    }
}

#[test]
fn reduced_motion_snaps_the_height_and_the_chevron() {
    let mut d = support::driver(
        vec2(400.0, 400.0),
        common::base_text(egui::Theme::Light),
        App::default(),
        view,
    )
    .step(std::time::Duration::from_millis(10))
    .motion(Animation::Reduced)
    .build();
    d.frames(4);
    d.click(Target::role(AccessRole::Button, TITLE));
    d.frames(2);
    assert_eq!(d.app().env, Shown::Open, "precondition: opened");
    assert!(
        d.rect(Target::suffix("/Region")).height() > 20.0,
        "the height snapped open"
    );
    let head = d.rect(Target::suffix("/Header"));
    assert_eq!(support::chevron_in(&d, head), "chevron-up");
}

#[test]
fn a_disabled_header_neither_toggles_nor_takes_focus() {
    let mut harness = harness_of(App {
        enablement: Enablement::Disabled,
        ..App::default()
    });
    header(&harness).click();
    harness.run_steps(10);
    support::past_bar(&mut harness);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.state().app.changes.is_empty());
    assert_ne!(support::focused_path(&harness).as_deref(), Some(HEADER));
}

#[test]
fn the_disclosure_button_keeps_its_name_and_says_whether_it_is_open() {
    let mut harness = harness();
    let button = |harness: &Harness<'_, Rig<App>>| {
        harness
            .get_by_role_and_label(AccessRole::Button, "src")
            .accesskit_node()
            .data()
            .is_expanded()
    };
    assert_eq!(button(&harness), Some(false));
    harness
        .get_by_role_and_label(AccessRole::Button, "src")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().app.folds, vec![Shown::Open]);
    assert_eq!(button(&harness), Some(true));
    assert!(
        harness
            .get_by_role_and_label(AccessRole::Button, "src")
            .accesskit_node()
            .controls()
            .next()
            .is_none(),
        "it controls no region"
    );
}

#[test]
fn an_unnamed_disclosure_button_is_reported() {
    struct Rig {
        layout: eggshell_ui::LayoutState,
        fold: Shown,
    }
    let mut harness = Harness::builder()
        .with_size(vec2(100.0, 100.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, rig: &mut Rig| {
                let Rig { layout, fold } = rig;
                let shown = *fold;
                layout
                    .build(ui.ctx(), |b| {
                        b.disclosure("fold", shown)
                            .on_change(|fold: &mut Shown, to| *fold = to);
                    })
                    .layout(ui.max_rect())
                    .draw(fold, ui);
            },
            Rig {
                layout: eggshell_ui::LayoutState::new(&eggshell_ui::SharedStyle::new(
                    crate::support::shadcn(),
                )),
                fold: Shown::Closed,
            },
        );
    harness.run_steps(2);
    eggshell_ui::testing::assert_reported(&harness.ctx, Problem::Unnamed);
}

#[test]
fn the_disclosure_button_is_a_square_with_an_accent_tint_under_the_pointer() {
    use egui::epaint::Shape;
    let mut harness = harness();
    let rect = rect_of(&harness, r#"/"fold""#);
    assert_eq!(
        (rect.width(), rect.height()),
        (24.0, 24.0),
        "a 24 pt square"
    );
    let accent = support::shell(&harness).style().tokens.accent;
    let tinted = |harness: &Harness<'_, Rig<App>>| {
        support::shapes(harness)
            .into_iter()
            .any(|shape| match shape {
                Shape::Rect(shape) => support::same(shape.rect, rect) && shape.fill == accent,
                _ => false,
            })
    };
    assert!(!tinted(&harness), "precondition: no tint at rest");
    support::hover_over(&mut harness, rect.center());
    harness.run_steps(40);
    assert!(tinted(&harness), "the accent tint under the pointer");
}

fn driver_with(edit: impl Fn(&mut eggshell_ui::Style)) -> eggshell_ui::testing::Driver<App> {
    let mut d = support::driver(
        vec2(400.0, 400.0),
        common::base_text(egui::Theme::Light),
        App::default(),
        view,
    )
    .style(&eggshell_ui::SharedStyle::new(support::shadcn_with(edit)))
    .build();
    d.frames(4);
    d
}

/// A section's header is shadcn's accordion trigger (accordion.tsx, vega):
/// `border` (transparent) and `py-4` around a `text-sm` line.
#[test]
fn a_sections_header_is_shadcns_accordion_trigger() {
    let d = driver_with(|_| {});
    let header = d.rect(Target::suffix(HEADER));
    assert_eq!(
        header.height(),
        1.0 + 16.0 + 20.0 + 16.0 + 1.0,
        "{header:?}"
    );
}

/// The section draws from the style's sheet: an App rule restyles its header.
#[test]
fn an_app_rule_restyles_a_sections_header() {
    let d = driver_with(|style| {
        style
            .sheet
            .as_app()
            .rule(eggshell_ui::owned::accordion::Part::Trigger, |t| {
                t.bg(egui::Color32::RED)
            });
    });
    let header = d.rect(Target::suffix(HEADER));
    assert_eq!(support::box_at(&d, header).fill, egui::Color32::RED);
}

/// The header's title and its chevron.
fn title_and_chevron(d: &eggshell_ui::testing::Driver<App>) -> (egui::Rect, egui::Rect) {
    (
        rect_of(d, &format!("{HEADER}/<div>")),
        rect_of(d, &format!("{HEADER}/<glyph>")),
    )
}

/// A section's header is shadcn's accordion trigger with nothing over it: in
/// Vega the chevron is `ml-auto` at the end of the row, and `items-start`
/// puts it level with the title's first line.
#[test]
fn a_sections_chevron_is_where_the_generated_sheet_puts_it() {
    let d = driver_with(|_| {});
    let header = d.rect(Target::suffix(HEADER));
    let (title, chevron) = title_and_chevron(&d);
    assert_eq!(
        chevron.right(),
        header.right() - 1.0,
        "{header:?} {chevron:?}"
    );
    assert_eq!(chevron.top(), title.top(), "{title:?} {chevron:?}");
}

/// The turn of the disclosure button's chevron, in degrees clockwise from
/// pointing right, read off the icon's quad.
fn fold_degrees(d: &eggshell_ui::testing::Driver<App>) -> f32 {
    let at = d.rect(Target::suffix(r#"/"fold"/<glyph>"#));
    let icons: Vec<_> = support::textured(d)
        .into_iter()
        .filter(|mesh| at.contains(mesh.calc_bounds().center()))
        .collect();
    assert_eq!(icons.len(), 1, "the button draws one chevron");
    support::turn(icons[0]).round() % 360.0
}

#[test]
fn the_disclosure_buttons_chevron_turns_over_150_ms() {
    let mut d = support::driver(
        vec2(400.0, 400.0),
        common::base_text(egui::Theme::Light),
        App::default(),
        view,
    )
    .step(core::time::Duration::from_millis(10))
    .settle_within(core::time::Duration::from_millis(30))
    .build();
    d.frames(4);
    assert_eq!(fold_degrees(&d), 0.0, "closed, it points right");
    d.click(Target::suffix(r#"/"fold""#));
    let mut opening = vec![fold_degrees(&d)];
    for _ in 0..30 {
        d.frames(1);
        opening.push(fold_degrees(&d));
    }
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
    assert_eq!(opening[20], 90.0, "and rests within 150 ms: {opening:?}");
    d.set_motion(Animation::Reduced);
    d.ctx().global_style_mut(|style| style.animation_time = 0.0);
    d.click(Target::suffix(r#"/"fold""#)).frames(2);
    assert_eq!(fold_degrees(&d), 0.0, "under reduced motion it snaps back");
}
