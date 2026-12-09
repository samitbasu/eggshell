//! TODO(prose): the tabs' parts, which the segmented control draws too, and
//! their recorded exceptions over the generated `cn-tabs*` look.

#[cfg(feature = "tabs")]
mod widget;

#[cfg(feature = "tabs")]
pub use widget::{Chain, Changes, Ext, Unset};

use crate::contract::TextSize;
use crate::contract::{Keyed, Size, Variant};
use crate::rule::{Value, k};
use crate::sheet::{Key, Sheet, When};
use crate::theme::size;
use crate::{Aria, Builder, Match};

use super::{Enablement, segmented, segmented::Cell};

/// TODO(prose): the anatomy of tabs: shadcn's `tabs`. A segmented control is
/// a list of triggers alone.
///
/// TODO(prose): the keys its rules see: the size, `aria-disabled`, a list's
/// variant (shadcn's `default`, the only one eggshell draws), a trigger's
/// `aria-selected` (shadcn's `data-active`), and `data-[rows=wrapping]` on a
/// list and its triggers when they wrap, a key of eggshell's own: shadcn's
/// lists do not wrap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// TODO(prose): the tabs, holding the list and the panel.
    Root,
    /// TODO(prose): the track of triggers.
    List,
    /// TODO(prose): one trigger: a tab, or a segment.
    Trigger,
    /// TODO(prose): the panel of the selected tab.
    Content,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "tabs.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Root => "tabs",
            Self::List => "tabs-list",
            Self::Trigger => "tabs-trigger",
            Self::Content => "tabs-content",
        }
    }
}

/// The attribute of a list whose triggers wrap onto more rows.
const WRAPPING: (&str, &str) = ("rows", "wrapping");

/// The attribute of a list drawn on a panel.
const ON_PANEL: (&str, &str) = ("backdrop", "panel");

/// What a list is drawn on: the fill of the nearest container above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// No fill, or the page's `background`.
    Page,
    /// Any other fill, such as a card or a `muted` panel.
    Panel,
}

impl Backdrop {
    /// The backdrop of a list built by `b`.
    pub fn of<A>(b: &Builder<'_, '_, A>) -> Self {
        match b.fill() {
            Some(fill) if fill != b.style().tokens.background => Self::Panel,
            _ => Self::Page,
        }
    }
}

/// The keys a list and its triggers share.
fn shared_keys(size: Size, rows: segmented::Rows, enablement: Enablement) -> Vec<Key> {
    let mut keys = vec![Key::Size(size)];
    if rows == segmented::Rows::Wrapping {
        keys.push(Key::Attr(WRAPPING.0, WRAPPING.1));
    }
    if enablement == Enablement::Disabled {
        keys.push(Key::Aria(Aria::Disabled));
    }
    keys
}

impl Part {
    /// TODO(prose): the size whose rules draw triggers of `size` here: `size`, or the style's default reported as missing.
    #[track_caller]
    pub fn size_key<A>(b: &Builder<'_, '_, A>, size: Size) -> Size {
        let sizes = sizes();
        sizes.lookup(b.ctx(), size);
        sizes.key_for(size)
    }

    /// TODO(prose): the keys of a list of `size` laid out in `rows` on `backdrop`, for [`Builder::part`](crate::Builder::part).
    ///
    /// ```
    /// use eggshell_ui::contract::Size;
    /// use eggshell_ui::owned::{Enablement, segmented, tabs::{Backdrop, Part}};
    ///
    /// let keys = Part::list_keys(
    ///     Size::DEFAULT,
    ///     segmented::Rows::One,
    ///     Enablement::Enabled,
    ///     Backdrop::Page,
    /// );
    /// assert_eq!(keys.len(), 2);
    /// ```
    pub fn list_keys(
        size: Size,
        rows: segmented::Rows,
        enablement: Enablement,
        backdrop: Backdrop,
    ) -> Vec<Key> {
        let mut keys = shared_keys(size, rows, enablement);
        keys.push(Key::Variant(Variant::DEFAULT));
        if backdrop == Backdrop::Panel {
            keys.push(Key::Attr(ON_PANEL.0, ON_PANEL.1));
        }
        keys
    }

    /// TODO(prose): the keys of a trigger in such a list, the selected one if `cell` is pressed.
    ///
    /// ```
    /// use eggshell_ui::Aria;
    /// use eggshell_ui::contract::Size;
    /// use eggshell_ui::owned::{segmented::{Cell, self}, Enablement, tabs::Part};
    /// use eggshell_ui::sheet::Key;
    ///
    /// let keys = Part::trigger_keys(
    ///     Size::DEFAULT,
    ///     segmented::Rows::One,
    ///     Cell::Pressed,
    ///     Enablement::Enabled,
    /// );
    /// assert!(keys.contains(&Key::Aria(Aria::Selected)));
    /// ```
    pub fn trigger_keys(
        size: Size,
        rows: segmented::Rows,
        cell: Cell,
        enablement: Enablement,
    ) -> Vec<Key> {
        let mut keys = shared_keys(size, rows, enablement);
        if cell == Cell::Pressed {
            keys.push(Key::Aria(Aria::Selected));
        }
        keys
    }
}

/// The sizes the tabs and the segmented control are drawn at: shadcn's one
/// and eggshell's own smaller two.
fn sizes() -> Keyed<Size, ()> {
    Keyed::new(Size::DEFAULT, ())
        .with(size::SM, ())
        .with(size::XS, ())
}

/// A tab list's and its triggers' metrics at a size. The track's padding is
/// `k::list_padding` and the gap between wrapped rows 2 pt at every size.
struct Metrics {
    height: Value<f32>,
    cell_padding_x: Value<f32>,
    cell_padding_y: Value<f32>,
    icon_size: Value<f32>,
    text: Option<Value<TextSize>>,
}

/// tabs.tsx, trigger: `h-[calc(100%-1px)]`.
const CELL_TRIM: f32 = 1.0;

/// The trigger's `border`.
const CELL_BORDER: f32 = 1.0;

/// The gap between a wrapping list's rows.
const ROW_GAP: f32 = 2.0;

fn metrics(size: Size) -> Metrics {
    let at = |height: Value<f32>,
              cell_padding_x: Value<f32>,
              icon_size: Value<f32>,
              text: Option<Value<TextSize>>| {
        let line = text.as_ref().unwrap_or(&k::control_text_size).line_height();
        let inside = height
            .sub(k::list_padding.scale(2.0))
            .offset(-CELL_TRIM)
            .offset(-2.0 * CELL_BORDER);
        // tabs.tsx, trigger: `px-2 py-1` in a box 1 px shorter than the
        // list's inside, which overflows its `text-sm` by 1 px (Luma's
        // `p-1` list by 3 px); the overflow comes out of the padding
        // instead, as centring the text in CSS draws it.
        let cell_padding_y = k::cell_padding_y
            .mul(k::spacing)
            .offset(-CELL_TRIM / 2.0)
            .min(inside.sub(line).div(2.0));
        Metrics {
            height,
            cell_padding_x,
            cell_padding_y,
            icon_size,
            text,
        }
    };
    let padding_x = || k::cell_padding_x.mul(k::spacing);
    let icon = || k::icon_size.mul(k::spacing);
    match size {
        s if s == size::XS => at(
            k::control_height.sub(k::points(3.0)),
            padding_x().sub(k::points(1.0)).max(0.0),
            k::points(3.0),
            Some(k::text.xs),
        ),
        s if s == size::SM => at(
            k::control_height.sub(k::points(1.0)),
            padding_x(),
            icon(),
            None,
        ),
        _ => at(k::control_height, padding_x(), icon(), None),
    }
}

/// Writes the tabs' recorded exceptions over the rules at the sheet's current
/// layer: on a panel the list's track takes the `input` fill, where shadcn's
/// `bg-muted` would vanish on a muted panel and fade on a dark card (#346);
/// a trigger's
/// `h-[calc(100%-1px)]` is the list's full height inside a list padded half a
/// point more, with the point its `text-sm` would overflow taken out of its
/// own padding; the sizes other than the default keep their metrics; and
/// wrapping lists, eggshell's own, keep their rows, with each trigger growing
/// from its content's width where `flex-1` would share a row equally.
pub(crate) fn write_exceptions(sheet: &mut Sheet) {
    sheet.rule_when(
        Part::List,
        When::always().attr(ON_PANEL.0, ON_PANEL.1),
        |t| t.bg(k::input),
    );
    let one_row = When::always().not_attr(WRAPPING.0, WRAPPING.1);
    let wrapping = When::always().attr(WRAPPING.0, WRAPPING.1);
    let sizes = sizes();
    let default = sizes.default_key();
    for size in sizes.keys() {
        let when = When::always().size(size);
        let m = metrics(size);
        sheet.rule_when(Part::Trigger, when, |t| t.py_px(m.cell_padding_y));
        sheet.rule_when(Part::List, one_row.size(size), |t| {
            t.py_px(k::list_padding.offset(CELL_TRIM / 2.0))
        });
        sheet.rule_when(Part::List, wrapping.size(size), |t| {
            t.flex_wrap().h_auto().gap_px(ROW_GAP)
        });
        if size == default {
            sheet.rule_when(Part::List, when, |t| t);
            continue;
        }
        sheet.rule_when(Part::List, one_row.size(size), |t| t.h_px(m.height));
        sheet.rule_when(Part::Trigger, when, |t| {
            let t = t
                .px_px(m.cell_padding_x)
                .descendants(Match::glyph(), |g| g.size_px(m.icon_size));
            match m.text {
                Some(text) => t.text_size(text.size(), text.line_height()),
                None => t,
            }
        });
    }
    sheet.rule_when(Part::Trigger, one_row, |t| t.h_full());
    sheet.rule_when(Part::Trigger, wrapping, |t| t.h_auto().basis_auto());
}
