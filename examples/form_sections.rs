//! Grouped form sections of labelled rows (#370): a titled, divided section
//! beside every control with a track, a plain one, and a labelled row outside
//! any section.

use eggshell_examples::common;

use eggshell_ui::prelude::*;
use eggshell_ui::{Builder, Progress, tw};

pub struct Settings {
    pub gain: f64,
    pub mute: bool,
    pub rate: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gain: 60.0,
            mute: false,
            rate: 48,
        }
    }
}

/// ```html
/// <div class="flex flex-col gap-6 p-4 w-[420px]">
///   <fieldset><legend>Audio</legend>
///     <div class="rounded-xl border bg-card py-2 divide-y">
///       <div role="group">Gain <input type="range"></div> …
///     </div>
///   </fieldset>
///   <fieldset><legend>Device</legend> …</fieldset>
///   <div role="group">Version <span class="text-muted-foreground">0.1.0</span></div>
/// </div>
/// ```
pub fn view<'f>(b: &mut Builder<'_, 'f, Settings>, settings: &'f Settings) {
    // shadcn's `FieldGroup`: `gap-6` (Rhea's too, `style-rhea.css` 381),
    // `gap-5` in Nova, `gap-7` in Maia and Luma (`style-maia.css` 629,
    // `style-luma.css` 381), `gap-4` in Lyra and Mira (`style-mira.css` 628),
    // `gap-10` in Sera (`style-sera.css` 619).
    let gap = match b.look().tokens.shadcn_style {
        eggshell_ui::theme::ShadcnStyle::Vega => 6.0,
        eggshell_ui::theme::ShadcnStyle::Nova => 5.0,
        eggshell_ui::theme::ShadcnStyle::Maia => 7.0,
        eggshell_ui::theme::ShadcnStyle::Lyra => 4.0,
        eggshell_ui::theme::ShadcnStyle::Mira => 4.0,
        eggshell_ui::theme::ShadcnStyle::Luma => 7.0,
        eggshell_ui::theme::ShadcnStyle::Sera => 10.0,
        eggshell_ui::theme::ShadcnStyle::Rhea => 6.0,
        _ => 6.0,
    };
    b.div_with_key(
        "Page",
        tw().flex().flex_col().gap(gap).p(4.0).w_px(420.0),
        |b| {
            b.form_section("audio")
                .title("Audio")
                .divided()
                .children(|b| {
                    b.labeled("gain", "Gain", |b| {
                        b.div(tw().w_px(160.0), |b| {
                            b.slider("gain", settings.gain, 0.0..=100.0)
                                .named("Gain")
                                .on_change(|s: &mut Settings, v| s.gain = v);
                        });
                    });
                    b.labeled("mute", "Mute", |b| {
                        b.switch_unlabeled("mute", settings.mute)
                            .named("Mute")
                            .on_change(|s: &mut Settings, on| s.mute = on);
                    });
                    b.labeled("sample-rate", "Sample rate", |b| {
                        b.segmented("rate", settings.rate, [(44, "44.1 kHz"), (48, "48 kHz")])
                            .named("Sample rate")
                            .on_change(|s: &mut Settings, rate| s.rate = rate);
                    });
                    b.labeled_text("latency", "Latency", "5.3 ms");
                });
            b.form_section("device").title("Device").children(|b| {
                b.labeled_text("name", "Name", "Built-in Output");
                b.labeled("buffer", "Buffer", |b| {
                    b.progress("buffer", Progress::new(0.4))
                        .named("Buffer")
                        .classes(tw().w_px(160.0))
                        .add();
                });
                b.labeled_text(
                    "long",
                    "A label too long for one line is cut short with an ellipsis",
                    "Value",
                );
            });
            b.labeled_text("version", "Version", "0.1.0");
        },
    );
}

fn main() -> eframe::Result {
    common::trace_input();
    common::run("form_sections", Settings::default(), view)
}
