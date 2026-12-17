//! What the checkbox, the switch and the toggle share: a chain over a
//! control that shows one of two values, and for the checkbox and the
//! switch, the state of a control beside its label or in a card.

use std::marker::PhantomData;
use std::rc::Rc;

use egui::{Context, Id};

use super::options::{Configure, Interactive, Options, Resolved, Respond, Validity};
use super::{
    BoolValues, Card, CardForm, Enablement, Form, Mark, OnResponse, RowForm, Tip, choice_card,
    choice_label,
};
use crate::builder::Slot;
use crate::contract::Size;
use crate::focus::Autofocus;
use crate::{Builder, Tw};

/// A chain over a control that shows `current`, one of two values: `true`
/// or `false` for a `bool`, or those of [`values`](Self::values). A click
/// passes the other value to `on_change`. The checkbox, the switch and the
/// toggle chains are this over their own control.
#[must_use = "a checkbox, switch or toggle is not added until you call `.on_change(..)`"]
pub struct TwoValued<C, T, V = BoolValues> {
    pub(super) control: C,
    pub(super) current: T,
    pub(super) values: V,
}

impl<C, T> TwoValued<C, T> {
    pub(super) fn new(control: C, current: T) -> Self {
        Self {
            control,
            current,
            values: BoolValues,
        }
    }

    /// The values the control moves between: `off` when off and `on` when on.
    pub fn values(self, off: T, on: T) -> TwoValued<C, T, [T; 2]> {
        TwoValued {
            control: self.control,
            current: self.current,
            values: [off, on],
        }
    }
}

impl<C: Control> TwoValued<C, bool> {
    /// Adds the control. `on_change` runs with the new value when it is
    /// clicked, or activated with Space or Enter.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut C::App, bool) + 'static) {
        self.values(false, true).on_change(on_change);
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, on_change: impl Fn(&mut C::App, &Context, bool) + 'static) {
        self.values(false, true).on_change_with(on_change);
    }
}

impl<C: Control, T: Copy + PartialEq + 'static> TwoValued<C, T, [T; 2]> {
    /// Adds the control. `on_change` runs with the new value when it is
    /// clicked, or activated with Space or Enter.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut C::App, T) + 'static) {
        self.on_change_with(move |app, _, value| on_change(app, value));
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, on_change: impl Fn(&mut C::App, &Context, T) + 'static) {
        let (mark, toggled) = flip(self.values, self.current);
        self.control
            .finish(mark, Rc::new(move |app, ctx| on_change(app, ctx, toggled)));
    }
}

/// The mark of `current` among the two `[off, on]` values, and the value a
/// click moves to.
pub(super) fn flip<T: Copy + PartialEq>([off, on]: [T; 2], current: T) -> (Mark, T) {
    if current == on {
        (Mark::On, off)
    } else {
        (Mark::Off, on)
    }
}

/// A control a [`TwoValued`] chain adds: the checkbox's, the switch's or
/// the toggle's.
pub trait Control: sealed::Sealed {
    /// The application the control's handler changes.
    type App;

    /// Adds the control showing `mark`, running `on_toggle` when it is
    /// clicked.
    #[doc(hidden)]
    #[track_caller]
    fn finish(self, mark: Mark, on_toggle: Toggle<Self::App>);
}

pub(super) mod sealed {
    pub trait Sealed {}
}

impl<A, X, F> sealed::Sealed for Checkable<'_, '_, A, X, F> {}

impl<A> sealed::Sealed for super::button::Chain<'_, '_, A> {}

/// What a click on a two-valued control runs.
pub(super) type Toggle<A> = Rc<dyn Fn(&mut A, &Context)>;

impl<C: Configure, T, V> crate::owned::options::sealed::HasOptions for TwoValued<C, T, V> {
    fn options(&mut self) -> &mut Options {
        self.control.options()
    }
}

impl<C: Configure, T, V> crate::owned::options::Configure for TwoValued<C, T, V> {}

impl<C: Interactive, T, V> Interactive for TwoValued<C, T, V> {}

impl<C: Respond, T, V> crate::owned::options::sealed::HasResponses for TwoValued<C, T, V> {
    type App = C::App;

    fn responses(&mut self) -> &mut OnResponse<C::App> {
        self.control.responses()
    }
}

/// A checkbox or switch being configured: a control beside its label, or
/// in a card. `own` holds what only one of them has: nothing for a
/// checkbox, the [`Track`](super::switch::Track) for a switch. `F` is
/// [`RowForm`] or, after [`card`](TwoValued::card), [`CardForm`].
pub struct Checkable<'a, 'f, A, X, F = RowForm> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    label: Option<String>,
    description: Option<String>,
    form: Form,
    opts: Options,
    validity: Validity,
    size: Option<Size>,
    on_response: OnResponse<A>,
    pub(super) own: X,
    shape: PhantomData<fn() -> F>,
}

impl<'a, 'f, A: 'static, X> Checkable<'a, 'f, A, X> {
    pub(super) fn new<K: crate::Key>(
        b: Builder<'a, 'f, A>,
        key: K,
        label: Option<String>,
        own: X,
    ) -> Self {
        Self {
            slot: b.slot(&key),
            b,
            label,
            description: None,
            form: Form::Row,
            opts: Options::new(),
            validity: Validity::Valid,
            size: None,
            on_response: OnResponse::default(),
            own,
            shape: PhantomData,
        }
    }
}

impl<'a, 'f, A: 'static, X, F> Checkable<'a, 'f, A, X, F> {
    /// Resolves the options, as the control is added.
    pub(super) fn settle(self) -> Settled<'a, 'f, A, X> {
        let Self {
            mut b,
            slot,
            label,
            description,
            form,
            opts,
            validity,
            size,
            on_response,
            own,
            shape: _,
        } = self;
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(&mut b, slot.id);
        // A card's label is drawn before the control it holds, so the
        // control names itself by the card's title.
        let name = match form {
            Form::Row => name.unwrap_or_default(),
            Form::Card => name.or_else(|| label.clone()).unwrap_or_default(),
        };
        Settled {
            size: b.size_of(size),
            b,
            slot,
            validity,
            on_response,
            own,
            name,
            tooltip,
            autofocus,
            face: Face {
                form,
                label,
                description,
                caller,
                enablement,
            },
        }
    }
}

impl<A, T, V, X, F> TwoValued<Checkable<'_, '_, A, X, F>, T, V> {
    /// TODO(prose): marks the control invalid while `error` is `Some`, as
    /// [`text_field::Chain::invalid`](crate::owned::text_field::Chain::invalid)
    /// does: its border and ring turn destructive, and so does its field's label.
    pub fn invalid(mut self, error: Option<impl Into<String>>) -> Self {
        self.control.validity = Validity::of(error);
        self
    }

    /// TODO(prose): draws at the style's size `size`, over the one the subtree inherits.
    pub fn size(mut self, size: Size) -> Self {
        self.control.size = Some(size);
        self
    }
}

impl<'a, 'f, A, T, V, X> TwoValued<Checkable<'a, 'f, A, X>, T, V> {
    /// TODO(prose): draws the control as a choice card: the label holds it,
    /// the control after the label and the description, and a click
    /// anywhere on the card toggles it. It returns the chain as
    /// [`CardForm`], which alone takes [`description`](Self::description).
    pub fn card(self) -> TwoValued<Checkable<'a, 'f, A, X, CardForm>, T, V> {
        let c = self.control;
        TwoValued {
            control: Checkable {
                b: c.b,
                slot: c.slot,
                label: c.label,
                description: c.description,
                form: Form::Card,
                opts: c.opts,
                validity: c.validity,
                size: c.size,
                on_response: c.on_response,
                own: c.own,
                shape: PhantomData,
            },
            current: self.current,
            values: self.values,
        }
    }
}

impl<A, T, V, X> TwoValued<Checkable<'_, '_, A, X, CardForm>, T, V> {
    /// TODO(prose): the text under a card's label.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.control.description = Some(text.into());
        self
    }
}

impl<A, X, F> crate::owned::options::sealed::HasOptions for Checkable<'_, '_, A, X, F> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, X, F> crate::owned::options::Configure for Checkable<'_, '_, A, X, F> {}

impl<A, X, F> Interactive for Checkable<'_, '_, A, X, F> {}

impl<A, X, F> crate::owned::options::sealed::HasResponses for Checkable<'_, '_, A, X, F> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

/// A checkbox or switch with its options resolved, ready to draw.
pub(super) struct Settled<'a, 'f, A, X> {
    pub(super) b: Builder<'a, 'f, A>,
    pub(super) slot: Slot,
    pub(super) validity: Validity,
    pub(super) size: Size,
    pub(super) on_response: OnResponse<A>,
    pub(super) own: X,
    /// The control's accessible name.
    pub(super) name: String,
    pub(super) tooltip: Tip,
    pub(super) autofocus: Autofocus,
    pub(super) face: Face,
}

/// What the row or the card around a checkbox or switch shows.
pub(super) struct Face {
    pub(super) form: Form,
    label: Option<String>,
    description: Option<String>,
    /// The caller's classes, over the row's or the card's.
    caller: Tw,
    pub(super) enablement: Enablement,
}

/// Places the control `control` that `build` builds in the row `row`
/// beside its label, or in a card, as `face` says. A click on the label or
/// the card runs `on_toggle`; the label's node is keyed `label_key`.
pub(super) fn place<A: 'static, K: crate::Key>(
    b: &mut Builder<'_, '_, A>,
    label_key: K,
    face: Face,
    control: Id,
    row: Tw,
    on_toggle: Toggle<A>,
    build: impl FnOnce(&mut Builder<'_, '_, A>),
) {
    let Face {
        form,
        label,
        description,
        caller,
        enablement,
    } = face;
    match form {
        Form::Row => b.div(row.merge(caller), |b| {
            build(b);
            if let Some(label) = label {
                choice_label(b, label_key, control, label, enablement, move |app, ctx| {
                    on_toggle(app, ctx)
                });
            }
        }),
        Form::Card => {
            let card = Card {
                control,
                title: label.unwrap_or_default(),
                description,
                enablement,
                classes: caller,
            };
            choice_card(
                b,
                label_key,
                card,
                row,
                move |app, ctx| on_toggle(app, ctx),
                build,
            );
        }
    }
}
