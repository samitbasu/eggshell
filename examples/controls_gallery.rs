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
//! The disclosure, navigation, overlay, data and form sections show one of
//! each of the other controls: an overlay behind a button that opens it.

use eggshell_examples::common;

use core::time::Duration;
use eggshell_ui::prelude::*;
use std::collections::BTreeMap;

use common::glyphs::{self, Glyph};
use eggshell_ui::Align;
use eggshell_ui::contract::{Look, Variant};
use eggshell_ui::overlay::{Anchor, Modal, Placement, Shown, Side};
use eggshell_ui::owned;
use eggshell_ui::owned::accordion::Single;
use eggshell_ui::owned::button::{Face, variant};
use eggshell_ui::owned::choice::Choice;
use eggshell_ui::owned::dialog::Dialog;
use eggshell_ui::owned::notify::{Lifetime, Notice, NoticeId, ScreenAnchor};
use eggshell_ui::owned::separator::Orientation;
use eggshell_ui::owned::sidebar::{
    self, ButtonSize, Collapsible, Skeleton, Variant as SidebarVariant,
};
use eggshell_ui::owned::splitter::PaneSize;
use eggshell_ui::owned::table::Column;
use eggshell_ui::owned::text_field::{self, Field};
use eggshell_ui::owned::toggle_group;
use eggshell_ui::rule::k;
use eggshell_ui::scroll::Axis;
use eggshell_ui::sheet::when;
use eggshell_ui::theme::{BaseColor, Palette, ThemeColor, size};
use eggshell_ui::widget::TextEdit;
use eggshell_ui::{Aria, Builder, Distance, Icon, Progress, TextStyle, Track, Tw, icons, tw};
use egui::{Color32, Context, Rect, Response, Role, Stroke, StrokeKind, Ui, UiBuilder, vec2};

type B<'b, 'f> = Builder<'b, 'f, State>;
type S<'b, 'f> = Builder<'b, 'f, State>;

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
    /// The select that starts with nothing chosen.
    pub owned_region: Option<usize>,
    pub owned_number_field: f64,
    /// The tags the labels section's removable chips show.
    pub owned_tags: Vec<&'static str>,
    /// The preset's base colour and theme colour, applied to the whole page.
    pub base: BaseColor,
    pub theme_color: ThemeColor,
    pub disclosure: Disclosures,
    pub navigation: Navigation,
    pub overlays: Overlays,
    pub data: Data,
    pub splitters: Splitters,
    pub forms: Forms,
    pub groups: Groups,
    pub sidebars: Sidebars,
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
    /// The accordion, the collapsible section and the disclosure button.
    Disclosure,
    /// Tabs, a toggle group, the menu bar and the navigation menu.
    Navigation,
    /// A button for each overlay that opens it, and the hover card.
    Overlays,
    /// The table, separators, a splitter, Markdown and key chips.
    Data,
    /// A form section and fields with icons.
    Forms,
    /// The choice cards: a radio group, a checkbox and a switch as cards.
    Cards,
    /// Splitters between filled panes, with or without the grip.
    Splitters,
    /// Button groups: shadcn's examples, a split button and icon toggles.
    ButtonGroups,
    /// Sidebars: shadcn's sidebar blocks, on the left and on the right.
    Sidebars,
    /// The same sidebars closed: off their edges, and down to their icons.
    SidebarsCollapsed,
}

impl Section {
    pub const ALL: [(Self, &'static str); 15] = [
        (Self::Cells, "text"),
        (Self::Buttons, "button"),
        (Self::Choices, "choice"),
        (Self::Values, "value"),
        (Self::Labels, "label"),
        (Self::Disclosure, "disclosure"),
        (Self::Navigation, "navigation"),
        (Self::Overlays, "overlay"),
        (Self::Data, "data"),
        (Self::Forms, "form"),
        (Self::Cards, "card"),
        (Self::Splitters, "splitter"),
        (Self::ButtonGroups, "button group"),
        (Self::Sidebars, "sidebar"),
        (Self::SidebarsCollapsed, "sidebar collapsed"),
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
            owned_region: None,
            owned_number_field: 3.0,
            owned_tags: TAGS.to_vec(),
            base: BaseColor::Neutral,
            theme_color: common::ACCENT,
            disclosure: Disclosures::default(),
            navigation: Navigation::default(),
            overlays: Overlays::default(),
            data: Data::default(),
            splitters: Splitters::default(),
            forms: Forms::default(),
            groups: Groups::default(),
            sidebars: Sidebars::default(),
        }
    }
}

/// Colours the preset with the chosen base and theme colours, then sets the
/// egui style the widgets are sized and drawn with.
pub fn prepare(ctx: &Context, state: &State) {
    common::use_palette(
        ctx,
        Palette::new()
            .base(state.base)
            .theme_color(state.theme_color),
    );
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = state.padding.size();
        style.spacing.interact_size = state.interact.size();
    });
}

/// A toggle variant the preset does not define: solid when on, as a selected
/// tool in a toolbar is. It is added to the look of the one row that uses it.
const ARMED: Variant = Variant("armed");

/// `look` with the armed toggle variant: the default variant's look off,
/// and solid in `primary` when on, under the pointer too.
fn add_armed_variant(look: &mut Look) {
    look.sheet.rule_when(
        owned::toggle::Part::Root,
        when().variant(ARMED).aria(Aria::Pressed),
        |t| {
            t.bg(k::primary)
                .text_color(k::primary_foreground)
                .hover(|p| p.bg(k::primary).text_color(k::primary_foreground))
        },
    );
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
    probe: impl FnOnce(&mut Ui, f32, &Look) -> Rect,
) {
    let computed = ui.max_rect();
    let look = eggshell_ui::NodeUi::node_look(ui);
    show(state, ui);
    let offered = state.offered_width();
    let room = Rect::from_min_size(computed.min, vec2(offered, computed.height()));
    let natural = ui
        .scope_builder(
            UiBuilder::new().id_salt("probe").max_rect(room).invisible(),
            |ui| probe(ui, offered, &look),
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
            let field = TextEdit::singleline(&text).placeholder(label).named(label);
            b.widget(control, fill, field, move |s, ui, w| {
                observed(
                    s,
                    ui,
                    control,
                    Never,
                    |s, ui| {
                        w.show(ui, &mut s.single);
                    },
                    |ui, width, look| {
                        natural_edit(ui, look, &text, Lines::Single, width, Some(label)).rect
                    },
                );
            });
        }
        Control::EditMulti => {
            let text = state.multi.clone();
            let field = TextEdit::multiline(&text, 2)
                .placeholder(label)
                .named(label);
            b.widget(control, fill, field, move |s, ui, w| {
                observed(
                    s,
                    ui,
                    control,
                    Never,
                    |s, ui| {
                        w.show(ui, &mut s.multi);
                    },
                    |ui, width, look| natural_edit(ui, look, &text, MULTI, width, Some(label)).rect,
                );
            });
        }
        Control::Field => {
            let text = state.field_single.clone();
            let field = Field::singleline(&text).placeholder(label);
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
                        |ui, width, look| {
                            natural_edit(ui, look, &text, Lines::Single, width, Some(label)).rect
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
                        |ui, width, look| natural_edit(ui, look, &text, ONE_ROW, width, None).rect,
                    );
                });
        }
    }
}

/// How many lines an egui text edit shows.
#[derive(Clone, Copy)]
enum Lines {
    Single,
    Multi { min: usize },
}

const MULTI: Lines = Lines::Multi { min: 2 };
const ONE_ROW: Lines = Lines::Multi { min: 1 };

/// A text edit as egui sizes it on its own, `width` wide, with `look`'s
/// input section mapped onto its `Ui` as the library maps it.
fn natural_edit(
    ui: &mut Ui,
    look: &Look,
    text: &str,
    lines: Lines,
    width: f32,
    hint: Option<&str>,
) -> Response {
    let mut buffer = text.to_owned();
    let mut edit = match lines {
        Lines::Single => egui::TextEdit::singleline(&mut buffer),
        Lines::Multi { min } => egui::TextEdit::multiline(&mut buffer).desired_rows(min),
    }
    .desired_width(width);
    if let Some(hint) = hint {
        edit = edit.hint_text(hint);
    }
    ui.scope(|ui| {
        let focus = eggshell_ui::WindowFocus::of(ui.ctx());
        look.map_input(ui.style_mut(), eggshell_ui::contract::Size::DEFAULT, focus);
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
    b.div_with_key(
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
    let (status, color) = status(state, control, t.muted_foreground);
    b.div(
        tw().flex()
            .flex_col()
            .gap(1.0)
            .p(2.0)
            .border(1.0)
            .border_color(t.border)
            .rounded_px(t.radius.lg())
            .bg(t.card)
            .text_color(t.card_foreground),
        |b| {
            b.div(tw().flex().justify_between().gap(2.0), |b| {
                b.text(tw(), control.name());
                b.text(tw().text_color(color), status);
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
    let theme_name = |color| match color {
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
        .on_change(|s: &mut State, color| s.theme_color = color);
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
        for (color, name, meaning) in [
            (COMPUTED, "Blue", "the rect the library computed"),
            (DRAWN, "Orange", "the rect egui returned"),
            (FLAG, "Red", "they differ by more than a point"),
        ] {
            b.div(tw().flex().items_start().gap(2.0), |b| {
                b.rule(tw().w_px(10.0).h_px(10.0).mt(1.5).bg(color));
                b.text(tw().text_color(muted), format!("{name}: {meaning}"));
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
            Section::Disclosure => b.scope(Section::Disclosure, |s| disclosure_section(s, state)),
            Section::Navigation => b.scope(Section::Navigation, |s| navigation_section(s, state)),
            Section::Overlays => b.scope(Section::Overlays, |s| overlays_section(s, state)),
            Section::Data => b.scope(Section::Data, |s| data_section(s, state)),
            Section::Forms => b.scope(Section::Forms, |s| forms_section(s, state)),
            Section::Cards => b.scope(Section::Cards, |s| cards_section(s, state)),
            Section::Splitters => b.scope(Section::Splitters, |s| splitters_section(s, state)),
            Section::ButtonGroups => {
                b.scope(Section::ButtonGroups, |s| button_groups_section(s, state))
            }
            Section::Sidebars => b.scope(Section::Sidebars, |s| {
                sidebars_section(s, state, Shelf::Open);
            }),
            Section::SidebarsCollapsed => b.scope(Section::SidebarsCollapsed, |s| {
                sidebars_section(s, state, Shelf::Collapsed);
            }),
        },
    );
}

const VARIANTS: [(&str, eggshell_ui::contract::Variant); 5] = [
    ("default", variant::DEFAULT),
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
                .text_color(common::tokens(b.ctx()).muted_foreground),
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
            b.with_look(add_armed_variant, |b| {
                b.toggle("armed", "Armed", state.owned_toggled)
                    .variant(ARMED)
                    .on_change(|s: &mut State, toggled| s.owned_toggled = toggled);
            });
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
                    b.button(
                        ("icon-only", key),
                        owned::button::Face::icon(plus.clone(), "Add"),
                    )
                    .size(size::ICON)
                    .variant(variant)
                    .on_click(|s: &mut State| s.owned_clicks += 1);
                }
                let sun = glyphs::icon(b.ctx(), Glyph::Sun);
                b.toggle(
                    "icon-toggle",
                    owned::button::Face::icon(sun, "Bright"),
                    state.owned_toggled,
                )
                .size(size::ICON)
                .on_change(|s: &mut State, toggled| s.owned_toggled = toggled);
            });
        });
        tooltip_row(b, "Default tooltip");
        b.with_look(
            |look| {
                look.sheet.rule(owned::tooltip::Part::Content, |classes| {
                    classes
                        .px(6.0)
                        .py(3.0)
                        .bg(k::primary)
                        .border_color(k::primary)
                        .text_color(k::primary_foreground)
                });
            },
            |b| tooltip_row(b, "Scoped tooltip"),
        );
    });
}

/// A row named `name` with a button whose tooltip is drawn in the look here.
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
                .refused("Your organization decides this")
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
                    owned::choice::Choice::new(Unit::Imperial, "Dark").into(),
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

/// The slider and select, enabled and disabled, a select with nothing chosen
/// yet, and the number field.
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
        row(b, "select, placeholder", |b| {
            b.select("select-placeholder", state.owned_region, REGION_OPTIONS)
                .placeholder("Pick a region")
                .named("Region")
                .classes(tw().w_px(150.0))
                .on_change(|s: &mut State, region| s.owned_region = region);
        });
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
    ("default", owned::badge::variant::DEFAULT),
    ("secondary", owned::badge::variant::SECONDARY),
    ("destructive", owned::badge::variant::DESTRUCTIVE),
    ("outline", owned::badge::variant::OUTLINE),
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
                        .variant(owned::badge::variant::SECONDARY)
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
                .variant(owned::alert::variant::DESTRUCTIVE)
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
                    b.badge("count", "3")
                        .variant(owned::badge::variant::SECONDARY)
                        .add();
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

/// What the disclosure section's controls hold.
pub struct Disclosures {
    pub accordion: Option<usize>,
    pub section: Shown,
    pub disclosure: Shown,
    /// Whether the tree's `src` and `tests` are open.
    pub tree: [Shown; 2],
    pub tree_selected: Option<&'static str>,
}

/// The tree's folders and their files, by path, as the file tree example has them.
const TREE: [(&str, &[&str]); 2] = [
    ("src", &["src/main.rs", "src/lib.rs"]),
    ("tests", &["tests/it.rs"]),
];

/// The accordion's sections, as the accordion example has them.
const ACCORDION: [(&str, &str); 3] = [
    (
        "Is it accessible?",
        "Yes. Every box is a real node, so the accessibility tree is the layout tree.",
    ),
    (
        "Is it animated?",
        "Yes. A section is as tall as its content wants times how far it has opened.",
    ),
    (
        "Does it stretch the text?",
        "No. The content keeps its own size and is clipped.",
    ),
];

impl Default for Disclosures {
    fn default() -> Self {
        Self {
            accordion: None,
            section: Shown::Closed,
            disclosure: Shown::Closed,
            tree: [Shown::Open, Shown::Closed],
            tree_selected: None,
        }
    }
}

/// The accordion, a collapsible section, a lone disclosure button and a
/// file tree.
fn disclosure_section(s: &mut S<'_, '_>, state: &State) {
    let open = &state.disclosure;
    rows(s, |b| {
        row_of(b, "accordion", LABELS_COLUMN, |b| {
            b.div(tw().w_full(), |b| {
                b.accordion("accordion", Single::collapsible(open.accordion))
                    .on_change(|s: &mut State, open| s.disclosure.accordion = open)
                    .items(|items| {
                        for (index, (title, body)) in ACCORDION.into_iter().enumerate() {
                            items.item(index, title).children(|s| s.text(tw(), body));
                        }
                    });
            });
        });
        row_of(b, "collapsible", LABELS_COLUMN, |b| {
            b.div(tw().w_full(), |b| {
                b.section("section", "Environment", open.section)
                    .on_change(|s: &mut State, shown| s.disclosure.section = shown)
                    .children(|b| {
                        b.div(tw().flex().flex_col().gap(1.0), |b| {
                            for line in ["Branch: main", "Runtime: local"] {
                                b.text(tw(), line);
                            }
                        });
                    });
            });
        });
        row(b, "disclosure", |b| {
            b.disclosure("disclosure", open.disclosure)
                .named("src")
                .on_change(|s: &mut State, shown| s.disclosure.disclosure = shown);
        });
        row_of(b, "tree", LABELS_COLUMN, |b| {
            b.div(tw().w_full(), |b| {
                b.tree("tree").named("Files").children(|t| {
                    let selected = open.tree_selected;
                    for (at, (folder, files)) in TREE.into_iter().enumerate() {
                        t.folder(folder, folder, open.tree[at])
                            .selected(selected == Some(folder))
                            .on_select(move |s: &mut State| {
                                s.disclosure.tree_selected = Some(folder)
                            })
                            .on_change(move |s: &mut State, shown| s.disclosure.tree[at] = shown)
                            .children(|t| {
                                for &file in files {
                                    let name = file.rsplit('/').next().unwrap_or(file);
                                    t.file(file, name)
                                        .selected(selected == Some(file))
                                        .on_select(move |s: &mut State| {
                                            s.disclosure.tree_selected = Some(file);
                                        })
                                        .add();
                                }
                            });
                    }
                    t.file("Cargo.toml", "Cargo.toml")
                        .selected(selected == Some("Cargo.toml"))
                        .on_select(|s: &mut State| s.disclosure.tree_selected = Some("Cargo.toml"))
                        .add();
                });
            });
        });
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReportTab {
    Overview,
    Analytics,
    Exports,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Appearance {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Select,
    Pan,
    Zoom,
}

const TOOLS: [(Tool, Glyph, &str); 3] = [
    (Tool::Select, Glyph::Sun, "Select"),
    (Tool::Pan, Glyph::Moon, "Pan"),
    (Tool::Zoom, Glyph::Monitor, "Zoom"),
];

/// What the navigation section's controls hold.
pub struct Navigation {
    pub report: ReportTab,
    pub appearance: Appearance,
    pub tool: Tool,
    pub grid: bool,
    pub page: &'static str,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            report: ReportTab::Overview,
            appearance: Appearance::Light,
            tool: Tool::Select,
            grid: false,
            page: "Introduction",
        }
    }
}

/// The navigation menu's panels, as the navigation menu example has them.
const STARTED: [(&str, &str); 3] = [
    (
        "Introduction",
        "Re-usable components built using Radix UI and Tailwind CSS.",
    ),
    (
        "Installation",
        "How to install dependencies and structure your app.",
    ),
    ("Typography", "Styles for headings, paragraphs, lists...etc"),
];

const COMPONENTS: [(&str, &str); 4] = [
    (
        "Alert Dialog",
        "A modal dialog that interrupts the user with important content and expects a response.",
    ),
    (
        "Hover Card",
        "For sighted users to preview content available behind a link.",
    ),
    (
        "Progress",
        "Displays an indicator showing the completion progress of a task.",
    ),
    (
        "Tabs",
        "A set of layered sections of content that are displayed one at a time.",
    ),
];

fn nav_links(b: &mut B<'_, '_>, current: &'static str, links: &[(&'static str, &'static str)]) {
    for &(title, description) in links {
        b.nav_link(title, title)
            .description(description)
            .current(title == current)
            .on_click(move |s: &mut State| s.navigation.page = title);
    }
}

/// Tabs plain and with icons, a toggle group, the menu bar and the
/// navigation menu.
fn navigation_section(s: &mut S<'_, '_>, state: &State) {
    let nav = &state.navigation;
    rows(s, |b| {
        row_of(b, "tabs", LABELS_COLUMN, |b| {
            b.tabs(
                "tabs",
                nav.report,
                [
                    Choice::new(ReportTab::Overview, "Overview"),
                    Choice::new(ReportTab::Analytics, "Analytics"),
                    Choice::new(ReportTab::Exports, "Exports")
                        .enablement(owned::Enablement::Disabled),
                ],
            )
            .named("Reports")
            .on_change(|s: &mut State, report| s.navigation.report = report)
            .panel(|b, report| {
                b.text(tw(), format!("The {report:?} report."));
            });
        });
        row_of(b, "tabs, icons", LABELS_COLUMN, |b| {
            let icon = |glyph| glyphs::icon(b.ctx(), glyph);
            let options = [
                Choice::new(Appearance::Light, "Light").icon(icon(Glyph::Sun)),
                Choice::new(Appearance::Dark, "Dark").icon(icon(Glyph::Moon)),
                Choice::new(Appearance::System, "System")
                    .icon(icon(Glyph::Monitor))
                    .refused("Not on this platform"),
            ];
            b.tabs("tabs-icons", nav.appearance, options)
                .named("Appearance")
                .on_change(|s: &mut State, appearance| s.navigation.appearance = appearance)
                .panel(|b, appearance| {
                    b.text(tw(), format!("{appearance:?} is chosen."));
                });
        });
        row(b, "toggle group", |b| {
            let tools = toggle_group::Group::new("tools", nav.tool)
                .with_options(owned::button::Options::new().size(size::ICON))
                .on_change(|s: &mut State, tool| s.navigation.tool = tool);
            b.div_with_key("tools", tw().flex().items_center().gap(1.0), |b| {
                for (tool, glyph, name) in TOOLS {
                    let face = glyphs::icon(b.ctx(), glyph);
                    b.toggle_item(&tools, tool, owned::button::Face::icon(face, name))
                        .tooltip(name)
                        .add();
                }
            });
        });
        row_of(b, "menubar", LABELS_COLUMN, |b| menubar(b, nav));
        row_of(b, "navigation menu", LABELS_COLUMN, |b| {
            let current = nav.page;
            b.navigation_menu("navigation")
                .named("Main")
                .panel("started", "Getting started", move |p| {
                    p.div(tw().flex().flex_col().gap(1.0).w_px(300.0), |g| {
                        nav_links(g, current, &STARTED);
                    });
                })
                .panel("components", "Components", move |p| {
                    p.div(tw().grid().grid_cols(2).gap(2.0).w_px(500.0), |g| {
                        nav_links(g, current, &COMPONENTS);
                    });
                })
                .link("docs", "Docs", move |link| {
                    link.current(current == "Docs")
                        .on_click(|s: &mut State| s.navigation.page = "Docs");
                })
                .add();
        });
    });
}

/// The menu bar example's File, Edit, View and disabled Help, as plain
/// items: the gallery claims no shortcuts.
fn menubar(b: &mut B<'_, '_>, nav: &Navigation) {
    let grid = nav.grid;
    let said = |_: &mut State| {};
    b.menubar("menubar").menus(|bar| {
        bar.menu("file", "File").items(|m| {
            m.item("new", "New").shortcut("Ctrl+N").on_click(said);
            m.item("open", "Open…").shortcut("Ctrl+O").on_click(said);
            m.submenu("recent", "Open Recent", |m| {
                for name in ["notes.md", "budget.csv", "draft.txt"] {
                    m.item(("recent", name), name).on_click(said);
                }
            });
            m.separator();
            m.item("save", "Save").shortcut("Ctrl+S").on_click(said);
        });
        bar.menu("edit", "Edit").items(|m| {
            m.item("undo", "Undo").shortcut("Ctrl+Z").on_click(said);
            m.item("redo", "Redo")
                .shortcut("Ctrl+Shift+Z")
                .enablement(owned::Enablement::Disabled)
                .on_click(said);
            m.separator();
            m.item("cut", "Cut").shortcut("Ctrl+X").on_click(said);
            m.item("copy", "Copy").shortcut("Ctrl+C").on_click(said);
            m.item("paste", "Paste").shortcut("Ctrl+V").on_click(said);
        });
        bar.menu("view", "View").items(|m| {
            m.checkbox_item("grid", "Show Grid", grid)
                .on_change(|s: &mut State, grid| s.navigation.grid = grid);
        });
        bar.menu("help", "Help")
            .enablement(owned::Enablement::Disabled)
            .items(|m| {
                m.item("about", "About").on_click(said);
            });
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Framework {
    Next,
    SvelteKit,
    Nuxt,
    Remix,
    Astro,
}

const FRAMEWORKS: [(Framework, &str); 5] = [
    (Framework::Next, "Next.js"),
    (Framework::SvelteKit, "SvelteKit"),
    (Framework::Nuxt, "Nuxt.js"),
    (Framework::Remix, "Remix"),
    (Framework::Astro, "Astro"),
];

const CITIES: [&str; 8] = [
    "Amsterdam",
    "Athens",
    "Berlin",
    "Bern",
    "Lisbon",
    "London",
    "Paris",
    "Zürich",
];

const PAGES: [(&str, &[&str]); 4] = [
    ("Getting started", &["install", "intro"]),
    ("Layout", &["flex", "grid"]),
    ("Overlays", &["popover", "menu", "dialog"]),
    ("Theming", &["shadcn", "colors"]),
];

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Default)]
pub enum MenuSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl MenuSize {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Small, "Small"),
        (Self::Medium, "Medium"),
        (Self::Large, "Large"),
    ];
}

#[derive(Clone, Copy, Debug)]
pub enum NoticeAction {
    CopyDetails,
    OpenLog,
}

/// What the overlays section's controls hold, and which of the overlays it
/// owns are open.
#[derive(Default)]
pub struct Overlays {
    pub dialog: Shown,
    pub alert_dialog: Shown,
    pub sheet: Shown,
    pub popover: bool,
    pub palette: bool,
    pub name: String,
    pub snap: bool,
    pub size: MenuSize,
    pub framework: Option<Framework>,
    pub city: String,
    pub toast: Option<Notice>,
    pub notices: Vec<Notice<NoticeAction>>,
    pub posted: u64,
}

impl Overlays {
    fn next_notice(&mut self) -> NoticeId {
        self.posted += 1;
        NoticeId::new(self.posted)
    }
}

/// A button per overlay that opens it, the dropdown and context menus, the
/// combobox and autosuggest, and a hover card's handle; then the overlays the
/// buttons open.
fn overlays_section(s: &mut S<'_, '_>, state: &State) {
    let o = &state.overlays;
    rows(s, |b| {
        row(b, "dialog", |b| {
            b.button("dialog", "Edit profile")
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| s.overlays.dialog = Shown::Open);
        });
        row(b, "alert dialog", |b| {
            b.button("alert-dialog", "Delete profile")
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| s.overlays.alert_dialog = Shown::Open);
        });
        row(b, "sheet", |b| {
            b.button("sheet", "Open sheet")
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| s.overlays.sheet = Shown::Open);
        });
        row(b, "popover", |b| {
            b.button("popover", "Open popover")
                .variant(variant::OUTLINE)
                .opens_popup()
                .on_click(|s: &mut State| s.overlays.popover = !s.overlays.popover);
            if o.popover {
                popover(b);
            }
        });
        row(b, "dropdown menu", |b| dropdown_menu(b, o));
        row(b, "context menu", |b| context_menu(b));
        row(b, "command palette", |b| {
            b.button("command-palette", "Search…")
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| s.overlays.palette = true);
        });
        row_of(b, "combobox", LABELS_COLUMN, |b| {
            b.combobox("combobox", o.framework, FRAMEWORKS)
                .placeholder("Select framework…")
                .named("Framework")
                .classes(tw().w_px(200.0))
                .on_clear(|s: &mut State| s.overlays.framework = None)
                .on_change(|s: &mut State, value| s.overlays.framework = Some(value));
        });
        row_of(b, "autosuggest", LABELS_COLUMN, |b| {
            b.autosuggest("autosuggest", &o.city, CITIES.map(str::to_owned))
                .placeholder("City")
                .named("City")
                .classes(tw().w_px(200.0))
                .on_change(|s: &mut State, city| s.overlays.city = city);
        });
        row(b, "hover card", |b| {
            b.hover_card("hover-card")
                .trigger(tw().flex(), |t| {
                    t.button("handle", "@nextjs")
                        .variant(variant::GHOST)
                        .on_click(|_: &mut State| {});
                })
                .content(|c| {
                    profile(
                        c,
                        "@nextjs",
                        "The React Framework – created and maintained by @vercel.",
                        "December 2021",
                    );
                });
        });
        row(b, "toast", |b| {
            b.button("toast", "Show toast")
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| {
                    let id = s.overlays.next_notice();
                    s.overlays.toast = Some(Notice::new(id, "Copied to the clipboard."));
                });
        });
        row(b, "notice", |b| {
            b.button("notice", "Post notice")
                .variant(variant::OUTLINE)
                .on_click(|s: &mut State| {
                    let id = s.overlays.next_notice();
                    s.overlays.notices.push(
                        Notice::new(id, "Export failed.")
                            .action("Copy details", NoticeAction::CopyDetails)
                            .action("Open log", NoticeAction::OpenLog),
                    );
                });
        });
    });
    dialog(s, o);
    alert_dialog(s, o);
    sheet(s, o);
    command_palette(s, o);
    notifications(s, o);
}

/// shadcn's popover demo's heading and description.
fn popover(b: &mut B<'_, '_>) {
    let trigger = b.id_of("popover");
    b.overlay("popover-content")
        .anchor(Anchor::Node(trigger))
        .placement(Placement::below().gap(Distance::new(4.0)))
        .named("Dimensions")
        .on_dismiss(|s: &mut State| s.overlays.popover = false)
        .popover(|s| {
            s.text(tw().font_medium(), "Dimensions");
            s.text(tw(), "Set the dimensions for the layer.");
        });
}

/// The menu example's Actions, with no commands behind its items.
fn dropdown_menu(b: &mut B<'_, '_>, o: &Overlays) {
    let (snap, size) = (o.snap, o.size);
    b.dropdown_menu("dropdown-menu", "Actions")
        .variant(variant::OUTLINE)
        .items(|m| {
            m.item("copy", "Copy").on_click(|_: &mut State| {});
            m.item("paste", "Paste")
                .enablement(owned::Enablement::Disabled)
                .on_click(|_: &mut State| {});
            m.separator();
            m.label("View");
            m.checkbox_item("snap", "Snap to guides", snap)
                .on_change(|s: &mut State, snap| s.overlays.snap = snap);
            m.separator();
            m.label("Size");
            for (each, label) in MenuSize::ALL {
                m.radio_item(("size", label), label, each, size)
                    .on_change(|s: &mut State, size| s.overlays.size = size);
            }
            m.separator();
            m.submenu("arrange", "Arrange", |m| {
                m.item("front", "Bring to front")
                    .on_click(|_: &mut State| {});
                m.item("back", "Send to back").on_click(|_: &mut State| {});
            });
            m.separator();
            m.item("delete", "Delete")
                .shortcut("Del")
                .destructive()
                .on_click(|_: &mut State| {});
        });
}

/// A box that opens a context menu on a secondary click.
///
/// ```html
/// <div class="flex h-16 w-full items-center justify-center rounded-md border">Right-click here</div>
/// ```
fn context_menu(b: &mut B<'_, '_>) {
    let t = common::tokens(b.ctx());
    b.div_with_key(
        "context-menu",
        tw().flex()
            .h_px(64.0)
            .w_full()
            .items_center()
            .justify_center()
            .rounded_md()
            .border(1.0)
            .border_color(t.border),
        |b| b.text(tw(), "Right-click here"),
    )
    .context_menu(|m| {
        m.item("back", "Back").on_click(|_: &mut State| {});
        m.item("forward", "Forward")
            .enablement(owned::Enablement::Disabled)
            .on_click(|_: &mut State| {});
        m.item("reload", "Reload").on_click(|_: &mut State| {});
        m.submenu("more", "More Tools", |m| {
            m.item("save-page", "Save Page…")
                .on_click(|_: &mut State| {});
            m.item("developer", "Developer Tools")
                .on_click(|_: &mut State| {});
        });
        m.separator();
        m.item("delete", "Delete")
            .destructive()
            .on_click(|_: &mut State| {});
    });
}

fn calendar() -> Icon {
    Icon::new(egui::ImageSource::Bytes {
        uri: "bytes://lucide-calendar.svg".into(),
        bytes: br##"<svg color="#fff" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v4"/><path d="M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18"/></svg>"##
            .as_slice()
            .into(),
    })
}

/// The hover card example's profile: an avatar, the handle, the bio and when
/// they joined.
fn profile(b: &mut B<'_, '_>, handle: &str, bio: &str, joined: &str) {
    let t = common::tokens(b.ctx());
    let initial = handle
        .chars()
        .nth(1)
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    b.div(tw().flex().gap(4.0), |b| {
        b.div(
            tw().size_px(40.0)
                .rounded_full()
                .bg(t.muted)
                .flex()
                .items_center()
                .justify_center()
                .shrink_0(),
            |b| b.text(tw().font_semibold(), initial),
        );
        b.div(tw().flex().flex_col().gap(1.0), |b| {
            b.text(
                tw().font_semibold().role(common::sized(14.0)),
                handle.to_owned(),
            );
            b.text(tw().role(common::sized(14.0)), bio.to_owned());
            b.div(tw().flex().items_center().pt(2.0).gap(2.0), |b| {
                b.icon(
                    tw().size_px(16.0).text_color(t.muted_foreground),
                    calendar(),
                );
                b.text(
                    tw().text_color(t.muted_foreground)
                        .role(common::sized(12.0)),
                    format!("Joined {joined}"),
                );
            });
        });
    });
}

/// The dialog example's profile editor, without its nested role picker.
fn dialog(b: &mut B<'_, '_>, o: &Overlays) {
    let name = o.name.clone();
    b.overlay("dialog-content")
        .modal(Modal::Center)
        .shown(o.dialog)
        .on_dismiss(|s: &mut State| s.overlays.dialog = Shown::Closed)
        .dialog(
            Dialog::new("Edit profile")
                .description("Make changes to your profile here. Click save when you're done."),
            |d| {
                d.body(|s| {
                    s.div(tw().flex().flex_col().gap(2.0), |s| {
                        s.text(tw().role(common::sized(14.0)).font_medium(), "Name");
                        common::text_box(
                            s,
                            "name",
                            ("Name", Role::TextInput),
                            (Field::singleline(&name).placeholder("Your name"), None),
                            |s: &mut State| &mut s.overlays.name,
                        );
                    });
                });
                d.footer(|f| {
                    f.cancel("Cancel", |button| button.add())
                        .default("Save changes", |button| {
                            button.on_click(|s: &mut State| s.overlays.dialog = Shown::Closed);
                        })
                });
            },
        );
}

fn alert_dialog(b: &mut B<'_, '_>, o: &Overlays) {
    b.overlay("alert-dialog-content")
        .modal(Modal::Center)
        .shown(o.alert_dialog)
        .on_dismiss(|s: &mut State| s.overlays.alert_dialog = Shown::Closed)
        .alert_dialog(
            Dialog::new("Are you absolutely sure?")
                .description(
                    "This action cannot be undone. This will permanently delete your profile.",
                )
                .classes(tw().max_w_px(448.0)),
            |d| {
                d.footer(|f| {
                    f.cancel("Cancel", |button| button.add())
                        .default("Continue", |button| {
                            button
                                .variant(variant::DESTRUCTIVE)
                                .on_click(|s: &mut State| {
                                    s.overlays.alert_dialog = Shown::Closed;
                                });
                        })
                });
            },
        );
}

fn sheet(b: &mut B<'_, '_>, o: &Overlays) {
    b.overlay("sheet-content")
        .modal(Modal::Edge(Side::Right))
        .shown(o.sheet)
        .on_dismiss(|s: &mut State| s.overlays.sheet = Shown::Closed)
        .dialog(
            Dialog::new("Settings").description(
                "Adjust how the app behaves. Esc or a click outside closes the sheet.",
            ),
            |d| {
                d.footer(|f| f.cancel("Close", |button| button.add()));
            },
        );
}

fn command_palette(b: &mut B<'_, '_>, o: &Overlays) {
    b.command_dialog("command-palette-content")
        .shown(o.palette)
        .on_dismiss(|s: &mut State| s.overlays.palette = false)
        .placeholder("Type a command or search…")
        .named("Command palette")
        .items(|items| {
            items.group("Pages", |items| {
                for (title, tags) in PAGES {
                    items
                        .item(title, title)
                        .keywords(tags.iter().copied())
                        .on_click(|_: &mut State| {});
                }
            });
        });
}

fn notifications(b: &mut B<'_, '_>, o: &Overlays) {
    b.notifications("toast-stack", o.toast.as_slice())
        .at(ScreenAnchor::BottomCenter, Distance::new(24.0))
        .lifetime(Lifetime::Dwell(Duration::from_millis(4000)))
        .on_dismiss(|s: &mut State, _, _| s.overlays.toast = None)
        .add();
    b.notifications("notice-stack", &o.notices)
        .at(ScreenAnchor::TopRight, Distance::new(24.0))
        .on_action(|_: &mut State, _, _| {})
        .on_dismiss(|s: &mut State, id, _| s.overlays.notices.retain(|notice| notice.id != id))
        .add();
}

/// What the data section's splitter holds.
pub struct Data {
    pub pane: PaneSize,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            pane: PaneSize::new(140.0),
        }
    }
}

/// What the splitter section's panes hold, the grip, and their sizes.
pub struct Splitters {
    pub side: PaneSize,
    pub top: PaneSize,
    pub grip: bool,
    pub content: PaneContent,
}

impl Default for Splitters {
    fn default() -> Self {
        Self {
            side: PaneSize::new(160.0),
            top: PaneSize::new(90.0),
            grip: false,
            content: PaneContent::Muted,
        }
    }
}

/// What fills the splitter section's panes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaneContent {
    /// Each pane `bg-muted`, its name centred.
    Muted,
    /// Each pane a scroll area of paragraphs longer than the pane.
    Text,
    /// Each pane a different solid colour, edge to edge.
    Colors,
}

/// Tailwind's sky, amber and emerald 500: far apart in hue and lightness
/// from each other and from the page in both themes.
const PANE_COLORS: [Color32; 3] = [
    Color32::from_rgb(0x0e, 0xa5, 0xe9),
    Color32::from_rgb(0xf5, 0x9e, 0x0b),
    Color32::from_rgb(0x10, 0xb9, 0x81),
];

const PANE_TEXT: [&str; 4] = [
    "A splitter sits between two panes and sizes one of them. Drag it, or Tab to it and use the arrow keys.",
    "This text scrolls inside its own pane, so where the pane ends, the text is cut off by the pane's edge and nothing else.",
    "The line down the middle of a splitter is one point wide. The splitter's hit area around it is six points wide and takes that room in the layout.",
    "Scroll down to see the last paragraph meet the bottom of the pane.",
];

/// shadcn's Resizable demo, a pane beside two stacked ones, with its panes
/// filled as `content` says, so the splitter's line and the room its hit
/// area takes beside it show against what the panes hold.
///
/// ```html
/// <ResizablePanelGroup orientation="horizontal" class="rounded-lg border">
///   <ResizablePanel>One</ResizablePanel>
///   <ResizableHandle withHandle? />
///   <ResizablePanel>
///     <ResizablePanelGroup orientation="vertical">
///       <ResizablePanel>Two</ResizablePanel>
///       <ResizableHandle withHandle? />
///       <ResizablePanel>Three</ResizablePanel>
///     </ResizablePanelGroup>
///   </ResizablePanel>
/// </ResizablePanelGroup>
/// ```
fn splitters_section(s: &mut S<'_, '_>, state: &State) {
    let panes = &state.splitters;
    let (side, top, grip, content) = (panes.side, panes.top, panes.grip, panes.content);
    rows(s, |b| {
        row(b, "grip", |b| {
            b.checkbox("grip", "with_handle()", grip)
                .on_change(|s: &mut State, on| s.splitters.grip = on);
        });
        row_of(b, "panes", LABELS_COLUMN, |b| {
            b.segmented(
                "content",
                content,
                [
                    Choice::new(PaneContent::Muted, "Muted"),
                    Choice::new(PaneContent::Text, "Scrolling text"),
                    Choice::new(PaneContent::Colors, "Colors"),
                ],
            )
            .on_change(|s: &mut State, content| s.splitters.content = content);
        });
        row_of(b, "splitters", LABELS_COLUMN, |b| {
            let t = common::tokens(b.ctx());
            let pane = |b: &mut B<'_, '_>, key: &'static str, fill: Color32, size: Tw| {
                let size = size.min_w_0().min_h_0();
                match content {
                    PaneContent::Muted => {
                        b.div_with_key(
                            key,
                            size.flex().items_center().justify_center().bg(fill),
                            |b| b.text(tw().font_medium(), key),
                        );
                    }
                    PaneContent::Text => {
                        b.scroll(key, size.bg(t.muted)).axis(Axis::Y).children(|s| {
                            s.div(tw().flex().flex_col().gap(2.0).p(3.0), |s| {
                                s.text(tw().font_medium(), key);
                                for paragraph in PANE_TEXT {
                                    s.text(tw(), paragraph);
                                }
                            });
                        });
                    }
                    PaneContent::Colors => {
                        b.div_with_key(key, size.bg(fill), |_| {});
                    }
                }
            };
            let fills = match content {
                PaneContent::Colors => PANE_COLORS,
                PaneContent::Muted | PaneContent::Text => [t.muted; 3],
            };
            b.div_with_key(
                "group",
                tw().flex()
                    .h_px(240.0)
                    .w_full()
                    .rounded_lg()
                    .border(1.0)
                    .border_color(t.border)
                    .overflow_hidden(),
                |b| {
                    pane(b, "One", fills[0], tw().w_px(side.into()).shrink_0());
                    let splitter = b.splitter("side").before(side).range(80.0..=280.0);
                    let splitter = if grip {
                        splitter.with_handle()
                    } else {
                        splitter
                    };
                    splitter
                        .named("Sides")
                        .on_resize(|s: &mut State, size| s.splitters.side = size);
                    b.div(tw().flex().flex_col().flex_1().min_w_0(), |b| {
                        pane(b, "Two", fills[1], tw().h_px(top.into()).shrink_0());
                        let splitter = b.splitter("top").before(top).range(40.0..=180.0);
                        let splitter = if grip {
                            splitter.with_handle()
                        } else {
                            splitter
                        };
                        splitter
                            .named("Top")
                            .on_resize(|s: &mut State, size| s.splitters.top = size);
                        pane(b, "Three", fills[2], tw().flex_1());
                    });
                },
            );
        });
    });
}

/// The first of the table example's invoices.
const INVOICES: [(&str, &str, &str, &str); 3] = [
    ("INV-001", "Paid", "Credit card", "$250.00"),
    ("INV-002", "Pending", "PayPal", "$150.00"),
    ("INV-003", "Unpaid", "Bank transfer", "$350.00"),
];

const MARKDOWN: &str =
    "A paragraph with **strong**, *emphasis* and `inline code`.\n\n- A bullet\n- Another";

/// A table, separators, a splitter between two panes, Markdown and key
/// chips.
fn data_section(s: &mut S<'_, '_>, state: &State) {
    let pane = state.data.pane;
    rows(s, |b| {
        row_of(b, "table", LABELS_COLUMN, |b| {
            b.table("table")
                .named("Invoices")
                .columns([
                    Column::new(Track::auto()),
                    Column::new(Track::auto()),
                    Column::new(Track::fr(1.0)),
                    Column::new(Track::auto()).align(Align::End),
                ])
                .header(|h| {
                    for heading in ["Invoice", "Status", "Method", "Amount"] {
                        h.cell_text(heading);
                    }
                })
                .rows(
                    &INVOICES,
                    |(id, ..)| *id,
                    |row, (id, status, method, amount)| {
                        row.cell(|b| b.text(tw().font_medium(), *id));
                        row.cell_text(*status);
                        row.cell_text(*method);
                        row.cell_text(*amount);
                    },
                )
                .add();
        });
        row_of(b, "separator", LABELS_COLUMN, |b| {
            b.div_with_key("separator", tw().flex().flex_col().gap(2.0).w_full(), |b| {
                b.text(tw(), "Radix Primitives");
                b.separator(Orientation::Horizontal);
                b.div(tw().flex().h_px(20.0).items_center().gap(4.0), |b| {
                    b.text(tw(), "Blog");
                    b.separator(Orientation::Vertical);
                    b.text(tw(), "Docs");
                    b.separator(Orientation::Vertical);
                    b.text(tw(), "Source");
                });
            });
        });
        row_of(b, "splitter", LABELS_COLUMN, |b| {
            let t = common::tokens(b.ctx());
            b.div(
                tw().flex()
                    .h_px(80.0)
                    .w_full()
                    .rounded_md()
                    .border(1.0)
                    .border_color(t.border)
                    .overflow_hidden(),
                |b| {
                    b.div(
                        tw().p(2.0)
                            .w_px(pane.into())
                            .min_w_0()
                            .overflow_hidden()
                            .bg(t.muted),
                        |b| b.text(tw(), "One"),
                    );
                    b.splitter("splitter")
                        .before(pane)
                        .range(80.0..=280.0)
                        .reset_to(140.0)
                        .named("Pane")
                        .on_resize(|s: &mut State, size| s.data.pane = size);
                    b.div(tw().p(2.0).flex_1().min_w_0(), |b| b.text(tw(), "Two"));
                },
            );
        });
        row_of(b, "markdown", LABELS_COLUMN, |b| {
            b.div(tw().w_full(), |b| b.markdown("markdown", MARKDOWN).add());
        });
        row(b, "kbd", |b| {
            b.div_with_key("kbd", tw().flex().items_center().gap(1.0), |b| {
                b.kbd("Ctrl");
                b.kbd("K");
            });
        });
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Compute {
    Kubernetes,
    Machine,
    Bare,
}

/// What the forms section's controls hold.
pub struct Forms {
    pub gain: f64,
    pub mute: bool,
    pub query: String,
    pub compute: Compute,
    pub backups: bool,
    pub shared: bool,
}

impl Default for Forms {
    fn default() -> Self {
        Self {
            gain: 60.0,
            mute: false,
            query: String::new(),
            compute: Compute::Kubernetes,
            backups: false,
            shared: true,
        }
    }
}

/// A form section of labelled rows, fields with icons and the choice cards.
fn forms_section(s: &mut S<'_, '_>, state: &State) {
    let f = &state.forms;
    rows(s, |b| {
        row_of(b, "form section", LABELS_COLUMN, |b| {
            b.div(tw().w_full(), |b| {
                b.form_section("form-section")
                    .title("Audio")
                    .divided()
                    .children(|b| {
                        b.labeled("gain", "Gain", |b| {
                            b.div(tw().w_px(120.0), |b| {
                                b.slider("gain", f.gain, 0.0..=100.0)
                                    .named("Gain")
                                    .on_change(|s: &mut State, v| s.forms.gain = v);
                            });
                        });
                        b.labeled("mute", "Mute", |b| {
                            b.switch_unlabeled("mute", f.mute)
                                .named("Mute")
                                .on_change(|s: &mut State, on| s.forms.mute = on);
                        });
                        b.labeled_text("latency", "Latency", "5.3 ms");
                    });
            });
        });
        row(b, "field, leading icon", |b| {
            b.text_field("field-leading", f.query.clone())
                .named("Search")
                .placeholder("Search")
                .classes(tw().w_full())
                .leading(Icon::new(icons::SEARCH))
                .on_change(|s: &mut State, query| s.forms.query = query);
        });
        row(b, "field, trailing icon", |b| {
            b.text_field("field-trailing", "lucide")
                .named("Clearable")
                .classes(tw().w_full())
                .trailing(Icon::new(icons::CLOSE))
                .on_change(|_: &mut State, _| {});
        });
    });
}

fn cards_section(s: &mut S<'_, '_>, state: &State) {
    let f = &state.forms;
    rows(s, |b| {
        row_of(b, "radio cards", LABELS_COLUMN, |b| {
            b.radio_cards(
                "radio-cards",
                f.compute,
                [
                    Choice::new(Compute::Kubernetes, "Kubernetes")
                        .description("Run GPU workloads on a K8s configured cluster."),
                    Choice::new(Compute::Machine, "Virtual Machine")
                        .description("Access a VM configured cluster to run workloads."),
                    Choice::new(Compute::Bare, "Bare metal")
                        .description("Not available in this region.")
                        .enablement(owned::Enablement::Disabled),
                ],
            )
            .classes(tw().w_full())
            .on_change(|s: &mut State, compute| s.forms.compute = compute);
        });
        row_of(b, "checkbox card", LABELS_COLUMN, |b| {
            b.checkbox("checkbox-card", "Nightly backups", f.backups)
                .card()
                .description("Keep a snapshot of every volume for seven days.")
                .classes(tw().w_full())
                .on_change(|s: &mut State, backups| s.forms.backups = backups);
        });
        row_of(b, "switch card", LABELS_COLUMN, |b| {
            b.switch("switch-card", "Share across devices", f.shared)
                .card()
                .description(
                    "Focus is shared across devices, and turns off when you leave the app.",
                )
                .classes(tw().w_full())
                .on_change(|s: &mut State, shared| s.forms.shared = shared);
        });
    });
}

/// The text style the gallery's layout starts from.
pub fn base_text() -> TextStyle {
    common::base_text(egui::Theme::Light)
}

fn main() -> eframe::Result {
    common::Run::new()
        .size(WINDOW)
        .prepare(prepare)
        .run("controls_gallery", State::default(), view)
}

/// What the button group section's controls hold.
pub struct Groups {
    pub query: String,
    pub amount: String,
    pub currency: Currency,
    pub label: MailLabel,
    pub popover: bool,
    pub follow: bool,
    pub themes: [bool; 3],
    pub snap: bool,
}

impl Default for Groups {
    fn default() -> Self {
        Self {
            query: String::new(),
            amount: String::new(),
            currency: Currency::default(),
            label: MailLabel::default(),
            popover: false,
            follow: false,
            themes: [true, false, false],
            snap: false,
        }
    }
}

/// The currencies of shadcn's select example.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Currency {
    #[default]
    Dollar,
    Euro,
    Pound,
}

impl Currency {
    const ALL: [(Self, &'static str); 3] =
        [(Self::Dollar, "$"), (Self::Euro, "€"), (Self::Pound, "£")];
}

/// The labels of shadcn's demo's "Label As..." submenu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MailLabel {
    #[default]
    Personal,
    Work,
    Other,
}

impl MailLabel {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Personal, "Personal"),
        (Self::Work, "Work"),
        (Self::Other, "Other"),
    ];
}

const GROUP_COLUMN: f32 = 800.0;

/// shadcn's button group examples, a split button with a dropdown menu and
/// a cluster of outline icon toggles divided by their shared borders.
fn button_groups_section(s: &mut S<'_, '_>, state: &State) {
    let g = &state.groups;
    let outline = |b: &mut B<'_, '_>, key: &'static str, label: &'static str| {
        b.button(key, label)
            .variant(variant::OUTLINE)
            .on_click(|s: &mut State| s.owned_clicks += 1);
    };
    rows(s, |b| {
        row_of(b, "demo", GROUP_COLUMN, |b| {
            b.button_group("demo", Orientation::Horizontal, |b| {
                b.button_group("back", Orientation::Horizontal, |b| {
                    b.button(
                        "back",
                        Face::icon(Icon::new(icons::CHEVRON_LEFT), "Go Back"),
                    )
                    .variant(variant::OUTLINE)
                    .size(size::ICON)
                    .on_click(|_: &mut State| {});
                })
                .add();
                b.button_group("file", Orientation::Horizontal, |b| {
                    outline(b, "archive", "Archive");
                    outline(b, "report", "Report");
                })
                .add();
                b.button_group("snooze", Orientation::Horizontal, |b| {
                    outline(b, "snooze", "Snooze");
                    let more = glyphs::icon(b.ctx(), Glyph::Ellipsis);
                    b.dropdown_menu("more", Face::icon(more, "More Options"))
                        .variant(variant::OUTLINE)
                        .with_options(owned::button::Options::new().size(size::ICON))
                        .items(|m| {
                            m.item("read", "Mark as Read").on_click(|_: &mut State| {});
                            m.item("archive", "Archive").on_click(|_: &mut State| {});
                            m.separator();
                            m.item("snooze", "Snooze").on_click(|_: &mut State| {});
                            m.submenu("label", "Label As...", |m| {
                                for (label, name) in MailLabel::ALL {
                                    m.radio_item(("label", name), name, label, g.label)
                                        .on_change(|s: &mut State, label| s.groups.label = label);
                                }
                            });
                            m.separator();
                            m.item("trash", "Trash")
                                .destructive()
                                .on_click(|_: &mut State| {});
                        });
                })
                .add();
            })
            .named("Mail")
            .add();
        });
        row_of(b, "orientation", GROUP_COLUMN, |b| {
            b.div(tw().flex().items_start().gap(3.0), |b| {
                b.button_group("media", Orientation::Vertical, |b| {
                    for (key, icon, name) in [
                        ("plus", icons::PLUS, "Louder"),
                        ("minus", icons::MINUS, "Quieter"),
                    ] {
                        b.button(key, Face::icon(Icon::new(icon), name))
                            .variant(variant::OUTLINE)
                            .size(size::ICON)
                            .on_click(|_: &mut State| {});
                    }
                })
                .named("Media controls")
                .add();
                b.button_group("tools", Orientation::Vertical, |b| {
                    icon_toggles(b, g);
                })
                .named("Tools")
                .add();
            });
        });
        row_of(b, "size", GROUP_COLUMN, |b| {
            b.div(tw().flex().flex_wrap().items_center().gap(3.0), |b| {
                for (key, label, text, icon) in [
                    ("sm", "Small", size::SM, size::ICON_SM),
                    (
                        "default",
                        "Default",
                        eggshell_ui::contract::Size::DEFAULT,
                        size::ICON,
                    ),
                    ("lg", "Large", size::LG, size::ICON_LG),
                ] {
                    b.button_group(("size", key), Orientation::Horizontal, |b| {
                        for word in [label, "Button", "Group"] {
                            b.button(word, word)
                                .variant(variant::OUTLINE)
                                .size(text)
                                .on_click(|_: &mut State| {});
                        }
                        b.button("add", Face::icon(Icon::new(icons::PLUS), "Add"))
                            .variant(variant::OUTLINE)
                            .size(icon)
                            .on_click(|_: &mut State| {});
                    })
                    .add();
                }
            });
        });
        row_of(b, "nested", GROUP_COLUMN, |b| {
            b.button_group("pages", Orientation::Horizontal, |b| {
                b.button_group("numbers", Orientation::Horizontal, |b| {
                    for page in ["1", "2", "3", "4", "5"] {
                        b.button(page, page)
                            .variant(variant::OUTLINE)
                            .size(size::SM)
                            .on_click(|_: &mut State| {});
                    }
                })
                .add();
                b.button_group("steps", Orientation::Horizontal, |b| {
                    for (key, icon, name) in [
                        ("previous", icons::CHEVRON_LEFT, "Previous"),
                        ("next", icons::CHEVRON_RIGHT, "Next"),
                    ] {
                        b.button(key, Face::icon(Icon::new(icon), name))
                            .variant(variant::OUTLINE)
                            .size(size::ICON_SM)
                            .on_click(|_: &mut State| {});
                    }
                })
                .add();
            })
            .named("Pages")
            .add();
        });
        row_of(b, "separator", GROUP_COLUMN, |b| {
            b.button_group("clipboard", Orientation::Horizontal, |b| {
                for (at, word) in ["Copy", "Paste"].into_iter().enumerate() {
                    if at > 0 {
                        owned::button_group::separator(b);
                    }
                    b.button(word, word)
                        .variant(variant::SECONDARY)
                        .size(size::SM)
                        .on_click(|_: &mut State| {});
                }
            })
            .add();
        });
        row_of(b, "split", GROUP_COLUMN, |b| {
            b.div(tw().flex().items_center().gap(3.0), |b| {
                b.button_group("split", Orientation::Horizontal, |b| {
                    b.button("button", "Button")
                        .variant(variant::SECONDARY)
                        .on_click(|_: &mut State| {});
                    owned::button_group::separator(b);
                    b.button("add", Face::icon(Icon::new(icons::PLUS), "Add"))
                        .variant(variant::SECONDARY)
                        .size(size::ICON)
                        .on_click(|_: &mut State| {});
                })
                .add();
                b.button_group("follow", Orientation::Horizontal, |b| {
                    b.button("follow", if g.follow { "Following" } else { "Follow" })
                        .variant(variant::OUTLINE)
                        .on_click(|s: &mut State| s.groups.follow = !s.groups.follow);
                    b.dropdown_menu(
                        "follow-menu",
                        Face::icon(Icon::new(icons::CHEVRON_DOWN), "More follow options"),
                    )
                    .variant(variant::OUTLINE)
                    .with_options(owned::button::Options::new().size(size::ICON))
                    .items(|m| {
                        m.item("mute", "Mute Conversation")
                            .on_click(|_: &mut State| {});
                        m.item("read", "Mark as Read").on_click(|_: &mut State| {});
                        m.item("block", "Block User").on_click(|_: &mut State| {});
                        m.separator();
                        m.item("delete", "Delete Conversation")
                            .destructive()
                            .on_click(|_: &mut State| {});
                    });
                })
                .add();
            });
        });
        row_of(b, "input", GROUP_COLUMN, |b| {
            b.button_group("search", Orientation::Horizontal, |b| {
                b.text_field("query", g.query.clone())
                    .named("Search")
                    .placeholder("Search...")
                    .on_change(|s: &mut State, query| s.groups.query = query);
                b.button("go", Face::icon(Icon::new(icons::SEARCH), "Search"))
                    .variant(variant::OUTLINE)
                    .size(size::ICON)
                    .on_click(|_: &mut State| {});
            })
            .add();
        });
        row_of(b, "text", GROUP_COLUMN, |b| {
            b.button_group("url", Orientation::Horizontal, |b| {
                owned::button_group::text(b, "https://");
                b.text_field("host", "example.com")
                    .named("URL")
                    .on_change(|_: &mut State, _| {});
            })
            .add();
        });
        row_of(b, "select", GROUP_COLUMN, |b| {
            b.button_group("payment", Orientation::Horizontal, |b| {
                b.button_group("amount", Orientation::Horizontal, |b| {
                    b.select("currency", g.currency, Currency::ALL)
                        .named("Currency")
                        .on_change(|s: &mut State, currency| s.groups.currency = currency);
                    b.text_field("amount", g.amount.clone())
                        .named("Amount")
                        .placeholder("10.00")
                        .on_change(|s: &mut State, amount| s.groups.amount = amount);
                })
                .add();
                b.button_group("send", Orientation::Horizontal, |b| {
                    b.button("send", Face::icon(Icon::new(icons::ARROW_RIGHT), "Send"))
                        .variant(variant::OUTLINE)
                        .size(size::ICON)
                        .on_click(|_: &mut State| {});
                })
                .add();
            })
            .add();
        });
        row_of(b, "popover", GROUP_COLUMN, |b| {
            b.button_group("copilot", Orientation::Horizontal, |b| {
                b.button("copilot", "Copilot")
                    .variant(variant::OUTLINE)
                    .on_click(|_: &mut State| {});
                b.button(
                    "copilot-popover",
                    Face::icon(Icon::new(icons::CHEVRON_DOWN), "Open Popover"),
                )
                .variant(variant::OUTLINE)
                .size(size::ICON)
                .on_click(|s: &mut State| s.groups.popover = !s.groups.popover);
                if g.popover {
                    let trigger = b.id_of("copilot-popover");
                    b.overlay("copilot-content")
                        .anchor(Anchor::Node(trigger))
                        .placement(Placement::below().gap(Distance::new(4.0)))
                        .named("Agent Tasks")
                        .on_dismiss(|s: &mut State| s.groups.popover = false)
                        .popover(|s| {
                            s.text(tw().font_medium(), "Agent Tasks");
                            s.text(tw(), "Describe your task in natural language.");
                        });
                }
            })
            .add();
        });
        row_of(b, "icon toggles", GROUP_COLUMN, |b| {
            b.button_group("themes", Orientation::Horizontal, |b| {
                icon_toggles(b, g);
            })
            .named("Themes")
            .add();
        });
    });
}

/// Outline icon toggles whose shared borders divide them, the first on and
/// the last refused with a reason, then a "more" menu.
fn icon_toggles(b: &mut B<'_, '_>, g: &Groups) {
    for (at, glyph, name) in [
        (0, Glyph::Sun, "Light"),
        (1, Glyph::Moon, "Dark"),
        (2, Glyph::Monitor, "System"),
    ] {
        let icon = glyphs::icon(b.ctx(), glyph);
        b.toggle(name, Face::icon(icon, name), g.themes[at])
            .variant(variant::OUTLINE)
            .size(size::ICON)
            .tooltip(name)
            .when(at == 2, |toggle| toggle.refused("Follows the system"))
            .on_change(move |s: &mut State, on| s.groups.themes[at] = on);
    }
    let more = glyphs::icon(b.ctx(), Glyph::Ellipsis);
    b.dropdown_menu("more", Face::icon(more, "More"))
        .variant(variant::OUTLINE)
        .with_options(owned::button::Options::new().size(size::ICON))
        .items(|m| {
            m.checkbox_item("snap", "Snap to guides", g.snap)
                .on_change(|s: &mut State, snap| s.groups.snap = snap);
        });
}

/// What the sidebar section's sidebars hold: the page each has open,
/// whether the inset sidebar's "Playground" and its "Platform" group are
/// open, the docs sidebar's search, how many the parts sidebar's "Add" has
/// added to its small item's count, and whether each frame's sidebar is
/// open, in the sidebar section and in the collapsed one.
pub struct Sidebars {
    pub docs: &'static str,
    pub guide: &'static str,
    pub app: &'static str,
    pub playground: bool,
    pub platform: bool,
    pub parts: &'static str,
    pub search: String,
    pub added: u32,
    pub open: [bool; 4],
    pub collapsed: [bool; 4],
}

impl Default for Sidebars {
    fn default() -> Self {
        Self {
            docs: "Data Fetching",
            guide: "Data Fetching",
            app: "History",
            playground: true,
            platform: true,
            parts: "Default",
            search: String::new(),
            added: 0,
            open: [true; 4],
            collapsed: [false; 4],
        }
    }
}

impl Sidebars {
    /// Whether the sidebar of `frame` on `shelf` is open.
    fn shown(&self, shelf: Shelf, frame: usize) -> Shown {
        Shown::from(self.shelf(shelf)[frame])
    }

    fn shelf(&self, shelf: Shelf) -> &[bool; 4] {
        match shelf {
            Shelf::Open => &self.open,
            Shelf::Collapsed => &self.collapsed,
        }
    }

    fn shelf_mut(&mut self, shelf: Shelf) -> &mut [bool; 4] {
        match shelf {
            Shelf::Open => &mut self.open,
            Shelf::Collapsed => &mut self.collapsed,
        }
    }
}

/// Which section a sidebar frame is in: the one whose sidebars start open,
/// or the one whose sidebars start closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shelf {
    Open,
    Collapsed,
}

/// What a frame's provider tells the state when its sidebar is asked to
/// open or close, for `frame` on `shelf`.
fn open_change((shelf, frame): (Shelf, usize)) -> impl FnOnce(&mut State, bool) + 'static {
    move |s: &mut State, open| s.sidebars.shelf_mut(shelf)[frame] = open
}

/// The size of each of the sidebar section's frames.
const SIDEBAR_FRAME: egui::Vec2 = egui::vec2(484.0, 376.0);

/// The pages of shadcn's `sidebar-01` and `sidebar-03` blocks.
const DOCS: [(&str, &[&str]); 3] = [
    ("Getting Started", &["Installation", "Project Structure"]),
    (
        "Building Your Application",
        &[
            "Routing",
            "Data Fetching",
            "Rendering",
            "Caching",
            "Styling",
        ],
    ),
    (
        "API Reference",
        &["Components", "File Conventions", "Functions"],
    ),
];

/// shadcn's sidebar blocks in four frames: `sidebar-01` on the left,
/// `sidebar-03` floating on the right, both sliding off their edges,
/// `sidebar-07` inset on the left with a folding group and hover actions,
/// and the menu button's sizes, outline, badges and skeletons inset on the
/// right, both narrowing to their icons. Each has a rail and a trigger in
/// its inset's header; on the `Collapsed` shelf they start closed.
fn sidebars_section(s: &mut S<'_, '_>, state: &State, shelf: Shelf) {
    let t = common::tokens(s.ctx());
    let frame = tw()
        .w_px(SIDEBAR_FRAME.x)
        .h_px(SIDEBAR_FRAME.y)
        .shrink_0()
        .border(1.0)
        .border_color(t.border)
        .rounded_px(t.radius.lg())
        .overflow_hidden();
    s.div(tw().flex().flex_wrap().gap(3.0).p(3.0), |b| {
        b.div_with_key("sidebar-01", frame.clone(), |b| {
            docs_sidebar(b, state, (shelf, 0));
        });
        b.div_with_key("sidebar-03", frame.clone(), |b| {
            guide_sidebar(b, state, (shelf, 1));
        });
        b.div_with_key("sidebar-07", frame.clone(), |b| {
            app_sidebar(b, state, (shelf, 2));
        });
        b.div_with_key("parts", frame, |b| parts_sidebar(b, state, (shelf, 3)));
    });
}

/// An inset's header: the sidebar's trigger and a rule beside its page's
/// title, over a rule, as shadcn's blocks'.
fn inset_header(b: &mut B<'_, '_>, title: &str) {
    let t = common::tokens(b.ctx());
    b.div(
        tw().flex()
            .h(12.0)
            .shrink_0()
            .items_center()
            .gap(2.0)
            .border_b(1.0)
            .border_color(t.border)
            .px(4.0),
        |b| {
            b.sidebar_trigger("trigger").classes(tw().ml(-1.0)).add();
            b.separator_with_key("rule", Orientation::Vertical)
                .classes(tw().mr(2.0).h(4.0).self_auto())
                .add();
            b.text(tw().text_sm().font_medium(), title.to_owned());
        },
    );
    b.div(tw().flex().flex_1().flex_col().gap(4.0).p(4.0), |b| {
        for row in 0..3 {
            b.div_with_key(
                row,
                tw().h(12.0).rounded_px(t.radius.xl()).bg(t.muted),
                |_| {},
            );
        }
    });
}

/// A logo's square: an icon on `sidebar-primary`, as shadcn's switchers draw.
fn logo(b: &mut B<'_, '_>, icon: Icon) {
    let t = common::tokens(b.ctx());
    b.div(
        tw().flex()
            .size(8.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded_px(t.radius.lg())
            .bg(t.sidebar_primary)
            .text_color(t.sidebar_primary_foreground),
        |b| b.icon(tw().size(4.0), icon),
    );
}

/// Two lines beside a logo: a title over a muted line.
fn two_lines(b: &mut B<'_, '_>, title: &str, line: &str) {
    b.div(tw().flex().flex_1().min_w_0().flex_col().gap(0.5), |b| {
        b.text(tw().font_medium().truncate(), title.to_owned());
        b.text(tw().text_xs().truncate(), line.to_owned());
    });
}

/// shadcn's `sidebar-01`: a version switcher and a search field over groups
/// of links, on the left.
fn docs_sidebar(b: &mut B<'_, '_>, state: &State, at: (Shelf, usize)) {
    let page = state.sidebars.docs;
    let search = state.sidebars.search.clone();
    let provider = b.sidebar_provider("docs", |p| {
        p.sidebar(move |s| {
            s.header(|b| {
                b.sidebar_menu("switcher", |b| {
                    b.sidebar_menu_item("version", |b| {
                        b.sidebar_menu_button("version", "Documentation")
                            .size(ButtonSize::Large)
                            .content(|b| {
                                logo(b, Icon::new(icons::FILE));
                                two_lines(b, "Documentation", "v1.0.1");
                                b.icon(tw().ml_auto(), Icon::new(icons::CHEVRON_DOWN));
                            })
                            .on_click(|_: &mut State| {});
                    });
                });
                b.text_field("search", search.as_str())
                    .placeholder("Search the docs...")
                    .leading(Icon::new(icons::SEARCH))
                    .size(size::SM)
                    .classes(tw().h(8.0))
                    .named("Search the docs")
                    .on_change(|s: &mut State, text| s.sidebars.search = text);
            });
            s.content("groups", |b| {
                for (title, pages) in DOCS {
                    b.sidebar_group(title, |b| {
                        b.sidebar_menu("pages", |b| {
                            for name in pages.iter().copied() {
                                b.sidebar_menu_item(name, |b| {
                                    b.sidebar_menu_button(name, name)
                                        .is_active(name == page)
                                        .link(format!("#{name}"))
                                        .on_click(move |s: &mut State| s.sidebars.docs = name);
                                });
                            }
                        });
                    })
                    .label(title)
                    .add();
                }
            })
            .add();
        })
        .rail()
        .add();
        p.inset(move |b| inset_header(b, page));
    });
    provider
        .open(state.sidebars.shown(at.0, at.1), open_change(at))
        .add();
}

/// shadcn's `sidebar-03`: one group of sections, each with a sub-menu of
/// links, floating on the right.
fn guide_sidebar(b: &mut B<'_, '_>, state: &State, at: (Shelf, usize)) {
    let page = state.sidebars.guide;
    let provider = b.sidebar_provider("guide", |p| {
        p.inset(move |b| inset_header(b, page));
        p.sidebar(move |s| {
            s.content("sections", |b| {
                b.sidebar_group("sections", |b| {
                    b.sidebar_menu("sections", |b| {
                        for (title, pages) in DOCS {
                            b.sidebar_menu_item(title, |b| {
                                b.sidebar_menu_button(title, title)
                                    .link(format!("#{title}"))
                                    .classes(tw().font_medium())
                                    .on_click(|_: &mut State| {});
                                b.sidebar_menu_sub("pages", |b| {
                                    for name in pages.iter().copied() {
                                        b.sidebar_menu_sub_item(name, |b| {
                                            b.sidebar_menu_sub_button(name, name)
                                                .is_active(name == page)
                                                .link(format!("#{name}"))
                                                .on_click(move |s: &mut State| {
                                                    s.sidebars.guide = name;
                                                });
                                        });
                                    }
                                });
                            });
                        }
                    });
                })
                .add();
            })
            .add();
        })
        .side(sidebar::Side::Right)
        .variant(SidebarVariant::Floating)
        .rail()
        .add();
    });
    provider
        .open(state.sidebars.shown(at.0, at.1), open_change(at))
        .add();
}

/// shadcn's `sidebar-07`: a team over a folding "Platform" group whose
/// "Playground" opens a sub-menu, and projects with actions shown on hover,
/// inset on the left, over its user.
fn app_sidebar(b: &mut B<'_, '_>, state: &State, at: (Shelf, usize)) {
    let g = &state.sidebars;
    let (page, playground, platform) = (g.app, g.playground, g.platform);
    let more = glyphs::icon(b.ctx(), Glyph::Ellipsis);
    let provider = b.sidebar_provider("app", |p| {
        p.sidebar(move |s| {
            s.header(|b| {
                b.sidebar_menu("team", |b| {
                    b.sidebar_menu_item("team", |b| {
                        b.sidebar_menu_button("team", "Acme Inc")
                            .size(ButtonSize::Large)
                            .content(|b| {
                                logo(b, Icon::new(icons::FOLDER));
                                two_lines(b, "Acme Inc", "Enterprise");
                            })
                            .on_click(|_: &mut State| {});
                    });
                });
            });
            s.content("nav", |b| {
                b.sidebar_group("platform", |b| {
                    b.sidebar_menu("platform", |b| {
                        b.sidebar_menu_item("playground", |b| {
                            b.sidebar_menu_button("playground", "Playground")
                                .icon(Icon::new(icons::PLAY))
                                .on_click(move |s: &mut State| {
                                    s.sidebars.playground = !playground;
                                });
                            if playground {
                                b.sidebar_menu_sub("pages", |b| {
                                    for name in ["History", "Settings"] {
                                        b.sidebar_menu_sub_item(name, |b| {
                                            b.sidebar_menu_sub_button(name, name)
                                                .is_active(name == page)
                                                .on_click(move |s: &mut State| {
                                                    s.sidebars.app = name;
                                                });
                                        });
                                    }
                                });
                            }
                        });
                    });
                })
                .label("Platform")
                .collapsible(Shown::from(platform), |s: &mut State, open| {
                    s.sidebars.platform = open;
                })
                .add();
                b.sidebar_group("projects", |b| {
                    b.sidebar_menu("projects", |b| {
                        for name in ["Design Engineering", "Sales & Marketing"] {
                            b.sidebar_menu_item(name, |b| {
                                b.sidebar_menu_button(name, name)
                                    .icon(Icon::new(icons::FOLDER))
                                    .action(
                                        sidebar::Action::menu(more.clone(), "More", |m| {
                                            m.item("view", "View Project").on_click(|_| {});
                                            m.item("share", "Share Project").on_click(|_| {});
                                            m.separator();
                                            m.item("delete", "Delete Project").on_click(|_| {});
                                        })
                                        .show_on_hover(),
                                    )
                                    .on_click(|_: &mut State| {});
                            });
                        }
                    });
                })
                .label("Projects")
                .add();
            })
            .add();
            s.footer(|b| {
                b.sidebar_menu("user", |b| {
                    b.sidebar_menu_item("user", |b| {
                        b.sidebar_menu_button("user", "shadcn")
                            .size(ButtonSize::Large)
                            .content(|b| {
                                let t = common::tokens(b.ctx());
                                b.div(
                                    tw().flex()
                                        .size(8.0)
                                        .shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .rounded_px(t.radius.lg())
                                        .bg(t.muted),
                                    |b| b.text(tw().text_xs(), "CN"),
                                );
                                two_lines(b, "shadcn", "m@example.com");
                            })
                            .on_click(|_: &mut State| {});
                    });
                });
            });
        })
        .variant(SidebarVariant::Inset)
        .collapsible(Collapsible::Icon)
        .rail()
        .add();
        p.inset(move |b| inset_header(b, page));
    });
    provider
        .open(state.sidebars.shown(at.0, at.1), open_change(at))
        .add();
}

/// The menu button's sizes and outline, badges, a group's action that adds
/// to the small item's count, and placeholders, inset on the right.
fn parts_sidebar(b: &mut B<'_, '_>, state: &State, at: (Shelf, usize)) {
    let active = state.sidebars.parts;
    let added = state.sidebars.added;
    let provider = b.sidebar_provider("parts", |p| {
        p.inset(move |b| inset_header(b, active));
        p.sidebar(move |s| {
            s.content("parts", |b| {
                b.sidebar_group("sizes", |b| {
                    b.sidebar_menu("sizes", |b| {
                        for (name, size, badge) in [
                            ("Small", ButtonSize::Small, 3 + added),
                            ("Default", ButtonSize::Default, 24),
                            ("Large", ButtonSize::Large, 128),
                        ] {
                            b.sidebar_menu_item(name, |b| {
                                b.sidebar_menu_button(name, name)
                                    .icon(Icon::new(icons::INFO))
                                    .size(size)
                                    .is_active(name == active)
                                    .badge(badge.to_string())
                                    .on_click(move |s: &mut State| s.sidebars.parts = name);
                            });
                        }
                        b.sidebar_menu_item("outline", |b| {
                            b.sidebar_menu_button("outline", "Outline")
                                .icon(Icon::new(icons::FILE))
                                .outline()
                                .is_active(active == "Outline")
                                .on_click(|s: &mut State| s.sidebars.parts = "Outline");
                        });
                    });
                })
                .label("Sizes")
                .action(Icon::new(icons::PLUS), "Add", |s: &mut State| {
                    s.sidebars.added += 1;
                })
                .add();
                b.sidebar_separator();
                b.sidebar_group("loading", |b| {
                    b.sidebar_menu("loading", |b| {
                        for row in 0..2 {
                            b.sidebar_menu_item(row, |b| {
                                b.sidebar_menu_skeleton(row, Skeleton::IconAndText);
                            });
                        }
                    });
                })
                .label("Loading")
                .add();
            })
            .add();
        })
        .side(sidebar::Side::Right)
        .variant(SidebarVariant::Inset)
        .collapsible(Collapsible::Icon)
        .rail()
        .add();
    });
    provider
        .open(state.sidebars.shown(at.0, at.1), open_change(at))
        .add();
}
