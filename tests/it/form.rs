//! The extras' form section and labelled rows (#370), through the real draw
//! path and AccessKit, in the shadcn preset the rig applies; and the
//! preset's tracks, which are the generated sheets' fills.

use eggshell_ui::contract::Size;
use eggshell_ui::owned::{Enablement, progress, segmented, slider, tabs};
use eggshell_ui::prelude::*;
use eggshell_ui::theme::{BaseColor, Palette, Shadcn, ShadcnStyle, ThemeColor, Tokens};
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
    let tokens = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
    TextStyle::new(tokens.text_role(), tokens.foreground)
}

/// ```html
/// <div class="flex flex-col gap-6 p-4 w-[360px]">
///   <fieldset><legend>Audio</legend>
///     <Card size="sm">
///       <div role="group" aria-label="Gain">Gain <button>Reset</button></div>
///       <Separator />
///       <div role="group" aria-label="Sample rate">Sample rate <span>48 kHz</span></div>
///     </Card>
///     </div>
///   </fieldset>
///   <div role="group" aria-label="Outside">Outside <span>value</span></div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key(
        "Page",
        tw().flex().flex_col().gap(6.0).p(4.0).w_px(360.0),
        |b| {
            b.form_section("audio")
                .title("Audio")
                .divided()
                .children(|b| {
                    b.labeled("gain", "Gain", |b| {
                        b.button("reset", format!("Reset {:.0}", app.gain))
                            .on_click(|app: &mut App| app.gain = 0.0);
                    });
                    b.labeled_text("sample-rate", "Sample rate", "48 kHz");
                });
            b.labeled_text("outside", "Outside", "value");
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
const GAIN: &str = r#"/"Page"/"audio"/"Box"/"gain""#;
const RATE: &str = r#"/"Page"/"audio"/"Box"/"sample-rate""#;
const OUTSIDE: &str = r#"/"Page"/"outside""#;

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

/// A section whose first row is shown only some of the time.
fn conditional_view(b: &mut Builder<'_, '_, bool>, first: &bool) {
    b.div_with_key("Page", tw().flex().flex_col().p(4.0).w_px(360.0), |b| {
        b.form_section("rows").divided().children(|b| {
            if *first {
                b.labeled("first", "First", |b| b.button("go", "Go").add());
            }
            b.labeled("second", "Second", |b| b.button("go", "Go").add());
        });
    });
}

#[test]
fn a_row_keeps_focus_when_a_row_before_it_appears_or_goes() {
    const SECOND: &str = r#"/"Page"/"rows"/"Box"/"second"/"Value"/"go""#;
    let mut harness = support::harness(vec2(420.0, 300.0), base(), true, conditional_view);
    harness.state_mut().companion = support::Companion::Alone;
    harness.run_steps(4);
    harness
        .get_by_role_and_label(Role::Button, "Second")
        .focus();
    harness.run_steps(2);
    assert_eq!(support::focused_path(&harness).as_deref(), Some(SECOND));
    for first in [false, true] {
        harness.state_mut().app = first;
        harness.run_steps(4);
        assert_eq!(
            harness
                .query_by_role_and_label(Role::Button, "First")
                .is_some(),
            first,
            "the first row is shown only when asked for"
        );
        assert_eq!(
            support::focused_path(&harness).as_deref(),
            Some(SECOND),
            "focus stays on the second row with the first row shown: {first}"
        );
    }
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

/// The track fill `style`'s generated sheet gives a slider: `bg-muted`, or
/// Luma's and Rhea's `bg-input/90` and Sera's `bg-input/50`.
fn generated_slider_track(style: ShadcnStyle, tokens: &Tokens) -> Color32 {
    match style.name() {
        "Luma" | "Rhea" => tokens.input.gamma_multiply(0.9),
        "Sera" => tokens.input.gamma_multiply(0.5),
        _ => tokens.muted,
    }
}

/// The tracks are what the generated sheets give, on a section as on the
/// page: tabs.tsx's and progress.tsx's `bg-muted`, and the slider's own.
#[test]
fn every_track_is_the_generated_fill() {
    for theme in [Theme::Light, Theme::Dark] {
        for &shadcn in ShadcnStyle::ALL {
            for base in BaseColor::ALL {
                for color in ThemeColor::ALL {
                    let preset = Shadcn::new(shadcn)
                        .palette(Palette::new().base(base).theme_color(color))
                        .tokens(theme);
                    let look = eggshell_ui::theme::Shadcn::look(&preset);
                    let tokens = &preset;
                    let at = format!("{theme:?} {} {base:?} {color:?}", shadcn.name());
                    let filled = |classes: eggshell_ui::Tw| classes.paint_classes().background;
                    assert_eq!(
                        filled(support::part_at(&look, slider::Part::Track, &[])),
                        Some(generated_slider_track(shadcn, tokens)),
                        "{at}: slider"
                    );
                    assert_eq!(
                        filled(support::part_at(
                            &look,
                            tabs::Part::List,
                            &tabs::Part::list_keys(
                                Size::DEFAULT,
                                segmented::Rows::One,
                                Enablement::Enabled,
                            ),
                        )),
                        Some(tokens.muted),
                        "{at}: segmented"
                    );
                    assert_eq!(
                        filled(support::part_at(&look, progress::Part::Root, &[])),
                        Some(tokens.muted),
                        "{at}: progress"
                    );
                }
            }
        }
    }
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

/// A choice field is shadcn's `w-full` `Field`: it fills a form's line, and
/// in a wrapping row beside a button it takes a line of its own.
#[test]
fn a_choice_field_fills_its_line_in_a_form_and_in_a_row() {
    fn view(b: &mut Builder<'_, '_, App>, _: &App) {
        b.div_with_key(
            "Page",
            tw().flex().flex_col().gap(6.0).p(4.0).w_px(360.0),
            |b| {
                b.div_with_key(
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
    let row = rect_of(&harness, r#"/"Page"/"Row""#);
    assert!(
        inline.top() >= go.bottom(),
        "below the button: {inline:?} {go:?}"
    );
    assert!(
        (inline.width() - row.width()).abs() < 0.5,
        "the row's width: {inline:?} in {row:?}"
    );
    let section = rect_of(&harness, r#"/"Page"/"audio"/"Box""#);
    let formed = field("formed");
    assert!(
        (formed.width() - section.width()).abs() < 0.5,
        "the form's line: {formed:?} in {section:?}"
    );
}

/// A section's frame is shadcn's card at `size="sm"` (card.tsx: `ring-1
/// rounded-xl bg-card`, and `py-(--card-spacing) gap-(--card-spacing)` at
/// `--spacing(4)`), drawn from the look's sheet; a divided section's
/// separator takes the card's gap on each side.
#[test]
fn a_sections_frame_is_shadcns_small_card() {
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
        Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light).card,
        "bg-card"
    );
    let (first, second) = (rect_of(&harness, GAIN), rect_of(&harness, RATE));
    assert_eq!(first.top() - frame.top(), 16.0, "py-4");
    assert_eq!(frame.bottom() - second.bottom(), 16.0, "py-4");
    assert_eq!(
        second.top() - first.bottom(),
        16.0 + 1.0 + 16.0,
        "gap-4, h-px, gap-4"
    );
}

/// A section at the default size is spaced as shadcn's default card.
#[test]
fn a_section_at_the_default_size_is_spaced_as_the_default_card() {
    fn view(b: &mut Builder<'_, '_, App>, _: &App) {
        b.div_with_key("Page", tw().flex().flex_col().p(4.0).w_px(360.0), |b| {
            b.form_section("audio").size(Size::DEFAULT).children(|b| {
                b.labeled_text("gain", "Gain", "0 dB");
                b.labeled_text("sample-rate", "Sample rate", "48 kHz");
            });
        });
    }
    let mut harness = support::harness(vec2(420.0, 300.0), base(), App::default(), view);
    harness.state_mut().companion = support::Companion::Alone;
    harness.run_steps(4);
    let frame = rect_of(&harness, BOX);
    let (first, second) = (rect_of(&harness, GAIN), rect_of(&harness, RATE));
    assert_eq!(first.top() - frame.top(), 24.0, "py-6");
    assert_eq!(
        second.top() - first.bottom(),
        24.0,
        "gap-6, and no separator"
    );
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

/// How an app closes a form section up. The section's spacing is the
/// card's sheet rules, so an app rule on [`CardPart::Root`] (at the app
/// layer, over the size's rule) sets its padding and gap; a negative margin
/// on its separators or rows pulls them over the card's spacing. A negative
/// padding or gap is not clamped: the rows leave the box or overlap.
mod tighter {
    use super::*;
    use eggshell_ui::owned::form::CardPart;
    use eggshell_ui::owned::separator;
    use eggshell_ui::testing::Target;

    fn view(b: &mut Builder<'_, '_, App>, _: &App) {
        b.div_with_key("Page", tw().flex().flex_col().p(4.0).w_px(360.0), |b| {
            b.form_section("audio").divided().children(|b| {
                b.labeled_text("gain", "Gain", "0 dB");
                b.labeled_text("sample-rate", "Sample rate", "48 kHz");
            });
        });
    }

    /// The first row's offset into the box and the space between the rows,
    /// in a look `edit` has changed.
    fn spacing(edit: impl Fn(&mut eggshell_ui::Look)) -> (f32, f32) {
        let mut d = support::driver(vec2(420.0, 300.0), base(), App::default(), view)
            .look(&eggshell_ui::SharedLook::new(support::shadcn_with(edit)))
            .build();
        d.frames(4);
        let frame = d.rect(Target::suffix(BOX));
        let (first, second) = (d.rect(Target::suffix(GAIN)), d.rect(Target::suffix(RATE)));
        (first.top() - frame.top(), second.top() - first.bottom())
    }

    #[test]
    fn the_small_card_spaces_the_rows_and_the_separator_between_them() {
        assert_eq!(spacing(|_| {}), (16.0, 16.0 + 1.0 + 16.0));
    }

    #[test]
    fn an_app_rule_on_the_card_sets_its_padding_and_gap() {
        let tight = spacing(|look| {
            look.sheet
                .as_app()
                .rule(CardPart::Root, |t| t.py(2.0).gap(0.0));
        });
        assert_eq!(tight, (8.0, 1.0), "py-2, and the rows touch the separator");
    }

    #[test]
    fn a_negative_margin_on_the_separators_pulls_the_rows_together() {
        let tight = spacing(|look| {
            look.sheet
                .as_app()
                .rule(separator::Part::Root, |t| t.my(-4.0));
        });
        assert_eq!(
            tight,
            (16.0, 1.0),
            "-my-4 takes back the gap-4 on each side"
        );
    }

    #[test]
    fn a_negative_margin_on_the_rows_pulls_them_into_the_cards_spacing() {
        let tight = spacing(|look| {
            look.sheet
                .as_app()
                .rule(eggshell_ui::owned::form::ItemPart::Root, |t| t.my(-2.0));
        });
        assert_eq!(tight, (16.0 - 8.0, 33.0 - 16.0));
    }
}
