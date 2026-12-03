//! The owned stepper: a number field with two buttons that step it.

use std::fmt::Debug;
use std::hash::Hash;
use std::rc::Rc;

use egui::{Key, Role, WidgetInfo};

use super::number::field::Session;
use super::number::{Edit, Edits, Step, ValueRange, pressed};
use super::options::{Configure, Interactive, Options, Resolved, Respond, Validity};
use super::{
    Enablement, FieldHooks, OnResponse, Tip, centered, described, input, text_sized, tip_describes,
    tipped_whole,
};
use crate::builder::Slot;
use crate::contract::{Size, StepperStyle};
use crate::focus::{Autofocus, Select};
use crate::overlay_input::Blur;
use crate::owned::text_field::{self, Field};
use crate::sheet::Key as SheetKey;
use crate::{Builder, Icon, icons, tw};

#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Box,
    Field,
    Addon,
    Decrease,
    Increase,
}

/// A number between the ends of a range, edited as text and stepped by two
/// buttons, drawn from the [`Style`](crate::Style). shadcn has no number
/// field: this is its `InputGroup` with the field as its input and the
/// buttons as `InputGroupButton`s (`ghost`, `icon-xs`) in an addon at its
/// end, decrease then increase, as shadcn's button group example puts minus
/// and plus after a field. Start one with [`Builder::stepper`] and
/// finish it with [`on_change`](Self::on_change).
///
/// With the field focused, ArrowUp and ArrowDown step the value. Typed
/// numbers apply as they parse, are clamped to the range, and snap to the
/// step when the field loses focus. A button is disabled at its end of the
/// range. The buttons are not Tab stops: the keyboard steps in the field.
///
/// TODO(prose): a click in the field places the caret; a double click or Tab
/// selects the whole value, as the slider's readout does.
///
/// ```html
/// <div data-slot="input-group" class="w-28">
///   <input data-slot="input-group-control" inputmode="decimal">
///   <div data-slot="input-group-addon" data-align="inline-end">
///     <button data-slot="input-group-button" data-size="icon-xs">−</button>
///     <button data-slot="input-group-button" data-size="icon-xs">+</button>
///   </div>
/// </div>
/// ```
///
/// Its shared options come from [`Configure`],
/// [`Interactive`] and
/// [`Respond`], in scope through the
/// [`prelude`](crate::prelude). Its response is the field's.
#[must_use = "a stepper is not added until you call `.on_change(..)`"]
pub struct Chain<'a, 'f, A> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    value: f64,
    range: ValueRange,
    step: Step,
    opts: Options,
    size: Option<Size>,
    hooks: FieldHooks<A>,
    edits: Edits<A>,
    validity: Validity,
}

impl<'a, 'f, A: 'static> Chain<'a, 'f, A> {
    /// A stepper at `value` within `range`, stepping by [`Step::ONE`].
    pub(super) fn new<K: crate::Key>(
        b: Builder<'a, 'f, A>,
        key: K,
        value: f64,
        range: ValueRange,
    ) -> Self {
        Self {
            slot: b.slot(&key),
            b,
            value,
            range,
            step: Step::ONE,
            opts: Options::new(),
            size: None,
            hooks: FieldHooks::default(),
            edits: Edits::default(),
            validity: Validity::Valid,
        }
    }

    /// The distance one button press moves the value.
    pub fn step(mut self, step: Step) -> Self {
        self.step = step;
        self
    }

    /// Runs `then` when Enter is pressed in the field.
    pub fn when_submitted(mut self, then: impl Fn(&mut A) + 'static) -> Self {
        self.hooks.submitted(then);
        self
    }

    /// Runs `then` with why, when the field loses focus. Enter blurs it too:
    /// `when_submitted` runs first, then this with [`Blur::Submitted`].
    pub fn when_blurred(mut self, then: impl Fn(&mut A, Blur) + 'static) -> Self {
        self.hooks.blurred(then);
        self
    }

    /// Runs `then` as each edit begins and ends (see [`Edit`]): once for each
    /// press of a button or of an arrow key, and once for typing in the
    /// field, from its first change until it loses focus.
    pub fn on_edit(mut self, then: impl Fn(&mut A, Edit) + 'static) -> Self {
        self.edits.set(then);
        self
    }

    /// Takes keyboard focus in its field in the first frame the stepper is
    /// built after a frame in which it was not.
    pub fn focus_on_appear(mut self) -> Self {
        self.opts.set_autofocus(Autofocus::OnAppear(Select::None));
        self
    }

    /// TODO(prose): what the stepper selects when it takes focus, by any of
    /// [`focus_now`](Interactive::focus_now), [`focus_on_open`](Interactive::focus_on_open),
    /// [`focus_on_appear`](Self::focus_on_appear): with [`Select::All`], typing
    /// replaces the number, as a browser's `input.select()` arranges.
    /// [`Select::None`] until it is set.
    pub fn select_on_focus(mut self, select: Select) -> Self {
        self.opts.set_select(select);
        self
    }

    /// TODO(prose): draws at the style's size `size`, over the one the subtree inherits.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// TODO(prose): marks the stepper invalid while `error` is `Some`, as
    /// [`TextFieldChain::invalid`](crate::owned::text_field::TextFieldChain::invalid)
    /// does: its group's border and ring turn destructive, because its field
    /// is invalid.
    pub fn invalid(mut self, error: Option<impl Into<String>>) -> Self {
        self.validity = Validity::of(error);
        self
    }

    /// Adds the stepper. `set` runs with the new value.
    #[track_caller]
    pub fn on_change(self, set: impl Fn(&mut A, f64) + 'static) {
        self.on_change_with(move |app, _, value| set(app, value));
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, set: impl Fn(&mut A, &egui::Context, f64) + 'static) {
        let set = Rc::new(set);
        let Self {
            mut b,
            slot,
            value,
            range,
            step,
            opts,
            size,
            hooks,
            edits,
            validity,
        } = self;
        let value = range.checked(b.ctx(), slot.id, value);
        let Resolved {
            name,
            classes,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(&mut b, slot.id);
        let style = b.style().clone();
        let stepper = &style.stepper;
        let metrics = *stepper.sizes.lookup(b.ctx(), b.size_of(size));
        let (low, high) = (range.start(), range.end());
        let invalid = validity.key(enablement);
        let spec = Spec {
            validity,
            value,
            range,
            step,
            name: name.unwrap_or_default(),
            tooltip,
            hooks,
            edits,
            autofocus,
        };
        // shadcn has no number field: the stepper is an input group (its
        // one source), the field its input and the buttons its addon's.
        let mut keys = super::input::keys(style.input.sizes.key_for(b.size_of(size)), false);
        keys.push(SheetKey::Attr(STEPPER.0, STEPPER.1));
        if enablement == Enablement::Disabled {
            keys.push(SheetKey::Aria(crate::Aria::Disabled));
        }
        let own = tw().items_center().w_px(112.0);
        let own = match enablement {
            Enablement::Enabled => own,
            Enablement::Disabled => own.inert(),
        };
        let group = b.part(input::GroupPart::Root, &keys, own.merge(classes));
        let tooltip = spec.tooltip.clone();
        let field_box = centered(text_sized(&b, metrics.text))
            .justify_start()
            .grow()
            .min_w_0()
            .h_full();
        let input_size = style.input.sizes.key_for(b.size_of(size));
        let own_button = (input_size != Size::DEFAULT).then_some((metrics.button, metrics.glyph));
        let mut control_keys = super::input::keys(input_size, false);
        control_keys.push(SheetKey::Attr("addon", input::INLINE_END));
        control_keys.push(SheetKey::Attr(STEPPER.0, STEPPER.1));
        control_keys.extend(invalid);
        let control = b.part(
            input::GroupPart::Input,
            &control_keys,
            tw().w_full().min_w_0().h_full(),
        );
        let mut addon_keys = vec![
            SheetKey::Size(input_size),
            SheetKey::Attr("align", input::INLINE_END),
            SheetKey::Attr(STEPPER.0, STEPPER.1),
        ];
        if enablement == Enablement::Disabled {
            addon_keys.push(SheetKey::Aria(crate::Aria::Disabled));
        }
        let addon = b.part(
            input::GroupPart::Addon,
            &addon_keys,
            tw().attr("align", input::INLINE_END),
        );
        let button = |b: &mut Builder<'_, '_, A>, at_end: bool| {
            let disabled = at_end || enablement == Enablement::Disabled;
            let keys: Vec<SheetKey> = match disabled {
                true => vec![SheetKey::Aria(crate::Aria::Disabled)],
                false => Vec::new(),
            };
            let own = tw().sense_click().focusable_none();
            let own = if disabled { own.inert() } else { own };
            let own = match own_button {
                Some((side, glyph)) => own
                    .size_px(side)
                    .descendants(crate::Match::glyph(), |g| g.size_px(glyph)),
                None => own,
            };
            input::group_button(b, &keys).merge(own)
        };
        let (decrease, increase) = (button(&mut b, value <= low), button(&mut b, value >= high));
        let field = Field::singleline("").bare();
        let measured = field.clone();
        b.claim(&slot);
        b.scope_with(&slot, |b| {
            let editing = b.id_of(Node::Field).with("editing");
            b.div_id(Node::Box, group, |b| {
                b.div(field_box, |b| {
                    let spec = spec.clone();
                    let set = set.clone();
                    b.leaf(Node::Field, control, move |m| {
                        text_field::measure(m, &measured)
                    })
                    .open_focus(autofocus.open_focus())
                    .draw_widgets(move |app, ui| spec.run_field(app, ui, &field, editing, &*set));
                });
                b.div_id(Node::Addon, addon, |b| {
                    for (part, classes, icon, steps, label) in [
                        (Node::Decrease, decrease, icons::MINUS, -1, "Decrease"),
                        (Node::Increase, increase, icons::PLUS, 1, "Increase"),
                    ] {
                        let spec = spec.clone();
                        let set = set.clone();
                        let name = format!("{label} {}", spec.name);
                        b.div_id(part, classes, |b| b.glyph(tw(), Icon::new(icon)))
                            .announces(Role::Button)
                            .draw(move |app, ui| {
                                let response =
                                    described(ui, Role::Button, None, name.trim(), &None);
                                tip_describes(&response, &spec.tooltip);
                                if response.clicked() {
                                    spec.edits.once(app, |app| {
                                        let value = spec.step.moved(spec.value, steps, spec.range);
                                        set(app, ui.ctx(), value);
                                    });
                                }
                            });
                    }
                });
            })
            .senses_for(&tooltip)
            .draw(move |_, ui| tipped_whole(ui, &tooltip));
        });
    }
}

/// The key a stepper's group, input and addon carry, for its recorded
/// exceptions.
const STEPPER: (&str, &str) = ("stepper", "true");

/// Writes the stepper's recorded exceptions over a preset's input group: its
/// value inset by its own metrics at each size (#446), and an addon as tall
/// as its buttons. shadcn's addon is `py-1.5` around an `icon-xs` button,
/// 36 pt in an `h-9` group's 34 pt inside its border; CSS lets that overflow
/// unseen, and eggshell's smaller fields are shorter still.
pub(crate) fn write_exceptions(sheet: &mut crate::sheet::Sheet, stepper: &StepperStyle) {
    use crate::sheet::When;
    let marked = || When::always().attr(STEPPER.0, STEPPER.1);
    sheet.rule_when(input::GroupPart::Addon, marked(), |t, _| t.py(0.0));
    for size in stepper.sizes.keys() {
        sheet.rule_when(input::GroupPart::Input, marked().size(size), move |t, k| {
            t.pl_px(value_inset(k, size))
        });
    }
}

/// The inset of a stepper's value at a size: the input's at the default,
/// eggshell's own smaller fields' at the others.
fn value_inset(k: &crate::theme::Tokens, size: Size) -> f32 {
    if size == Size::DEFAULT {
        k.points(k.input_padding.x)
    } else {
        k.points(k.own_input_padding_x)
    }
}

/// What a stepper's field and buttons act on.
struct Spec<A> {
    validity: Validity,
    value: f64,
    range: ValueRange,
    step: Step,
    name: String,
    tooltip: Tip,
    hooks: FieldHooks<A>,
    edits: Edits<A>,
    autofocus: Autofocus,
}

impl<A> Clone for Spec<A> {
    fn clone(&self) -> Self {
        Self {
            validity: self.validity.clone(),
            value: self.value,
            range: self.range,
            step: self.step,
            name: self.name.clone(),
            tooltip: self.tooltip.clone(),
            hooks: self.hooks.clone(),
            edits: self.edits.clone(),
            autofocus: self.autofocus,
        }
    }
}

impl<A> Spec<A> {
    /// Shows the field for a frame: the arrow keys step it, and what is
    /// typed is committed, snapped to the step, by Enter or leaving the
    /// field, and reverted by Escape (see [`Session`]).
    fn run_field(
        &self,
        app: &mut A,
        ui: &mut egui::Ui,
        field: &Field,
        editing: egui::Id,
        set: impl Fn(&mut A, &egui::Context, f64),
    ) {
        let ctx = ui.ctx().clone();
        let set = |app: &mut A, value| set(app, &ctx, value);
        let parse = |text: &str| text.trim().parse::<f64>().ok();
        let (low, high) = (self.range.start(), self.range.end());
        let mut value = self.value;
        let session = Session::of(editing);
        let mut typed = session.typed(ui.ctx());
        if ui.memory(|memory| memory.has_focus(Field::id_in(ui))) {
            let current = typed.as_deref().and_then(parse).unwrap_or(value);
            let steps =
                i32::from(pressed(ui, Key::ArrowUp)) - i32::from(pressed(ui, Key::ArrowDown));
            if steps != 0 {
                value = self.step.moved(current, steps, self.range);
                typed = None;
                session.forget_typed(ui.ctx());
                if session.is_open(ui.ctx()) {
                    set(app, value);
                } else {
                    self.edits.once(app, |app| set(app, value));
                }
            }
        }
        let mut text = typed.unwrap_or_else(|| format!("{value:.*}", self.step.decimals()));
        let response = text_field::show(ui, &mut text, field);
        tip_describes(&response, &self.tooltip);
        self.validity.describe(ui.ctx(), response.id);
        let asked = self.autofocus.apply(ui.ctx(), &response);
        let opening = text_field::Opening::of_number(&response, asked);
        text_field::select_number(ui, &response, &text, opening);
        response.widget_info(|| WidgetInfo {
            label: Some(self.name.clone()),
            ..WidgetInfo::drag_value(ui.is_enabled(), value)
        });
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(low);
            node.set_max_numeric_value(high);
        });
        if response.changed() {
            let shown = format!("{value:.*}", self.step.decimals());
            session.open(app, ui.ctx(), &shown, &self.edits);
            session.keep(ui.ctx(), &text);
        } else if response.lost_focus() {
            let accept = |text: &str| {
                parse(text).map(|number| self.step.snap(self.range.clamp(number), self.range))
            };
            session.close(app, ui, (&text, value), accept, (&self.edits, &set));
        }
        self.hooks.run(app, ui, &response, field.enter());
    }
}

impl<A> Configure for Chain<'_, '_, A> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A> Interactive for Chain<'_, '_, A> {}

impl<A> Respond for Chain<'_, '_, A> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.hooks.response
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A stepper at `value` within `range`. Assistive technology sees its
    /// field as a `Role::SpinButton`, and its buttons as `Role::Button`s named
    /// `"Increase <name>"` and `"Decrease <name>"`.
    pub fn stepper<K: crate::Key>(
        &mut self,
        key: K,
        value: f64,
        range: impl Into<ValueRange>,
    ) -> Chain<'_, 'f, A> {
        Chain::new(self.reborrow(), key, value, range.into())
    }
}
