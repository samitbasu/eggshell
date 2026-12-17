//! The chip: a badge that can be clicked, removed, or both.

use std::rc::Rc;

use crate::contract::{BoxLook, Variant};
use crate::focus::Autofocus;
use crate::owned::options::{Interactive, Options, Resolved};
use crate::owned::{Enablement, NoHandler, OnResponse, Tip, tip_describes};
use crate::{Builder, Icon, Key, NodeUi as _, Tw, icons, tw};
use egui::{Context, Modifiers, Role};

use super::{Face, Look};

/// TODO(prose): a chip handler given with [`on_click`](ChipChain::on_click)
/// or [`on_remove`](ChipChain::on_remove).
pub struct Handler<A>(Rc<ChipFn<A>>);

type ChipFn<A> = dyn Fn(&mut A, &Context);

/// What a chip does: a chip that does nothing is a badge.
enum Actions<A> {
    Click(Handler<A>),
    Remove(Handler<A>),
    Both {
        click: Handler<A>,
        remove: Handler<A>,
    },
}

impl<A> Actions<A> {
    fn split(self) -> (Option<Handler<A>>, Option<Handler<A>>) {
        match self {
            Self::Click(click) => (Some(click), None),
            Self::Remove(remove) => (None, Some(remove)),
            Self::Both { click, remove } => (Some(click), Some(remove)),
        }
    }
}

/// Which part of a chip is its Tab stop.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// The chip, which is a button.
    Chip,
    /// The ×, on a chip that is only removed.
    Remove,
}

/// TODO(prose): a chip, a [`badge`](super::Ext::badge) that takes
/// input. Start one with [`Ext::chip`](super::Ext::chip), give it
/// an [`on_click`](Self::on_click), an [`on_remove`](Self::on_remove) or
/// both, and finish it with [`add`](Self::add).
///
/// A clickable chip is a button and a Tab stop; a removable one ends in a ×,
/// a button named "Remove \<label\>", and Backspace or Delete removes it
/// while it has focus. A chip that is only removable has the × as its Tab
/// stop. Either way the focus ring surrounds the whole chip, and the
/// chip's tooltip shows over all of it; its focus request and
/// [`on_response`](crate::owned::options::Respond::on_response) are its Tab stop's.
///
/// A chip with neither handler is not a chip, and cannot be added:
///
/// ```compile_fail
/// use eggshell_ui::Builder;
/// use eggshell_ui::prelude::*;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.chip("tag", "Rust").add();
/// }
/// ```
#[must_use = "a chip is not added until you call `.add()`"]
pub struct ChipChain<'s, 'b, 'f, A, K, C, R> {
    parts: Parts<'s, 'b, 'f, A, K>,
    click: C,
    remove: R,
}

/// What a chip is, apart from what it does.
struct Parts<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    face: Face,
    opts: Options,
    on_response: OnResponse<A>,
}

impl<A, K, C, R> crate::owned::options::sealed::HasOptions for ChipChain<'_, '_, '_, A, K, C, R> {
    fn options(&mut self) -> &mut Options {
        &mut self.parts.opts
    }
}

impl<A, K, C, R> crate::owned::options::Configure for ChipChain<'_, '_, '_, A, K, C, R> {}

impl<A, K, C, R> Interactive for ChipChain<'_, '_, '_, A, K, C, R> {}

impl<A, K, C, R> crate::owned::options::sealed::HasResponses for ChipChain<'_, '_, '_, A, K, C, R> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.parts.on_response
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key> ChipChain<'s, 'b, 'f, A, K, NoHandler, NoHandler> {
    pub(super) fn new(b: &'s mut Builder<'b, 'f, A>, key: K, label: String) -> Self {
        Self {
            parts: Parts {
                b,
                key,
                face: Face::new(label),
                opts: Options::new(),
                on_response: OnResponse::default(),
            },
            click: NoHandler,
            remove: NoHandler,
        }
    }
}

impl<A: 'static, K: Key, C, R> ChipChain<'_, '_, '_, A, K, C, R> {
    /// TODO(prose): draws the chip as the style's variant `variant`.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.parts.face.variant = Some(variant);
        self
    }

    /// TODO(prose): puts `icon` before the label, in the label's colour.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.parts.face.icon = Some(icon);
        self
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key, R> ChipChain<'s, 'b, 'f, A, K, NoHandler, R> {
    /// TODO(prose): makes the chip a button: `on_click` runs when it is
    /// clicked or activated with Space or Enter.
    pub fn on_click(
        self,
        on_click: impl Fn(&mut A) + 'static,
    ) -> ChipChain<'s, 'b, 'f, A, K, Handler<A>, R> {
        self.on_click_with(move |app, _| on_click(app))
    }

    /// Like [`on_click`](Self::on_click), with a handler that also gets the
    /// egui context, for an effect the context performs.
    pub fn on_click_with(
        self,
        on_click: impl Fn(&mut A, &Context) + 'static,
    ) -> ChipChain<'s, 'b, 'f, A, K, Handler<A>, R> {
        ChipChain {
            parts: self.parts,
            click: Handler(Rc::new(on_click)),
            remove: self.remove,
        }
    }
}

impl<'s, 'b, 'f, A: 'static, K: Key, C> ChipChain<'s, 'b, 'f, A, K, C, NoHandler> {
    /// TODO(prose): ends the chip in a ×: `on_remove` runs when the × is
    /// clicked, or Backspace or Delete is pressed while the chip has focus.
    pub fn on_remove(
        self,
        on_remove: impl Fn(&mut A) + 'static,
    ) -> ChipChain<'s, 'b, 'f, A, K, C, Handler<A>> {
        self.on_remove_with(move |app, _| on_remove(app))
    }

    /// Like [`on_remove`](Self::on_remove), with a handler that also gets
    /// the egui context, for an effect the context performs.
    pub fn on_remove_with(
        self,
        on_remove: impl Fn(&mut A, &Context) + 'static,
    ) -> ChipChain<'s, 'b, 'f, A, K, C, Handler<A>> {
        ChipChain {
            parts: self.parts,
            click: self.click,
            remove: Handler(Rc::new(on_remove)),
        }
    }
}

impl<A: 'static, K: Key> ChipChain<'_, '_, '_, A, K, Handler<A>, NoHandler> {
    /// TODO(prose): adds the chip.
    #[track_caller]
    pub fn add(self) {
        self.parts.finish(Actions::Click(self.click));
    }
}

impl<A: 'static, K: Key> ChipChain<'_, '_, '_, A, K, NoHandler, Handler<A>> {
    /// TODO(prose): adds the chip.
    #[track_caller]
    pub fn add(self) {
        self.parts.finish(Actions::Remove(self.remove));
    }
}

impl<A: 'static, K: Key> ChipChain<'_, '_, '_, A, K, Handler<A>, Handler<A>> {
    /// TODO(prose): adds the chip.
    #[track_caller]
    pub fn add(self) {
        self.parts.finish(Actions::Both {
            click: self.click,
            remove: self.remove,
        });
    }
}

impl<A: 'static, K: Key> Parts<'_, '_, '_, A, K> {
    #[track_caller]
    fn finish(self, actions: Actions<A>) {
        let Self {
            b,
            key,
            face,
            opts,
            on_response,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(b, slot.id);
        let (badge, core) = (b.look().badge.clone(), b.look().clone());
        let look = face.look(&badge);
        let name = name.unwrap_or_else(|| face.label.clone());
        #[cfg(debug_assertions)]
        if name.is_empty() {
            let id = egui::Id::NULL.with(("unnamed-chip", format!("{key:?}")));
            crate::report(b.ctx(), crate::Problem::Unnamed, Some(id), || {
                format!(
                    "the chip {key:?} has no label and no name: assistive technology cannot read it"
                )
            });
        }
        let (click, remove) = actions.split();
        let stop = match click {
            Some(_) => Stop::Chip,
            None => Stop::Remove,
        };
        // The ring while the × has the focus is the chip's own, not a look.
        let ring = match stop {
            Stop::Chip => tw(),
            Stop::Remove => focus_ring(look, &core, enablement),
        };
        let root = match stop {
            Stop::Chip => super::Root::Clickable,
            Stop::Remove => super::Root::Static,
        };
        let classes = face.part(b, &badge, root, enablement.apply(ring).merge(caller));
        let removes = remove.map(|Handler(remove)| remove);
        let (chip_hook, remove_hook) = match stop {
            Stop::Chip => (
                Some(Hook {
                    autofocus,
                    on_response,
                    described: None,
                }),
                None,
            ),
            Stop::Remove => (
                None,
                Some(Hook {
                    autofocus,
                    on_response,
                    described: tooltip.clone(),
                }),
            ),
        };
        let node = b.div_in(&slot, classes, |s| {
            face.content(s);
            if let Some(remove) = &removes {
                remove_button(s, &badge, &name, remove_hook, remove.clone());
            }
        });
        let node = node.tip_whole(tooltip);
        if let Some(Handler(click)) = click {
            let node = node
                .role(Role::Button)
                .named(name)
                .clickable()
                .on_click_with(move |app, ctx| click(app, ctx));
            let node = match chip_hook {
                Some(hook) => node
                    .open_focus(hook.autofocus.open_focus())
                    .draw(hook.run()),
                None => node,
            };
            if let Some(remove) = removes {
                let _ = node.draw(removes_on_key(remove));
            }
        }
    }
}

/// The focus request and response hook of a chip, for its Tab stop, which
/// the chip's tooltip describes when the stop is not the chip itself.
struct Hook<A> {
    autofocus: Autofocus,
    on_response: OnResponse<A>,
    described: Tip,
}

impl<A: 'static> Hook<A> {
    fn run(self) -> impl FnOnce(&mut A, &mut egui::Ui) + 'static {
        move |app, ui| {
            let response = ui.node_response();
            tip_describes(&response, &self.described);
            self.autofocus.apply(ui.ctx(), &response);
            self.on_response.run(app, &response);
        }
    }
}

/// The ring of a chip whose × is its Tab stop, shown while the × has focus.
fn focus_ring(look: BoxLook, core: &crate::Look, enablement: Enablement) -> Tw {
    match enablement {
        Enablement::Enabled => {
            let ring = look.paint.focus.unwrap_or(core.tokens.focus());
            let border = look.paint.states.focused.border;
            tw().focus_within(|p| {
                p.border_color(border)
                    .ring(ring.width.into())
                    .ring_color(ring.color)
            })
        }
        Enablement::Disabled => tw(),
    }
}

/// The × of a removable chip named `name`, with the chip's `hook` when it
/// is the chip's Tab stop.
fn remove_button<A: 'static>(
    b: &mut Builder<'_, '_, A>,
    badge: &Look,
    name: &str,
    hook: Option<Hook<A>>,
    remove: Rc<ChipFn<A>>,
) {
    let classes = tw()
        .flex()
        .items_center()
        .justify_center()
        .shrink_0()
        .sense_click()
        .transition(badge.transition)
        .attr("icon", "inline-end");
    let classes = b.part(super::Part::Remove, &[], classes);
    let classes = match hook {
        None => classes.focusable_none(),
        Some(_) => classes,
    };
    let clicked = remove.clone();
    let node = b
        .div_with_key("remove", classes, |s| {
            s.icon(tw(), Icon::new(icons::CLOSE));
        })
        .role(Role::Button)
        .named(format!("Remove {name}"))
        .clickable()
        .on_click_with(move |app, ctx| clicked(app, ctx));
    if let Some(hook) = hook {
        let _ = node
            .open_focus(hook.autofocus.open_focus())
            .draw(hook.run())
            .draw(removes_on_key(remove));
    }
}

/// Runs `remove` when Backspace or Delete is pressed while the node has
/// focus.
fn removes_on_key<A: 'static>(
    remove: Rc<ChipFn<A>>,
) -> impl FnOnce(&mut A, &mut egui::Ui) + 'static {
    move |app, ui| {
        if !ui.node_response().has_focus() {
            return;
        }
        let pressed = ui.input_mut(|input| {
            input.consume_key(Modifiers::NONE, egui::Key::Backspace)
                || input.consume_key(Modifiers::NONE, egui::Key::Delete)
        });
        if pressed {
            remove(app, ui.ctx());
        }
    }
}
