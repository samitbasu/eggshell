//! TODO(prose): badges, small labels after shadcn/ui's Badge, and chips,
//! badges that can be clicked or removed.
//!
//! ```
//! use eggshell_ui::Builder;
//! use eggshell_ui::prelude::*;
//!
//! struct App { tags: Vec<String>, filter: Option<String> }
//!
//! fn view(b: &mut Builder<'_, '_, App>, app: &App) {
//!     b.badge("new", "New").add();
//!     for (index, tag) in app.tags.iter().enumerate() {
//!         let picked = tag.clone();
//!         b.chip(("tag", index), tag.as_str())
//!             .on_click(move |app: &mut App| app.filter = Some(picked.clone()))
//!             .on_remove(move |app: &mut App| {
//!                 app.tags.remove(index);
//!             })
//!             .add();
//!     }
//! }
//! ```

mod chip;
mod look;

use crate::contract::{BoxLook, Variant};
use crate::owned::NoHandler;
use crate::owned::options::{Options, Resolved};
use crate::sheet::Key as SheetKey;
use crate::{Builder, Icon, Key, Tw, tw};

/// shadcn's badge variants, by shadcn's names. A badge that names none is
/// [`DEFAULT`](variant::DEFAULT).
pub mod variant {
    use crate::contract::Variant;

    /// `default`: filled with the primary colour.
    pub const DEFAULT: Variant = Variant::DEFAULT;
    /// `secondary`: filled with the secondary colour.
    pub const SECONDARY: Variant = Variant("secondary");
    /// `destructive`: in the destructive colour.
    pub const DESTRUCTIVE: Variant = Variant("destructive");
    /// `outline`: bordered, on the background.
    pub const OUTLINE: Variant = Variant("outline");
    /// `ghost`: no fill until the pointer is over it.
    pub const GHOST: Variant = Variant("ghost");
    /// `link`: primary-coloured text, underlined under the pointer.
    pub const LINK: Variant = Variant("link");
}

/// TODO(prose): a badge's anatomy for the style's sheet: shadcn's `badge`.
/// A chip is a badge too, one that can be clicked or removed.
///
/// TODO(prose): the keys its rules see: the variant, and `data-[link=true]`
/// on a chip that can be clicked, shadcn's badge rendered as a link (`[a]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the badge.
    Root,
    /// TODO(prose): a removable chip's ×.
    Remove,
}

/// Whether a badge's root takes clicks, as a chip that is a button does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Root {
    Static,
    Clickable,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "badge.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "badge",
            Self::Remove => "badge-remove",
        }
    }
}

/// Writes the badge's recorded exceptions: the × of a removable chip, which
/// shadcn's badge has no slot for, draws its glyph at `size-3`, as the
/// badge's own icon is (`size-2.5` in Mira, `style-mira.css` 96); Mira's
/// and Sera's text is `text-[0.625rem]` (`style-mira.css` 96,
/// `style-sera.css` 92) on the page's `leading-normal` line, which the
/// importer cannot map yet.
pub(crate) fn write_exceptions(sheet: &mut crate::sheet::Sheet, style: crate::theme::ShadcnStyle) {
    use crate::theme::ShadcnStyle;
    sheet.rule(Part::Remove, |t| {
        let side = match style {
            #[cfg(feature = "style-vega")]
            ShadcnStyle::Vega => 3.0,
            #[cfg(feature = "style-nova")]
            ShadcnStyle::Nova => 3.0,
            #[cfg(feature = "style-maia")]
            ShadcnStyle::Maia => 3.0,
            #[cfg(feature = "style-lyra")]
            ShadcnStyle::Lyra => 3.0,
            #[cfg(feature = "style-mira")]
            ShadcnStyle::Mira => 2.5,
            #[cfg(feature = "style-luma")]
            ShadcnStyle::Luma => 3.0,
            #[cfg(feature = "style-sera")]
            ShadcnStyle::Sera => 3.0,
            #[cfg(feature = "style-rhea")]
            ShadcnStyle::Rhea => 3.0,
        };
        t.children(crate::Match::icon(), |glyph| glyph.size(side))
    });
    sheet.rule(Part::Root, |t| match style {
        #[cfg(feature = "style-vega")]
        ShadcnStyle::Vega => t,
        #[cfg(feature = "style-nova")]
        ShadcnStyle::Nova => t,
        #[cfg(feature = "style-maia")]
        ShadcnStyle::Maia => t,
        #[cfg(feature = "style-lyra")]
        ShadcnStyle::Lyra => t,
        #[cfg(feature = "style-mira")]
        ShadcnStyle::Mira => {
            let size = crate::rule::k::text.base.size().scale(0.625);
            t.text_px(&size).leading_px(size.scale(1.5))
        }
        #[cfg(feature = "style-luma")]
        ShadcnStyle::Luma => t,
        #[cfg(feature = "style-sera")]
        ShadcnStyle::Sera => {
            let size = crate::rule::k::text.base.size().scale(0.625);
            t.text_px(&size).leading_px(size.scale(1.5))
        }
        #[cfg(feature = "style-rhea")]
        ShadcnStyle::Rhea => t,
    });
}

/// The attribute of a chip that can be clicked: shadcn's badge as a link.
const LINK: (&str, &str) = ("link", "true");

pub use chip::{ChipChain, Handler};
pub use look::Look;

/// TODO(prose): adds [`badge`](Self::badge) and [`chip`](Self::chip) to the
/// builder.
pub trait Ext<'b, 'f, A> {
    /// TODO(prose): a badge reading `text`: a label that takes no input.
    /// Finish it with [`add`](Chain::add).
    fn badge<'s, K: Key>(&'s mut self, key: K, text: impl Into<String>) -> Chain<'s, 'b, 'f, A, K>;

    /// TODO(prose): a chip reading `label`: a badge that can be clicked, or
    /// removed with its × or with Backspace or Delete while it has focus, or
    /// both. It is added by [`add`](ChipChain::add) once it has an
    /// [`on_click`](ChipChain::on_click) or an
    /// [`on_remove`](ChipChain::on_remove).
    fn chip<'s, K: Key>(
        &'s mut self,
        key: K,
        label: impl Into<String>,
    ) -> ChipChain<'s, 'b, 'f, A, K, NoHandler, NoHandler>;
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn badge<'s, K: Key>(&'s mut self, key: K, text: impl Into<String>) -> Chain<'s, 'b, 'f, A, K> {
        Chain {
            b: self,
            key,
            opts: Options::new(),
            face: Face::new(text.into()),
        }
    }

    fn chip<'s, K: Key>(
        &'s mut self,
        key: K,
        label: impl Into<String>,
    ) -> ChipChain<'s, 'b, 'f, A, K, NoHandler, NoHandler> {
        ChipChain::new(self, key, label.into())
    }
}

/// What a badge and a chip both show and are drawn with.
struct Face {
    label: String,
    variant: Option<Variant>,
    icon: Option<Icon>,
}

impl Face {
    fn new(label: String) -> Self {
        Self {
            label,
            variant: None,
            icon: None,
        }
    }

    /// The look of the face's variant, else the look's default.
    fn look(&self, look: &Look) -> BoxLook {
        *look.variants.get(self.variant(look))
    }

    fn variant(&self, look: &Look) -> Variant {
        self.variant.unwrap_or(look.variants.default_key())
    }

    /// The variant the look draws for the badge's: a variant its sheet
    /// does not name is reported and drawn as the look's default.
    #[track_caller]
    fn drawn(&self, ctx: &egui::Context, sheet: &crate::sheet::Sheet, look: &Look) -> Variant {
        let variant = self.variant(look);
        if sheet
            .keys::<Part>()
            .any(|key| key == SheetKey::Variant(variant))
        {
            return variant;
        }
        crate::report(
            ctx,
            crate::Problem::MissingLookEntry,
            Some(egui::Id::NULL.with(("style-entry", format!("{variant:?}")))),
            || format!("the look defines no {variant:?}; drawing its default entry"),
        );
        look.variants.default_key()
    }

    /// The badge's classes: the look's sheet, then `classes` over them.
    #[track_caller]
    fn part<A>(&self, b: &mut Builder<'_, '_, A>, look: &Look, root: Root, classes: Tw) -> Tw {
        let drawn = self.drawn(b.ctx(), &b.look().sheet, look);
        let mut keys = vec![SheetKey::Variant(drawn)];
        let stop = match root {
            Root::Clickable => {
                keys.push(SheetKey::Attr(LINK.0, LINK.1));
                tw().sense_click()
            }
            Root::Static => tw(),
        };
        b.part(Part::Root, &keys, stop.merge(classes))
    }

    /// Builds the icon and the label.
    fn content<A>(self, b: &mut Builder<'_, '_, A>) {
        if let Some(icon) = self.icon {
            b.icon(tw().shrink_0().attr("icon", "inline-start"), icon);
        }
        b.text(tw(), self.label);
    }
}

/// TODO(prose): a badge, after shadcn/ui's Badge: a label drawn in the
/// [`Look`] variant's rest colours, which takes no input. Start one
/// with [`Ext::badge`] and finish it with [`add`](Self::add).
///
/// ```html
/// <span class="inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 rounded-4xl border border-transparent px-2 py-0.5 text-xs font-medium whitespace-nowrap bg-primary text-primary-foreground">Badge</span>
/// ```
#[must_use = "a badge is not added until you call `.add()`"]
pub struct Chain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    opts: Options,
    face: Face,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Chain<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for Chain<'_, '_, '_, A, K> {}

impl<A: 'static, K: Key> Chain<'_, '_, '_, A, K> {
    /// TODO(prose): draws the badge as the style's variant `variant`.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.face.variant = Some(variant);
        self
    }

    /// TODO(prose): puts `icon` before the text, in the text's colour.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.face.icon = Some(icon);
        self
    }

    /// TODO(prose): adds the badge.
    #[track_caller]
    pub fn add(self) {
        let Self { b, key, opts, face } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, slot.id);
        let badge = b.look().badge.clone();
        // A node shows its name to assistive technology only if it senses.
        let own = match name {
            Some(_) => tw().sense_hover(),
            None => tw(),
        };
        let classes = face.part(b, &badge, Root::Static, own.merge(classes));
        let node = b
            .div_in(&slot, classes, |s| face.content(s))
            .tip_whole(tooltip);
        if let Some(name) = name {
            node.named(name);
        }
    }
}
