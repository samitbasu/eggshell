//! Drift guards: for the text edit, the size the library computes from
//! content, style and galley equals the size egui allocates when it draws the
//! widget. Each case varies the text, the font size and the style, and a
//! width that makes text wrap.

use eggshell_ui::theme::{Shadcn, ShadcnStyle};
use eggshell_ui::widget::{MultiLine, SingleLine, Stock, TextEdit};
use eggshell_ui::{Look, TextSpec, TextStyle, Weight, Width};
use egui::{
    Color32, Context, FontFamily, Rect, Response, Style, Theme, Ui, UiBuilder, Vec2, pos2, vec2,
};

fn text_style(size: f32) -> TextStyle {
    TextStyle::new(
        TextSpec {
            size,
            line_height: size * 1.25,
            family: FontFamily::Proportional,
            weight: Weight::Normal,
        },
        Color32::WHITE,
    )
}

/// A change to egui's default style that widget sizes depend on.
struct Tweak {
    name: &'static str,
    apply: fn(&mut Style),
    preset: Option<(Theme, ShadcnStyle)>,
}

const TWEAKS: [Tweak; 22] = [
    Tweak {
        name: "shadcn vega light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Vega)),
    },
    Tweak {
        name: "shadcn vega dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Vega)),
    },
    Tweak {
        name: "shadcn nova light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Nova)),
    },
    Tweak {
        name: "shadcn nova dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Nova)),
    },
    Tweak {
        name: "shadcn lyra light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Lyra)),
    },
    Tweak {
        name: "shadcn lyra dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Lyra)),
    },
    Tweak {
        name: "shadcn maia light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Maia)),
    },
    Tweak {
        name: "shadcn maia dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Maia)),
    },
    Tweak {
        name: "shadcn mira light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Mira)),
    },
    Tweak {
        name: "shadcn mira dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Mira)),
    },
    Tweak {
        name: "shadcn luma light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Luma)),
    },
    Tweak {
        name: "shadcn luma dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Luma)),
    },
    Tweak {
        name: "shadcn sera light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Sera)),
    },
    Tweak {
        name: "shadcn sera dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Sera)),
    },
    Tweak {
        name: "shadcn rhea light",
        apply: |_| {},
        preset: Some((Theme::Light, ShadcnStyle::Rhea)),
    },
    Tweak {
        name: "shadcn rhea dark",
        apply: |_| {},
        preset: Some((Theme::Dark, ShadcnStyle::Rhea)),
    },
    Tweak {
        name: "default",
        apply: |_| {},
        preset: None,
    },
    Tweak {
        name: "roomy buttons",
        apply: |style| {
            style.spacing.button_padding = vec2(11.0, 5.0);
            style.spacing.interact_size = vec2(52.0, 31.0);
        },
        preset: None,
    },
    Tweak {
        name: "big icons",
        apply: |style| {
            style.spacing.icon_width = 19.0;
            style.spacing.icon_spacing = 7.0;
        },
        preset: None,
    },
    Tweak {
        name: "frameless buttons",
        apply: |style| style.visuals.button_frame = false,
        preset: None,
    },
    Tweak {
        name: "loose lines",
        apply: |style| style.spacing.extra_text_line_spacing = 3.0,
        preset: None,
    },
    Tweak {
        name: "wide controls",
        apply: |style| {
            style.spacing.slider_width = 170.0;
            style.spacing.combo_width = 140.0;
            style.spacing.text_edit_width = 210.0;
            style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(2.0, Color32::GRAY);
            style.visuals.widgets.inactive.expansion = 2.0;
        },
        preset: None,
    },
];

const SIZES: [f32; 3] = [11.0, 14.0, 21.0];
const WIDTHS: [Option<f32>; 3] = [None, Some(150.0), Some(70.0)];

/// What egui allocates for `add`, drawn in a `Ui` `width` wide with the
/// node's font override, as the draw phase sets up its own.
fn drawn(
    Tweaked { ctx, look }: &Tweaked,
    text: &TextStyle,
    width: Option<f32>,
    mut add: impl FnMut(&mut Ui) -> Response,
) -> Vec2 {
    let mut size = Vec2::ZERO;
    for _ in 0..2 {
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.style_mut().override_font_id = Some(text.spec.font_id(ui.ctx()));
            let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(width.unwrap_or(5000.0), 5000.0));
            ui.scope_builder(UiBuilder::new().max_rect(room), |ui| {
                look.map_input(
                    ui.style_mut(),
                    eggshell_ui::contract::Size::DEFAULT,
                    eggshell_ui::WindowFocus::Focused,
                );
                size = add(ui).rect.size();
            });
        });
        output.drop_without_applying_deltas();
    }
    size
}

/// A context with a tweak applied and its fonts loaded, which sizes mean
/// nothing without, and the look its widgets are estimated and drawn in.
struct Tweaked {
    ctx: Context,
    look: std::sync::Arc<eggshell_ui::Look>,
}

/// The tweak's context and look: the preset's, else Vega's light one. A field is drawn with the look's input section mapped onto
/// its `Ui`, as the library draws its text edits.
fn context(tweak: &Tweak) -> Tweaked {
    let ctx = Context::default();
    let preset = tweak.preset.map(|(theme, shadcn)| {
        ctx.set_theme(theme);
        let look = Shadcn::new(shadcn).build(theme);
        ctx.style_mut_of(theme, |egui| look.egui_style(theme, egui));
        for font in &look.fonts {
            ctx.add_font(font.clone());
        }
        look
    });
    ctx.global_style_mut(tweak.apply);
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .drop_without_applying_deltas();
    let look = preset.unwrap_or_else(|| Shadcn::new(ShadcnStyle::Vega).build(egui::Theme::Light));
    Tweaked {
        ctx,
        look: std::sync::Arc::new(look),
    }
}

fn estimate(
    Tweaked { ctx, look }: &Tweaked,
    text: &TextStyle,
    width: Option<f32>,
    widget: &impl Stock,
) -> Vec2 {
    widget.size(ctx, text, look, width.map(Width::new))
}

type Add = Box<dyn Fn(&mut Ui, Option<f32>) -> Response>;

/// One case: the library's widget and the egui widget drawn for it.
struct Case<W> {
    widget: W,
    add: Add,
}

/// Asserts the estimate equals the drawn size over every tweak, font size and
/// width. Returns whether some case grew taller than at its natural width,
/// so callers can assert that wrapping was exercised.
fn agrees<W: Stock>(cases: impl Fn(&str) -> Case<W>, labels: &[&str]) -> bool {
    let mut wrapped = false;
    for tweak in &TWEAKS {
        let tweaked = context(tweak);
        for size in SIZES {
            let text = text_style(size);
            for width in WIDTHS {
                for label in labels {
                    let case = cases(label);
                    let expected = drawn(&tweaked, &text, width, |ui| (case.add)(ui, width));
                    let got = estimate(&tweaked, &text, width, &case.widget);
                    assert_eq!(
                        got, expected,
                        "tweak {:?}, font {size}, width {width:?}, label {label:?}",
                        tweak.name
                    );
                    let natural = estimate(&tweaked, &text, None, &case.widget);
                    wrapped |= got.y > natural.y;
                }
            }
        }
    }
    wrapped
}

const TEXTS: [&str; 5] = [
    "",
    "short",
    "two\nlines",
    "a paragraph of text long enough to wrap in a narrow field and more besides",
    "supercalifragilisticexpialidocious-and-unbreakable",
];

/// How many lines a case's field shows.
#[derive(Clone, Copy)]
enum Lines {
    Single,
    Multi { min: usize },
}

/// A text edit in either of its states.
#[derive(Clone)]
enum Edit {
    Single(TextEdit<SingleLine>),
    Multi(TextEdit<MultiLine>),
}

impl Edit {
    fn new(text: &str, lines: Lines) -> Self {
        match lines {
            Lines::Single => Self::Single(TextEdit::singleline(text)),
            Lines::Multi { min } => Self::Multi(TextEdit::multiline(text, min)),
        }
    }

    fn placeholder(self, placeholder: &str) -> Self {
        match self {
            Self::Single(edit) => Self::Single(edit.placeholder(placeholder)),
            Self::Multi(edit) => Self::Multi(edit.placeholder(placeholder)),
        }
    }

    fn bare(self) -> Self {
        match self {
            Self::Single(edit) => Self::Single(edit.bare()),
            Self::Multi(edit) => Self::Multi(edit.bare()),
        }
    }
}

impl Stock for Edit {
    fn size(
        &self,
        ctx: &Context,
        text: &TextStyle,
        look: &std::sync::Arc<Look>,
        width: Option<Width>,
    ) -> Vec2 {
        match self {
            Self::Single(edit) => edit.size(ctx, text, look, width),
            Self::Multi(edit) => edit.size(ctx, text, look, width),
        }
    }
}

fn text_edit_case(text: &str, hint: Option<&'static str>, lines: Lines) -> Case<Edit> {
    let widget = Edit::new(text, lines);
    let widget = match hint {
        Some(hint) => widget.placeholder(hint),
        None => widget,
    };
    let text = text.to_owned();
    Case {
        widget,
        add: Box::new(move |ui, width| {
            let mut buffer = text.clone();
            let mut edit = match lines {
                Lines::Single => egui::TextEdit::singleline(&mut buffer),
                Lines::Multi { min } => egui::TextEdit::multiline(&mut buffer).desired_rows(min),
            };
            if let Some(width) = width {
                edit = edit.desired_width(width);
            }
            if let Some(hint) = hint {
                edit = edit.hint_text(hint);
            }
            ui.add(edit)
        }),
    }
}

#[test]
fn single_line_text_edit() {
    for hint in [
        None,
        Some("Type here"),
        Some("a hint far too long to fit a narrow field"),
    ] {
        agrees(|text| text_edit_case(text, hint, Lines::Single), &TEXTS);
    }
}

#[test]
fn a_masked_one_line_field_is_the_size_of_a_shown_one() {
    agrees(
        |text| Case {
            widget: TextEdit::singleline(text).masked(),
            add: Box::new({
                let text = text.to_owned();
                move |ui, width| {
                    let mut buffer = text.clone();
                    let mut edit = egui::TextEdit::singleline(&mut buffer).password(true);
                    if let Some(width) = width {
                        edit = edit.desired_width(width);
                    }
                    ui.add(edit)
                }
            }),
        },
        &TEXTS,
    );
}

fn bare_case(text: &str, lines: Lines) -> Case<Edit> {
    let widget = Edit::new(text, lines);
    let text = text.to_owned();
    Case {
        widget: widget.placeholder("Reply").bare(),
        add: Box::new(move |ui, width| {
            ui.spacing_mut().interact_size.y = 0.0;
            let role_line = ui.style().override_font_id.as_ref().map_or(0.0, |f| f.size) * 1.25;
            let mut buffer = text.clone();
            let mut edit = match lines {
                Lines::Single => {
                    egui::TextEdit::singleline(&mut buffer).min_size(vec2(0.0, role_line))
                }
                Lines::Multi { min } => egui::TextEdit::multiline(&mut buffer).desired_rows(min),
            };
            if let Some(width) = width {
                edit = edit.desired_width(width);
            }
            ui.add(edit.hint_text("Reply").frame(egui::Frame::NONE))
        }),
    }
}

#[test]
fn bare_text_edits_have_no_margin() {
    let mut wrapped = false;
    for lines in [
        Lines::Single,
        Lines::Multi { min: 1 },
        Lines::Multi { min: 3 },
    ] {
        wrapped |= agrees(|text| bare_case(text, lines), &TEXTS);
    }
    assert!(wrapped, "precondition: long text wraps in a narrow width");
    let tweaked = context(&TWEAKS[0]);
    let text = text_style(14.0);
    let framed = estimate(&tweaked, &text, Some(200.0), &TextEdit::multiline("x", 3));
    let bare = estimate(
        &tweaked,
        &text,
        Some(200.0),
        &TextEdit::multiline("x", 3).bare(),
    );
    assert!(bare.y < framed.y, "the margin is gone: {bare:?} {framed:?}");
}

#[test]
fn multi_line_text_edit() {
    let mut wrapped = false;
    for lines in [Lines::Multi { min: 1 }, Lines::Multi { min: 3 }] {
        for hint in [
            None,
            Some("Type here"),
            Some("a hint far too long to fit a narrow field"),
        ] {
            wrapped |= agrees(|text| text_edit_case(text, hint, lines), &TEXTS);
        }
    }
    assert!(wrapped, "precondition: long text wraps in a narrow width");
}

#[test]
fn a_row_cap_stops_a_multi_line_field_growing() {
    let tweak = &TWEAKS[0];
    let tweaked = context(tweak);
    let text = text_style(14.0);
    let long = "line\n".repeat(12);
    let free = estimate(&tweaked, &text, Some(200.0), &TextEdit::multiline(&long, 2));
    let capped = estimate(
        &tweaked,
        &text,
        Some(200.0),
        &TextEdit::multiline(&long, 2).max_rows(4),
    );
    let short = estimate(
        &tweaked,
        &text,
        Some(200.0),
        &TextEdit::multiline("", 2).max_rows(4),
    );
    assert!(
        free.y > capped.y,
        "precondition: the text is taller than the cap"
    );
    assert!(
        capped.y > short.y,
        "four rows are taller than the two-row minimum"
    );
    assert_eq!(capped.x, free.x);
    let one_more = estimate(
        &tweaked,
        &text,
        Some(200.0),
        &TextEdit::multiline(&long, 2).max_rows(5),
    );
    assert!(one_more.y > capped.y);
}

/// The estimates are for a resting widget. egui folds a hovered or pressed
/// widget's stroke and expansion into its margin, so the size must not move.
#[test]
fn hover_press_and_focus_do_not_change_the_size() {
    #[derive(Default)]
    struct Sizes {
        button: Vec2,
        edit: Vec2,
        text: String,
    }
    let mut harness = egui_kittest::Harness::builder()
        .with_size(vec2(400.0, 200.0))
        .build_ui_state(
            |ui, sizes: &mut Sizes| {
                sizes.button = ui.add(egui::Button::new("Press me")).rect.size();
                sizes.edit = ui
                    .add(egui::TextEdit::singleline(&mut sizes.text).hint_text("name"))
                    .rect
                    .size();
            },
            Sizes::default(),
        );
    harness.run();
    let resting = (harness.state().button, harness.state().edit);
    assert!(resting.0.x > 0.0 && resting.1.x > 0.0, "precondition");

    let button_at = pos2(30.0, 15.0);
    harness.hover_at(button_at);
    harness.run_steps(3);
    assert_eq!(harness.state().button, resting.0, "hovered");
    harness.drag_at(button_at);
    harness.run_steps(2);
    assert_eq!(harness.state().button, resting.0, "pressed");
    harness.drop_at(button_at);

    let edit_at = pos2(100.0, 45.0);
    harness.hover_at(edit_at);
    harness.run_steps(2);
    harness.drag_at(edit_at);
    harness.step();
    harness.drop_at(edit_at);
    harness.run_steps(3);
    assert!(
        harness.ctx.memory(|memory| memory.focused().is_some()),
        "precondition: the click focused the text edit"
    );
    assert_eq!(harness.state().edit, resting.1, "focused");
}
