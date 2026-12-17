//! TODO(prose): a collapsible section with an owned header, and the
//! disclosure button that folds a tree row.
//!
//! A [`section`](SectionExt::section) is a header over a
//! [`collapsible`](crate::Builder::collapsible): the header is a
//! button that says whether the section is open and which region it
//! controls, and its chevron points down or up as it is closed or open. A
//! [`disclosure`](Ext::disclosure) is the chevron alone, as a
//! button, which turns over 150 ms as it opens or closes.
//!
//! ```
//! use eggshell_ui::overlay::Shown;
//! use eggshell_ui::{Builder, tw};
//! use eggshell_ui::prelude::*;
//!
//! struct App { env: Shown, src: Shown }
//!
//! fn view<'f>(b: &mut Builder<'_, 'f, App>, app: &'f App) {
//!     b.section("env", "Environment", app.env)
//!         .on_change(|app: &mut App, shown| app.env = shown)
//!         .children(|b| b.text(tw(), "main"));
//!     b.disclosure("src", app.src)
//!         .named("src")
//!         .on_change(|app: &mut App, shown| app.src = shown);
//! }
//! ```

mod look;
mod section;
mod tree;

use crate::owned::accordion;
use crate::rule::k;
use std::rc::Rc;

use crate::overlay::Shown;
use crate::owned::options::{Interactive, Options, Resolved};
use crate::owned::{Enablement, NoHandler, OnResponse, button::Face, hooked};
use crate::{Builder, Key, NodeUi as _, Problem, Progress, tw};
use egui::Role;

pub use look::Look;
pub use section::SectionChain;
pub(crate) use tree::write_tree_exceptions;
pub use tree::{FileChain, FileTreePart, FolderChain, Tree, TreeChain, TreeExt};

/// TODO(prose): a section's `on_change`, given.
pub struct OnChange<A>(ChangeFn<A>);

/// What a section runs with the state its header asks for.
type ChangeFn<A> = Rc<dyn Fn(&mut A, &egui::Context, Shown)>;

/// shadcn rules its items off with `not-last:border-b` on each item. An
/// accordion's items are built one at a time, so whether an item is the last
/// is not known when its classes are; the accordion's column draws the same
/// lines between its items with `divide-y`, which, unlike a border, takes no
/// room, as the separator has always been drawn.
pub(crate) fn write_exceptions(sheet: &mut crate::sheet::Sheet) {
    sheet.rule(accordion::Part::Root, |t| {
        t.divide_y(1.0).divide_color(k::border)
    });
}

/// TODO(prose): a disclosure button's anatomy for the style's sheet, as
/// shadcn names a lone open/close trigger: `collapsible.tsx`'s.
///
/// TODO(prose): the keys its rules see: `aria-expanded` and `aria-disabled`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum CollapsiblePart {
    /// TODO(prose): the button.
    Trigger,
    /// TODO(prose): its chevron.
    TriggerIcon,
}

impl crate::sheet::Part for CollapsiblePart {
    const SOURCE: &'static str = "collapsible.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Trigger => "collapsible-trigger",
            Self::TriggerIcon => "collapsible-trigger-icon",
        }
    }
}

/// Writes the disclosure button's recorded exceptions: shadcn's collapsible
/// has no classes, so the button is drawn as shadcn's ghost `icon-xs`
/// button (see [`button_keys`]) with the look the user chose for it over
/// that: the accent under the pointer, and a 16 pt chevron in
/// `muted-foreground`. The chevron's size and colour are the button's
/// rule over its glyphs, since that wins over the glyph's own part. The
/// chevron turns as shadcn's own disclosure chevron does, in the file tree
/// of `collapsible-example.tsx`: `transition-transform`, 150 ms along
/// Tailwind's default curve. A section header's face icon is `size-4`, as
/// the accordion's chevron is.
pub(crate) fn write_collapsible_exceptions(sheet: &mut crate::sheet::Sheet) {
    sheet.rule(CollapsiblePart::TriggerIcon, |t| {
        t.transition_transform(std::time::Duration::from_millis(150))
    });
    sheet.rule(CollapsiblePart::Trigger, |t| {
        t.hover(|paint| paint.bg(k::accent))
            .descendants(crate::Match::icon(), |glyph| {
                glyph.size_px(16.0).text_color(k::muted_foreground)
            })
    });
    sheet.rule(accordion::Part::Trigger, |t| {
        t.descendants(crate::Match::icon(), |glyph| glyph.size(4.0))
    });
}

/// The keys of the button a disclosure button is drawn as: shadcn's ghost
/// `icon-xs`, disabled with it. It never says it is expanded, which turns a
/// ghost button `bg-muted`.
fn button_keys(enablement: Enablement) -> Vec<crate::sheet::Key> {
    use crate::sheet::Key;
    let mut keys = vec![
        Key::Variant(crate::owned::button::variant::GHOST),
        Key::Size(crate::theme::size::ICON_XS),
    ];
    if enablement == Enablement::Disabled {
        keys.push(Key::Aria(crate::Aria::Disabled));
    }
    keys
}

fn toggled(shown: Shown) -> Shown {
    match shown {
        Shown::Open => Shown::Closed,
        Shown::Closed => Shown::Open,
    }
}

/// How far open the chevron keyed `id` is drawn: on its way to `shown`
/// over its classes' [`transition_transform`](crate::Tw::transition_transform),
/// or there at once. A chevron seen for the first time is there already.
fn turned(ctx: &egui::Context, id: egui::Id, classes: &crate::Tw, shown: Shown) -> Progress {
    match classes.turn_motion() {
        Some((duration, easing)) => {
            crate::transition::animate(ctx, id, progress_of(shown), duration, easing)
        }
        None => progress_of(shown),
    }
}

fn progress_of(shown: Shown) -> Progress {
    match shown {
        Shown::Open => Progress::END,
        Shown::Closed => Progress::START,
    }
}

/// The accessible name a face gives.
fn name_of(face: &Face) -> &str {
    match face {
        Face::Label(name) | Face::Icon(_, name) | Face::Empty(name) => name,
    }
}

/// TODO(prose): adds [`section`](Self::section) to the builder.
pub trait SectionExt<'b, 'f, A> {
    /// TODO(prose): a section headed by `face`, open as `current` says. It
    /// is built by [`children`](SectionChain::children) once it has an
    /// [`on_change`](SectionChain::on_change):
    ///
    /// ```compile_fail
    /// use eggshell_ui::Builder;
    /// use eggshell_ui::overlay::Shown;
    /// use eggshell_ui::prelude::*;
    ///
    /// fn view(b: &mut Builder<'_, '_, ()>) {
    ///     b.section("env", "Environment", Shown::Open).children(|_| {});
    /// }
    /// ```
    fn section<'s, K: Key>(
        &'s mut self,
        key: K,
        face: impl Into<Face>,
        current: Shown,
    ) -> SectionChain<'s, 'b, 'f, A, K, NoHandler>;
}

impl<'b, 'f, A: 'static> SectionExt<'b, 'f, A> for Builder<'b, 'f, A> {
    fn section<'s, K: Key>(
        &'s mut self,
        key: K,
        face: impl Into<Face>,
        current: Shown,
    ) -> SectionChain<'s, 'b, 'f, A, K, NoHandler> {
        SectionChain::new(self, key, face.into(), current)
    }
}

/// TODO(prose): adds [`disclosure`](Self::disclosure) to the builder.
pub trait Ext<'b, 'f, A> {
    /// TODO(prose): a disclosure button, a chevron that says whether what it
    /// folds is open as `current` says, outside a tree. Its chevron turns
    /// over 150 ms, at once under reduced motion. Name it
    /// with [`named`](crate::owned::options::Configure::named): an unnamed one is reported
    /// as [`Unnamed`](Problem::Unnamed). It is added by
    /// [`on_change`](Chain::on_change).
    fn disclosure<'s, K: Key>(&'s mut self, key: K, current: Shown) -> Chain<'s, 'b, 'f, A, K>;
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn disclosure<'s, K: Key>(&'s mut self, key: K, current: Shown) -> Chain<'s, 'b, 'f, A, K> {
        Chain {
            b: self,
            key,
            current,
            opts: Options::new(),
            on_response: OnResponse::default(),
        }
    }
}

/// TODO(prose): a disclosure button: see
/// [`Ext::disclosure`].
///
/// Its shared options come from [`Configure`](crate::owned::options::Configure), [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond), in scope through the [`prelude`](crate::prelude), and are
/// all the button's. Its name is the row's label, the same open or closed;
/// `expanded` says which.
#[must_use = "a disclosure button is added by `.on_change(..)`"]
pub struct Chain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    current: Shown,
    opts: Options,
    on_response: OnResponse<A>,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Chain<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for Chain<'_, '_, '_, A, K> {}

impl<A, K> Interactive for Chain<'_, '_, '_, A, K> {}

impl<A, K> crate::owned::options::sealed::HasResponses for Chain<'_, '_, '_, A, K> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

impl<A: 'static, K: Key> Chain<'_, '_, '_, A, K> {
    /// TODO(prose): adds the button; `on_change` runs with the state a
    /// click, Enter or Space asks for.
    #[track_caller]
    pub fn on_change(self, on_change: impl Fn(&mut A, Shown) + 'static) {
        self.on_change_with(move |app, _, shown| on_change(app, shown));
    }

    /// Like [`on_change`](Self::on_change), with a handler that also gets the egui
    /// context, for an effect the context performs.
    #[track_caller]
    pub fn on_change_with(self, on_change: impl Fn(&mut A, &egui::Context, Shown) + 'static) {
        let Self {
            b,
            key,
            current,
            opts,
            on_response,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(b, slot.id);
        let look = b.look().disclosure.clone();
        let mut keys = vec![];
        if current.is_open() {
            keys.push(crate::sheet::Key::Aria(crate::Aria::Expanded));
        }
        if enablement == Enablement::Disabled {
            keys.push(crate::sheet::Key::Aria(crate::Aria::Disabled));
        }
        let sense = enablement.apply(tw().sense_click());
        let box_classes = b.part_over(
            (crate::owned::button::Part::Root, &button_keys(enablement)),
            CollapsiblePart::Trigger,
            &keys,
            sense
                .flex()
                .items_center()
                .justify_center()
                .shrink_0()
                .merge(classes),
        );
        let glyph_classes = b.part(CollapsiblePart::TriggerIcon, &keys, tw().shrink_0());
        let glyph = look.tree.at(turned(
            b.ctx(),
            slot.id.with("chevron"),
            &glyph_classes,
            current,
        ));
        let button = b
            .div_in(&slot, box_classes, |b| b.icon(glyph_classes, glyph))
            .role(Role::Button)
            .expanded(current.is_open())
            .open_focus(autofocus.open_focus());
        let button = match name {
            Some(name) => button.named(name),
            None => button.draw(|_, ui| {
                crate::report(
                    ui.ctx(),
                    Problem::Unnamed,
                    Some(ui.node_response().id),
                    || {
                        "a disclosure button has no name; give it the row's label with `.named(..)`"
                            .to_owned()
                    },
                );
            }),
        };
        let button = button.draw(hooked(tooltip, autofocus, on_response));
        if enablement == Enablement::Enabled {
            button
                .clickable()
                .on_click_with(move |app: &mut A, ctx| on_change(app, ctx, toggled(current)));
        }
    }
}
