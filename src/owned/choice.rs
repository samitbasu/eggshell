//! The options of the choice widgets: [`Choice`], the [`IntoChoice`]
//! conversions that let a call site pass whatever it already has, and the
//! decorated options only some controls draw: [`WithIcon`] and
//! [`WithDescription`].

use std::fmt::Display;

use super::options::Refused;
use super::{Enablement, options::IntoTip};
use crate::Icon;
use crate::owned::tooltip::Tooltip;

/// One option of a radio group, a segmented control or a select: the `value`
/// it chooses and how it is shown.
///
/// ```
/// # use eggshell_ui::owned::{choice::Choice, Enablement};
/// let beta = Choice::new(2, "Beta")
///     .tooltip("Not final")
///     .enablement(Enablement::Disabled);
/// ```
#[derive(Clone, Debug)]
pub struct Choice<T> {
    /// What choosing the option gives to the handler.
    pub(crate) value: T,
    /// The visible text, and the option's accessible name.
    pub(crate) label: String,
    /// Shown while the pointer hovers the option, also when it is disabled.
    /// It adds to the option's accessible name and does not replace it.
    tooltip: Option<String>,
    /// Whether this option takes input, on top of its widget's own.
    enablement: Enablement,
    /// Why the option is disabled; `None` while it is not refused.
    refusal: Option<String>,
}

impl<T> Choice<T> {
    /// An enabled option without icon or tooltip.
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            tooltip: None,
            enablement: Enablement::Enabled,
            refusal: None,
        }
    }

    /// Puts `icon` before the label, tinted by the text colour of the option
    /// in each state and sized by the look. Only a segmented control and
    /// tabs draw an icon, so only they take the option this returns.
    pub fn icon(self, icon: Icon) -> WithIcon<Self> {
        WithIcon {
            choice: self,
            icon: Some(icon),
        }
    }

    /// TODO(prose): shows `text` under the label of a card. Only
    /// [`radio_cards`](crate::Builder::radio_cards) draws one, so only it
    /// takes the option this returns.
    pub fn description(self, text: impl Into<String>) -> WithDescription<Self> {
        WithDescription {
            choice: self,
            description: Some(text.into()),
        }
    }

    /// Shows `text` while the pointer hovers the option.
    pub fn tooltip(mut self, text: impl IntoTip) -> Self {
        self.tooltip = text.into_tip();
        self
    }

    /// Whether the option takes input. A disabled option cannot be chosen with
    /// the pointer or the keyboard, is skipped by the arrow keys, is announced
    /// as disabled and is drawn in the disabled look.
    pub fn enablement(mut self, enablement: impl Into<Enablement>) -> Self {
        let enablement = enablement.into();
        self.enablement = enablement;
        self
    }

    /// TODO(prose): disabled while `reason` is `Some`, with the reason in
    /// place of the option's tooltip and as its accessible description. `None`
    /// clears it; the last call wins.
    pub fn refused(mut self, reason: impl IntoTip) -> Self {
        self.refusal = reason.into_tip();
        self
    }

    /// The option's enablement within a group that is `group`, and the
    /// tooltip it shows. A refused group's reason shows once, on the control,
    /// so its options show none of their own.
    pub(super) fn gated(
        &self,
        group: Enablement,
        refused: Refused,
    ) -> (Enablement, Option<Tooltip>) {
        let own_refusal = match self.refusal {
            Some(_) => Enablement::Disabled,
            None => Enablement::Enabled,
        };
        let tooltip = match refused {
            Refused::Yes => None,
            Refused::No => match (&self.refusal, &self.tooltip) {
                (Some(reason), _) => Some(Tooltip::refusal(reason.clone())),
                (None, Some(text)) => Some(Tooltip::text(text.clone())),
                (None, None) => None,
            },
        };
        (group.and(self.enablement).and(own_refusal), tooltip)
    }
}

/// What a choice widget accepts as one of its options.
///
/// Implemented for:
/// - `T: Copy + Display`: the value, labelled by its `Display`;
/// - `&T` with `T: Copy + Display`, so a slice of values (`ALL.iter()`) can be
///   passed as it is;
/// - `(T, impl Into<String>)`: the value and its label;
/// - [`Choice<T>`], for a tooltip or a disabled option;
/// - each of the first three as an option of `Option<T>`, its value wrapped
///   in `Some`, for a select that starts with nothing chosen.
///
/// An option with an icon ([`WithIcon`]) or a description
/// ([`WithDescription`]) is not one: only the controls that draw them take
/// those.
pub trait IntoChoice<T> {
    /// The option.
    fn into_choice(self) -> Choice<T>;
}

impl<T: Copy + Display> IntoChoice<T> for T {
    fn into_choice(self) -> Choice<T> {
        Choice::new(self, self.to_string())
    }
}

impl<T: Copy + Display> IntoChoice<T> for &T {
    fn into_choice(self) -> Choice<T> {
        Choice::new(*self, self.to_string())
    }
}

impl<T, S: Into<String>> IntoChoice<T> for (T, S) {
    fn into_choice(self) -> Choice<T> {
        Choice::new(self.0, self.1)
    }
}

impl<T: Copy + Display> IntoChoice<Option<T>> for T {
    fn into_choice(self) -> Choice<Option<T>> {
        Choice::new(Some(self), self.to_string())
    }
}

impl<T: Copy + Display> IntoChoice<Option<T>> for &T {
    fn into_choice(self) -> Choice<Option<T>> {
        Choice::new(Some(*self), self.to_string())
    }
}

impl<T, S: Into<String>> IntoChoice<Option<T>> for (T, S) {
    fn into_choice(self) -> Choice<Option<T>> {
        Choice::new(Some(self.0), self.1)
    }
}

impl<T> IntoChoice<T> for Choice<T> {
    fn into_choice(self) -> Choice<T> {
        self
    }
}

/// An option with an icon before its label: what [`Choice::icon`] returns,
/// and what a segmented control and tabs take. Every plain option converts
/// into one with no icon, and `(value, icon, label)` into one with an icon.
/// A control that draws no icon does not take it:
///
/// ```compile_fail
/// use eggshell_ui::owned::choice::Choice;
/// use eggshell_ui::{Builder, Icon, icons};
///
/// fn view(b: &mut Builder<'_, '_, u8>, app: &u8) {
///     b.radio_group("size", *app, [Choice::new(0, "Small").icon(Icon::new(icons::CHECK))])
///         .on_change(|app, size| *app = size);
/// }
/// ```
///
/// A list that mixes options with and without icons converts the plain ones
/// with `.into()`:
///
/// ```
/// use eggshell_ui::owned::choice::Choice;
/// use eggshell_ui::{Builder, Icon, icons};
///
/// fn view(b: &mut Builder<'_, '_, u8>, app: &u8) {
///     b.segmented(
///         "size",
///         *app,
///         [Choice::new(0, "Small").icon(Icon::new(icons::CHECK)), (1, "Large").into()],
///     )
///     .on_change(|app, size| *app = size);
/// }
/// ```
#[derive(Clone, Debug)]
pub struct WithIcon<C> {
    choice: C,
    icon: Option<Icon>,
}

/// An option with a description under its label: what
/// [`Choice::description`] returns, and what
/// [`radio_cards`](crate::Builder::radio_cards) takes. Every plain option
/// converts into one with no description. A control that draws no
/// description does not take it:
///
/// ```compile_fail
/// use eggshell_ui::owned::choice::Choice;
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, u8>, app: &u8) {
///     b.segmented("plan", *app, [Choice::new(0, "Pro").description("For teams")])
///         .on_change(|app, plan| *app = plan);
/// }
/// ```
#[derive(Clone, Debug)]
pub struct WithDescription<C> {
    choice: C,
    description: Option<String>,
}

impl<T> WithIcon<Choice<T>> {
    /// As [`Choice::tooltip`].
    pub fn tooltip(mut self, text: impl IntoTip) -> Self {
        self.choice = self.choice.tooltip(text);
        self
    }

    /// As [`Choice::enablement`].
    pub fn enablement(mut self, enablement: impl Into<Enablement>) -> Self {
        self.choice = self.choice.enablement(enablement);
        self
    }

    /// As [`Choice::refused`].
    pub fn refused(mut self, reason: impl IntoTip) -> Self {
        self.choice = self.choice.refused(reason);
        self
    }

    pub(super) fn into_parts(self) -> (Choice<T>, Option<Icon>) {
        (self.choice, self.icon)
    }
}

impl<T> WithDescription<Choice<T>> {
    /// As [`Choice::tooltip`].
    pub fn tooltip(mut self, text: impl IntoTip) -> Self {
        self.choice = self.choice.tooltip(text);
        self
    }

    /// As [`Choice::enablement`].
    pub fn enablement(mut self, enablement: impl Into<Enablement>) -> Self {
        self.choice = self.choice.enablement(enablement);
        self
    }

    /// As [`Choice::refused`].
    pub fn refused(mut self, reason: impl IntoTip) -> Self {
        self.choice = self.choice.refused(reason);
        self
    }

    pub(super) fn into_parts(self) -> (Choice<T>, Option<String>) {
        (self.choice, self.description)
    }
}

impl<T> AsRef<Choice<T>> for Choice<T> {
    fn as_ref(&self) -> &Choice<T> {
        self
    }
}

impl<T> AsRef<Choice<T>> for WithIcon<Choice<T>> {
    fn as_ref(&self) -> &Choice<T> {
        &self.choice
    }
}

impl<T> AsRef<Choice<T>> for WithDescription<Choice<T>> {
    fn as_ref(&self) -> &Choice<T> {
        &self.choice
    }
}

impl<T> From<Choice<T>> for WithIcon<Choice<T>> {
    fn from(choice: Choice<T>) -> Self {
        Self { choice, icon: None }
    }
}

impl<T: Copy + Display> From<T> for WithIcon<Choice<T>> {
    fn from(value: T) -> Self {
        value.into_choice().into()
    }
}

impl<T: Copy + Display> From<&T> for WithIcon<Choice<T>> {
    fn from(value: &T) -> Self {
        value.into_choice().into()
    }
}

impl<T, S: Into<String>> From<(T, S)> for WithIcon<Choice<T>> {
    fn from(option: (T, S)) -> Self {
        option.into_choice().into()
    }
}

impl<T, S: Into<String>> From<(T, Icon, S)> for WithIcon<Choice<T>> {
    fn from((value, icon, label): (T, Icon, S)) -> Self {
        Choice::new(value, label).icon(icon)
    }
}

impl<T> From<Choice<T>> for WithDescription<Choice<T>> {
    fn from(choice: Choice<T>) -> Self {
        Self {
            choice,
            description: None,
        }
    }
}

impl<T: Copy + Display> From<T> for WithDescription<Choice<T>> {
    fn from(value: T) -> Self {
        value.into_choice().into()
    }
}

impl<T: Copy + Display> From<&T> for WithDescription<Choice<T>> {
    fn from(value: &T) -> Self {
        value.into_choice().into()
    }
}

impl<T, S: Into<String>> From<(T, S)> for WithDescription<Choice<T>> {
    fn from(option: (T, S)) -> Self {
        option.into_choice().into()
    }
}

/// The option a group's focus goes to: the chosen one, or the first enabled
/// one when no enabled option is chosen, as the group's Tab stop.
pub(super) fn focus_target<T: PartialEq, O: AsRef<Choice<T>>>(
    options: &[O],
    current: &T,
    group: Enablement,
) -> Option<usize> {
    let enabled = |option: &O| option.as_ref().gated(group, Refused::No).0 == Enablement::Enabled;
    options
        .iter()
        .position(|option| option.as_ref().value == *current && enabled(option))
        .or_else(|| options.iter().position(enabled))
}

pub(super) fn collect<T, O: IntoChoice<T>>(options: impl IntoIterator<Item = O>) -> Vec<Choice<T>> {
    options.into_iter().map(IntoChoice::into_choice).collect()
}

pub(super) fn collect_into<C, O: Into<C>>(options: impl IntoIterator<Item = O>) -> Vec<C> {
    options.into_iter().map(Into::into).collect()
}
