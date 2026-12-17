//! WCAG 2 contrast of the token pairs the components draw, for every base
//! colour with every theme colour in light and dark. A text pair under 4.5:1
//! fails unless the preset's `REGISTRY_MISSES` lists it; borders are
//! reported, not checked. Then the warning `Shadcn::apply` gives in a debug
//! build for other colours.

use eggshell_ui::theme::ShadcnStyle;
use std::sync::Arc;

use eggshell_ui::contract::Themed;
use eggshell_ui::testing::{assert_no_reports, assert_reported, reports};
use eggshell_ui::theme::{
    BaseColor, ContrastPair, ContrastRatio, Palette, REGISTRY_MISSES, Shadcn, ThemeColor, Tokens,
};
use eggshell_ui::{Builder, LayoutState, Problem};
use egui::{Color32, Context, Theme};

fn tokens(theme: Theme, base: BaseColor, color: ThemeColor) -> Tokens {
    Shadcn::new(ShadcnStyle::Vega)
        .palette(Palette::new().base(base).theme_color(color))
        .tokens(theme)
}

fn every_combination() -> impl Iterator<Item = (Theme, BaseColor, ThemeColor)> {
    [Theme::Light, Theme::Dark].into_iter().flat_map(|theme| {
        BaseColor::ALL.into_iter().flat_map(move |base| {
            ThemeColor::ALL
                .into_iter()
                .map(move |color| (theme, base, color))
        })
    })
}

#[test]
fn text_pairs_reach_4_5_to_1_or_are_listed_misses() {
    let mut used = [false; REGISTRY_MISSES.len()];
    let mut unlisted = Vec::new();
    let mut worst: Vec<(ContrastPair, f32, String)> = ContrastPair::ALL
        .iter()
        .map(|pair| (*pair, f32::INFINITY, String::new()))
        .collect();
    for (theme, base, color) in every_combination() {
        let t = tokens(theme, base, color);
        for (pair, lowest, at) in &mut worst {
            let (_, surface) = pair.colors(&t);
            assert_eq!(
                surface.a(),
                255,
                "{pair:?}: precondition: an opaque surface"
            );
            let ratio = f32::from(pair.ratio(&t));
            if ratio < *lowest {
                *lowest = ratio;
                *at = format!("{theme:?} {base:?} {color:?}");
            }
            if pair.ratio(&t) >= ContrastRatio::AA_TEXT {
                continue;
            }
            let listed = REGISTRY_MISSES.iter().position(|m| {
                m.theme == theme
                    && m.pair == *pair
                    && m.base.is_none_or(|b| b == base)
                    && m.color.is_none_or(|c| c == color)
            });
            match listed {
                Some(i) => {
                    used[i] = true;
                    assert!(
                        (REGISTRY_MISSES[i].ratio - ratio).abs() < 0.006,
                        "{theme:?} {base:?} {color:?} {pair:?}: {ratio:.3}, listed {}",
                        REGISTRY_MISSES[i].ratio
                    );
                }
                None => unlisted.push(format!("{theme:?} {base:?} {color:?} {pair:?}: {ratio:.2}")),
            }
        }
    }
    println!("worst ratio per pair:");
    for (pair, lowest, at) in &worst {
        println!("  {}: {lowest:.2}:1 ({at})", pair.name());
    }
    assert!(
        unlisted.is_empty(),
        "under 4.5:1 and not listed: {unlisted:#?}"
    );
    let stale: Vec<usize> = (0..REGISTRY_MISSES.len()).filter(|i| !used[*i]).collect();
    assert!(
        stale.is_empty(),
        "listed misses that no longer occur: {stale:?}"
    );
}

#[test]
fn borders_and_inputs_against_the_page_are_reported() {
    let mut worst = [
        (f32::INFINITY, String::new()),
        (f32::INFINITY, String::new()),
    ];
    for (theme, base, color) in every_combination() {
        let t = tokens(theme, base, color);
        for ((lowest, at), line) in worst.iter_mut().zip([t.border, t.input]) {
            let ratio = f32::from(ContrastRatio::between(
                t.background.blend(line),
                t.background,
            ));
            if ratio < *lowest {
                *lowest = ratio;
                *at = format!("{theme:?} {base:?} {color:?}");
            }
        }
    }
    let [(border, at_border), (input, at_input)] = worst;
    println!("border on background, lowest: {border:.2}:1 ({at_border}); 3:1 is not checked");
    println!("input on background, lowest: {input:.2}:1 ({at_input}); 3:1 is not checked");
}

/// A context whose layout is given `preset`'s look, then given it again as
/// a new look.
fn applied(preset: &Tokens) -> Context {
    let ctx = Context::default();
    let given = || Themed::both(Arc::new(eggshell_ui::theme::Shadcn::look(preset)));
    let shared = eggshell_ui::SharedLook::new(given());
    let mut layout = LayoutState::new(&shared);
    for _ in 0..2 {
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = layout.build(ui.ctx(), |_: &mut Builder<'_, '_, ()>| {});
        })
        .drop_without_applying_deltas();
        shared.set(given());
    }
    ctx
}

/// Light tokens whose primary button label is grey on grey.
fn low_contrast() -> Tokens {
    let mut preset = Shadcn::new(ShadcnStyle::Vega).tokens(egui::Theme::Light);
    preset.primary = Color32::from_rgb(0x33, 0x33, 0x33);
    preset.primary_foreground = Color32::from_rgb(0x55, 0x55, 0x55);
    preset
}

#[test]
fn the_default_themes_and_every_palette_warn_of_nothing() {
    for (theme, base, color) in every_combination() {
        let preset = Shadcn::new(ShadcnStyle::Vega)
            .palette(Palette::new().base(base).theme_color(color))
            .tokens(theme);
        assert_no_reports(&applied(&preset));
    }
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        assert_no_reports(&applied(&Shadcn::new(ShadcnStyle::Vega).tokens(theme)));
    }
}

#[test]
fn a_low_contrast_token_set_is_reported_once_in_a_debug_build() {
    let preset = low_contrast();
    let ratio = ContrastPair::PrimaryForegroundOnPrimary.ratio(&preset);
    assert!(ratio < ContrastRatio::AA_TEXT, "precondition: {ratio}");
    let ctx = applied(&preset);
    if cfg!(debug_assertions) {
        let report = assert_reported(&ctx, Problem::LowContrast);
        assert_eq!(
            report.count, 2,
            "one report, counted again when the look is given again"
        );
        assert_eq!(reports(&ctx).len(), 1);
        assert_eq!(
            report.message,
            format!("primary-foreground on primary is {ratio} in Light (AA text needs 4.50:1)")
        );
        assert_eq!(preset.primary, Color32::from_rgb(0x33, 0x33, 0x33));
    } else {
        assert_no_reports(&ctx);
    }
}

#[test]
fn an_accepted_pair_is_not_reported() {
    let pair = ContrastPair::PrimaryForegroundOnPrimary;
    for theme in [Theme::Light, Theme::Dark] {
        let accepted = Shadcn::new(ShadcnStyle::Vega)
            .accept_contrast(pair)
            .tokens(theme);
        assert_eq!(accepted.accepted_contrast, [pair], "{theme:?}");
    }
    let mut preset = low_contrast();
    preset.accepted_contrast.push(pair);
    assert_no_reports(&applied(&preset));
}
