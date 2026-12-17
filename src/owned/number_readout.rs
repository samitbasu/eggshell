//! The owned number readout: a number shown as text, which a click edits.

use std::rc::Rc;

use super::number::readout::{Format, Parse, Readout, Set};
use super::number::{Edit, Edits, Step, ValueRange};
use super::options::{Interactive, Options, Resolved};
use super::{OnResponse, tipped_whole};
use crate::builder::Slot;
use crate::contract::Size;
use crate::{Builder, tw};

/// TODO(prose): a number shown as text, which a click edits when it is
/// [`editable`](Self::editable): the readout of a slider, without the track.
/// Start one with [`Builder::number_readout`] and finish it with
/// [`on_change`](Self::on_change), or [`add`](Self::add) for one that only
/// shows the value.
///
/// It takes the colour of the text around it.
///
/// ```
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::Builder;
///
/// struct App { gain: f64 }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.number_readout("gain", app.gain, -380.0..=380.0)
///         .format(|v| format!("{v:.1} dB"))
///         .editable(|text| text.trim_end_matches("dB").trim().parse().ok())
///         .named("Gain")
///         .on_change(|app, v| app.gain = v);
/// }
/// ```
///
/// Its shared options come from [`Configure`](crate::owned::options::Configure),
/// [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond), in scope through the
/// [`prelude`](crate::prelude). Its focus and response are those
/// of the button that opens it, or of the field while it is open.
#[must_use = "a number readout is not added until you call `.on_change(..)` or `.add()`"]
pub struct Chain<'a, 'f, A> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    value: f64,
    range: ValueRange,
    step: Step,
    format: Option<Format>,
    parse: Option<Parse>,
    opts: Options,
    size: Option<Size>,
    edits: Edits<A>,
    on_response: OnResponse<A>,
}

impl<'b, 'f, A: 'static> Builder<'b, 'f, A> {
    /// TODO(prose): `value` within `range`, shown as text; see [`Chain`].
    pub fn number_readout<K: crate::Key>(
        &mut self,
        key: K,
        value: f64,
        range: impl Into<ValueRange>,
    ) -> Chain<'_, 'f, A> {
        Chain {
            slot: self.slot(&key),
            b: self.reborrow(),
            value,
            range: range.into(),
            step: Step::ONE,
            format: None,
            parse: None,
            opts: Options::new(),
            size: None,
            edits: Edits::default(),
            on_response: OnResponse::default(),
        }
    }
}

impl<A: 'static> Chain<'_, '_, A> {
    /// TODO(prose): the value as `format` writes it; the step's decimals until then.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// TODO(prose): a click edits the value as text that `parse` reads. Enter
    /// or leaving the field commits it, clamped to the range and snapped to
    /// the step; Escape reverts it.
    pub fn editable(mut self, parse: impl Fn(&str) -> Option<f64> + 'static) -> Self {
        self.parse = Some(Rc::new(parse));
        self
    }

    /// TODO(prose): the distance between the values a typed one snaps to.
    pub fn step(mut self, step: Step) -> Self {
        self.step = step;
        self
    }

    /// TODO(prose): the size of the field it opens into, over the one the subtree inherits.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Runs `then` as each edit begins and ends (see [`Edit`]): Began as it
    /// opens, Ended as it closes, the value set between.
    pub fn on_edit(mut self, then: impl Fn(&mut A, Edit) + 'static) -> Self {
        self.edits.set(then);
        self
    }

    /// Adds it. `set` runs with the value typed in it.
    #[track_caller]
    pub fn on_change(self, set: impl Fn(&mut A, f64) + 'static) {
        self.on_change_with(move |app, _, value| set(app, value));
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, set: impl Fn(&mut A, &egui::Context, f64) + 'static) {
        self.finish(Rc::new(set));
    }

    /// Adds it, showing the value only.
    #[track_caller]
    pub fn add(mut self) {
        self.parse = None;
        self.finish(Rc::new(|_: &mut A, _: &egui::Context, _| {}));
    }

    #[track_caller]
    fn finish(self, set: Set<A>) {
        let Self {
            mut b,
            slot,
            value,
            range,
            step,
            format,
            parse,
            opts,
            size,
            edits,
            on_response,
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
        let readout = Readout {
            value,
            format,
            parse,
            step,
            origin: range.start(),
            reach: range,
            name: name.unwrap_or_default(),
            enablement,
            text: tw(),
            paint: None,
            size: b.size_of(size),
            describes: tooltip.clone(),
            autofocus,
        };
        let wrapper = tw().flex().items_center().merge(classes);
        b.div_in(&slot, wrapper, |b| readout.show(b, set, edits, on_response))
            .senses_for(&tooltip)
            .draw(move |_, ui| tipped_whole(ui, &tooltip));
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
        &mut self.on_response
    }
}
