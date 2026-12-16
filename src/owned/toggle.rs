//! The owned toggle: a button that shows whether it is on.

use super::toggle_group::Member;
use super::two_valued::{Control, Toggle, TwoValued};
use super::{Mark, Unset, button, button::Face};
use crate::contract::{Size, Variant};
use crate::rule::{RuleTw, k};
use crate::sheet::{Sheet, when};
use crate::theme::size;
use crate::{Aria, Builder, Icon, Match};

/// shadcn's toggle variants, by shadcn's names. A toggle that names none is
/// [`DEFAULT`](variant::DEFAULT).
pub mod variant {
    use crate::contract::Variant;

    /// `default`: no fill until it is on or under the pointer.
    pub const DEFAULT: Variant = Variant::DEFAULT;
    /// `outline`: bordered.
    pub const OUTLINE: Variant = Variant("outline");
}

/// TODO(prose): a toggle's anatomy for the [`Sheet`]:
/// its box, which carries its variant, its size, and `aria-pressed` while it
/// is on. A member of a toggle group is a toggle too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// TODO(prose): the toggle's box.
    Root,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "toggle.tsx";

    fn slot(self) -> &'static str {
        "toggle"
    }
}

/// Writes the toggle's recorded exceptions over its generated look:
///
/// - A pressed toggle is `bg-muted` in every variant. Tailwind emits
///   `aria-pressed:bg-muted` (`.cn-toggle`) after the variants' plain
///   `bg-transparent`, so it wins in CSS; the generated rules keep the
///   style sheet's order, where the variant's comes last.
/// - The sizes shadcn's toggle does not have, eggshell's `xs` and the
///   square icon sizes, keep their metrics: `xs` is three units shorter
///   than the default with two units less padding, and an icon toggle is as
///   wide as a default control and unpadded.
pub(crate) fn write_exceptions(sheet: &mut Sheet) {
    sheet.rule_when(Part::Root, when().aria(Aria::Pressed), |t| t.bg(k::muted));
    let tiny = |t: RuleTw| {
        t.h(k::control_units.offset(-3.0))
            .min_w(k::control_units.offset(-3.0))
            .rounded_px(k::radius_control_small)
            .descendants(Match::icon(), |g| g.size(3.0))
    };
    let square = |t: RuleTw| t.min_w(k::control_units).px(0.0);
    sheet.rule_when(Part::Root, when().size(size::XS), |t| {
        tiny(t)
            .px(k::toggle_padding_x.offset(-2.0).max(0.0))
            .gap(k::control_gap.min(1.0))
    });
    sheet.rule_when(Part::Root, when().size(size::ICON), |t| {
        square(
            t.h(k::control_units)
                .rounded_px(k::radius_control)
                .gap(k::control_gap)
                .descendants(Match::icon(), |g| g.size(k::icon_size)),
        )
    });
    sheet.rule_when(Part::Root, when().size(size::ICON_SM), |t| {
        square(
            t.h(k::control_units.offset(-1.0))
                .rounded_px(k::radius_control_small)
                .gap(k::control_gap.min(1.5))
                .descendants(Match::icon(), |g| g.size(k::icon_size)),
        )
    });
    sheet.rule_when(Part::Root, when().size(size::ICON_XS), |t| {
        square(tiny(t).gap(k::control_gap.min(1.0)))
    });
}

/// A member of a [`toggle_group::Group`](super::toggle_group::Group) whose
/// value is a `V`: a toggle with the group's options, finished with
/// [`add`](super::two_valued::TwoValued::add). Start one with [`Builder::toggle_item`].
pub type ItemChain<'a, 'f, A, V> = Chain<'a, 'f, A, (), Member<A, V>>;

/// A toggle button drawn from the sheet's rules for its [`Part`],
/// with an icon, a label or both. Start one with [`Builder::toggle`] and
/// finish it with [`on_change`](super::two_valued::TwoValued::on_change).
///
/// It shows `current` and is pressed when that is its `on` value: `true` for a
/// `bool`, or the second of [`values`](super::two_valued::TwoValued::values). A click passes the other
/// value to `on_change`. Its other options are those of a
/// [`button::Chain`], with [`Configure`](super::options::Configure),
/// [`Interactive`](super::options::Interactive) and
/// [`Respond`](super::options::Respond).
///
/// ```
/// # use eggshell_ui::Builder;
/// #[derive(Clone, Copy, PartialEq)]
/// enum Weight { Normal, Bold }
/// struct App { weight: Weight, italic: bool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.toggle("bold", "Bold", app.weight)
///         .values(Weight::Normal, Weight::Bold)
///         .on_change(|app, weight| app.weight = weight);
///     b.toggle("italic", "Italic", app.italic)
///         .on_change(|app, italic| app.italic = italic);
/// }
/// ```
pub type Chain<'a, 'f, A, T, V = Unset> = TwoValued<button::Chain<'a, 'f, A>, T, V>;

impl<'a, 'f, A: 'static, T, V> Chain<'a, 'f, A, T, V> {
    /// Applies shared `options`: what they set overrides what the chain has
    /// so far, and what is set after them overrides them.
    pub fn with_options(mut self, options: button::Options) -> Self {
        self.control = self.control.with_options(options);
        self
    }

    /// Puts `icon` before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.control = self.control.icon(icon);
        self
    }

    /// Draws the toggle as the off and on looks of the look's toggle variant
    /// `variant`.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.control = self.control.variant(variant);
        self
    }

    /// Draws the toggle at the look's size `size`.
    pub fn size(mut self, size: Size) -> Self {
        self.control = self.control.size(size);
        self
    }

    /// Builds `body`'s nodes inside the toggle after its face; see
    /// [`button::Chain::children`].
    pub fn children(mut self, body: impl for<'s> FnOnce(&mut Builder<'s, 'f, A>) + 'a) -> Self {
        self.control = self.control.children(body);
        self
    }
}

impl<'a, 'f, A: 'static> Control for button::Chain<'a, 'f, A> {
    type App = A;

    #[track_caller]
    fn finish(self, mark: Mark, on_toggle: Toggle<A>) {
        self.marked(mark)
            .on_click_with(move |app, ctx| on_toggle(app, ctx));
    }
}

impl<'a, 'f, A: 'static> Chain<'a, 'f, A, ()> {
    /// Makes the toggle a member of a toggle group, finished with
    /// [`add`](super::two_valued::TwoValued::add).
    pub(super) fn member<V>(self, member: Member<A, V>) -> ItemChain<'a, 'f, A, V> {
        TwoValued {
            control: self
                .control
                .role(member.role)
                .in_virtual_group(member.group.clone()),
            current: (),
            values: member,
        }
    }
}

impl<'a, 'f, A: 'static, V: Clone + 'static> ItemChain<'a, 'f, A, V> {
    /// Adds the member, on as the group's current value says. Pressing it
    /// calls the group's `on_change` with the group's new value, unless the
    /// press changes nothing.
    #[track_caller]
    pub fn add(self) {
        let Member {
            mark,
            next,
            on_change,
            ..
        } = self.values;
        self.control.marked(mark).on_click_with(move |app, ctx| {
            if let (Some(next), Some(on_change)) = (&next, &on_change) {
                on_change(app, ctx, next.clone());
            }
        });
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A toggle button showing `face` and `current`: a `bool`, or with
    /// [`values`](super::two_valued::TwoValued::values) any two-valued type. Assistive
    /// technology sees a `Role::Button`, toggled on or off.
    pub fn toggle<K: crate::Key, T: Copy + PartialEq + 'static>(
        &mut self,
        key: K,
        face: impl Into<Face>,
        current: T,
    ) -> Chain<'_, 'f, A, T> {
        TwoValued::new(
            button::Chain::new(self.reborrow(), key, face.into()),
            current,
        )
    }

    /// A member of `group` whose value is `value`, showing `face`, on when
    /// the group's current value holds it. Members may sit anywhere below
    /// the builder that places them, with other nodes between them.
    /// Assistive technology sees each member of a single group as a
    /// `Role::RadioButton`, and of a multiple group as a `Role::Button`,
    /// toggled on or off.
    pub fn toggle_item<
        T: Copy + PartialEq + std::hash::Hash + std::fmt::Debug + 'static,
        K: super::toggle_group::Kind,
    >(
        &mut self,
        group: &super::toggle_group::Group<A, T, K>,
        value: T,
        face: impl Into<Face>,
    ) -> ItemChain<'_, 'f, A, K::Value<T>> {
        group.item(self.reborrow(), value, face.into())
    }
}
