//! The owned toggle: a button that shows whether it is on.

use egui::Role;

use super::options::{self, Configure, Interactive, Respond};
use super::toggle_group::Member;
use super::{Mark, OnResponse, Unset, button, button::Face, flip};
use crate::contract::{Size, Variant};
use crate::rule::{RuleTw, k};
use crate::sheet::{Sheet, When};
use crate::theme::{ShadcnStyle, size};
use crate::{Aria, Builder, Icon, Match, Scope};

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
/// - Off, a toggle's text is `text-foreground` and under the pointer
///   `text-muted-foreground`; on, it is `bg-accent text-accent-foreground`,
///   under the pointer too. The user chose this look of shadcn's earlier
///   toggle for eggshell's toggles (#18, item 23), where shadcn's current
///   one is `hover:text-foreground` and `aria-pressed:bg-muted`.
/// - Vega's default toggle keeps the `px-2` of shadcn's earlier toggle,
///   where `style-vega.css` (1359) now has `px-2.5`.
/// - The sizes shadcn's toggle does not have, eggshell's `xs` and the
///   square icon sizes, keep their metrics: `xs` is three units shorter than
///   the default with two units less padding, and an icon toggle is as wide
///   as a default control and unpadded.
pub(crate) fn write_exceptions(sheet: &mut Sheet, style: ShadcnStyle) {
    #[cfg(not(feature = "style-vega"))]
    let _ = style;
    #[cfg(feature = "style-vega")]
    if style == ShadcnStyle::Vega {
        sheet.rule_when(Part::Root, When::always().size(Size::DEFAULT), |t| {
            t.px(2.0)
        });
    }
    sheet.rule(Part::Root, |t| {
        t.text(k::foreground).hover(|p| p.text(k::muted_foreground))
    });
    sheet.rule_when(Part::Root, When::always().aria(Aria::Pressed), |t| {
        t.bg(k::accent)
            .text(k::accent_foreground)
            .hover(|p| p.bg(k::accent).text(k::accent_foreground))
    });
    let tiny = |t: RuleTw| {
        t.h(k::control_units.offset(-3.0))
            .min_w(k::control_units.offset(-3.0))
            .rounded_px(k::radius_control_small)
            .descendants(Match::glyph(), |g| g.size(3.0))
    };
    let square = |t: RuleTw| t.min_w(k::control_units).px(0.0);
    sheet.rule_when(Part::Root, When::always().size(size::XS), |t| {
        tiny(t)
            .px(k::toggle_padding_x.offset(-2.0).max(0.0))
            .gap(k::control_gap.min(1.0))
    });
    sheet.rule_when(Part::Root, When::always().size(size::ICON), |t| {
        square(
            t.h(k::control_units)
                .rounded_px(k::radius_control)
                .gap(k::control_gap)
                .descendants(Match::glyph(), |g| g.size(k::icon_size)),
        )
    });
    sheet.rule_when(Part::Root, When::always().size(size::ICON_SM), |t| {
        square(
            t.h(k::control_units.offset(-1.0))
                .rounded_px(k::radius_control_small)
                .gap(k::control_gap.min(1.5))
                .descendants(Match::glyph(), |g| g.size(k::icon_size)),
        )
    });
    sheet.rule_when(Part::Root, When::always().size(size::ICON_XS), |t| {
        square(tiny(t).gap(k::control_gap.min(1.0)))
    });
}

/// A member of a [`toggle_group::Group`](super::toggle_group::Group): a toggle with the
/// group's options, finished with [`add`](Chain::add). Start one with
/// [`Builder::toggle_item`].
pub type ItemChain<'a, 'f, A, T> = Chain<'a, 'f, A, T, Member<A, T>>;

/// A toggle button drawn from the sheet's rules for its [`Part`],
/// with an icon, a label or both. Start one with [`Builder::toggle`] and
/// finish it with [`on_change`](Self::on_change).
///
/// It shows `current` and is pressed when that is its `on` value: `true` for a
/// `bool`, or the second of [`values`](Self::values). A click passes the other
/// value to `on_change`. Its other options are those of a
/// [`button::Chain`], with [`Configure`], [`Interactive`] and [`Respond`].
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
#[must_use = "a toggle is not added until you call `.on_change(..)`"]
pub struct Chain<'a, 'f, A, T, V = Unset> {
    button: button::Chain<'a, 'f, A>,
    current: T,
    values: V,
}

impl<'a, 'f, A: 'static, T: Copy + PartialEq + 'static> Chain<'a, 'f, A, T> {
    pub(super) fn new<K: crate::Key>(
        b: Builder<'a, 'f, A>,
        key: K,
        face: Face,
        current: T,
    ) -> Self {
        Self {
            button: button::Chain::new(b, key, face),
            current,
            values: Unset,
        }
    }

    /// Makes the toggle a member of a toggle group: on when `current` is the
    /// member's value, reported as a radio button, and finished with
    /// [`add`](Chain::add).
    pub(super) fn member(self, member: Member<A, T>) -> ItemChain<'a, 'f, A, T> {
        Chain {
            button: self.button.role(Role::RadioButton),
            current: self.current,
            values: member,
        }
    }

    /// The values the toggle switches between: `off` when released and `on`
    /// when pressed.
    pub fn values(self, off: T, on: T) -> Chain<'a, 'f, A, T, [T; 2]> {
        Chain {
            button: self.button,
            current: self.current,
            values: [off, on],
        }
    }
}

impl<'a, 'f, A: 'static, T, V> Chain<'a, 'f, A, T, V> {
    /// Applies shared `options`: what they set overrides what the chain has
    /// so far, and what is set after them overrides them.
    pub fn with_options(mut self, options: button::Options) -> Self {
        self.button = self.button.with_options(options);
        self
    }

    /// Puts `icon` before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    /// Draws the toggle as the off and on looks of the style's toggle variant
    /// `variant`.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.button = self.button.variant(variant);
        self
    }

    /// Draws the toggle at the style's size `size`.
    pub fn size(mut self, size: Size) -> Self {
        self.button = self.button.size(size);
        self
    }

    /// Builds `body`'s nodes inside the toggle after its face; see
    /// [`button::Chain::children`].
    pub fn children(mut self, body: impl for<'s> FnOnce(&mut Scope<'s, 'f, A>) + 'a) -> Self {
        self.button = self.button.children(body);
        self
    }
}

impl<A, T, V> Configure for Chain<'_, '_, A, T, V> {
    fn options(&mut self) -> &mut options::Options {
        self.button.options()
    }
}

impl<A, T, V> Interactive for Chain<'_, '_, A, T, V> {}

impl<A, T, V> Respond for Chain<'_, '_, A, T, V> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        self.button.responses()
    }
}

impl<'a, 'f, A: 'static> Chain<'a, 'f, A, bool> {
    /// Adds the toggle. `on_change` runs with the new value when it is
    /// clicked or activated with Space or Enter.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut A, bool) + 'static) {
        self.values(false, true).on_change(on_change);
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, on_change: impl Fn(&mut A, &egui::Context, bool) + 'static) {
        self.values(false, true).on_change_with(on_change);
    }
}

impl<'a, 'f, A: 'static, T: Copy + PartialEq + 'static> Chain<'a, 'f, A, T, [T; 2]> {
    /// Adds the toggle. `on_change` runs with the new value when it is
    /// clicked or activated with Space or Enter.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut A, T) + 'static) {
        self.on_change_with(move |app, _, value| on_change(app, value));
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, on_change: impl Fn(&mut A, &egui::Context, T) + 'static) {
        let (mark, toggled) = flip(self.values, self.current);
        self.button
            .marked(mark)
            .on_click_with(move |app, ctx| on_change(app, ctx, toggled));
    }
}

impl<'a, 'f, A: 'static, T: Copy + PartialEq + 'static> ItemChain<'a, 'f, A, T> {
    /// Adds the member. It is on when the group's current value is its own;
    /// pressing it calls the group's `on_change` with its value, unless it is
    /// already on.
    #[track_caller]
    pub fn add(self) {
        let Member { value, on_change } = self.values;
        let mark = Mark::from(self.current == value);
        self.button.marked(mark).on_click_with(move |app, ctx| {
            if mark == Mark::Off
                && let Some(on_change) = on_change
            {
                on_change(app, ctx, value);
            }
        });
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A toggle button showing `face` and `current`: a `bool`, or with
    /// [`values`](Chain::values) any two-valued type. Assistive
    /// technology sees a `Role::Button`, toggled on or off.
    pub fn toggle<K: crate::Key, T: Copy + PartialEq + 'static>(
        &mut self,
        key: K,
        face: impl Into<Face>,
        current: T,
    ) -> Chain<'_, 'f, A, T> {
        Chain::new(self.reborrow(), key, face.into(), current)
    }

    /// A member of `group` that is on when the group's current value is
    /// `value`, showing `face`. Members may sit anywhere below the builder
    /// that places them, with other nodes between them. Assistive technology
    /// sees each member as a `Role::RadioButton`.
    pub fn toggle_item<T: Copy + PartialEq + std::hash::Hash + std::fmt::Debug + 'static>(
        &mut self,
        group: &super::toggle_group::Group<A, T>,
        value: T,
        face: impl Into<Face>,
    ) -> ItemChain<'_, 'f, A, T> {
        group.item(self.reborrow(), value, face.into())
    }
}
