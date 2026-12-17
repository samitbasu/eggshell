//! TODO(prose): a line between groups of content: shadcn's `separator`.

use egui::Role;

use crate::owned::options::{Options, Resolved};
use crate::sheet::Key as SheetKey;
use crate::{Builder, Key, NodeUi as _, tw};

/// TODO(prose): a separator's anatomy for the style's sheet.
///
/// TODO(prose): the keys its rules see: `data-[orientation=…]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the line.
    Root,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "separator.tsx";

    fn slot(self) -> &'static str {
        "separator"
    }
}

/// TODO(prose): which way a separator runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: horizontal or vertical.
pub enum Orientation {
    /// TODO(prose): across, between blocks stacked down.
    Horizontal,
    /// TODO(prose): down, between items side by side.
    Vertical,
}

impl Orientation {
    pub(crate) fn key(self) -> SheetKey {
        match self {
            Self::Horizontal => SheetKey::Attr("orientation", "horizontal"),
            Self::Vertical => SheetKey::Attr("orientation", "vertical"),
        }
    }
}

impl<'b, 'f, A: 'static> Builder<'b, 'f, A> {
    /// TODO(prose): a separator running as `orientation` says. Like shadcn's,
    /// it is decorative: assistive technology does not see it.
    pub fn separator(&mut self, orientation: Orientation) {
        let classes = self.part(Part::Root, &[orientation.key()], tw());
        self.div(classes, |_| {});
    }

    /// TODO(prose): a [`separator`](Self::separator) keyed `key`, which takes
    /// the shared options: classes, a tooltip, and a name, which makes it
    /// no longer decorative. Finish it with [`add`](Chain::add).
    pub fn separator_with_key<K: Key>(
        &mut self,
        key: K,
        orientation: Orientation,
    ) -> Chain<'_, 'b, 'f, A, K> {
        Chain {
            b: self,
            key,
            orientation,
            opts: Options::new(),
        }
    }
}

/// TODO(prose): a separator. Start one with
/// [`Builder::separator_with_key`] and finish it with [`add`](Self::add).
///
/// ```html
/// <div data-slot="separator" data-orientation="horizontal" role="none" class="shrink-0 bg-border data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full"></div>
/// ```
#[must_use = "a separator is not added until you call `.add()`"]
pub struct Chain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    orientation: Orientation,
    opts: Options,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Chain<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for Chain<'_, '_, '_, A, K> {}

impl<A: 'static, K: Key> Chain<'_, '_, '_, A, K> {
    /// TODO(prose): adds the separator. A named one is announced as a
    /// separator, as shadcn's is with `decorative={false}`.
    #[track_caller]
    pub fn add(self) {
        let Self {
            b,
            key,
            orientation,
            opts,
        } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, slot.id);
        // A node shows its role to assistive technology only if it senses.
        let own = match name {
            Some(_) => tw().sense_hover(),
            None => tw(),
        };
        let classes = b.part(Part::Root, &[orientation.key()], own.merge(classes));
        let node = b.div_in(&slot, classes, |_| {}).tip_whole(tooltip);
        if let Some(name) = name {
            let along = match orientation {
                Orientation::Horizontal => egui::accesskit::Orientation::Horizontal,
                Orientation::Vertical => egui::accesskit::Orientation::Vertical,
            };
            node.role(Role::Splitter).named(name).draw(move |_, ui| {
                ui.ctx()
                    .accesskit_node_builder(ui.node_response().id, |node| {
                        node.set_orientation(along);
                    });
            });
        }
    }
}
