//! The preset's tones (#129): each is its status tokens, in both themes.

use eggshell_ui::Tone;
use eggshell_ui::contract::ToneColors;
use eggshell_ui::theme::Tokens;
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use egui::Theme;

fn expected(t: &Tokens, tone: Tone) -> ToneColors {
    let (tone, foreground) = match tone {
        Tone::Info => (t.info, t.info_foreground),
        Tone::Success => (t.success, t.success_foreground),
        Tone::Warning => (t.warning, t.warning_foreground),
        other => panic!("no tokens known for {other:?}"),
    };
    ToneColors { tone, foreground }
}

#[test]
fn each_tone_is_its_status_tokens() {
    for theme in [Theme::Light, Theme::Dark] {
        let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(theme);
        for tone in Tone::ALL {
            assert_eq!(
                tokens.tones().get(tone),
                expected(&tokens, tone),
                "{theme:?} {tone:?}"
            );
        }
    }
}

#[test]
fn every_tone_has_its_own_color() {
    for theme in [Theme::Light, Theme::Dark] {
        let tones = Shadcn::new(ShadcnStyle::Vega).tokens(theme).tones();
        for (i, a) in Tone::ALL.into_iter().enumerate() {
            for b in Tone::ALL.into_iter().skip(i + 1) {
                assert_ne!(
                    tones.get(a).tone,
                    tones.get(b).tone,
                    "{theme:?}: {a:?} and {b:?}"
                );
            }
        }
    }
}
