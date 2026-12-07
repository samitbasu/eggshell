//! What macOS and Windows receive for the examples' trees, through
//! [`support::platforms`]: the form sections, the open style select and
//! the sample-rate segmented control.

use eggshell_ui::Builder;
use eggshell_ui::testing::Target;
use eggshell_ui::theme::{ShadcnStyle, Tokens};
use egui::{Theme, vec2};
use egui_kittest::kittest::NodeT as _;

use crate::support::{self, platforms};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form_sections.rs"]
mod form_sections_example;

fn base() -> eggshell_ui::TextStyle {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    eggshell_ui::TextStyle::new(tokens.text_role(), tokens.foreground)
}

/// The version of `krate` that `Cargo.lock` pins.
fn locked(krate: &str) -> Option<String> {
    let lock = include_str!("../../Cargo.lock");
    let mut lines = lock.lines();
    lines
        .by_ref()
        .find(|line| *line == format!("name = \"{krate}\""))?;
    lines
        .next()?
        .strip_prefix("version = \"")?
        .strip_suffix('"')
        .map(str::to_owned)
}

/// The mapping in `support::platforms` is a copy of the adapters' own: a
/// new adapter version needs the copy checked against it, and the
/// constants moved, before this passes.
#[test]
fn the_platform_mapping_copies_the_locked_adapters() {
    assert_eq!(
        locked("accesskit_macos").as_deref(),
        Some(platforms::MACOS),
        "check support/platforms.rs against the new accesskit_macos/src/node.rs"
    );
    assert_eq!(
        locked("accesskit_windows").as_deref(),
        Some(platforms::WINDOWS),
        "check support/platforms.rs against the new accesskit_windows/src/node.rs"
    );
}

fn form_sections() -> String {
    let mut harness = support::harness(
        vec2(460.0, 560.0),
        base(),
        form_sections_example::Settings::default(),
        form_sections_example::view,
    );
    harness.state_mut().companion = support::Companion::Alone;
    harness.run_steps(4);
    platforms::platform_outline(harness.root().accesskit_node())
}

#[test]
fn the_form_sections_example_as_macos_and_windows_receive_it() {
    assert_eq!(
        form_sections(),
        r#"
AXGroup:AXApplicationGroup title="Audio" | Group name="Audio"
  AXStaticText value="Audio" | Text name="Audio"
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="Gain" | Text name="Gain"
    AXSlider title="Gain" value=60 | Slider name="Gain" range=60
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="Mute" | Text name="Mute"
    AXCheckBox:AXSwitch title="Mute" value=false | Button name="Mute" toggle=False
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="Sample rate" | Text name="Sample rate"
    AXRadioGroup title="Sample rate" | Group name="Sample rate"
      AXRadioButton title="Sample rate, 44.1 kHz" value=false | RadioButton name="Sample rate, 44.1 kHz" selected=false
      AXRadioButton title="Sample rate, 48 kHz" value=true | RadioButton name="Sample rate, 48 kHz" selected=true
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="Latency" | Text name="Latency"
    AXStaticText value="5.3 ms" | Text name="5.3 ms"
AXGroup:AXApplicationGroup title="Device" | Group name="Device"
  AXStaticText value="Device" | Text name="Device"
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="Name" | Text name="Name"
    AXStaticText value="Built-in Output" | Text name="Built-in Output"
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="Buffer" | Text name="Buffer"
    AXProgressIndicator title="Buffer" value=40 | ProgressBar name="Buffer" range=40
  AXGroup:AXApplicationGroup | Group
    AXStaticText value="A label too long for one line is cut short with an ellipsis" | Text name="A label too long for one line is cut short with an ellipsis"
    AXStaticText value="Value" | Text name="Value"
AXGroup:AXApplicationGroup | Group
  AXStaticText value="Version" | Text name="Version"
  AXStaticText value="0.1.0" | Text name="0.1.0"
"#.trim_start()
    );
}

/// Each option of the sample rate says which field it is in, on both
/// platforms, and its chosen state.
#[test]
fn the_sample_rates_options_say_their_field_on_macos_and_windows() {
    let tree = form_sections();
    let rate: Vec<&str> = tree
        .lines()
        .skip_while(|line| !line.contains("AXRadioGroup"))
        .take(3)
        .collect();
    assert_eq!(
        rate,
        [
            r#"    AXRadioGroup title="Sample rate" | Group name="Sample rate""#,
            r#"      AXRadioButton title="Sample rate, 44.1 kHz" value=false | RadioButton name="Sample rate, 44.1 kHz" selected=false"#,
            r#"      AXRadioButton title="Sample rate, 48 kHz" value=true | RadioButton name="Sample rate, 48 kHz" selected=true"#,
        ]
    );
}

#[test]
fn the_open_style_select_as_macos_and_windows_receive_it() {
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        eggshell_examples::common::style_select(b, "style");
    }
    let mut d = support::driver(vec2(400.0, 400.0), base(), (), view).build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    d.click(Target::suffix(r#"/"style""#)).frames(6);
    assert_eq!(
        platforms::platform_outline(d.harness().root().accesskit_node()),
        r#"
AXPopUpButton title="Style" value="Vega" | ComboBox name="Style" value="Vega"
AXList title="Style" | List name="Style"
  AXStaticText value="Vega" | ListItem name="Vega" selected=true
  AXStaticText value="Nova" | ListItem name="Nova" selected=false
  AXStaticText value="Maia" | ListItem name="Maia" selected=false
  AXStaticText value="Lyra" | ListItem name="Lyra" selected=false
  AXStaticText value="Mira" | ListItem name="Mira" selected=false
  AXStaticText value="Luma" | ListItem name="Luma" selected=false
  AXStaticText value="Sera" | ListItem name="Sera" selected=false
  AXStaticText value="Rhea" | ListItem name="Rhea" selected=false
"#
        .trim_start()
    );
}
