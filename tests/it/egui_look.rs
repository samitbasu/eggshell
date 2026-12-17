//! TODO(prose): egui's own look from a layout's style (#435): a layout sets
//! egui's visuals, spacing and fonts from its style, exactly as the preset
//! maps them, so raw egui widgets look as they always have.

use eggshell_ui::contract::Themed;
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use eggshell_ui::{Builder, LayoutState, tw};
use egui::{Context, Theme, vec2};
use egui_kittest::Harness;

/// egui's styles for both themes, in their debug form (their number
/// formatters compare by pointer, and each context makes its own), and its
/// fonts' names, after `setup`.
fn egui_after(
    setup: impl FnOnce(&Context),
    layout: Option<LayoutState>,
) -> (String, String, Vec<String>) {
    let mut harness = Harness::builder()
        .with_size(vec2(200.0, 100.0))
        .build_ui_state(
            |ui, layout: &mut Option<LayoutState>| {
                if let Some(layout) = layout {
                    layout
                        .build(ui.ctx(), |b: &mut Builder<'_, '_, ()>| {
                            b.div(tw(), |_| {});
                        })
                        .layout(ui.max_rect())
                        .draw(&mut (), ui);
                }
            },
            layout,
        );
    setup(&harness.ctx);
    harness.run_steps(3);
    let ctx = &harness.ctx;
    let mut faces: Vec<String> =
        ctx.fonts(|fonts| fonts.definitions().font_data.keys().cloned().collect());
    faces.sort();
    (
        format!("{:#?}", ctx.style_of(Theme::Light)),
        format!("{:#?}", ctx.style_of(Theme::Dark)),
        faces,
    )
}

/// egui's look as the preset in `style` maps it, written straight into the
/// context: each theme's egui style, and the preset's fonts.
fn applied(style: ShadcnStyle) -> (String, String, Vec<String>) {
    egui_after(
        |ctx| {
            for theme in [Theme::Light, Theme::Dark] {
                let half = Shadcn::new(style).build(theme);
                ctx.style_mut_of(theme, |egui| half.egui_style(theme, egui));
                for font in &half.fonts {
                    ctx.add_font(font.clone());
                }
            }
        },
        None,
    )
}

fn themed(style: ShadcnStyle) -> (String, String, Vec<String>) {
    egui_after(
        |_| {},
        Some(LayoutState::new(&eggshell_ui::SharedLook::new(
            Shadcn::new(style).themed(),
        ))),
    )
}

#[test]
fn a_layout_s_look_gives_egui_the_preset_s_look_in_both_themes() {
    for &style in ShadcnStyle::ALL {
        let (light, dark, _) = applied(style);
        let (themed_light, themed_dark, _) = themed(style);
        assert!(light == themed_light, "{style:?} light");
        assert!(dark == themed_dark, "{style:?} dark");
    }
}

/// The fonts in `faces` that are not eggshell's own symbol backings, which
/// follow the faces a layout's look declares.
fn added(faces: Vec<String>) -> Vec<String> {
    faces
        .into_iter()
        .filter(|face| !face.starts_with("eggshell-symbols"))
        .collect()
}

#[test]
fn a_layout_s_look_gives_egui_the_preset_s_fonts() {
    let preset = added(applied(ShadcnStyle::Vega).2);
    let layout = added(themed(ShadcnStyle::Vega).2);
    let plain = added(egui_after(|_| {}, None).2);
    assert_ne!(preset, plain, "precondition: the preset adds fonts");
    assert_eq!(layout, preset);
}

#[test]
fn set_gives_egui_the_new_look_on_the_next_build() {
    let (lyra_light, _, _) = applied(ShadcnStyle::Lyra);
    let (vega_light, _, _) = applied(ShadcnStyle::Vega);
    assert!(lyra_light != vega_light, "precondition: the styles differ");
    let shared = eggshell_ui::SharedLook::new(Shadcn::new(ShadcnStyle::Vega));
    let mut harness = Harness::builder()
        .with_size(vec2(200.0, 100.0))
        .with_theme(Theme::Light)
        .build_ui_state(
            |ui, layout: &mut LayoutState| {
                layout
                    .build(ui.ctx(), |b: &mut Builder<'_, '_, ()>| {
                        b.div(tw(), |_| {});
                    })
                    .layout(ui.max_rect())
                    .draw(&mut (), ui);
            },
            LayoutState::new(&shared),
        );
    harness.run_steps(2);
    assert!(
        format!("{:#?}", harness.ctx.style_of(Theme::Light)) == vega_light,
        "precondition: Vega"
    );
    shared.set(Shadcn::new(ShadcnStyle::Lyra).themed());
    harness.run_steps(2);
    assert!(format!("{:#?}", harness.ctx.style_of(Theme::Light)) == lyra_light);
}

#[test]
fn the_look_s_tokens_are_the_preset_s() {
    for theme in [Theme::Light, Theme::Dark] {
        let preset = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        assert_eq!(
            eggshell_ui::theme::Shadcn::look(&preset).tokens,
            preset,
            "{theme:?}"
        );
    }
    let _: Themed<std::sync::Arc<eggshell_ui::Look>> = Shadcn::new(ShadcnStyle::Vega).themed();
}

#[test]
fn each_token_lands_where_egui_reads_it() {
    let mut look = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega)
        .build(egui::Theme::Light);
    let mut shade = 0u8;
    let mut next = || {
        shade += 9;
        egui::Color32::from_rgb(shade, 255 - shade, shade / 2)
    };
    let t = &mut look.tokens;
    for color in [
        &mut t.background,
        &mut t.foreground,
        &mut t.popover,
        &mut t.primary,
        &mut t.secondary,
        &mut t.secondary_foreground,
        &mut t.muted,
        &mut t.accent,
        &mut t.accent_foreground,
        &mut t.destructive,
        &mut t.border,
        &mut t.input,
        &mut t.ring,
    ] {
        *color = next();
    }
    t.radius = eggshell_ui::contract::RadiusScale::new(9.0);
    t.control_units = eggshell_ui::contract::Units::new(10.25);
    t.text.sm.size = eggshell_ui::contract::Points::new(17.0);
    let t = look.tokens.clone();
    let mut egui = egui::Style::default();
    look.egui_style(Theme::Light, &mut egui);
    let v = &egui.visuals;
    let w = &v.widgets;
    assert_eq!(
        (v.panel_fill, v.window_fill, v.window_stroke.color),
        (t.background, t.popover, t.border)
    );
    assert_eq!(
        (v.hyperlink_color, v.faint_bg_color, v.error_fg_color),
        (t.primary, t.muted, t.destructive)
    );
    assert_eq!(
        (w.noninteractive.fg_stroke.color, w.inactive.weak_bg_fill),
        (t.foreground, t.secondary)
    );
    assert_eq!(
        (w.inactive.fg_stroke.color, w.inactive.bg_stroke.color),
        (t.secondary_foreground, t.input)
    );
    assert_eq!(
        (
            w.active.weak_bg_fill,
            w.active.fg_stroke.color,
            w.active.bg_stroke.color
        ),
        (t.accent, t.accent_foreground, t.ring)
    );
    assert_eq!(v.window_corner_radius.nw, 9);
    assert_eq!(w.inactive.corner_radius.nw, 7, "rounded-md");
    assert_eq!(egui.spacing.interact_size.y, 41.0);
    assert_eq!(egui.text_styles[&egui::TextStyle::Body].size, 17.0);
}
