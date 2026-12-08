//! The extras' form section and labelled rows (#370), through the real draw
//! path and AccessKit, in the shadcn preset the rig applies; and the
//! preset's invariant that a control's track is as visible on a section as
//! on the page.

use eggshell_ui::contract::Size;
use eggshell_ui::owned::form::CardPart;
use eggshell_ui::owned::{Enablement, Mark, progress, slider, switch};
use eggshell_ui::prelude::*;
use eggshell_ui::theme::{
    BaseColor, ContrastRatio, Palette, Shadcn, ShadcnStyle, ThemeColor, Tokens,
};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::{Color32, Role, Theme, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, Rig, Seen as _, rect_of};

#[derive(Default)]
struct App {
    gain: f64,
}

fn base() -> TextStyle {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    TextStyle::new(tokens.text_role(), tokens.foreground)
}

/// ```html
/// <div class="flex flex-col gap-6 p-4 w-[360px]">
///   <fieldset><legend>Audio</legend>
///     <div class="rounded-xl border bg-card py-2 divide-y">
///       <div role="group" aria-label="Gain">Gain <button>Reset</button></div>
///       <div role="group" aria-label="Sample rate">Sample rate <span>48 kHz</span></div>
///     </div>
///   </fieldset>
///   <div role="group" aria-label="Outside">Outside <span>value</span></div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_id(
        "Page",
        tw().flex().flex_col().gap(6.0).p(4.0).w_px(360.0),
        |b| {
            b.form_section("audio")
                .title("Audio")
                .divided()
                .children(|b| {
                    b.labeled("Gain", |b| {
                        b.button("reset", format!("Reset {:.0}", app.gain))
                            .on_click(|app: &mut App| app.gain = 0.0);
                    });
                    b.labeled_text("Sample rate", "48 kHz");
                });
            b.labeled_text("Outside", "value");
        },
    );
}

fn harness() -> Harness<'static, Rig<App>> {
    let mut harness = support::harness(vec2(420.0, 300.0), base(), App::default(), view);
    harness.state_mut().companion = support::Companion::Alone;
    harness.ctx.set_theme(Theme::Light);
    harness.run_steps(4);
    harness
}

const BOX: &str = r#"/"Page"/"audio"/"Box""#;
const GAIN: &str = r#"/"Page"/"audio"/"Box"/("eggshell-labeled", 0)"#;
const RATE: &str = r#"/"Page"/"audio"/"Box"/("eggshell-labeled", 1)"#;
const OUTSIDE: &str = r#"/"Page"/("eggshell-labeled", 0)"#;

/// A row is shadcn's item, `px-4` inside its 1 pt border, in a section or
/// outside one.
#[test]
fn a_rows_value_is_inset_by_the_items_padding() {
    let harness = harness();
    let frame = rect_of(&harness, BOX);
    let row = rect_of(&harness, RATE);
    let value = rect_of(&harness, &format!("{RATE}/\"Value\""));
    // The frame is shadcn's card, edged by a ring, which takes no room.
    assert!(
        (row.left() - frame.left()).abs() < 0.5 && (frame.right() - row.right()).abs() < 0.5,
        "the row spans the box, so the rule above it does: {row:?} in {frame:?}"
    );
    assert!(
        (row.right() - value.right() - 17.0).abs() < 0.5,
        "the value is inset: {value:?} in {row:?}"
    );
    let outside = rect_of(&harness, OUTSIDE);
    let outside_value = rect_of(&harness, &format!("{OUTSIDE}/\"Value\""));
    assert!(
        (outside.right() - outside_value.right() - 17.0).abs() < 0.5,
        "inset outside a section too: {outside_value:?} in {outside:?}"
    );
}

#[test]
fn the_section_is_a_group_named_by_its_title_and_each_row_a_group_with_no_name() {
    let harness = harness();
    let groups: Vec<_> = harness
        .query_all_by_role(Role::Group)
        .map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(
        groups,
        [Some("Audio".to_owned()), None, None, None],
        "the section, then its two rows and the row outside it, in reading order"
    );
    let section = harness.get_by_role_and_label(Role::Group, "Audio");
    let titles: Vec<_> = section
        .accesskit_node()
        .labelled_by()
        .map(|title| (title.role(), title.value()))
        .collect();
    assert_eq!(titles, [(Role::Label, Some("Audio".to_owned()))]);
    let button = harness.get_by_role_and_label(Role::Button, "Gain");
    let labels: Vec<_> = button
        .accesskit_node()
        .labelled_by()
        .map(|label| (label.role(), label.value()))
        .collect();
    assert_eq!(
        labels,
        [(Role::Label, Some("Gain".to_owned()))],
        "the row's label names its control"
    );
}

#[test]
fn a_text_value_is_a_label_beside_its_rows_label() {
    let harness = harness();
    let value = harness.get_by(support::text("48 kHz"));
    assert_eq!(
        support::text_runs(value.accesskit_node()).as_deref(),
        Some("48 kHz"),
        "selectable, its runs spell its text"
    );
    assert_eq!(value.accesskit_node().labelled_by().count(), 0);
    assert_eq!(
        support::container_of(value.accesskit_node()),
        Some((Role::Group, None)),
        "in its row, which has no name"
    );
    let label = harness
        .get_by(support::text("Sample rate"))
        .accesskit_node();
    assert_eq!(
        nearest_group(label).map(|at| at.id()),
        nearest_group(value.accesskit_node()).map(|at| at.id()),
        "the label and its value share the row"
    );
}

/// The fill a track draws, over `surface`.
fn over(surface: Color32, track: Color32) -> Color32 {
    surface.blend(track)
}

#[test]
fn every_track_shows_on_a_section_at_least_as_well_as_on_the_page() {
    let mut worse = Vec::new();
    for theme in [Theme::Light, Theme::Dark] {
        for &look in ShadcnStyle::ALL {
            for base in BaseColor::ALL {
                for colour in ThemeColor::ALL {
                    let preset = Shadcn::for_theme(theme, look)
                        .with_palette(Palette::new().base(base).theme(colour));
                    let style = preset.style();
                    let section = support::part_at(&style, CardPart::Root, &[])
                        .paint_classes()
                        .background
                        .unwrap_or(Color32::TRANSPARENT);
                    let page = preset.tokens.background;
                    assert_ne!(
                        section,
                        Color32::TRANSPARENT,
                        "precondition: the section has a fill"
                    );
                    let tracks = [
                        (
                            "slider",
                            support::part_at(&style, slider::Part::Track, &[])
                                .paint_classes()
                                .background
                                .expect("a slider's track is filled"),
                        ),
                        ("segmented", style.tokens.input),
                        (
                            "switch off",
                            support::part_at(
                                &style,
                                switch::Part::Root,
                                &switch::Part::keys(Size::DEFAULT, Mark::Off, Enablement::Enabled),
                            )
                            .paint_classes()
                            .background
                            .expect("a switch's track is filled"),
                        ),
                        (
                            "progress",
                            support::part_at(&style, progress::Part::Root, &[])
                                .paint_classes()
                                .background
                                .expect("a progress bar's track is filled"),
                        ),
                    ];
                    for (name, track) in tracks {
                        let on_page = f32::from(ContrastRatio::between(over(page, track), page));
                        let on_section =
                            f32::from(ContrastRatio::between(over(section, track), section));
                        if on_section + 0.005 < on_page {
                            worse.push(format!(
                                "{theme:?} {} {base:?} {colour:?} {name}: {on_section:.2} on the section, {on_page:.2} on the page",
                                look.name()
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(worse.is_empty(), "{worse:#?}");
}

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/form_sections.rs"]
mod form_sections_example;

#[test]
fn the_example_passes_kittests_accessibility_check() {
    let mut harness = support::harness(
        vec2(460.0, 560.0),
        base(),
        form_sections_example::Settings::default(),
        form_sections_example::view,
    );
    harness.state_mut().companion = support::Companion::Alone;
    harness.run();
}

/// A choice field fills a form's line, as shadcn's `Field` does, and is as
/// wide as its content inline, beside a button in a row.
#[test]
fn a_choice_field_fills_a_form_and_is_its_contents_width_inline() {
    fn view(b: &mut Builder<'_, '_, App>, _: &App) {
        b.div_id(
            "Page",
            tw().flex().flex_col().gap(6.0).p(4.0).w_px(360.0),
            |b| {
                b.div_id(
                    "Row",
                    tw().flex().flex_wrap().items_center().gap(2.0),
                    |b| {
                        b.button("go", "Go").add();
                        b.checkbox("inline", "Inline", false)
                            .on_change(|_: &mut App, _| {});
                    },
                );
                b.form_section("audio").children(|b| {
                    b.checkbox("formed", "Formed", false)
                        .on_change(|_: &mut App, _| {});
                });
            },
        );
    }
    let mut harness = support::harness(vec2(420.0, 300.0), base(), App::default(), view);
    harness.state_mut().companion = support::Companion::Alone;
    harness.run_steps(4);
    let field = |key: &str| {
        harness
            .placed()
            .into_iter()
            .find(|(path, _, _)| path.contains(&format!("\"{key}\"")) && path.ends_with("<div>"))
            .map(|(_, rect, _)| rect)
            .expect("the field")
    };
    let (go, inline) = (rect_of(&harness, r#"/"Page"/"Row"/"go""#), field("inline"));
    assert_eq!(
        inline.center().y.round(),
        go.center().y.round(),
        "on the button's line"
    );
    assert!(inline.width() < 120.0, "as wide as its content: {inline:?}");
    let section = rect_of(&harness, r#"/"Page"/"audio"/"Box""#);
    let formed = field("formed");
    assert!(
        (formed.width() - section.width()).abs() < 0.5,
        "the form's line: {formed:?} in {section:?}"
    );
}

/// A section's frame is shadcn's card (card.tsx: `ring-1 rounded-xl
/// bg-card`), drawn from the style's sheet; as recorded, it keeps the
/// section's own vertical padding, not the card's `py-6`.
#[test]
fn a_sections_frame_is_shadcns_card_with_the_sections_padding() {
    let harness = harness();
    let frame = rect_of(&harness, BOX);
    let drawn = support::box_at(&harness, frame);
    assert_eq!(drawn.stroke.width, 0.0, "a ring, not a border");
    assert_eq!(
        drawn.corner_radius,
        egui::CornerRadius::same(14),
        "rounded-xl"
    );
    assert_eq!(
        drawn.fill,
        Tokens::for_theme(Theme::Light, ShadcnStyle::Vega).card,
        "bg-card"
    );
    let first = rect_of(&harness, GAIN);
    assert_eq!(first.top() - frame.top(), 8.0, "the section's padding");
}

/// The nearest group around `node`.
fn nearest_group(
    node: egui_kittest::kittest::AccessKitNode<'_>,
) -> Option<egui_kittest::kittest::AccessKitNode<'_>> {
    let mut at = node.parent();
    while let Some(node) = at {
        if node.role() == Role::Group {
            return Some(node);
        }
        at = node.parent();
    }
    None
}

/// The form sections example as a screen reader walks it: each section a
/// group named by its title, each row a group with no name, and each
/// control in its row named by the row's label, so the label is heard
/// once, with the control.
#[test]
fn the_examples_sections_are_named_and_its_rows_name_their_controls() {
    let mut harness = support::harness(
        vec2(460.0, 560.0),
        base(),
        form_sections_example::Settings::default(),
        form_sections_example::view,
    );
    harness.state_mut().companion = support::Companion::Alone;
    harness.run_steps(4);
    for (role, name) in [
        (Role::Slider, "Gain"),
        (Role::Switch, "Mute"),
        (Role::RadioGroup, "Sample rate"),
        (Role::ProgressIndicator, "Buffer"),
    ] {
        let control = harness.get_by_role_and_label(role, name).accesskit_node();
        let labels: Vec<_> = control
            .labelled_by()
            .map(|label| (label.role(), label.value()))
            .collect();
        assert_eq!(
            labels,
            [(Role::Label, Some(name.to_owned()))],
            "{name} is named by its row's label"
        );
        let label = control.labelled_by().next().expect("checked above");
        let row = nearest_group(control).expect("the control is in a row");
        assert_eq!(row.label(), None, "{name}'s row has no name");
        assert_eq!(
            nearest_group(label).map(|at| at.id()),
            Some(row.id()),
            "{name} and its label share the row"
        );
    }
    assert_eq!(
        support::outline(harness.root().accesskit_node()),
        "\
Group \"Audio\"
  Label \"Audio\"
  Group
    Label \"Gain\"
    Slider \"Gain\"
  Group
    Label \"Mute\"
    Switch \"Mute\"
  Group
    Label \"Sample rate\"
    RadioGroup \"Sample rate\"
      RadioButton \"Sample rate, 44.1 kHz\"
      RadioButton \"Sample rate, 48 kHz\"
  Group
    Label \"Latency\"
    Label \"5.3 ms\"
Group \"Device\"
  Label \"Device\"
  Group
    Label \"Name\"
    Label \"Built-in Output\"
  Group
    Label \"Buffer\"
    ProgressIndicator \"Buffer\"
  Group
    Label \"A label too long for one line is cut short with an ellipsis\" runs=\"A label too long for one line is cut short with …\"
    Label \"Value\"
Group
  Label \"Version\"
  Label \"0.1.0\"
"
    );
}
