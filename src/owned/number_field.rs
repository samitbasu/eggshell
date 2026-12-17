//! The owned number field: a number edited as text, stepped by the arrow keys.

use std::rc::Rc;

use egui::{Key, WidgetInfo};

use super::number::field::Session;
use super::number::{Edit, Edits, Step, ValueRange, pressed};
use super::options::{Interactive, Options, Validity};
use super::{FieldHooks, OnResponse, Tip, tip_describes, tipped};
use crate::builder::Slot;
use crate::contract::Size;
use crate::focus::{Autofocus, Select};
use crate::overlay_input::Blur;
use crate::owned::text_field::{self, Field};
use crate::{Builder, tw};

/// A number between the ends of a range, edited as text and stepped by the
/// keyboard, drawn from the [`Look`](crate::Look): shadcn's `Input
/// type="number"`, a text field with the input's look and no spin buttons.
/// Start one with [`Builder::number_field`] and finish it with
/// [`on_change`](Self::on_change).
///
/// With the field focused, ArrowUp and ArrowDown step the value. Typed
/// numbers apply as they parse, are clamped to the range, and snap to the
/// step when the field loses focus.
///
/// TODO(prose): a click in the field places the caret; a double click or Tab
/// selects the whole value, as the slider's readout does.
///
/// ```html
/// <input data-slot="input" type="number" inputmode="decimal" class="w-28">
/// ```
///
/// Its shared options come from [`Configure`](crate::owned::options::Configure),
/// [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond), in scope through the
/// [`prelude`](crate::prelude). Its response is the field's.
#[must_use = "a number field is not added until you call `.on_change(..)`"]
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
    /// A number field at `value` within `range`, stepping by [`Step::ONE`].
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

    /// The distance one press of ArrowUp or ArrowDown moves the value.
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
    /// press of ArrowUp or ArrowDown, and once for typing in the
    /// field, from its first change until it loses focus.
    pub fn on_edit(mut self, then: impl Fn(&mut A, Edit) + 'static) -> Self {
        self.edits.set(then);
        self
    }

    /// Takes keyboard focus in its field in the first frame the number field is
    /// built after a frame in which it was not.
    pub fn focus_on_appear(mut self) -> Self {
        self.opts.set_autofocus(Autofocus::OnAppear(Select::None));
        self
    }

    /// TODO(prose): what the number field selects when it takes focus, by any of
    /// [`focus_now`](crate::owned::options::Interactive::focus_now), [`focus_on_open`](crate::owned::options::Interactive::focus_on_open),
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

    /// TODO(prose): marks the number field invalid while `error` is `Some`, as
    /// [`text_field::Chain::invalid`](crate::owned::text_field::Chain::invalid)
    /// does: its group's border and ring turn destructive, because its field
    /// is invalid.
    pub fn invalid(mut self, error: Option<impl Into<String>>) -> Self {
        self.validity = Validity::of(error);
        self
    }

    /// Adds the number field. `set` runs with the new value.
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
            b,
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
        let opts = Options::with_classes(tw().w_px(112.0)).merge(opts);
        let editing = slot.id.with("editing");
        text_field::Chain::of(b, slot, Field::singleline(""), (opts, size, validity)).place(
            move |resolved, _, _, validity, _| {
                let spec = Spec {
                    validity,
                    value,
                    range,
                    step,
                    name: resolved.name.clone().unwrap_or_default(),
                    tooltip: resolved.tooltip.clone(),
                    hooks,
                    edits,
                    autofocus: resolved.autofocus,
                };
                Box::new(move |app, ui, field| spec.run_field(app, ui, field, editing, &*set))
            },
        );
    }
}

/// What a number field acts on.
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
        let shown = text_field::show(ui, &mut text, field);
        let response = tipped(ui, shown, &self.tooltip);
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

impl<A> crate::owned::options::sealed::HasOptions for Chain<'_, '_, A> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A> crate::owned::options::Configure for Chain<'_, '_, A> {}

impl<A> Interactive for Chain<'_, '_, A> {}

impl<A> crate::owned::options::sealed::HasResponses for Chain<'_, '_, A> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.hooks.response
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A number field at `value` within `range`. Assistive technology sees its
    /// field as a `Role::SpinButton` with the range's ends.
    pub fn number_field<K: crate::Key>(
        &mut self,
        key: K,
        value: f64,
        range: impl Into<ValueRange>,
    ) -> Chain<'_, 'f, A> {
        Chain::new(self.reborrow(), key, value, range.into())
    }
}
