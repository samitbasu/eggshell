//! The tone table (#129): one entry per `Tone`, found by the tone.

use eggshell_ui::Tone;
use eggshell_ui::contract::ToneColors;
use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use egui::Color32;

#[test]
fn each_tone_finds_its_own_entry() {
    let mut look = Shadcn::new(ShadcnStyle::Vega).build(egui::Theme::Light);
    for (index, tone) in Tone::ALL.into_iter().enumerate() {
        let marker = ToneColors {
            tone: Color32::from_rgb(index as u8 + 1, 0, 0),
            foreground: Color32::from_rgb(0, index as u8 + 1, 0),
        };
        look.tones.set(tone, marker);
    }
    for (index, tone) in Tone::ALL.into_iter().enumerate() {
        assert_eq!(
            look.tones.get(tone).tone,
            Color32::from_rgb(index as u8 + 1, 0, 0),
            "{tone:?}"
        );
        assert_eq!(
            look.tones.get(tone).foreground,
            Color32::from_rgb(0, index as u8 + 1, 0),
            "{tone:?}"
        );
    }
}
