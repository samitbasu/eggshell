//! TODO(prose): the spinner, a loading indicator after shadcn/ui's Spinner:
//! lucide's `loader-circle`, turning.
//!
//! ```
//! use eggshell_ui::Builder;
//! use eggshell_ui::prelude::*;
//!
//! fn view(b: &mut Builder<'_, '_, ()>) {
//!     b.spinner("loading").add();
//!     b.spinner("saving").named("Saving").add();
//! }
//! ```

use std::time::Duration;

use crate::contract::{Keyed, Size};
use crate::owned::options::{Options, Resolved};
use crate::transition::cycle;
use crate::{Angle, Builder, Icon, Key, NodeUi as _, tw};
use egui::{Context, ImageSource, Role, WidgetInfo, include_image};

/// Lucide's `loader-circle` (ISC, `LUCIDE-LICENSE` beside it), the icon of
/// shadcn's `Loader2Icon`.
const LOADER: ImageSource<'static> = include_image!("loader-circle.svg");

/// TODO(prose): the look of [`spinner`](Ext::spinner)s.
///
/// ```
/// use std::time::Duration;
/// use eggshell_ui::owned::spinner::Look;
///
/// let mut page = eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega).build(egui::Theme::Light);
/// let mut look: Look = page.spinner.clone();
/// look.period = Duration::from_secs(2);
/// page.spinner = look;
/// assert_eq!(page.spinner.period, Duration::from_secs(2));
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Look {
    /// Side of the spinner per control size, in points.
    pub sizes: Keyed<Size, f32>,
    /// How long one turn takes.
    pub period: Duration,
}

/// TODO(prose): a spinner for the style's sheet, as shadcn's `spinner.tsx`
/// names it. Its turn is the widget's own motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the icon.
    Root,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "spinner.tsx";

    fn slot(self) -> &'static str {
        "spinner"
    }
}

impl Look {
    /// TODO(prose): a spinner as large as a control's icon at each of the
    /// style's sizes, turning once a second, as Tailwind's `animate-spin`.
    pub(crate) fn from_base(base: &crate::contract::Base<'_>) -> Self {
        use crate::theme::size;
        let t = base.tokens;
        let icon = t.points(t.icon_size);
        let tiny = t.points(crate::contract::Units::new(3.0));
        let sizes = Keyed::new(Size::DEFAULT, icon)
            .with(size::ICON, icon)
            .with(size::SM, icon)
            .with(size::XS, tiny)
            .with(size::ICON_SM, icon)
            .with(size::ICON_XS, tiny);
        Self {
            sizes,
            period: Duration::from_secs(1),
        }
    }
}

/// TODO(prose): adds [`spinner`](Self::spinner) to the builder.
pub trait Ext<'b, 'f, A> {
    /// TODO(prose): a spinner, drawn in the text colour at the control size
    /// and announced as a `Role::Status` named "Loading". Under reduced
    /// motion it stands still. Finish it with [`add`](Chain::add).
    fn spinner<'s, K: Key>(&'s mut self, key: K) -> Chain<'s, 'b, 'f, A, K>;
}

impl<'b, 'f, A: 'static> Ext<'b, 'f, A> for Builder<'b, 'f, A> {
    fn spinner<'s, K: Key>(&'s mut self, key: K) -> Chain<'s, 'b, 'f, A, K> {
        Chain {
            b: self,
            key,
            size: None,
            opts: Options::new(),
        }
    }
}

/// TODO(prose): a spinner. Start one with [`Ext::spinner`] and finish
/// it with [`add`](Self::add).
///
/// ```html
/// <svg role="status" aria-label="Loading" class="size-4 animate-spin">…loader-circle…</svg>
/// ```
#[must_use = "a spinner is not added until you call `.add()`"]
pub struct Chain<'s, 'b, 'f, A, K> {
    b: &'s mut Builder<'b, 'f, A>,
    key: K,
    size: Option<Size>,
    opts: Options,
}

impl<A, K> crate::owned::options::sealed::HasOptions for Chain<'_, '_, '_, A, K> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, K> crate::owned::options::Configure for Chain<'_, '_, '_, A, K> {}

impl<A: 'static, K: Key> Chain<'_, '_, '_, A, K> {
    /// TODO(prose): draws the spinner at the style's size `size`, in place of
    /// the control size it inherits.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// TODO(prose): adds the spinner.
    #[track_caller]
    pub fn add(self) {
        let Self { b, key, size, opts } = self;
        let slot = b.slot(&key);
        let Resolved {
            name,
            classes,
            tooltip,
            ..
        } = opts.resolve(b, slot.id);
        let ctx = b.ctx().clone();
        let look = b.look().spinner.clone();
        let size = size.unwrap_or_else(|| b.control_size());
        let side = *crate::owned::looks::entry(&ctx, &look.sizes, size);
        let name = name.unwrap_or_else(|| "Loading".to_owned());
        // The size is the widget's, from its size's entry (#348), over the
        // sheet's `size-4`.
        let classes = b.part(
            Part::Root,
            &[],
            tw().size_px(side)
                .shrink_0()
                .sense_hover()
                .focusable_none()
                .merge(classes),
        );
        let icon = Icon::new(LOADER).rotated(turned(&ctx, look.period));
        let _ = b
            .icon_with_key(key, classes, icon)
            .draw(move |_, ui| {
                let enabled = ui.is_enabled();
                ui.node_response()
                    .widget_info(|| WidgetInfo::labeled(Role::Status, enabled, &name));
            })
            .tip_whole(tooltip);
    }
}

/// How far a spinner has turned now: not at all under reduced motion.
fn turned(ctx: &Context, period: Duration) -> Angle {
    cycle(ctx, period).map_or(Angle::ZERO, |phase| {
        Angle::degrees(f32::from(phase) * 360.0)
    })
}
