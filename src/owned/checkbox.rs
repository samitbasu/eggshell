//! The owned checkbox: a box node that senses clicks and holds a check
//! glyph, beside a label node that toggles it too.

use std::fmt::Debug;
use std::hash::Hash;

use egui::Role;

use super::two_valued::{Checkable, Control, Settled, Toggle, TwoValued, place};
use super::{BoolValues, Mark, RowForm, check, choice_hit_outset, choice_row, described};
use crate::{Builder, tw};

#[derive(Clone, Copy, Debug, Hash)]
enum Node {
    Box,
    Label,
}

/// A checkbox drawn from the [`Look`](crate::Look), with an optional label. Start one with
/// [`Builder::checkbox`] and finish it with [`on_change`](super::two_valued::TwoValued::on_change).
///
/// It shows `current` and is checked when that is its `on` value: `true` for
/// a `bool`, or the second of [`values`](super::two_valued::TwoValued::values). A click passes the
/// other value to `on_change`.
///
/// Its shared options come from [`Configure`](super::options::Configure),
/// [`Interactive`](super::options::Interactive) and
/// [`Respond`](super::options::Respond): its
/// [`classes`](super::options::Configure::classes) are the whole row's, and
/// its response is the box's.
///
/// ```
/// # use eggshell_ui::Builder;
/// #[derive(Clone, Copy, PartialEq)]
/// enum Terms { Declined, Accepted }
/// struct App { terms: Terms, news: bool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.checkbox("terms", "I agree", app.terms)
///         .values(Terms::Declined, Terms::Accepted)
///         .on_change(|app, terms| app.terms = terms);
///     b.checkbox("news", "Send me news", app.news)
///         .on_change(|app, news| app.news = news);
/// }
/// ```
pub type Chain<'a, 'f, A, T, V = BoolValues, F = RowForm> =
    TwoValued<Checkable<'a, 'f, A, (), F>, T, V>;

impl<'a, 'f, A: 'static, F> Control for Checkable<'a, 'f, A, (), F> {
    type App = A;

    #[track_caller]
    fn finish(self, mark: Mark, on_toggle: Toggle<A>) {
        let Settled {
            mut b,
            slot,
            validity,
            size,
            on_response,
            name,
            tooltip,
            autofocus,
            face,
            ..
        } = self.settle();
        let enablement = face.enablement;
        let look = b.look().clone();
        let checkbox = &look.checkbox;
        let metrics = *checkbox.sizes.lookup(b.ctx(), size);
        let mut keys = face
            .form
            .keys(Part::keys(checkbox.sizes.key_for(size), mark, enablement));
        keys.extend(validity.key(enablement));
        let box_classes = b.part(Part::Root, &keys, enablement.senses());
        b.claim(&slot);
        b.scope_with(&slot, |b| {
            let control = b.id_of(Node::Box);
            let row = choice_row(
                b,
                &look.role_sized(&checkbox.text, metrics.text),
                (enablement, &validity),
                metrics.gap.map(f32::from),
            );
            let on_press = on_toggle.clone();
            let validity = validity.clone();
            let outset = choice_hit_outset(&look);
            let build_box = move |b: &mut Builder<'_, '_, A>| {
                b.div_with_key(Node::Box, box_classes, |b| {
                    let indicator = b.part(Part::Indicator, &keys, tw());
                    b.div(indicator, |b| {
                        if mark == Mark::On {
                            b.icon(tw(), check());
                        }
                    });
                })
                .hit_outset(outset)
                .open_focus(autofocus.open_focus())
                .draw(move |app, ui| {
                    let response = described(ui, Role::CheckBox, Some(mark), &name, &tooltip);
                    validity.describe(ui.ctx(), response.id);
                    autofocus.apply(ui.ctx(), &response);
                    if response.clicked() {
                        on_press(app, ui.ctx());
                    }
                    on_response.run(app, &response);
                });
            };
            place(b, Node::Label, face, control, row, on_toggle, build_box);
        });
    }
}

/// TODO(prose): the anatomy of a checkbox: shadcn's `checkbox`.
///
/// TODO(prose): the keys its rules see: the size, `aria-checked` (shadcn's
/// `data-checked`) and `aria-disabled`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the box.
    Root,
    /// TODO(prose): the check glyph in a ticked box.
    Indicator,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "checkbox.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "checkbox",
            Self::Indicator => "checkbox-indicator",
        }
    }
}

impl Part {
    /// TODO(prose): the keys of a checkbox of `size`, ticked if `mark` is on, for [`Builder::part`](crate::Builder::part).
    ///
    /// ```
    /// use eggshell_ui::Aria;
    /// use eggshell_ui::contract::Size;
    /// use eggshell_ui::owned::{checkbox::Part, Enablement, Mark};
    /// use eggshell_ui::sheet::Key;
    ///
    /// let keys = Part::keys(Size::DEFAULT, Mark::On, Enablement::Enabled);
    /// assert!(keys.contains(&Key::Aria(Aria::Checked)));
    /// ```
    pub fn keys(
        size: crate::contract::Size,
        mark: super::Mark,
        enablement: super::Enablement,
    ) -> Vec<crate::sheet::Key> {
        super::field::choice_keys(size, mark, enablement)
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A checkbox labelled `label` that shows `current`: a `bool`, or with
    /// [`values`](super::two_valued::TwoValued::values) any two-valued type. Assistive
    /// technology sees a `Role::CheckBox`.
    pub fn checkbox<K: crate::Key, T: Copy + PartialEq + 'static>(
        &mut self,
        key: K,
        label: impl Into<String>,
        current: T,
    ) -> Chain<'_, 'f, A, T> {
        TwoValued::new(
            Checkable::new(self.reborrow(), key, Some(label.into()), ()),
            current,
        )
    }

    /// A checkbox without a label.
    pub fn checkbox_unlabeled<K: crate::Key, T: Copy + PartialEq + 'static>(
        &mut self,
        key: K,
        current: T,
    ) -> Chain<'_, 'f, A, T> {
        TwoValued::new(Checkable::new(self.reborrow(), key, None, ()), current)
    }
}
