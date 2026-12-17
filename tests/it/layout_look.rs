//! TODO(prose): a layout's own style (#435): given to the `LayoutState` as a light and
//! dark pair and swapped through it, in place of the one derived from
//! egui's, for the build, the draw, the shell, tooltips, the base text and
//! the faces text is drawn in.

use eggshell_ui::prelude::*;
use eggshell_ui::theme::ShadcnStyle;
use std::sync::Arc;

use eggshell_ui::contract::Themed;
use eggshell_ui::testing::reports;
use eggshell_ui::{
    Builder, LayoutState, Look, NodeUi as _, Problem, SharedLook, TextSpec, Weight, tw,
};
use egui::{FontFamily, Theme, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

const LIGHT: f32 = 11.0;
const DARK: f32 = 22.0;

fn padded(padding: f32) -> Arc<Look> {
    let mut look = eggshell_ui::theme::Shadcn::new(ShadcnStyle::Vega).build(egui::Theme::Light);
    look.scroll.width = eggshell_ui::contract::Points::new(padding);
    Arc::new(look)
}

fn pair() -> Themed<Arc<Look>> {
    Themed {
        light: padded(LIGHT),
        dark: padded(DARK),
    }
}

struct Scene {
    layout: LayoutState,
    /// What the build's `Builder::look` gave.
    built: Option<f32>,
    /// What a draw closure's `node_look` gave.
    drawn: Option<f32>,
}

fn view(b: &mut Builder<'_, '_, ()>, built: &mut Option<f32>) {
    *built = Some(b.look().scroll.width.into());
    b.text_with_key("probe", tw(), "probe").draw(|_, ui| {
        let padding = f32::from(ui.node_look().scroll.width);
        ui.ctx()
            .data_mut(|data| data.insert_temp(egui::Id::NULL.with("drawn"), padding));
    });
}

fn harness(layout: LayoutState) -> Harness<'static, Scene> {
    let mut harness = Harness::builder()
        .with_size(vec2(300.0, 200.0))
        .with_theme(Theme::Light)
        .build_ui_state(
            |ui, scene: &mut Scene| {
                let mut built = None;
                scene
                    .layout
                    .build(ui.ctx(), |b| view(b, &mut built))
                    .layout(ui.max_rect())
                    .draw(&mut (), ui);
                scene.built = built;
                scene.drawn = ui
                    .ctx()
                    .data(|data| data.get_temp(egui::Id::NULL.with("drawn")));
            },
            Scene {
                layout,
                built: None,
                drawn: None,
            },
        );
    harness.run_steps(2);
    harness
}

/// The table rule width of the look derived from egui's.
fn derived() -> f32 {
    eggshell_ui::theme::Shadcn::new(ShadcnStyle::Vega)
        .build(egui::Theme::Light)
        .scroll
        .width
        .into()
}

#[test]
fn a_layout_s_own_look_is_the_one_it_builds_and_draws_with() {
    assert_ne!(derived(), LIGHT, "precondition");
    let harness = harness(LayoutState::new(&eggshell_ui::SharedLook::new(pair())));
    assert_eq!(harness.state().built, Some(LIGHT));
    assert_eq!(harness.state().drawn, Some(LIGHT));
}

#[test]
fn the_pair_follows_the_context_s_theme() {
    let mut harness = harness(LayoutState::new(&eggshell_ui::SharedLook::new(pair())));
    assert_eq!(harness.state().built, Some(LIGHT), "precondition: light");
    harness.ctx.set_theme(Theme::Dark);
    harness.run_steps(2);
    assert_eq!(harness.state().built, Some(DARK));
    assert_eq!(harness.state().drawn, Some(DARK));
}

#[test]
fn set_swaps_the_look_from_the_next_build() {
    let shared = SharedLook::new(pair());
    let mut harness = harness(LayoutState::new(&shared));
    shared.set(Themed {
        light: padded(33.0),
        dark: padded(33.0),
    });
    harness.run_steps(1);
    assert_eq!(harness.state().built, Some(33.0));
}

#[test]
fn every_layout_made_from_a_handle_follows_its_set() {
    let shared = SharedLook::new(pair());
    let mut layouts = [
        LayoutState::new(&shared),
        LayoutState::named("second", &shared),
    ];
    shared.set(Themed::both(padded(44.0)));
    let ctx = egui::Context::default();
    let mut built = Vec::new();
    ctx.run_ui(egui::RawInput::default(), |ui| {
        for layout in &mut layouts {
            let _ = layout.build(ui.ctx(), |b: &mut Builder<'_, '_, ()>| {
                built.push(f32::from(b.look().scroll.width));
            });
        }
    })
    .drop_without_applying_deltas();
    assert_eq!(built, [44.0, 44.0]);
}

#[test]
fn the_shell_reads_the_layout_s_look() {
    let harness = harness(LayoutState::new(&eggshell_ui::SharedLook::new(pair())));
    let shell = harness.state().layout.shell(&harness.ctx);
    assert_eq!(
        shell.look().scroll.width,
        eggshell_ui::contract::Points::new(LIGHT)
    );
    let plain = LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn()));
    assert_eq!(
        f32::from(plain.shell(&harness.ctx).look().scroll.width),
        derived(),
        "without a look of its own, the derived one"
    );
}

#[test]
fn without_base_text_the_root_text_is_the_layout_s_look_text() {
    fn tall() -> Arc<Look> {
        let mut look = eggshell_ui::theme::Shadcn::new(ShadcnStyle::Vega).build(egui::Theme::Light);
        look.text.line_height = 40.0;
        Arc::new(look)
    }
    let mut harness = Harness::builder()
        .with_size(vec2(300.0, 200.0))
        .build_ui_state(
            |ui, layout: &mut LayoutState| {
                let placed = layout
                    .build(ui.ctx(), |b: &mut Builder<'_, '_, ()>| {
                        b.text_with_key("line", tw(), "Line");
                    })
                    .layout(ui.max_rect());
                let height = placed.at("line").rect().height();
                ui.ctx()
                    .data_mut(|data| data.insert_temp(egui::Id::NULL.with("height"), height));
                placed.draw(&mut (), ui);
            },
            LayoutState::new(&eggshell_ui::SharedLook::new(Themed {
                light: tall(),
                dark: tall(),
            })),
        );
    harness.run_steps(2);
    let height: Option<f32> = harness
        .ctx
        .data(|data| data.get_temp(egui::Id::NULL.with("height")));
    assert_eq!(height, Some(40.0));
}

#[test]
fn a_tooltip_waits_as_the_layout_s_look_says() {
    fn delayed(delay: std::time::Duration) -> Arc<Look> {
        let mut look = eggshell_ui::theme::Shadcn::new(ShadcnStyle::Vega).build(egui::Theme::Light);
        let mut tooltip = look.tooltip.clone();
        tooltip.delay = delay;
        look.tooltip = tooltip;
        Arc::new(look)
    }
    let mut harness = Harness::builder()
        .with_size(vec2(300.0, 200.0))
        .with_step_dt(0.05)
        .build_ui_state(
            |ui, layout: &mut LayoutState| {
                layout
                    .build(ui.ctx(), |b: &mut Builder<'_, '_, ()>| {
                        b.div(tw().p(20.0), |b| {
                            b.button("save", "Save").tooltip("Saves it").add();
                        });
                    })
                    .layout(ui.max_rect())
                    .draw(&mut (), ui);
            },
            LayoutState::new(&eggshell_ui::SharedLook::new(Themed {
                light: delayed(std::time::Duration::ZERO),
                dark: delayed(std::time::Duration::ZERO),
            })),
        );
    assert!(
        eggshell_ui::theme::Shadcn::new(ShadcnStyle::Vega)
            .build(egui::Theme::Light)
            .tooltip
            .delay
            > std::time::Duration::from_millis(200),
        "precondition: the derived look would wait past the four steps"
    );
    harness.run_steps(2);
    harness.get_by_label("Save").hover();
    harness.run_steps(4);
    assert!(
        harness.query_by_label("Saves it").is_some(),
        "the layout's look opens it at once"
    );
}

/// A look that declares a face for Proportional at Medium.
/// The default look without the tokens' font, so it declares no weighted face.
fn fontless() -> Look {
    let mut tokens = eggshell_ui::theme::Shadcn::new(ShadcnStyle::Vega).tokens(egui::Theme::Light);
    tokens.font = None;
    eggshell_ui::theme::Shadcn::look(&tokens)
}

/// A look that declares no face for any weight.
fn faceless() -> Look {
    let mut look = fontless();
    look.faces = Default::default();
    look
}

fn with_medium() -> Arc<Look> {
    let mut look = fontless();
    look.faces = look.faces.clone().with(
        FontFamily::Proportional,
        Weight::Medium,
        FontFamily::Name("bespoke-medium".into()),
    );
    Arc::new(look)
}

fn medium_reports(layout: LayoutState) -> (usize, bool) {
    let mut harness = Harness::builder()
        .with_size(vec2(300.0, 200.0))
        .build_ui_state(
            |ui, layout: &mut LayoutState| {
                layout
                    .build(ui.ctx(), |b: &mut Builder<'_, '_, ()>| {
                        b.text_with_key("line", tw(), "Line");
                    })
                    .layout(ui.max_rect())
                    .draw(&mut (), ui);
            },
            layout,
        );
    harness.run_steps(3);
    let spec = TextSpec {
        size: 14.0,
        line_height: 20.0,
        family: FontFamily::Proportional,
        weight: Weight::Medium,
    };
    spec.font_id(&harness.ctx);
    let missing = reports(&harness.ctx)
        .iter()
        .filter(|report| report.problem == Problem::MissingFace)
        .count();
    let registered = harness
        .ctx
        .fonts(|fonts| fonts.families())
        .contains(&FontFamily::Name("bespoke-medium".into()));
    (missing, registered)
}

#[test]
fn text_is_drawn_in_the_faces_the_layout_s_look_declares() {
    let (missing, _) = medium_reports(LayoutState::new(&eggshell_ui::SharedLook::new(
        Themed::both(Arc::new(faceless())),
    )));
    assert_eq!(missing, 1, "precondition: the look declares no medium face");
    let (missing, _) = medium_reports(LayoutState::new(&eggshell_ui::SharedLook::new(Themed {
        light: with_medium(),
        dark: with_medium(),
    })));
    assert_eq!(missing, 0, "the layout's look declares one");
}

#[test]
fn the_symbol_face_backs_the_families_the_layout_s_look_declares() {
    let (_, registered) = medium_reports(LayoutState::new(&eggshell_ui::SharedLook::new(
        crate::support::shadcn(),
    )));
    assert!(!registered, "precondition: no layout declares the family");
    let (_, registered) = medium_reports(LayoutState::new(&eggshell_ui::SharedLook::new(Themed {
        light: with_medium(),
        dark: with_medium(),
    })));
    assert!(registered, "the build registers the symbol face under it");
}
