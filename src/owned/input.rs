//! The input family's parts, and the sheet rules that give them today's
//! [`InputLook`] look.
//!
//! TODO(#446): these rules are written from the values `InputLook` holds, as
//! the step that moves the mechanism onto the sheet; the generated rules of
//! shadcn's `cn-input` and `cn-input-group` replace them.

use egui::{Color32, Vec2};

use crate::contract::{InputLook, Size};
use crate::rule::{Value, k};
use crate::sheet::{Key, Sheet, when};
use crate::theme::{ShadcnStyle, Tokens};
use crate::{Aria, Match, Sides, Tw};

/// TODO(prose): the anatomy of a text field: shadcn's `input`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the field.
    Root,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "input.tsx";

    fn slot(self) -> &'static str {
        "input"
    }
}

/// The part of the sheet a text field's frame is read from: the input's
/// own, or a part that renders an input over classes of its own, as
/// shadcn's `SidebarInput` does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FramePart {
    #[default]
    Input,
    #[cfg(feature = "sidebar")]
    Sidebar,
}

impl FramePart {
    /// The part's classes for `keys` in `sheet`.
    pub(crate) fn resolve(self, sheet: &Sheet, keys: &[Key], tokens: &Tokens) -> Tw {
        match self {
            Self::Input => sheet.resolve(Part::Root, keys, tokens),
            #[cfg(feature = "sidebar")]
            Self::Sidebar => sheet.resolve(crate::owned::sidebar::Part::Input, keys, tokens),
        }
    }

    /// The part's classes for `keys` in `b`'s look, as
    /// [`Builder::resolved_part`](crate::Builder) resolves them.
    pub(crate) fn resolved<A: 'static>(
        self,
        b: &mut crate::Builder<'_, '_, A>,
        keys: &[Key],
    ) -> Tw {
        match self {
            Self::Input => b.resolved_part(Part::Root, keys),
            #[cfg(feature = "sidebar")]
            Self::Sidebar => b.resolved_part(crate::owned::sidebar::Part::Input, keys),
        }
    }
}

/// TODO(prose): the anatomy of a box that holds a field and what goes beside it: shadcn's `input-group`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum GroupPart {
    /// TODO(prose): the box.
    Root,
    /// TODO(prose): what sits beside the field.
    Addon,
    /// TODO(prose): a button in an addon.
    Button,
    /// TODO(prose): text in an addon.
    Text,
    /// TODO(prose): the field inside the box.
    Input,
    /// TODO(prose): a multi-line field inside the box.
    Textarea,
}

impl crate::sheet::Part for GroupPart {
    const SOURCE: &'static str = "input-group.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "input-group",
            Self::Addon => "input-group-addon",
            Self::Button => "input-group-button",
            Self::Text => "input-group-text",
            Self::Input => "input-group-control",
            Self::Textarea => "input-group-textarea",
        }
    }
}

/// The keys of a field or group of `size`, disabled or not.
pub(crate) fn keys(size: Size, enablement: super::Enablement) -> Vec<Key> {
    let mut keys = vec![Key::Size(size)];
    if enablement == super::Enablement::Disabled {
        keys.push(Key::Aria(Aria::Disabled));
    }
    keys
}

/// Writes the input's recorded exceptions (#446) over the generated look,
/// at the sheet's current layer: the sizes other than the default keep their
/// metrics, and Maia's and Luma's
/// groups around a textarea are `rounded-xl` and `rounded-2xl`.
pub(crate) fn write_exceptions(sheet: &mut Sheet, input: &InputLook, style: ShadcnStyle) {
    write_size_exceptions(sheet, input);
    write_textarea_exception(sheet, style);
}

/// Maia's group is `has-[textarea]:rounded-xl` (`style-maia.css` 1395) and
/// Luma's `has-[textarea]:rounded-2xl` (`style-luma.css` 299), whose variant
/// the importer cannot map yet; the group's textarea is its
/// `input-group-textarea` part.
fn write_textarea_exception(sheet: &mut Sheet, style: ShadcnStyle) {
    sheet.rule(GroupPart::Root, |t| match style {
        #[cfg(feature = "style-vega")]
        ShadcnStyle::Vega => t,
        #[cfg(feature = "style-nova")]
        ShadcnStyle::Nova => t,
        #[cfg(feature = "style-maia")]
        ShadcnStyle::Maia => t.has(
            Match::any().with_slot(crate::sheet::Part::slot(GroupPart::Textarea)),
            |b| b.rounded_px(k::radius.xl()),
        ),
        #[cfg(feature = "style-lyra")]
        ShadcnStyle::Lyra => t,
        #[cfg(feature = "style-mira")]
        ShadcnStyle::Mira => t,
        #[cfg(feature = "style-luma")]
        ShadcnStyle::Luma => t.has(
            Match::any().with_slot(crate::sheet::Part::slot(GroupPart::Textarea)),
            |b| b.rounded_px(k::radius.xl2()),
        ),
        #[cfg(feature = "style-sera")]
        ShadcnStyle::Sera => t,
        #[cfg(feature = "style-rhea")]
        ShadcnStyle::Rhea => t,
    });
}

/// Writes `input`'s sizes other than its default as rules over the generated
/// look: shadcn draws one field per style, and eggshell's smaller fields are
/// its own (a recorded exception, #446). Their control's text, their addons'
/// icons and the `icon_gap` between an icon and the text follow each size's
/// metrics; their height and padding are the preset's.
fn write_size_exceptions(sheet: &mut Sheet, input: &InputLook) {
    let default = input.sizes.default_key();
    // The default size keeps the generated look. Naming it says so, for the
    // check that a size its parts' rules leave out is a mistake.
    let keeps = when().size(default);
    sheet.rule_when(Part::Root, keeps, |t| t);
    #[cfg(feature = "sidebar")]
    sheet.rule_when(crate::owned::sidebar::Part::Input, keeps, |t| t);
    sheet.rule_when(GroupPart::Root, keeps, |t| t);
    sheet.rule_when(GroupPart::Input, keeps, |t| t);
    sheet.rule_when(GroupPart::Addon, keeps, |t| t);
    for size in input.sizes.keys().filter(|size| *size != default) {
        let m = *input.sizes.get(size);
        let when = when().size(size);
        if let Some(text) = m.text {
            sheet.rule_when(GroupPart::Input, when, move |t| {
                t.text_px(f32::from(text.size))
                    .leading_px(f32::from(text.line_height))
            });
        }
        let (icon, gap) = addon_icon(size);
        sheet.rule_when(GroupPart::Addon, when, |t| {
            t.children(Match::icon(), |g| g.size_px(icon))
        });
        sheet.rule_when(GroupPart::Input, when.attr("addon", INLINE_START), |t| {
            t.pl_px(&gap)
        });
        sheet.rule_when(GroupPart::Input, when.attr("addon", INLINE_END), |t| {
            t.pr_px(gap)
        });
    }
}

/// The side of an addon's icon and its gap to the control's text at a size
/// other than the default: eggshell's own smaller fields.
fn addon_icon(size: Size) -> (Value<f32>, Value<f32>) {
    use crate::theme::size;
    match size {
        s if s == size::XS => (k::points(3.0), k::points(1.5)),
        s if s == size::SM => (k::points(3.5), k::points(1.5)),
        _ => (k::points(4.0), k::points(2.0)),
    }
}

/// An input group's addon holding what `body` builds: shadcn's
/// `InputGroupAddon`, `cursor-text`, whose click focuses the group's text
/// field `field` (its slot's id) with its caret kept, as `input.focus()`
/// does. An addon of buttons leaves the clicks to them and is not built
/// with this.
pub(crate) fn addon<'f, A: 'static, K: crate::Key>(
    b: &mut crate::Builder<'_, 'f, A>,
    key: K,
    classes: Tw,
    field: egui::Id,
    body: impl FnOnce(&mut crate::Builder<'_, 'f, A>),
) {
    use crate::NodeUi as _;
    let classes = classes.sense_click().focusable_none();
    b.div_with_key(key, classes, body).draw(move |_, ui| {
        let response = ui.node_response();
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        if response.clicked() {
            ui.data_mut(|data| data.insert_temp(clicked_key(field), AddonClicked));
            ui.ctx().request_repaint();
        }
    });
}

/// Gives the text field `field` the focus if an [`addon`] of its group was
/// clicked. Called after the field is shown: a request before would lose
/// to the press, which egui counts as a click elsewhere.
pub(crate) fn focus_from_addon(ui: &egui::Ui, field: egui::Id, response: &egui::Response) {
    let clicked = ui.data_mut(|data| data.remove_temp::<AddonClicked>(clicked_key(field)));
    if clicked.is_some() {
        response.request_focus();
    }
}

fn clicked_key(field: egui::Id) -> egui::Id {
    field.with("addon-clicked")
}

/// An addon of a text field's group was clicked, and the field is to take
/// the focus.
#[derive(Clone, Copy, Default)]
struct AddonClicked;

/// Where an addon sits in its group, and so the side of the control it is
/// on, as shadcn's `data-align` says.
pub(crate) const INLINE_START: &str = "inline-start";
pub(crate) const INLINE_END: &str = "inline-end";

/// What a text field's own frame is drawn with, read from the sheet. A
/// side a state's border leaves out keeps its rest colour.
pub(crate) struct Frame {
    pub fill: Option<Color32>,
    pub rest: Sides<Option<Color32>>,
    pub hover: Sides<Option<Color32>>,
    pub focused: Sides<Option<Color32>>,
    pub text: Option<Color32>,
    pub border_width: f32,
    pub radius: u8,
    /// A one-line field's height; a taller field's text sets its height.
    pub height: f32,
    pub padding: Vec2,
}

impl Frame {
    pub(crate) fn of(classes: &Tw, tokens: &Tokens) -> Self {
        use crate::builder::length_px;
        use crate::tw::State;
        let width = classes.layout.border.left.into_raw();
        let layout = classes.layout_at(tokens.spacing);
        let rest = classes.paint.border_colors;
        let over = |state: Sides<Option<Color32>>| Sides {
            top: state.top.or(rest.top),
            right: state.right.or(rest.right),
            bottom: state.bottom.or(rest.bottom),
            left: state.left.or(rest.left),
        };
        Self {
            height: length_px(layout.size.height.into_raw()),
            padding: Vec2::new(
                length_px(layout.padding.left.into_raw()),
                length_px(layout.padding.top.into_raw()),
            ),
            fill: classes.paint.background,
            rest,
            hover: over(classes.variant_border(State::Hover)),
            focused: over(classes.variant_border(State::Focus)),
            text: classes.text.color,
            border_width: width.value(),
            radius: classes.paint_at(tokens.radius).radius.nw,
        }
    }

    /// Whether some state's sides differ in colour, as an underlined
    /// field's do. egui strokes its frame in one colour, so such a frame
    /// is painted by [`paint_sides`](Self::paint_sides) instead.
    pub(crate) fn sided(&self) -> bool {
        [self.rest, self.hover, self.focused].iter().any(|sides| {
            sides.right != sides.top || sides.bottom != sides.top || sides.left != sides.top
        })
    }

    /// Strokes the border of `rect`, rounded at `radius`, in the colour of
    /// the state `response` is in, but for its `open` sides: a field joined
    /// to its neighbours, whose corners beside an open side are square.
    pub(crate) fn paint_open(
        &self,
        painter: &egui::Painter,
        (rect, radius): (egui::Rect, egui::CornerRadius),
        open: crate::Sides<bool>,
        response: &egui::Response,
    ) {
        if !(open.top || open.right || open.bottom || open.left) {
            return;
        }
        let sides = if response.has_focus() {
            self.focused
        } else if response.hovered() {
            self.hover
        } else {
            self.rest
        };
        let Some(color) = sides.top.filter(|color| color.a() > 0) else {
            return;
        };
        let w = self.border_width;
        let past = |is_open: bool| if is_open { w } else { 0.0 };
        let stroked = egui::Rect::from_min_max(
            rect.min - egui::vec2(past(open.left), past(open.top)),
            rect.max + egui::vec2(past(open.right), past(open.bottom)),
        );
        painter
            .with_clip_rect(rect.intersect(painter.clip_rect()))
            .rect_stroke(
                stroked,
                radius,
                egui::Stroke::new(w, color),
                egui::StrokeKind::Inside,
            );
    }

    /// Paints the border of `rect` in the colours of the state `response`
    /// is in, side by side.
    pub(crate) fn paint_sides(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        response: &egui::Response,
    ) {
        use egui::{Rect, pos2};
        let sides = if response.has_focus() {
            self.focused
        } else if response.hovered() {
            self.hover
        } else {
            self.rest
        };
        let w = self.border_width;
        let (min, max) = (rect.min, rect.max);
        for (strip, color) in [
            (Rect::from_min_max(min, pos2(max.x, min.y + w)), sides.top),
            (Rect::from_min_max(pos2(max.x - w, min.y), max), sides.right),
            (
                Rect::from_min_max(pos2(min.x, max.y - w), max),
                sides.bottom,
            ),
            (Rect::from_min_max(min, pos2(min.x + w, max.y)), sides.left),
        ] {
            if let Some(color) = color.filter(|color| color.a() > 0) {
                painter.rect_filled(strip, 0.0, color);
            }
        }
    }
}

/// TODO(prose): eggshell's smaller fields, which shadcn does not draw: a `sm`
/// field a unit shorter than the preset's controls and a `xs` one three, each
/// with its own inline padding, over the generated look.
pub(crate) fn write_field_sizes(sheet: &mut Sheet) {
    use crate::theme::size;
    for (size, height, padding_x) in [
        (
            size::SM,
            k::control_units.offset(-1.0),
            k::own_input_padding_x,
        ),
        (
            size::XS,
            k::control_units.offset(-3.0),
            k::own_input_padding_x.offset(-1.0).max(0.0),
        ),
    ] {
        let when = when().size(size);
        sheet.rule_when(Part::Root, when, |c| c.h(&height).px(&padding_x));
        #[cfg(feature = "sidebar")]
        sheet.rule_when(crate::owned::sidebar::Part::Input, when, |c| {
            c.h(&height).px(&padding_x)
        });
        sheet.rule_when(GroupPart::Root, when, |c| c.h(&height));
        sheet.rule_when(GroupPart::Input, when, |c| c.px(&padding_x));
        sheet.rule_when(GroupPart::Addon, when.attr("align", "inline-start"), |c| {
            c.pl(&padding_x)
        });
        sheet.rule_when(GroupPart::Addon, when.attr("align", "inline-end"), |c| {
            c.pr(&padding_x)
        });
    }
    sheet.rule_when(Part::Root, when().size(size::XS), |c| c.py(0.5));
    #[cfg(feature = "sidebar")]
    sheet.rule_when(
        crate::owned::sidebar::Part::Input,
        when().size(size::XS),
        |c| c.py(0.5),
    );
}
