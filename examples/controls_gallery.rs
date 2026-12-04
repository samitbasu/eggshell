//! The text edits in their own leaves, with the size the library computed for
//! each outlined against the size egui gave it, and the owned controls below.
//!
//! A visual cross-check of the size computation in `eggshell_ui::widget`: each
//! cell outlines the leaf's rect (what layout reserved) in blue and the rect
//! egui returned when the widget was drawn into it in orange. They agree to
//! within a point, the slack of snapping a rect's edges to physical pixels one
//! at a time; beyond that the cell is outlined in red and says by how much.
//! Drag a cell's handle or use the slider to change the width the fields are
//! given, and vary the text size, `button_padding`, `interact_size` and the
//! hint text, which is how the computation drifts when it is wrong.
//!
//! The buttons, choices and values sections show every control built from
//! eggshell nodes, which have no size computation to check, and the labels
//! section the alerts, badges, chips, spinners and skeletons of `eggshell-ui-extras`.

use eggshell_examples::common;

use eggshell_ui::prelude::*;
use std::collections::BTreeMap;

use common::glyphs::{self, Glyph};
use eggshell_ui::contract::{Colors, Paint, States, Style, Variant};
use eggshell_ui::owned;
use eggshell_ui::owned::text_field::{self, Field};
use eggshell_ui::theme::{BaseColor, Palette, ThemeColor, size, variant};
use eggshell_ui::widget::{Lines, TextEdit};
use eggshell_ui::{Builder, Icon, Progress, Scope, TextStyle, Tw, icons, tw};
use egui::{Color32, Context, Rect, Response, Stroke, StrokeKind, Ui, UiBuilder, vec2};

type B<'b, 'f> = Builder<'b, 'f, State>;
type S<'b, 'f> = Scope<'b, 'f, State>;

const COMPUTED: Color32 = Color32::from_rgb(0x2a, 0x6f, 0xdb);
const DRAWN: Color32 = Color32::from_rgb(0xe0, 0x8a, 0x00);
const FLAG: Color32 = Color32::from_rgb(0xd0, 0x20, 0x20);

/// How far the rect egui allocated may be from the leaf's, in points, before
/// a cell is flagged. Drawing snaps each edge of a layout rect to a physical
/// pixel: an edge moves by half a pixel, and so the rect's size by up to a
/// whole one, which egui's unsnapped widget does not follow.
pub const TOLERANCE: f32 = 1.0;

/// A cell's width, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellWidth(f32);

impl CellWidth {
    const MIN: f32 = 80.0;
    const MAX: f32 = 320.0;

    /// `points` within the range the controls offer; NaN gives the minimum.
    pub fn new(points: f32) -> Self {
        Self(points.clamp(Self::MIN, Self::MAX))
    }
}

impl State {
    /// The width a leaf in a stage is offered: the cell's less the stage's
    /// padding and border.
    fn offered_width(&self) -> f32 {
        f32::from(self.cell_width) - 2.0 * STAGE_INSET
    }
}

/// A stage's padding (`p-1`, 4 points) and border (1 point).
const STAGE_INSET: f32 = 5.0;

/// The sidebar's width, `w-64`.
const PANEL_WIDTH: f32 = 256.0;

/// The rows' name column, `w-34`: wide enough for "destructive, disabled".
pub const NAME_COLUMN: f32 = 34.0;

impl From<CellWidth> for f32 {
    fn from(width: CellWidth) -> f32 {
        width.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextSize {
    Small,
    Body,
    Large,
}

impl TextSize {
    pub const ALL: [(Self, &'static str); 3] =
        [(Self::Small, "12"), (Self::Body, "14"), (Self::Large, "22")];

    fn points(self) -> f32 {
        match self {
            Self::Small => 12.0,
            Self::Body => 14.0,
            Self::Large => 22.0,
        }
    }
}

/// `Spacing::button_padding`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Padding {
    Tight,
    Standard,
    Roomy,
}

impl Padding {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Tight, "0, 0"),
        (Self::Standard, "16, 8"),
        (Self::Roomy, "12, 6"),
    ];

    fn size(self) -> egui::Vec2 {
        match self {
            Self::Tight => vec2(0.0, 0.0),
            Self::Standard => vec2(16.0, 8.0),
            Self::Roomy => vec2(12.0, 6.0),
        }
    }
}

/// `Spacing::interact_size`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interact {
    Small,
    Standard,
    Tall,
}

impl Interact {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Small, "24, 14"),
        (Self::Standard, "40, 36"),
        (Self::Tall, "64, 48"),
    ];

    fn size(self) -> egui::Vec2 {
        match self {
            Self::Small => vec2(24.0, 14.0),
            Self::Standard => vec2(40.0, 36.0),
            Self::Tall => vec2(64.0, 48.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Label {
    Short,
    Long,
    Wrapping,
}

impl Label {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Short, "short"),
        (Self::Long, "long"),
        (Self::Wrapping, "wrapping"),
    ];

    fn text(self) -> &'static str {
        match self {
            Self::Short => "OK",
            Self::Long => "A label of moderate length",
            Self::Wrapping => {
                "A label long enough that it has to wrap onto several lines in a narrow cell"
            }
        }
    }
}

/// The text inputs the gallery checks, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Control {
    Edit,
    EditMulti,
    Field,
    FieldMulti,
}

impl Control {
    pub const ALL: [Self; 4] = [Self::Edit, Self::EditMulti, Self::Field, Self::FieldMulti];

    fn name(self) -> &'static str {
        match self {
            Self::Edit => "widget::TextEdit",
            Self::EditMulti => "widget::TextEdit, multi-line",
            Self::Field => "prim::text_field",
            Self::FieldMulti => "prim::text_field, multi-line",
        }
    }
}

/// What a cell's leaf reserved and what egui's widget took.
#[derive(Clone, Copy, Debug)]
pub struct Report {
    pub computed: Rect,
    pub drawn: Rect,
}

impl Report {
    /// How far the rects' edges are apart, if that is more than
    /// [`TOLERANCE`].
    pub fn mismatch(&self) -> Option<egui::Vec2> {
        let off = |a: Rect, b: Rect| {
            let min = (a.min - b.min).abs();
            let max = (a.max - b.max).abs();
            vec2(min.x.max(max.x), min.y.max(max.y))
        };
        let off = off(self.computed, self.drawn);
        (off.x > TOLERANCE || off.y > TOLERANCE).then_some(off)
    }
}

pub struct State {
    pub cell_width: CellWidth,
    pub text_size: TextSize,
    pub padding: Padding,
    pub interact: Interact,
    pub label: Label,
    /// The last frame's report for each cell.
    pub reports: BTreeMap<Control, Report>,
    pub section: Section,
    pub single: String,
    pub multi: String,
    pub field_single: String,
    pub field_multi: String,
    pub on: bool,
    pub unit: Unit,
    /// What the owned section's checkbox, toggle, radio group and switch hold.
    pub owned_checked: bool,
    pub owned_toggled: bool,
    pub owned_radio: Unit,
    /// How often an owned button was clicked.
    pub owned_clicks: u32,
    /// What the owned slider, select and number field hold.
    pub owned_slider: f64,
    pub owned_select: usize,
    pub owned_number_field: f64,
    /// The tags the labels section's removable chips show.
    pub owned_tags: Vec<&'static str>,
    /// The preset's base colour and theme colour, applied to the whole page.
    pub base: BaseColor,
    pub theme_color: ThemeColor,
}

/// The size of the window the example opens with.
pub const WINDOW: egui::Vec2 = egui::vec2(1280.0, 800.0);

/// What the gallery's main area shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    /// Each text input in a cell outlined with its computed and drawn rects.
    Cells,
    /// The owned buttons: every variant enabled and disabled, and the toggle.
    Buttons,
    /// The owned checkbox, radio group, switch and segmented control.
    Choices,
    /// The owned slider, select and number field.
    Values,
    /// The extras' badges, chips, alerts, spinners and skeletons.
    Labels,
}

impl Section {
    const ALL: [(Self, &'static str); 5] = [
        (Self::Cells, "text"),
        (Self::Buttons, "button"),
        (Self::Choices, "choice"),
        (Self::Values, "value"),
        (Self::Labels, "label"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Metric,
    Imperial,
}

impl Default for State {
    fn default() -> Self {
        Self {
            cell_width: CellWidth::new(200.0),
            text_size: TextSize::Body,
            padding: Padding::Standard,
            interact: Interact::Standard,
            label: Label::Long,
            reports: BTreeMap::new(),
            single: "Some text".into(),
            multi: "Several lines of text that wrap\nonto more than one row".into(),
            field_single: String::new(),
            field_multi: "Grows with its content, up to a cap".into(),
            on: true,
            unit: Unit::Metric,
            section: Section::Cells,
            owned_checked: true,
            owned_toggled: true,
            owned_radio: Unit::Metric,
            owned_clicks: 0,
            owned_slider: 40.0,
            owned_select: 0,
            owned_number_field: 3.0,
            owned_tags: TAGS.to_vec(),
            base: BaseColor::Neutral,
            theme_color: common::ACCENT,
        }
    }
}

/// Colours the preset with the chosen base and theme colours, then sets the
/// egui style the widgets are sized and drawn with.
pub fn prepare(ctx: &Context, state: &State) {
    common::use_palette(
        ctx,
        Palette::new().base(state.base).theme(state.theme_color),
    );
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = state.padding.size();
        style.spacing.interact_size = state.interact.size();
    });
}

/// A toggle variant the preset does not define: solid when on, as a selected
/// tool in a toolbar is. It is added to the style of the one row that uses it.
const ARMED: Variant = Variant("armed");

/// `style` with the armed toggle variant, in the colours of `tokens`.
fn add_armed_variant(style: &mut Style, tokens: &eggshell_ui::theme::Tokens) {
    let off = *style.toggle.off.get(Variant::DEFAULT);
    let on = Paint::new(States::still(
        Colors {
            fill: tokens.primary,
            border: Color32::TRANSPARENT,
            text: tokens.primary_foreground,
        },
        tokens.background,
    ));
    style.toggle.off.insert(ARMED, off);
    style.toggle.on.insert(ARMED, on);
}

/// The base text of the gallery's cells.
fn cell_text(state: &State) -> Tw {
    tw().role(common::sized(state.text_size.points()))
}

/// Whether a widget may be larger than its leaf.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Overflow {
    /// It may not: its rect is what egui allocated.
    Never,
    /// It scrolls inside the leaf, so egui allocates the whole content and
    /// the part inside the leaf is what is compared.
    Scrolls,
}

/// Draws the control with `show`, then asks egui what `probe` allocates when
/// the same widget is added to a `Ui` as it would be on its own, as wide as
/// the width the leaf was offered. `show` places the widget in the leaf,
/// which fills it whatever the widget's size is, so only the probe can say
/// how large egui makes it. The probe is invisible and keeps its ids to
/// itself. It is given the width offered, for the widgets that take one.
fn observed(
    state: &mut State,
    ui: &mut Ui,
    control: Control,
    overflow: Overflow,
    show: impl FnOnce(&mut State, &mut Ui),
    probe: impl FnOnce(&mut Ui, f32, &Style) -> Rect,
) {
    let computed = ui.max_rect();
    let style = eggshell_ui::NodeUi::node_style(ui);
    show(state, ui);
    let offered = state.offered_width();
    let room = Rect::from_min_size(computed.min, vec2(offered, computed.height()));
    let natural = ui
        .scope_builder(
            UiBuilder::new().id_salt("probe").max_rect(room).invisible(),
            |ui| probe(ui, offered, &style),
        )
        .inner;
    let drawn = match overflow {
        Overflow::Never => natural,
        Overflow::Scrolls => natural.intersect(computed),
    };
    let report = Report { computed, drawn };
    let painter = ui.ctx().layer_painter(ui.layer_id());
    painter.rect_stroke(
        computed.expand(1.0),
        0.0,
        Stroke::new(1.0, COMPUTED),
        StrokeKind::Outside,
    );
    painter.rect_stroke(drawn, 0.0, Stroke::new(1.0, DRAWN), StrokeKind::Inside);
    if report.mismatch().is_some() {
        painter.rect_stroke(
            computed.union(drawn).expand(3.0),
            2.0,
            Stroke::new(2.0, FLAG),
            StrokeKind::Outside,
        );
    }
    state.reports.insert(control, report);
}

/// The leaf of `control`, built from the state's content.
fn leaf(b: &mut B<'_, '_>, state: &State, control: Control) {
    use Overflow::{Never, Scrolls};
    let label = state.label.text();
    let fill = tw().w_full();
    match control {
        Control::Edit => {
            let text = state.single.clone();
            let field = TextEdit::singleline(&text).hint(label).named(label);
            b.widget(control, fill, field, move |s, ui, w| {
                observed(
                    s,
                    ui,
                    control,
                    Never,
                    |s, ui| {
                        w.show(ui, &mut s.single);
                    },
                    |ui, width, style| {
                        natural_edit(ui, style, &text, Lines::Single, width, Some(label)).rect
                    },
                );
            });
        }
        Control::EditMulti => {
            let text = state.multi.clone();
            let field = TextEdit::multiline(&text, 2).hint(label).named(label);
            b.widget(control, fill, field, move |s, ui, w| {
                observed(
                    s,
                    ui,
                    control,
                    Never,
                    |s, ui| {
                        w.show(ui, &mut s.multi);
                    },
                    |ui, width, style| {
                        natural_edit(ui, style, &text, MULTI, width, Some(label)).rect
                    },
                );
            });
        }
        Control::Field => {
            let text = state.field_single.clone();
            let field = Field::singleline(&text).hint(label);
            let measured = field.clone();
            b.custom(control, fill)
                .measure(move |m| text_field::measure(m, &measured))
                .ui(move |s, ui| {
                    observed(
                        s,
                        ui,
                        control,
                        Never,
                        |s, ui| {
                            text_field::show(ui, &mut s.field_single, &field);
                        },
                        |ui, width, style| {
                            natural_edit(ui, style, &text, Lines::Single, width, Some(label)).rect
                        },
                    );
                });
        }
        Control::FieldMulti => {
            let text = state.field_multi.clone();
            let field = Field::multiline(&text, 1).max_rows(FIELD_ROWS).named(label);
            let measured = field.clone();
            b.custom(control, fill)
                .measure(move |m| text_field::measure(m, &measured))
                .ui(move |s, ui| {
                    observed(
                        s,
                        ui,
                        control,
                        Scrolls,
                        |s, ui| {
                            text_field::show(ui, &mut s.field_multi, &field);
                        },
                        |ui, width, style| {
                            natural_edit(ui, style, &text, ONE_ROW, width, None).rect
                        },
                    );
                });
        }
    }
}

const MULTI: Lines = Lines::Multi { min: 2, max: None };
const ONE_ROW: Lines = Lines::Multi { min: 1, max: None };

/// A text edit as egui sizes it on its own, `width` wide, with `style`'s
/// input section mapped onto its `Ui` as the library maps it.
fn natural_edit(
    ui: &mut Ui,
    style: &Style,
    text: &str,
    lines: Lines,
    width: f32,
    hint: Option<&str>,
) -> Response {
    let mut buffer = text.to_owned();
    let mut edit = match lines {
        Lines::Single => egui::TextEdit::singleline(&mut buffer),
        Lines::Multi { min, .. } => egui::TextEdit::multiline(&mut buffer).desired_rows(min),
    }
    .desired_width(width);
    if let Some(hint) = hint {
        edit = edit.hint_text(hint);
    }
    ui.scope(|ui| {
        style.map_input(ui.style_mut(), eggshell_ui::contract::Size::DEFAULT);
        ui.add(edit)
    })
    .inner
}

/// Rows after which the multi-line field scrolls.
const FIELD_ROWS: usize = 4;

/// What a cell's caption says about its report.
fn status(state: &State, control: Control, muted: Color32) -> (String, Color32) {
    match state.reports.get(&control) {
        None => (String::new(), muted),
        Some(report) => match report.mismatch() {
            None => ("ok".to_owned(), muted),
            Some(off) => (format!("MISMATCH {:.1} x {:.1}", off.x, off.y), FLAG),
        },
    }
}

/// A thin handle at a stage's right edge that drags the cell width.
///
/// ```html
/// <div class="w-2 rounded cursor-col-resize bg-border hover:bg-ring"></div>
/// ```
fn handle(b: &mut B<'_, '_>, control: Control) {
    let t = common::tokens(b.ctx());
    b.div_id(
        ("handle", control),
        tw().w_px(8.0)
            .rounded()
            .bg(t.border)
            .hover(|p| p.bg(t.ring))
            .sense_drag()
            .focusable_none(),
        |_| {},
    )
    .on_response(|state: &mut State, response| {
        if response.hovered() || response.dragged() {
            response
                .ctx
                .set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if response.dragged() {
            let dx = response.drag_delta().x;
            state.cell_width = CellWidth::new(f32::from(state.cell_width) + dx);
        }
    });
}

/// One control: its name and status, then a stage of the cell width with the
/// control's leaf in it and a handle beside it.
///
/// ```html
/// <div class="flex flex-col gap-1 p-2 border border-border rounded-xl bg-card">
///   <div class="flex justify-between gap-2"><span>widget::Button</span><span class="text-muted-foreground">ok</span></div>
///   <div class="flex gap-1">
///     <div class="flex flex-col items-start w-[200px] p-1 bg-muted border border-border">…leaf…</div>
///     <div class="w-2 rounded bg-border"></div>
///   </div>
/// </div>
/// ```
fn cell(b: &mut B<'_, '_>, state: &State, control: Control) {
    let t = common::tokens(b.ctx());
    let (status, colour) = status(state, control, t.muted_foreground);
    b.div(
        tw().flex()
            .flex_col()
            .gap(1.0)
            .p(2.0)
            .border(1.0)
            .border_color(t.border)
            .rounded_px(t.radius.lg())
            .bg(t.card)
            .text(t.card_foreground),
        |b| {
            b.div(tw().flex().justify_between().gap(2.0), |b| {
                b.text(tw(), control.name());
                b.text(tw().text(colour), status);
            });
            b.div(tw().flex().gap(1.0), |b| {
                b.div(
                    cell_text(state)
                        .flex()
                        .flex_col()
                        .items_start()
                        .w_px(f32::from(state.cell_width))
                        .p(1.0)
                        .bg(t.muted)
                        .border(1.0)
                        .border_color(t.border),
                    |b| leaf(b, state, control),
                );
                handle(b, control);
            });
        },
    );
}

/// The controls that vary what the cells are given.
///
/// ```html
/// <aside class="flex flex-col gap-3 p-3 w-64">
///   the base, theme and section selects, then for the cells section a range input,
///   four rows of choices and the legend
/// </aside>
/// ```
fn controls(b: &mut B<'_, '_>, state: &State) {
    palette_controls(b, state);
    common::captioned(b, "Section", |b| {
        b.select("section", state.section, Section::ALL)
            .named("Section")
            .classes(tw().w_full())
            .on_change(|s: &mut State, section| s.section = section);
    });
    if state.section == Section::Cells {
        cell_controls(b, state);
    }
}

/// The base colour and theme colour of the whole page. The base colour's own
/// theme is listed under the base colour's name, as shadcn lists it.
fn palette_controls(b: &mut B<'_, '_>, state: &State) {
    common::captioned(b, "Base", |b| {
        b.select("base", state.base, BaseColor::ALL.map(|c| (c, c.name())))
            .named("Base")
            .classes(tw().w_full())
            .on_change(|s: &mut State, base| s.base = base);
    });
    let base = state.base;
    let theme_name = |colour| match colour {
        ThemeColor::Base => base.name(),
        other => other.name(),
    };
    common::captioned(b, "Theme", |b| {
        b.select(
            "theme",
            state.theme_color,
            ThemeColor::ALL.map(|c| (c, theme_name(c))),
        )
        .named("Theme")
        .classes(tw().w_full())
        .on_change(|s: &mut State, colour| s.theme_color = colour);
    });
}

/// The controls that only vary the cells section, and its legend.
fn cell_controls(b: &mut B<'_, '_>, state: &State) {
    common::slider_row(
        b,
        "width",
        "Cell width (points)",
        f32::from(state.cell_width),
        CellWidth::MIN..=CellWidth::MAX,
        |s| &mut s.cell_width.0,
    );
    common::captioned(b, "Text size", |b| {
        common::choice(b, "text_size", state.text_size, &TextSize::ALL, |s| {
            &mut s.text_size
        });
    });
    common::captioned(b, "button_padding", |b| {
        common::choice(b, "padding", state.padding, &Padding::ALL, |s| {
            &mut s.padding
        });
    });
    common::captioned(b, "interact_size", |b| {
        common::choice(b, "interact", state.interact, &Interact::ALL, |s| {
            &mut s.interact
        });
    });
    common::captioned(b, "Label", |b| {
        common::choice(b, "label", state.label, &Label::ALL, |s| &mut s.label);
    });
    legend(b);
}

/// ```html
/// <div class="flex flex-col gap-1 text-muted-foreground">
///   <span><span class="text-[#2a6fdb]">blue</span>: the rect the library computed</span>
///   <span><span class="text-[#e08a00]">orange</span>: the rect egui returned</span>
///   <span><span class="text-[#d02020]">red</span>: they differ by more than 1 point</span>
/// </div>
/// ```
fn legend(b: &mut B<'_, '_>) {
    let muted = common::tokens(b.ctx()).muted_foreground;
    b.div(tw().flex().flex_col().gap(1.0), |b| {
        for (colour, name, meaning) in [
            (COMPUTED, "Blue", "the rect the library computed"),
            (DRAWN, "Orange", "the rect egui returned"),
            (FLAG, "Red", "they differ by more than a point"),
        ] {
            b.div(tw().flex().items_start().gap(2.0), |b| {
                b.rule(tw().w_px(10.0).h_px(10.0).mt(1.5).bg(colour));
                b.text(tw().text(muted), format!("{name}: {meaning}"));
            });
        }
    });
}

/// ```html
/// <div class="flex size-full">
///   <aside>…controls…</aside>
///   <div class="flex flex-wrap content-start gap-3 p-3 grow">…one cell per control…</div>
/// </div>
/// ```
pub fn view(b: &mut B<'_, '_>, state: &State) {
    common::with_panel(
        b,
        PANEL_WIDTH,
        |b| controls(b, state),
        |b| match state.section {
            Section::Cells => b.div(
                tw().flex()
                    .flex_wrap()
                    .content_start()
                    .items_start()
                    .gap(3.0)
                    .p(3.0),
                |b| {
                    for control in Control::ALL {
                        cell(b, state, control);
                    }
                },
            ),
            Section::Buttons => b.scope(Section::Buttons, |s| buttons_section(s, state)),
            Section::Choices => b.scope(Section::Choices, |s| choices_section(s, state)),
            Section::Values => b.scope(Section::Values, |s| values_section(s, state)),
            Section::Labels => b.scope(Section::Labels, |s| labels_section(s, state)),
        },
    );
}

const VARIANTS: [(&str, eggshell_ui::contract::Variant); 5] = [
    ("primary", variant::PRIMARY),
    ("secondary", variant::SECONDARY),
    ("destructive", variant::DESTRUCTIVE),
    ("outline", variant::OUTLINE),
    ("ghost", variant::GHOST),
];

const ENABLEMENTS: [owned::Enablement; 2] =
    [owned::Enablement::Enabled, owned::Enablement::Disabled];

/// `name`, with ", disabled" when `enablement` says so.
fn named(name: &str, enablement: owned::Enablement) -> String {
    match enablement {
        owned::Enablement::Enabled => name.to_owned(),
        owned::Enablement::Disabled => format!("{name}, disabled"),
    }
}

/// One row: a name, then the control.
fn row<'f>(b: &mut B<'_, 'f>, name: &str, control: impl FnOnce(&mut B<'_, 'f>)) {
    row_of(b, name, CONTROL_COLUMN, control);
}

const CONTROL_COLUMN: f32 = 170.0;

const ICONS_COLUMN: f32 = 180.0;

/// [`row`] with the control's column `width` points wide.
fn row_of<'f>(b: &mut B<'_, 'f>, name: &str, width: f32, control: impl FnOnce(&mut B<'_, 'f>)) {
    b.div(tw().flex().items_center().gap(4.0), |b| {
        b.div(
            tw().w(NAME_COLUMN)
                .shrink_0()
                .text(common::tokens(b.ctx()).muted_foreground),
            |b| {
                b.text(tw(), name);
            },
        );
        b.div(tw().w_px(width).shrink_0().flex().items_center(), control);
    });
}

/// A column of rows.
///
/// ```html
/// <div class="flex flex-col gap-3 p-3">
///   <div class="flex gap-4"><span class="w-34">name</span> control</div>
///   …
/// </div>
/// ```
fn rows<'f>(b: &mut B<'_, 'f>, rows: impl FnOnce(&mut B<'_, 'f>)) {
    b.div(tw().flex().flex_col().gap(3.0).p(3.0), rows);
}

/// A row per button variant, enabled and disabled, then the toggle.
fn buttons_section(s: &mut S<'_, '_>, state: &State) {
    rows(s, |b| {
        for enablement in ENABLEMENTS {
            for (name, variant) in VARIANTS {
                row(b, &named(name, enablement), |b| {
                    b.button(("button", name, enablement), "Button")
                        .variant(variant)
                        .enablement(enablement)
                        .on_click(|s: &mut State| s.owned_clicks += 1);
                });
            }
        }
        row(b, "toggle", |b| {
            b.toggle("toggle", "Toggle", state.owned_toggled)
                .on_change(|s: &mut State, toggled| s.owned_toggled = toggled);
        });
        row(b, "toggle, armed", |b| {
            let tokens = common::tokens(b.ctx());
            b.styled(
                |style| add_armed_variant(style, &tokens),
                |b| {
                    b.toggle("armed", "Armed", state.owned_toggled)
                        .variant(ARMED)
                        .on_change(|s: &mut State, toggled| s.owned_toggled = toggled);
                },
            );
        });
        row(b, "icon and label", |b| {
            let plus = glyphs::icon(b.ctx(), Glyph::Plus);
            b.button("icon-label", "Add")
                .icon(plus)
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| s.owned_clicks += 1);
        });
        row(b, "icon only", |b| {
            let plus = glyphs::icon(b.ctx(), Glyph::Plus);
            b.div(tw().flex().gap(2.0), |b| {
                for (key, variant) in [("outline", variant::OUTLINE), ("ghost", variant::GHOST)] {
                    b.button(("icon-only", key), (plus.clone(), "Add"))
                        .size(size::ICON)
                        .variant(variant)
                        .on_click(|s: &mut State| s.owned_clicks += 1);
                }
                let sun = glyphs::icon(b.ctx(), Glyph::Sun);
                b.toggle("icon-toggle", (sun, "Bright"), state.owned_toggled)
                    .size(size::ICON)
                    .on_change(|s: &mut State, toggled| s.owned_toggled = toggled);
            });
        });
        tooltip_row(b, "Default tooltip");
        let t = common::tokens(b.ctx());
        b.styled(
            |style| {
                style
                    .sheet
                    .rule(owned::tooltip::Part::Content, move |classes, _| {
                        classes
                            .px(6.0)
                            .py(3.0)
                            .bg(t.primary)
                            .border_color(t.primary)
                            .text(t.primary_foreground)
                    });
            },
            |b| tooltip_row(b, "Scoped tooltip"),
        );
    });
}

/// A row named `name` with a button whose tooltip is drawn in the style here.
fn tooltip_row(b: &mut B<'_, '_>, name: &'static str) {
    row(b, name, |b| {
        b.button(("tooltip", name), "Hover me")
            .variant(variant::OUTLINE)
            .tooltip(name)
            .on_click(|s: &mut State| s.owned_clicks += 1);
    });
}

/// The checkbox, radio group, switch and segmented control.
fn choices_section(s: &mut S<'_, '_>, state: &State) {
    rows(s, |b| {
        for enablement in ENABLEMENTS {
            row(b, &named("checkbox", enablement), |b| {
                b.checkbox(
                    ("checkbox", enablement),
                    "Accept terms",
                    state.owned_checked,
                )
                .enablement(enablement)
                .on_change(|s: &mut State, checked| s.owned_checked = checked);
            });
        }
        row(b, "checkbox, refused", |b| {
            b.checkbox("checkbox-refused", "Share usage data", state.owned_checked)
                .refused("Your organisation decides this")
                .on_change(|s: &mut State, checked| s.owned_checked = checked);
        });
        row(b, "radio group", |b| {
            b.radio_group(
                "radio",
                state.owned_radio,
                [(Unit::Metric, "Metric"), (Unit::Imperial, "Imperial")],
            )
            .on_change(|s: &mut State, unit| s.owned_radio = unit);
        });
        for enablement in ENABLEMENTS {
            row(b, &named("switch", enablement), |b| {
                b.switch(("switch", enablement), "Airplane mode", state.on)
                    .enablement(enablement)
                    .on_change(|s: &mut State, on| s.on = on);
            });
        }
        row(b, "segmented", |b| {
            b.segmented(
                "segmented",
                state.unit,
                [
                    owned::choice::Choice::new(Unit::Metric, "Metric"),
                    owned::choice::Choice::new(Unit::Imperial, "Imperial")
                        .tooltip("Feet and pounds"),
                ],
            )
            .tooltip("The units every reading is shown in")
            .on_change(|s: &mut State, unit| s.unit = unit);
        });
        // Luma's `px-3 gap-2` cells hold Geist's "Light" and "Dark" 2 pt
        // wider than the control column.
        row_of(b, "segmented, icons", ICONS_COLUMN, |b| {
            let (sun, moon) = (
                glyphs::icon(b.ctx(), Glyph::Sun),
                glyphs::icon(b.ctx(), Glyph::Moon),
            );
            b.segmented(
                "segmented-icons",
                state.unit,
                [(Unit::Metric, sun, "Light"), (Unit::Imperial, moon, "Dark")],
            )
            .on_change(|s: &mut State, unit| s.unit = unit);
        });
        row(b, "segmented, merged", |b| {
            let monitor = glyphs::icon(b.ctx(), Glyph::Monitor);
            b.segmented(
                "segmented-merged",
                state.unit,
                [
                    owned::choice::Choice::new(Unit::Metric, "Light").icon(monitor),
                    owned::choice::Choice::new(Unit::Imperial, "Dark"),
                ],
            )
            .classes(tw().w_full())
            .cells(tw().flex_1())
            .on_change(|s: &mut State, unit| s.unit = unit);
        });
        row(b, "segmented, refused", |b| {
            b.segmented(
                "segmented-refused",
                state.unit,
                [
                    owned::choice::Choice::new(Unit::Metric, "Metric"),
                    owned::choice::Choice::new(Unit::Imperial, "Imperial")
                        .tooltip("Feet and pounds"),
                ],
            )
            .refused("Units follow the project")
            .on_change(|s: &mut State, unit| s.unit = unit);
        });
        row(b, "choice, refused", |b| {
            b.segmented(
                "segmented-choice-refused",
                state.unit,
                [
                    owned::choice::Choice::new(Unit::Metric, "Metric"),
                    owned::choice::Choice::new(Unit::Imperial, "Imperial")
                        .refused("Not in this region"),
                ],
            )
            .on_change(|s: &mut State, unit| s.unit = unit);
        });
    });
}

/// The slider and select, enabled and disabled, and the number field.
fn values_section(s: &mut S<'_, '_>, state: &State) {
    rows(s, |b| {
        for enablement in ENABLEMENTS {
            row(b, &named("slider", enablement), |b| {
                b.slider(("slider", enablement), state.owned_slider, 0.0..=100.0)
                    .named("Volume")
                    .tooltip("How loud the alerts are")
                    .enablement(enablement)
                    .on_change(|s: &mut State, value| s.owned_slider = value);
            });
        }
        row(b, "progress", |b| {
            b.progress("progress", Progress::new(state.owned_slider as f32 / 100.0))
                .named("Volume")
                .classes(tw().w_px(150.0))
                .add();
        });
        for enablement in ENABLEMENTS {
            row(b, &named("select", enablement), |b| {
                b.select(("select", enablement), state.owned_select, REGION_OPTIONS)
                    .named("Region")
                    .classes(tw().w_px(150.0))
                    .enablement(enablement)
                    .on_change(|s: &mut State, region| s.owned_select = region);
            });
        }
        for enablement in ENABLEMENTS {
            row(b, &named("number", enablement), |b| {
                b.number_field(
                    ("number_field", enablement),
                    state.owned_number_field,
                    0.0..=10.0,
                )
                .named("Count")
                .tooltip("How many copies to print")
                .enablement(enablement)
                .on_change(|s: &mut State, value| s.owned_number_field = value);
            });
        }
        row(b, "field, refused", |b| {
            b.text_field("field-refused", "ada@example.com")
                .named("Email")
                .classes(tw().w_px(150.0))
                .refused("Managed by your account")
                .on_change(|_: &mut State, _| {});
        });
        row(b, "button, refused", |b| {
            b.button("refused", "Publish")
                .tooltip("Publishes the draft")
                .refused("Nothing to publish yet")
                .on_click(|s: &mut State| s.owned_clicks += 1);
        });
    });
}

const BADGE_VARIANTS: [(&str, Variant); 4] = [
    ("primary", variant::PRIMARY),
    ("secondary", variant::SECONDARY),
    ("destructive", variant::DESTRUCTIVE),
    ("outline", variant::OUTLINE),
];

const TAGS: [&str; 3] = ["Rust", "egui", "taffy"];

/// The labels section's controls are wider than one control.
const LABELS_COLUMN: f32 = 360.0;

/// A row per badge variant with a badge, one with an icon and a chip of each
/// kind, then removable tags, an alert plain and destructive, and the
/// spinner at each size and composed.
fn labels_section(s: &mut S<'_, '_>, state: &State) {
    rows(s, |b| {
        for (name, variant) in BADGE_VARIANTS {
            row_of(b, &format!("badge, {name}"), LABELS_COLUMN, |b| {
                b.div(tw().flex().items_center().gap(2.0), |b| {
                    b.badge(("badge", name), "Badge").variant(variant).add();
                    b.badge(("icon", name), "Verified")
                        .variant(variant)
                        .icon(Icon::new(icons::CHECK))
                        .add();
                    b.chip(("click", name), "Filter")
                        .variant(variant)
                        .on_click(|s: &mut State| s.owned_clicks += 1)
                        .add();
                    b.chip(("remove", name), "Tag")
                        .variant(variant)
                        .on_remove(|s: &mut State| s.owned_clicks += 1)
                        .add();
                    b.chip(("both", name), "Both")
                        .variant(variant)
                        .on_click(|s: &mut State| s.owned_clicks += 1)
                        .on_remove(|s: &mut State| s.owned_clicks += 1)
                        .add();
                });
            });
        }
        row_of(b, "chips, removable", LABELS_COLUMN, |b| {
            b.div(tw().flex().items_center().gap(2.0), |b| {
                for &tag in &state.owned_tags {
                    b.chip(("tag", tag), tag)
                        .variant(variant::SECONDARY)
                        .on_remove(move |s: &mut State| s.owned_tags.retain(|kept| *kept != tag))
                        .add();
                }
                b.button("reset-tags", "Reset")
                    .variant(variant::GHOST)
                    .size(size::XS)
                    .on_click(|s: &mut State| s.owned_tags = TAGS.to_vec());
            });
        });
        row_of(b, "alert", LABELS_COLUMN, |b| {
            b.alert("alert")
                .title("Your changes have been saved.")
                .description("An alert with a title and a description.")
                .add();
        });
        row_of(b, "alert, destructive", LABELS_COLUMN, |b| {
            b.alert("alert-destructive")
                .variant(variant::DESTRUCTIVE)
                .title("Input clipped on channel 2")
                .description("Lower the gain, or re-arm.")
                .action("Re-arm", |button| {
                    button.on_click(|s: &mut State| s.owned_clicks += 1);
                })
                .add();
        });
        row_of(b, "spinner", LABELS_COLUMN, |b| {
            b.div(tw().flex().items_center().gap(4.0), |b| {
                b.spinner("spinner").add();
                b.spinner("spinner-sm").size(size::SM).add();
                b.spinner("spinner-xs").size(size::XS).add();
            });
        });
        row_of(b, "spinner, composed", LABELS_COLUMN, |b| {
            b.div(tw().flex().items_center().gap(4.0), |b| {
                b.button("saving", "Saving")
                    .variant(variant::OUTLINE)
                    .enablement(owned::Enablement::Disabled)
                    .children(|s| s.spinner("spinner").named("Saving").add())
                    .add();
                b.div(tw().flex().items_center().gap(1.0), |b| {
                    b.spinner("syncing").named("Syncing").add();
                    b.badge("count", "3").variant(variant::SECONDARY).add();
                });
            });
        });
        // shadcn's Skeleton demo: `flex items-center space-x-4` of a
        // `size-12 rounded-full` and two lines, `h-4 w-[250px]` and `w-[200px]`.
        row_of(b, "skeleton", LABELS_COLUMN, |b| {
            b.div(tw().flex().items_center().gap(4.0), |b| {
                b.skeleton(tw().size_px(48.0).rounded_full());
                b.div(tw().flex().flex_col().gap(2.0), |b| {
                    b.skeleton(tw().h_px(16.0).w_px(250.0));
                    b.skeleton(tw().h_px(16.0).w_px(200.0));
                });
            });
        });
    });
}

const REGIONS: [&str; 3] = ["Europe", "North America", "Asia Pacific"];
const REGION_OPTIONS: [(usize, &str); 3] = [(0, REGIONS[0]), (1, REGIONS[1]), (2, REGIONS[2])];

/// The text style the gallery's layout starts from.
pub fn base_text() -> TextStyle {
    common::base_text(egui::Theme::Light)
}

fn main() -> eframe::Result {
    common::run_app_sized("controls_gallery", WINDOW, State::default(), prepare, view)
}
