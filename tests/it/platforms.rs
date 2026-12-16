//! What macOS and Windows receive for the examples' trees, through
//! [`support::platforms`]: the form sections, the open style select, the
//! sample-rate segmented control, the command palette's actions, the toggle
//! groups, the form's text style row and the open combobox.

use eggshell_ui::Builder;
use eggshell_ui::theme::Shadcn;
use eggshell_ui::testing::Target;
use eggshell_ui::theme::ShadcnStyle;
use egui::accesskit::Role;
use egui::{Theme, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, platforms};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form_sections.rs"]
mod form_sections_example;

fn base() -> eggshell_ui::TextStyle {
    let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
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

/// A selectable text's runs, which egui adds for a screen reader to move
/// through it, are no nodes of their own on either platform: the text is
/// one static text with its whole value.
#[test]
fn a_selectable_texts_runs_are_read_as_one_static_text() {
    let mut harness = support::harness(
        vec2(460.0, 560.0),
        base(),
        form_sections_example::Settings::default(),
        form_sections_example::view,
    );
    harness.state_mut().companion = support::Companion::Alone;
    harness.run_steps(4);
    let gain = harness.get_by(support::text("Gain"));
    assert_eq!(
        support::text_runs(gain.accesskit_node()).as_deref(),
        Some("Gain"),
        "the label is selectable text with runs"
    );
    let tree = platforms::platform_outline(harness.root().accesskit_node());
    let gains: Vec<&str> = tree.lines().filter(|line| line.contains("Gain")).collect();
    assert_eq!(
        gains,
        [
            r#"    AXStaticText value="Gain" | Text name="Gain""#,
            r#"    AXSlider title="Gain" value=60 | Slider name="Gain" range=60"#,
        ]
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
  AXStaticText value="Nova" | ListItem name="Nova"
  AXStaticText value="Maia" | ListItem name="Maia"
  AXStaticText value="Lyra" | ListItem name="Lyra"
  AXStaticText value="Mira" | ListItem name="Mira"
  AXStaticText value="Luma" | ListItem name="Luma"
  AXStaticText value="Sera" | ListItem name="Sera"
  AXStaticText value="Rhea" | ListItem name="Rhea"
"#
        .trim_start()
    );
}

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/command_palette.rs"]
mod palette_example;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/toggle_group.rs"]
mod toggle_group_example;

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form.rs"]
mod form_example;

/// The form's text style row: a group named once, by the row's text, whose
/// toggles say it first and are pressed or not on their own.
#[test]
fn the_forms_text_style_row_as_macos_and_windows_receive_it() {
    let mut d = support::driver(
        vec2(760.0, 900.0),
        base(),
        form_example::State::default(),
        form_example::view,
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    d.click(Target::role(Role::Button, "Italic")).frames(2);
    assert_eq!(d.app().marks, [form_example::Mark::Italic], "precondition");
    let outline = platforms::platform_outline(d.harness().root().accesskit_node());
    let row: Vec<&str> = outline
        .lines()
        .skip_while(|line| !line.contains(r#"value="Text style""#))
        .take(5)
        .collect();
    assert_eq!(
        row,
        [
            r#"AXStaticText value="Text style" | Text name="Text style""#,
            r#"AXGroup:AXApplicationGroup title="Text style" | Group name="Text style""#,
            r#"  AXCheckBox:AXToggle title="Text style, Bold" value=false | Button name="Text style, Bold" toggle=False"#,
            r#"  AXCheckBox:AXToggle title="Text style, Italic" value=true | Button name="Text style, Italic" toggle=True"#,
            r#"  AXCheckBox:AXToggle title="Text style, Underline" value=false | Button name="Text style, Underline" toggle=False"#,
        ],
        "{outline}"
    );
}

fn palette() -> eggshell_ui::testing::Driver<palette_example::State> {
    let mut d = support::driver(
        vec2(800.0, 700.0),
        base(),
        palette_example::State::default(),
        palette_example::view,
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    d
}

/// The lines of `outline` from the first that contains `from`, as many as
/// are indented past it.
fn subtree<'a>(outline: &'a str, from: &str) -> Vec<&'a str> {
    let mut lines = outline.lines().skip_while(|line| !line.contains(from));
    let Some(first) = lines.next() else {
        return Vec::new();
    };
    let depth = first.len() - first.trim_start().len();
    std::iter::once(first)
        .chain(lines.take_while(|line| line.len() - line.trim_start().len() > depth))
        .collect()
}

/// A checked command is a checkbox: macOS keeps its name as the title
/// beside its checked value, and Windows gets a checkbox with the Toggle
/// pattern. Neither is a selectable list item.
#[test]
fn the_palettes_actions_as_macos_and_windows_receive_them() {
    let mut d = palette();
    d.app_mut().grid = true;
    d.press(egui::KeyboardShortcut::new(
        egui::Modifiers::COMMAND,
        egui::Key::K,
    ))
    .frames(20);
    assert!(d.app().palette, "precondition: the palette is open");
    let outline = platforms::platform_outline(d.harness().root().accesskit_node());
    assert_eq!(
        subtree(&outline, r#"name="Actions""#),
        [
            r#"    AXGroup:AXApplicationGroup title="Actions" | Group name="Actions""#,
            r#"      Heading title="Actions" | Text name="Actions""#,
            r#"      AXStaticText value="Search…" | ListItem name="Search…""#,
            r#"      AXStaticText value="New file" | ListItem name="New file""#,
            r#"      AXStaticText value="Save" | ListItem name="Save""#,
            r#"      AXCheckBox title="Show grid" value=true | CheckBox name="Show grid" toggle=True"#,
            r#"      AXStaticText value="Delete" | ListItem name="Delete""#,
        ]
    );
}

/// A named toggle group's members say its name first on both platforms.
#[test]
fn the_toggle_group_example_as_macos_and_windows_receive_it() {
    let mut d = support::driver(
        vec2(500.0, 400.0),
        base(),
        toggle_group_example::State::default(),
        toggle_group_example::view,
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    assert_eq!(
        platforms::platform_outline(d.harness().root().accesskit_node()),
        r#"
AXStaticText value="Tools" | Text name="Tools"
AXRadioGroup title="Tools" | Group name="Tools"
  AXRadioButton title="Tools, Select" value=true help="Select" | RadioButton name="Tools, Select" selected=true help="Select"
  AXRadioButton title="Tools, Pan" value=false help="Pan" | RadioButton name="Tools, Pan" selected=false help="Pan"
  AXRadioButton title="Tools, Zoom" value=false help="Zoom" | RadioButton name="Tools, Zoom" selected=false help="Zoom"
  AXRadioButton title="Tools, Add port" value=false | RadioButton name="Tools, Add port" selected=false
  AXButton title="Port options" | Button name="Port options"
  AXRadioButton title="Tools, Delete" value=false | RadioButton name="Tools, Delete" selected=false
AXStaticText value="Lettering" | Text name="Lettering"
AXRadioGroup title="Lettering" | Group name="Lettering"
  AXRadioButton title="Lettering, Sans" value=true | RadioButton name="Lettering, Sans" selected=true
  AXRadioButton title="Lettering, Mono" value=false | RadioButton name="Lettering, Mono" selected=false
  AXRadioButton title="Lettering, Display" value=false | RadioButton name="Lettering, Display" selected=false
  AXRadioButton title="Lettering, Compact" value=false | RadioButton name="Lettering, Compact" selected=false
"#
        .trim_start()
    );
}

/// The combobox's open list is named after the combobox, by the same
/// label rather than a copy.
#[test]
fn the_open_combobox_as_macos_and_windows_receive_it() {
    let mut d = palette();
    d.click(Target::suffix("Chevron)")).frames(8);
    let outline = platforms::platform_outline(d.harness().root().accesskit_node());
    assert_eq!(
        subtree(&outline, "AXList"),
        [
            r#"AXList title="Framework" | List name="Framework""#,
            r#"  AXStaticText value="Next.js" | ListItem name="Next.js" selected=true"#,
            r#"  AXStaticText value="SvelteKit" | ListItem name="SvelteKit""#,
            r#"  AXStaticText value="Nuxt.js" | ListItem name="Nuxt.js""#,
            r#"  AXStaticText value="Remix" | ListItem name="Remix""#,
            r#"  AXStaticText value="Astro" | ListItem name="Astro""#,
        ]
    );
    let list = d.harness().get_by_role(Role::ListBox);
    let combobox = d
        .harness()
        .get_by_role_and_label(Role::ComboBox, "Framework");
    assert_eq!(
        list.accesskit_node()
            .labelled_by()
            .map(|label| label.id())
            .collect::<Vec<_>>(),
        [combobox.accesskit_node().id()],
        "the list is labelled by the combobox, not a copy of its name"
    );
}

/// A combobox in a form row is named by the row's label, and so is its
/// open list: by the same label, since AccessKit reads no label's label.
#[test]
fn a_combobox_in_a_row_names_its_open_list_by_the_rows_label() {
    use eggshell_ui::owned::command::Ext as _;
    use eggshell_ui::prelude::*;
    fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
        b.form_section("form").children(|b| {
            b.labeled("fruit", "Fruit", |b| {
                b.combobox(
                    "fruit",
                    None,
                    [(0u8, "Apple".to_owned()), (1, "Pear".to_owned())],
                )
                .on_change(|_, _| {});
            });
        });
    }
    let mut d = support::driver(vec2(400.0, 400.0), base(), (), view).build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    d.click(Target::suffix("Chevron)")).frames(8);
    let harness = d.harness();
    let combobox = harness
        .get_by_role_and_label(Role::ComboBox, "Fruit")
        .accesskit_node();
    let label = combobox
        .labelled_by()
        .next()
        .expect("precondition: the row's label names the combobox");
    assert_eq!(
        combobox.data().label(),
        None,
        "precondition: it has no name of its own"
    );
    let list = harness.get_by_role(Role::ListBox).accesskit_node();
    assert_eq!(
        list.labelled_by().map(|by| by.id()).collect::<Vec<_>>(),
        [label.id()]
    );
    assert_eq!(list.label().as_deref(), Some("Fruit"));
}

/// The toggle group example as the user runs it, under the examples' theme
/// bar: VoiceOver's next item goes through each group's members, and the
/// caret button among the tools, in the order they are drawn, and every
/// group has a frame around its members.
#[test]
fn a_screen_reader_steps_through_the_toggle_groups_in_order() {
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .build_ui(eggshell_examples::common::app_frame(
            toggle_group_example::State::default(),
            |_, _| {},
            toggle_group_example::view,
        ));
    h.run_steps(4);
    let root = h.root().accesskit_node();
    walks_through(
        root,
        Some("Tools"),
        &[
            "Tools, Select",
            "Tools, Pan",
            "Tools, Zoom",
            "Tools, Add port",
            "Port options",
            "Tools, Delete",
        ],
    );
    walks_through(
        root,
        Some("Lettering"),
        &[
            "Lettering, Sans",
            "Lettering, Mono",
            "Lettering, Display",
            "Lettering, Compact",
        ],
    );
    walks_through(root, None, &["Tools, Delete", "Lettering, Sans"]);
}

#[test]
fn a_screen_reader_steps_through_the_forms_text_style_row_in_order() {
    let mut d = support::driver(
        vec2(760.0, 900.0),
        base(),
        form_example::State::default(),
        form_example::view,
    )
    .build();
    d.frames(4);
    walks_through(
        d.harness().root().accesskit_node(),
        Some("Text style"),
        &[
            "Text style, Bold",
            "Text style, Italic",
            "Text style, Underline",
        ],
    );
}

#[test]
fn a_screen_reader_steps_through_the_palettes_headed_groups_in_order() {
    let mut d = palette();
    d.press(egui::KeyboardShortcut::new(
        egui::Modifiers::COMMAND,
        egui::Key::K,
    ))
    .frames(20);
    assert!(d.app().palette, "precondition: the palette is open");
    walks_through(
        d.harness().root().accesskit_node(),
        Some("Pages"),
        &[
            "Getting started",
            "Layout",
            "Overlays",
            "Commands",
            "Virtual lists",
            "Theming",
        ],
    );
    for _ in 0..9 {
        d.press(egui::Key::ArrowDown).frames(2);
    }
    d.frames(6);
    walks_through(
        d.harness().root().accesskit_node(),
        Some("Actions"),
        &["Search…", "New file", "Save", "Show grid"],
    );
}

#[test]
fn a_screen_reader_steps_through_the_open_combobox_in_order() {
    let mut d = palette();
    d.click(Target::suffix("Chevron)")).frames(8);
    walks_through(
        d.harness().root().accesskit_node(),
        Some("Framework"),
        &["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"],
    );
}

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/table.rs"]
mod table_example;

/// The table grouped by status: each status's rows are in a group whose
/// frame is around them, and a screen reader steps through them in order.
#[test]
fn a_screen_reader_steps_through_the_tables_row_groups_in_order() {
    let mut d = support::driver(
        vec2(640.0, 900.0),
        base(),
        table_example::Invoices::default(),
        table_example::view,
    )
    .build();
    d.frames(4);
    let table = d
        .harness()
        .get_by_role_and_label(Role::Table, "Invoices by status");
    let table = table.accesskit_node();
    walks_through(table, Some("Pending"), &["INV-002", "INV-006"]);
    walks_through(table, Some("Unpaid"), &["INV-003", "INV-007"]);
    walks_through(
        table,
        None,
        &[
            "INV-002", "INV-006", "INV-003", "INV-007", "INV-001", "INV-004", "INV-005",
        ],
    );
}

mod sizes {
    use eggshell_ui::owned::Mark;
    use eggshell_ui::owned::command::Ext as _;
    use eggshell_ui::prelude::*;
    use eggshell_ui::{Builder, Command, Commands};

    #[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
    enum Part {
        Palette,
        Small,
        Large,
    }

    #[derive(Default)]
    pub struct State {
        pub large: bool,
    }

    fn table() -> Commands<State> {
        Commands::new()
            .add(
                Part::Small,
                Command::new("Small", |state: &mut State| state.large = false)
                    .chosen(|state| Mark::from(!state.large)),
            )
            .add(
                Part::Large,
                Command::new("Large", |state: &mut State| state.large = true)
                    .chosen(|state| Mark::from(state.large)),
            )
    }

    pub fn view<'f>(b: &mut Builder<'_, 'f, State>, state: &'f State) {
        let table = table();
        b.commands(&table, state);
        b.command_dialog(Part::Palette)
            .shown(true)
            .named("Palette")
            .items(|items| items.commands("Size", &table, state));
    }
}

/// A chosen command is a radio button: macOS keeps its name as the title
/// beside its value, as for a checked one, and Windows gets a radio button
/// with the SelectionItem pattern. VoiceOver's cursor on either selects,
/// so runs, nothing, and its press runs it.
#[test]
fn a_palettes_chosen_commands_as_macos_and_windows_receive_them() {
    let mut d = support::driver(
        vec2(500.0, 400.0),
        base(),
        sizes::State::default(),
        sizes::view,
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(20);
    let outline = platforms::platform_outline(d.harness().root().accesskit_node());
    assert_eq!(
        subtree(&outline, r#"name="Size""#),
        [
            r#"    AXGroup:AXApplicationGroup title="Size" | Group name="Size""#,
            r#"      Heading title="Size" | Text name="Size""#,
            r#"      AXRadioButton title="Small" value=true | RadioButton name="Small" selected=true"#,
            r#"      AXRadioButton title="Large" value=false | RadioButton name="Large" selected=false"#,
        ],
        "{outline}"
    );
    for _ in 0..2 {
        let requests: Vec<_> = d
            .harness()
            .query_all_by_role(Role::RadioButton)
            .flat_map(|node| platforms::voiceover_reaches(&node.accesskit_node()))
            .collect();
        for request in requests {
            d.event(egui::Event::AccessKitActionRequest(request))
                .frames(3);
        }
        d.press(egui::Key::ArrowDown).frames(3);
    }
    assert!(!d.app().large, "the cursor runs nothing");
    let press = platforms::voiceover_presses(
        &d.harness()
            .get_by_role_and_label(Role::RadioButton, "Large")
            .accesskit_node(),
    )
    .expect("a chosen command can be pressed");
    d.event(egui::Event::AccessKitActionRequest(press))
        .frames(6);
    assert!(d.app().large, "VO-Space runs it");
}

/// VoiceOver's next item and a UI Automation tree walker both step from
/// the stop named `first` to the one named `last` through `expected`, in
/// order, inside the group named `group` if there is one, and nothing on
/// the way leads them astray (see [`platforms::wayward`]).
#[track_caller]
fn walks_through(
    root: egui_kittest::kittest::AccessKitNode<'_>,
    group: Option<&str>,
    expected: &[&str],
) {
    let (first, last) = (expected[0], expected[expected.len() - 1]);
    for platform in [platforms::Platform::MacOs, platforms::Platform::Windows] {
        let all = platforms::next_items(root, platform);
        let walked = platforms::stops_between(&all, first, last);
        let shown = platforms::walked(walked);
        // A cell is named by its text, which is a stop of its own.
        let mut met: Vec<&str> = walked
            .iter()
            .map(|stop| stop.name.as_str())
            .filter(|name| expected.contains(name))
            .collect();
        met.dedup();
        assert_eq!(met, expected, "{platform:?}:\n{shown}");
        if let Some(group) = group {
            let group = all
                .iter()
                .find(|stop| stop.holds && stop.name == group)
                .unwrap_or_else(|| panic!("{platform:?}: a group {group:?}\n{shown}"));
            assert!(
                walked.iter().all(|stop| stop.inside.contains(&group.id)),
                "{platform:?}: every stop is in {}\n{shown}",
                group.read
            );
        }
        let wayward = platforms::wayward(&all, walked);
        assert!(
            wayward.is_empty(),
            "{platform:?}:\n{}\n{shown}",
            wayward.join("\n")
        );
    }
}

/// The form's theme control is named "Theme", once: each option says it
/// first.
#[test]
fn the_forms_theme_row_as_macos_and_windows_receive_it() {
    let mut d = support::driver(
        vec2(760.0, 900.0),
        base(),
        form_example::State::default(),
        form_example::view,
    )
    .build();
    support::set_companion(&d, support::Companion::Alone);
    d.frames(4);
    let outline = platforms::platform_outline(d.harness().root().accesskit_node());
    let row: Vec<&str> = outline
        .lines()
        .skip_while(|line| !line.contains(r#"value="Theme""#))
        .take(5)
        .collect();
    assert_eq!(
        row,
        [
            r#"AXStaticText value="Theme" | Text name="Theme""#,
            r#"AXRadioGroup title="Theme" | Group name="Theme""#,
            r#"  AXRadioButton title="Theme, Light" value=false | RadioButton name="Theme, Light" selected=false"#,
            r#"  AXRadioButton title="Theme, Dark" value=false | RadioButton name="Theme, Dark" selected=false"#,
            r#"  AXRadioButton title="Theme, System" value=true | RadioButton name="Theme, System" selected=true"#,
        ],
        "{outline}"
    );
}
