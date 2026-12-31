//! The text edit: `egui::TextEdit` as a leaf, with a size the library computes.
//!
//! [`TextEdit`] holds the content that decides its size (the text, a placeholder, the
//! row count) and has a pure `size` from that content, the egui
//! [`Style`](egui::Style) and the text galley: it never runs the widget.
//! `show` places the real egui widget in exactly the leaf's content rect.
//! Use it through [`Builder::widget`](crate::Builder::widget), which keeps the
//! measure and the draw on the same value, or through
//! [`owned::text_field`](crate::owned::text_field):
//!
//! ```
//! # use eggshell_ui::{Builder, tw, widget::TextEdit};
//! # fn view(b: &mut Builder<'_, '_, String>) {
//! b.widget("name", tw(), TextEdit::singleline(""), |name, ui, field| {
//!     field.show(ui, name);
//! });
//! # }
//! ```
//!
//! The field is drawn from the [`Look`]'s input section, mapped onto the
//! node's `Ui` by [`Look::map_input`]; the size reads the same values.
//! `tests/it/sizing.rs` asserts that the size equals what egui allocates when
//! it draws the widget.

use egui::{
    Context, Frame, Margin, NumExt as _, Rect, Response, RichText, TextWrapMode, Ui, Vec2, vec2,
};
use std::marker::PhantomData;
use std::sync::Arc;
use taffy::Size;

use crate::contract::Size as ControlSize;
use crate::sizing::Sizer;
use crate::text::{Numerals, TextAlign};
use crate::{Look, Measure, NodeUi as _, TextStyle, Width};

mod caret;

/// A stock widget the builder can size.
pub trait Stock: Clone + 'static {
    /// The widget's size in `ctx` for text in `text` and controls in
    /// `look`, when `width` is the width it will be given. `None` is the
    /// natural width.
    fn size(&self, ctx: &Context, text: &TextStyle, look: &Arc<Look>, width: Option<Width>)
    -> Vec2;

    /// The size as a leaf's measure: the known or definite width is the
    /// width the widget is given.
    fn measure(&self, m: &Measure<'_>) -> Size<f32> {
        let size = self.size(m.ctx(), m.text(), m.look(), m.width().map(Width::new));
        Size {
            width: size.x,
            height: size.y,
        }
    }
}

/// Gives the widget its accessible name, the `aria-label` of the web.
fn announce(response: &Response, name: Option<&str>) {
    if let Some(name) = name {
        response
            .ctx
            .accesskit_node_builder(response.id, |node| node.set_label(name));
    }
}

/// Tells assistive technology the widget is a `role`, over the one egui's
/// widget gave it.
fn announce_role(response: &Response, role: Option<egui::Role>) {
    if let Some(role) = role {
        response
            .ctx
            .accesskit_node_builder(response.id, |node| node.set_role(role));
    }
}

/// Where a field is put in its leaf's `Ui`, and the margin around its text
/// there that its framing does not draw.
struct Placed {
    rect: Rect,
    margin: Margin,
}

/// How many lines a text edit shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lines {
    /// One line that scrolls sideways.
    Single,
    /// Wrapped text, at least `min` rows tall. With `max`, the field stops
    /// growing at that many rows and scrolls instead.
    Multi {
        /// Rows shown when the text is shorter.
        min: usize,
        /// Rows after which the field scrolls; unbounded when `None`.
        max: Option<usize>,
    },
}

/// What Enter does in a one-line field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Enter {
    /// TODO(prose): submits and gives up focus.
    #[default]
    Submit,
    /// TODO(prose): submits and keeps focus.
    KeepFocus,
}

/// The state of a [`TextEdit`] made by
/// [`singleline`](TextEdit::singleline): one line that scrolls sideways,
/// which alone takes [`on_enter`](TextEdit::on_enter).
///
/// ```
/// use eggshell_ui::widget::{Enter, TextEdit};
///
/// let field = TextEdit::singleline("name").on_enter(Enter::KeepFocus);
/// ```
///
/// Enter in a multi-line field starts a new line, so it takes no
/// `on_enter`:
///
/// ```compile_fail
/// use eggshell_ui::widget::{Enter, TextEdit};
///
/// let field = TextEdit::multiline("notes", 2).on_enter(Enter::KeepFocus);
/// ```
#[derive(Clone, Copy, Debug)]
pub enum SingleLine {}

/// The state of a [`TextEdit`] made by
/// [`multiline`](TextEdit::multiline): wrapped text that grows, which alone
/// takes [`max_rows`](TextEdit::max_rows).
///
/// ```
/// use eggshell_ui::widget::TextEdit;
///
/// let field = TextEdit::multiline("notes", 2).max_rows(6);
/// ```
///
/// A one-line field has one row, so it takes no `max_rows`:
///
/// ```compile_fail
/// use eggshell_ui::widget::TextEdit;
///
/// let field = TextEdit::singleline("name").max_rows(6);
/// ```
#[derive(Clone, Copy, Debug)]
pub enum MultiLine {}

/// Whether a text edit draws its frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Framing {
    Framed,
    Bare,
    /// Bare, over its node's padding box, with the node's side padding as
    /// its own margin.
    Inset,
}

/// `egui::TextEdit`, single- or multi-line, with optional placeholder text.
///
/// Holds the text as it is when the frame is built: the height of a
/// multi-line field follows its content. [`singleline`](Self::singleline)
/// and [`multiline`](Self::multiline) make it in one of its two states,
/// [`SingleLine`] and [`MultiLine`], each with the options that mean
/// something there.
#[derive(Debug)]
pub struct TextEdit<L = SingleLine> {
    text: String,
    placeholder: Option<String>,
    lines: Lines,
    /// Whether a one-line field hides what is typed.
    masked: bool,
    framing: Framing,
    name: Option<String>,
    role: Option<egui::Role>,
    size: ControlSize,
    enter: Enter,
    /// An ARIA state its frame's look takes, such as invalid.
    aria: Option<crate::Aria>,
    frame: crate::owned::input::FramePart,
    /// A framed field's padding before and after its text in place of its
    /// frame's, where icons are drawn over it.
    ends: (Option<f32>, Option<f32>),
    mode: PhantomData<fn() -> L>,
}

impl<L> Clone for TextEdit<L> {
    fn clone(&self) -> Self {
        Self {
            text: self.text.clone(),
            placeholder: self.placeholder.clone(),
            name: self.name.clone(),
            mode: PhantomData,
            ..*self
        }
    }
}

impl TextEdit<SingleLine> {
    /// The egui id of the field, of either state, a leaf's `ui` holds.
    pub fn id_in(ui: &Ui) -> egui::Id {
        field_id(ui)
    }

    /// A one-line field showing `text`.
    pub fn singleline(text: impl Into<String>) -> Self {
        Self::new(text.into(), Lines::Single)
    }

    /// TODO(prose): what Enter does in a one-line field.
    pub fn on_enter(mut self, enter: Enter) -> Self {
        self.enter = enter;
        self
    }
}

impl TextEdit<MultiLine> {
    /// A wrapping field showing `text`, `min` rows tall at least.
    pub fn multiline(text: impl Into<String>, min: usize) -> Self {
        Self::new(text.into(), Lines::Multi { min, max: None })
    }

    /// Stops the field growing at the height of a field `max` rows tall
    /// (egui's `desired_rows`). It scrolls instead.
    pub fn max_rows(mut self, max: usize) -> Self {
        if let Lines::Multi { min, .. } = self.lines {
            self.lines = Lines::Multi {
                min,
                max: Some(max.at_least(min)),
            };
        }
        self
    }
}

impl<L> TextEdit<L> {
    fn new(text: String, lines: Lines) -> Self {
        Self {
            text,
            placeholder: None,
            lines,
            masked: false,
            framing: Framing::Framed,
            name: None,
            role: None,
            size: ControlSize::DEFAULT,
            enter: Enter::Submit,
            aria: None,
            frame: crate::owned::input::FramePart::Input,
            ends: (None, None),
            mode: PhantomData,
        }
    }

    /// This field, its frame read from the sheet's part `frame`.
    #[cfg_attr(
        not(feature = "sidebar"),
        expect(dead_code, reason = "the sidebar's input uses it")
    )]
    pub(crate) fn framed_by(self, frame: crate::owned::input::FramePart) -> Self {
        Self { frame, ..self }
    }

    /// This field, `start` and `end` points of padding before and after
    /// its text where set, in place of its frame's.
    pub(crate) fn padded_ends(self, start: Option<f32>, end: Option<f32>) -> Self {
        Self {
            ends: (start, end),
            ..self
        }
    }

    /// The margin a framed field's text keeps from its frame, whose padding
    /// is `padding`.
    fn margin(&self, padding: Vec2) -> Margin {
        let mut margin = Margin::from(padding);
        if let Some(start) = self.ends.0 {
            margin.left = Margin::from(start).left;
        }
        if let Some(end) = self.ends.1 {
            margin.right = Margin::from(end).right;
        }
        margin
    }

    /// This field, its frame in the look of the ARIA state `aria`.
    pub(crate) fn aria(self, aria: Option<crate::Aria>) -> Self {
        Self { aria, ..self }
    }

    /// The text the field was built with.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// TODO(prose): the style's size the field is drawn and measured at.
    pub fn sized(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn is_single_line(&self) -> bool {
        self.lines == Lines::Single
    }

    pub(crate) fn enter(&self) -> Enter {
        match self.lines {
            Lines::Single => self.enter,
            Lines::Multi { .. } => Enter::Submit,
        }
    }

    /// The accessible name, the equivalent of `aria-label`.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// TODO(prose): the role assistive technology sees, `Role::TextInput` unless set.
    pub fn role(mut self, role: egui::Role) -> Self {
        self.role = Some(role);
        self
    }

    /// Shows dots for what is typed, like a password field. A one-line
    /// field's size does not depend on its text, so the size is unchanged.
    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }

    /// Draws no frame, margin or background: the field is its text, for a
    /// field that sits inside a box of the application's own.
    pub fn bare(mut self) -> Self {
        self.framing = Framing::Bare;
        self
    }

    /// Draws no frame or background, like [`bare`](Self::bare), and spans
    /// its leaf's side padding, with that padding inside the field: a press
    /// there lands in the field, as a press in an HTML input's padding does.
    /// The text sits where a bare field's would.
    pub(crate) fn inset(mut self) -> Self {
        self.framing = Framing::Inset;
        self
    }

    pub(crate) fn is_bare(&self) -> bool {
        self.framing == Framing::Bare
    }

    /// Greyed text shown while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    fn rows(&self) -> usize {
        match self.lines {
            Lines::Single => 1,
            Lines::Multi { min, .. } => min.at_least(1),
        }
    }

    /// Adds the field to `ui`, filling its rect, editing `text`. Focus and
    /// the cursor follow the leaf's identity. The field gives up its focus
    /// when the window loses it.
    ///
    /// The leaf was sized from the text as it was when the frame was built.
    /// A keystroke that changes the field's height asks egui for another
    /// pass, so the frame that is painted is laid out for the new text
    /// instead of showing one row too many or too few for a frame.
    pub fn show(&self, ui: &mut Ui, text: &mut String) -> Response {
        let focus = crate::contract::WindowFocus::of(ui.ctx());
        ui.node_look()
            .map_input_as(ui.style_mut(), (self.frame, self.size, focus), self.aria);
        let joined = match self.framing {
            Framing::Framed => crate::draw::joined(ui),
            Framing::Bare | Framing::Inset => None,
        };
        if let Some((radius, open)) = joined {
            join_frame(ui.style_mut(), radius, open);
        }
        if self.framing != Framing::Framed {
            // egui floors a single-line field at interact_size.y, which
            // map_input set to input.height; a bare field is its leaf's height.
            ui.spacing_mut().interact_size.y = 0.0;
        }
        let rect = ui.max_rect();
        let id = field_id(ui);
        if ui.input(|input| crate::window::blurred(&input.events)) {
            ui.memory_mut(|memory| memory.surrender_focus(id));
        }
        let width = Width::new(rect.width());
        let before = self.fit(&Sizer::for_ui(ui), text, Some(width));
        let before_text = text.clone();
        let node_text = crate::draw::node_text(ui);
        let wraps = self.lines != Lines::Single;
        let mut tabular = |ui: &Ui, buffer: &dyn egui::TextBuffer, wrap_width: f32| {
            let leaf = crate::measure::TextLeaf::plain(ui.ctx(), buffer.as_str(), &node_text);
            ui.ctx()
                .fonts_mut(|fonts| leaf.editing_galley(fonts, wraps.then_some(wrap_width)))
        };
        let mut edit = match self.lines {
            Lines::Single => egui::TextEdit::singleline(text),
            Lines::Multi { .. } => egui::TextEdit::multiline(text).desired_rows(self.rows()),
        }
        .id(id)
        .password(self.masked);
        let placed = self.placed(ui);
        edit = edit.desired_width(placed.rect.width());
        match (self.framing, self.lines) {
            (Framing::Bare, _) => edit = edit.frame(Frame::NONE),
            (Framing::Inset, _) => edit = edit.frame(Frame::NONE.inner_margin(placed.margin)),
            (Framing::Framed, _) => {
                let frame = Sizer::for_ui(ui)
                    .contract
                    .input_frame_as(self.frame, self.size, None);
                let margin = self.margin(frame.padding);
                edit = match focused_frame(ui, id, margin) {
                    Some(focused) => edit.frame(focused),
                    None => edit.margin(margin),
                };
            }
        }
        if self.enter() == Enter::KeepFocus {
            edit = edit.return_key(None);
        }
        if self.lines == Lines::Single {
            edit = edit
                .align(match node_text.align {
                    TextAlign::Left => egui::Align2::LEFT_CENTER,
                    TextAlign::Center => egui::Align2::CENTER_CENTER,
                    TextAlign::Right => egui::Align2::RIGHT_CENTER,
                })
                .min_size(vec2(0.0, rect.height()));
        }
        if node_text.numerals == Numerals::Tabular {
            edit = edit.layouter(&mut tabular);
        }
        if let Some(placeholder) = &self.placeholder {
            edit = edit.hint_text(placeholder.as_str());
        }
        if crate::long_press::takes_pointer(ui.ctx(), id) {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        crate::long_press::hold_drag(ui.ctx(), id);
        let caret = caret::take_over(ui);
        let show = |ui: &mut Ui, edit: egui::TextEdit<'_>| {
            let output = edit.show(ui);
            caret::paint(ui, &output, caret);
            let origin = output.galley_pos - vec2(output.galley.rect.left(), 0.0);
            crate::long_press::place(
                ui,
                output.response.response.id,
                (&output.galley, origin),
                output.cursor_range,
            );
            output.response.response
        };
        let response = match self.lines {
            Lines::Multi { max: Some(_), .. } if before.scrolls() => {
                ui.scope_builder(egui::UiBuilder::new().max_rect(placed.rect), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(id.with("scroll"))
                        .auto_shrink(false)
                        .min_scrolled_height(0.0)
                        .show(ui, |ui| show(ui, edit))
                        .inner
                })
                .inner
            }
            _ => {
                let put = egui::UiBuilder::new().max_rect(placed.rect).layout(
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                );
                ui.scope_builder(put, |ui| show(ui, edit)).inner
            }
        };
        if self.framing == Framing::Framed {
            let frame = ui
                .node_look()
                .input_frame_as(self.frame, self.size, self.aria);
            if frame.sided() {
                frame.paint_sides(ui.painter(), placed.rect, &response);
            } else if let Some((radius, open)) = joined {
                frame.paint_open(ui.painter(), (placed.rect, radius), open, &response);
            }
        }
        if response.has_focus() {
            let copies = if self.masked {
                crate::commands::Copies::No
            } else {
                crate::commands::Copies::Yes
            };
            crate::commands::FieldCan::note(ui.ctx(), id, text, copies);
        }
        crate::draw::drags(ui).claim_first_touch(ui.ctx(), &response);
        crate::long_press::follow(&response);
        announce(&response, self.name.as_deref());
        crate::draw::note_drawn_control(ui, response.id);
        announce_role(&response, self.role);
        if self.lines != Lines::Single
            && response.has_focus()
            && let Some(shell) = crate::shell::shell_or_report(ui, "multiline text-field focus")
        {
            crate::actions::note_multiline_focus(ui.ctx(), &shell.kept, response.id);
        }
        if response.changed() && *text != before_text {
            let after = self.fit(&Sizer::for_ui(ui), text, Some(width));
            if after.size.y != before.size.y {
                ui.ctx().request_discard("text field changed height");
            }
        }
        response
    }

    fn placed(&self, ui: &Ui) -> Placed {
        let content = ui.max_rect();
        match self.framing {
            Framing::Framed | Framing::Bare => Placed {
                rect: content,
                margin: Margin::ZERO,
            },
            Framing::Inset => {
                let padding = crate::draw::padding_box(ui);
                let margin = egui::epaint::MarginF32 {
                    left: (content.left() - padding.left()).round(),
                    right: (padding.right() - content.right()).round(),
                    ..egui::epaint::MarginF32::ZERO
                };
                Placed {
                    rect: Rect::from_x_y_ranges(padding.x_range(), content.y_range()),
                    margin: margin.into(),
                }
            }
        }
    }

    /// An unframed field is as tall as its text.
    fn unframed_floor(&self, sizer: &Sizer<'_>) -> f32 {
        match self.lines {
            Lines::Single => sizer.role_line_height.unwrap_or(0.0),
            Lines::Multi { .. } => 0.0,
        }
    }

    /// The size the field takes with `text` in it, and how tall its text
    /// would be if the cap did not stop it.
    fn fit(&self, sizer: &Sizer<'_>, text: &str, width: Option<Width>) -> Fit {
        let spacing = &sizer.style.spacing;
        let input = sizer.contract.input_frame_as(self.frame, self.size, None);
        let (frame, floor) = match self.framing {
            Framing::Framed => (
                Frame::new().inner_margin(self.margin(input.padding)),
                input.height,
            ),
            Framing::Bare | Framing::Inset => (Frame::NONE, self.unframed_floor(sizer)),
        };
        let margin = frame.total_margin().sum();
        let line = sizer.line_height();
        let allocate = width.map_or(spacing.text_edit_width, f32::from);
        let inner_width = allocate - margin.x;
        let min_inner_height = self.rows() as f32 * line;
        let min_size = vec2(allocate, (min_inner_height + margin.y).at_least(floor));

        let inner = match (&self.placeholder, text.is_empty()) {
            (Some(placeholder), true) => {
                let wrap = match self.lines {
                    Lines::Single => TextWrapMode::Truncate,
                    Lines::Multi { .. } => TextWrapMode::Wrap,
                };
                let placeholder = RichText::new(placeholder.as_str());
                sizer.galley(placeholder.into(), wrap, inner_width).size()
            }
            _ => {
                let galley = text_edit_galley(sizer, text, self.lines, inner_width, line);
                let mut size = galley.size();
                size.y = size.y.at_least(min_inner_height);
                if self.lines == Lines::Single {
                    size.x = size.x.at_most(inner_width);
                }
                size
            }
        };
        let natural = (inner + margin).at_least(min_size);
        let size = match self.lines {
            Lines::Multi { max: Some(max), .. } => natural.at_most(vec2(
                f32::INFINITY,
                (max as f32 * line + margin.y).at_least(min_size.y),
            )),
            _ => natural,
        };
        Fit { natural, size }
    }
}

/// egui's frame for a field joined to its neighbours: their corners, and
/// no stroke where a side is open, which
/// [`paint_open`](crate::owned::input::Frame::paint_open) strokes instead.
fn join_frame(style: &mut egui::Style, radius: egui::CornerRadius, open: crate::Sides<bool>) {
    let any_open = open.top || open.right || open.bottom || open.left;
    let widgets = &mut style.visuals.widgets;
    for widget in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        widget.corner_radius = radius;
        if any_open {
            widget.bg_stroke.color = egui::Color32::TRANSPARENT;
        }
    }
}

/// What a text edit takes, and what it would take without a cap.
struct Fit {
    natural: Vec2,
    size: Vec2,
}

impl Fit {
    /// Whether the cap hides some of the text, which then scrolls.
    fn scrolls(&self) -> bool {
        self.natural.y > self.size.y
    }
}

/// The frame of a framed field that was active last pass, which egui would
/// otherwise stroke in the selection colour, the colour it also paints
/// selected text in.
fn focused_frame(ui: &Ui, id: egui::Id, margin: Margin) -> Option<Frame> {
    let state = ui.ctx().read_response(id)?.widget_state();
    (state == egui::widget_style::WidgetState::Active).then(|| {
        let active = &ui.visuals().widgets.active;
        Frame {
            fill: ui.visuals().text_edit_bg_color(),
            corner_radius: active.corner_radius,
            stroke: active.bg_stroke,
            inner_margin: margin - Margin::from(active.bg_stroke.width),
            ..Frame::NONE
        }
    })
}

impl<L: 'static> Stock for TextEdit<L> {
    fn size(
        &self,
        ctx: &Context,
        text: &TextStyle,
        look: &Arc<Look>,
        width: Option<Width>,
    ) -> Vec2 {
        self.fit(&Sizer::new(ctx, text, look), &self.text, width)
            .size
    }
}

/// The egui id of the field a leaf's `ui` holds.
fn field_id(ui: &Ui) -> egui::Id {
    ui.make_persistent_id("text")
}

/// The galley egui's default text edit layouter makes.
fn text_edit_galley(
    sizer: &Sizer<'_>,
    text: &str,
    lines: Lines,
    wrap_width: f32,
    line_height: f32,
) -> std::sync::Arc<egui::Galley> {
    let font = sizer.font.clone();
    let mut job = match lines {
        Lines::Single => egui::text::LayoutJob::simple_singleline(
            text.to_owned(),
            font,
            egui::Color32::PLACEHOLDER,
        ),
        Lines::Multi { .. } => egui::text::LayoutJob::simple(
            text.to_owned(),
            font,
            egui::Color32::PLACEHOLDER,
            wrap_width,
        ),
    };
    job.keep_trailing_whitespace = true;
    for section in &mut job.sections {
        section.format.line_height = Some(line_height);
    }
    sizer.ctx.fonts_mut(|fonts| fonts.layout_job(job))
}
