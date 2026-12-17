//! The splitter: a handle between two panes of a flex container that sizes
//! one of them, which the pointer drags and the keyboard steps.

use std::ops::{Bound, RangeBounds};
use std::rc::Rc;

use std::time::Duration;

use egui::{CursorIcon, Key, Modifiers, Pos2, Role, Ui};
use taffy::FlexDirection;

use super::options::{Interactive, Options, Resolved};
use super::{OnResponse, number, tipped};
use crate::builder::Slot;
use crate::draw::pane_rect;
use crate::plane::Axis;
use crate::sheet::{Key as SheetKey, Sheet, when};
use crate::{Builder, NodeUi as _, Opacity, tw};

/// TODO(prose): a splitter's anatomy for the style's sheet, after shadcn's
/// `resizable` handle. The area's `hover:` holds while it is hovered or
/// focused, so the parts in it can follow with `group_hover:` once the area
/// is a `group`.
///
/// TODO(prose): the keys its rules see: `data-[orientation=vertical]` for a
/// splitter between side-by-side panes, whose line runs down,
/// `data-[orientation=horizontal]` for one between stacked panes,
/// `data-[dragging=true]` on every part while it is dragged, and
/// `data-[focus-visible=true]` while the area has keyboard focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the hit area, which takes the pointer and focus:
    /// shadcn's `after:` of the handle. It takes only the line's room in the
    /// layout and reaches over the panes on both sides, above them.
    Area,
    /// TODO(prose): what fills the hit area, a faint band while hot.
    Band,
    /// TODO(prose): the line along the middle: shadcn's `resizable-handle`.
    Handle,
    /// TODO(prose): the grip on the line, drawn when the splitter asks for
    /// it with [`with_handle`](Chain::with_handle): shadcn's
    /// `resizable-handle-icon`.
    HandleIcon,
}

impl crate::sheet::Part for Part {
    const SOURCE: &'static str = "resizable.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Area => "resizable-handle-area",
            Self::Band => "resizable-handle-band",
            Self::Handle => "resizable-handle",
            Self::HandleIcon => "resizable-handle-icon",
        }
    }
}

/// The attribute every part of a dragged splitter carries.
const DRAGGING: (&str, &str) = ("dragging", "true");

/// The attribute every part of a splitter with keyboard focus carries.
const FOCUS_VISIBLE: (&str, &str) = ("focus-visible", "true");

/// The hit area's points on each side of the line: with the 1 pt line it is
/// 7 points across, an odd number, so the line is centred on whole pixels.
const OVERHANG: f32 = 3.0;

/// Writes the splitter's recorded exceptions: its hit area, shadcn's
/// absolutely placed `after:` of the handle, is a node of its own around the
/// line whose negative margins give back all but the line's room, so the
/// panes meet the line, and which is stacked over them; its band centres the
/// line. shadcn turns the grip of a splitter between stacked panes with
/// `rotate-90`; here it swaps its width and height, `h-1 w-6` for the
/// generated `h-6 w-1`.
pub(crate) fn write_exceptions(sheet: &mut Sheet) {
    use crate::rule::k;
    // Opaque, unlike shadcn's translucent `bg-border`: egui paints in one
    // pass, so a translucent grip lets the line under it show through as a
    // stripe. Composited over the background, it looks as shadcn's does
    // there; a theme whose border is opaque is unchanged.
    let grip = k::border.faded_over(Opacity::new(1.0), k::background);
    let across = 2.0 * OVERHANG + 1.0;
    let vertical = when().attr("orientation", "vertical");
    let horizontal = when().attr("orientation", "horizontal");
    sheet
        .rule(Part::Area, |t| t.flex().shrink_0().self_stretch().z(1))
        .rule_when(Part::Area, vertical, |t| t.w_px(across).mx_px(-OVERHANG))
        .rule_when(Part::Area, horizontal, |t| t.h_px(across).my_px(-OVERHANG))
        .rule(Part::Band, |t| t.flex().flex_1().justify_center())
        .rule_when(Part::Band, horizontal, |t| t.flex_col())
        .rule(Part::HandleIcon, |t| t.bg(grip))
        .rule_when(Part::HandleIcon, horizontal, |t| t.w(6.0).h(1.0));
}

/// Writes [`Refinement::SplitterBand`](crate::refine::Refinement::SplitterBand),
/// the user's C2 look (#53): while the splitter is hot a band of
/// `primary`/15 fills its hit area and its line turns `primary`, fading in
/// and out over 150 ms.
pub(crate) fn write_band(sheet: &mut Sheet) {
    use crate::rule::k;
    let fade = Duration::from_millis(150);
    let dragging = when().attr(DRAGGING.0, DRAGGING.1);
    let band = || k::primary.gamma_multiply(Opacity::new(0.15));
    sheet
        .rule(Part::Area, |t| t.group())
        .rule(Part::Band, |t| {
            t.transition(fade).group_hover(|p| p.bg(band()))
        })
        .rule_when(Part::Band, dragging, |t| t.bg(band()))
        .rule(Part::Handle, |t| {
            t.transition(fade).group_hover(|p| p.bg(k::primary))
        })
        .rule_when(Part::Handle, dragging, |t| t.bg(k::primary));
}

/// TODO(prose): a pane's size along its container's axis, in points; never
/// negative or NaN.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct PaneSize(f32);

impl PaneSize {
    /// TODO(prose): `points`, at least zero; NaN is zero.
    pub fn new(points: f32) -> Self {
        Self(if points.is_nan() {
            0.0
        } else {
            points.max(0.0)
        })
    }
}

impl From<f32> for PaneSize {
    fn from(points: f32) -> Self {
        Self::new(points)
    }
}

impl From<PaneSize> for f32 {
    fn from(size: PaneSize) -> f32 {
        size.0
    }
}

/// Which neighbour of the splitter it sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Before,
    After,
}

/// The sizes a pane may take.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Limits {
    min: PaneSize,
    max: Option<PaneSize>,
}

impl Limits {
    const ANY: Self = Self {
        min: PaneSize(0.0),
        max: None,
    };

    /// The limits `range` sets, or `Err` with them ended at their start
    /// when `range` ends before it starts.
    fn of(range: impl RangeBounds<f32>) -> Result<Self, Self> {
        let end = |bound: Bound<&f32>| match bound {
            Bound::Included(&points) | Bound::Excluded(&points) => Some(PaneSize::new(points)),
            Bound::Unbounded => None,
        };
        let min = end(range.start_bound()).unwrap_or_default();
        match end(range.end_bound()) {
            Some(max) if max < min => Err(Self {
                min,
                max: Some(min),
            }),
            max => Ok(Self { min, max }),
        }
    }

    fn clamp(self, points: f32) -> PaneSize {
        let at_least = PaneSize::new(points).max(self.min);
        self.max.map_or(at_least, |max| at_least.min(max))
    }
}

impl PaneSize {
    fn max(self, other: Self) -> Self {
        if other > self { other } else { self }
    }

    fn min(self, other: Self) -> Self {
        if other < self { other } else { self }
    }
}

/// The axis a splitter moves along, and which way along it grows its pane.
#[derive(Clone, Copy, Debug)]
struct Travel {
    axis: Axis,
    grows: Grows,
}

/// Whether moving the handle towards the end of the axis grows the pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grows {
    TowardsEnd,
    TowardsStart,
}

/// The arrow keys that move a handle along `axis`, towards the start first.
fn keys(axis: Axis) -> (Key, Key) {
    match axis {
        Axis::X => (Key::ArrowLeft, Key::ArrowRight),
        Axis::Y => (Key::ArrowUp, Key::ArrowDown),
    }
}

fn cursor(axis: Axis) -> CursorIcon {
    match axis {
        Axis::X => CursorIcon::ResizeColumn,
        Axis::Y => CursorIcon::ResizeRow,
    }
}

impl Travel {
    fn of(direction: FlexDirection, side: Side) -> Self {
        let (horizontal, reversed) = match direction {
            FlexDirection::Row => (Axis::X, false),
            FlexDirection::RowReverse => (Axis::X, true),
            FlexDirection::Column => (Axis::Y, false),
            FlexDirection::ColumnReverse => (Axis::Y, true),
        };
        let grows = if (side == Side::Before) != reversed {
            Grows::TowardsEnd
        } else {
            Grows::TowardsStart
        };
        Self {
            axis: horizontal,
            grows,
        }
    }

    /// How much the pane grows when the handle moves `by` along the axis.
    fn growth(self, by: f32) -> f32 {
        match self.grows {
            Grows::TowardsEnd => by,
            Grows::TowardsStart => -by,
        }
    }
}

/// Where a press on the handle started, and the pane's size then.
#[derive(Clone, Copy, Debug)]
struct Press {
    pointer: f32,
    size: f32,
}

/// The grip's size across the line, in points: the line's, with a whole
/// number of physical pixels on each side, as near the declared size as
/// that allows. Snapped to pixels, its edges are then the line's moved by
/// whole pixels, so the two share one centre wherever the line falls.
/// shadcn's 4 pt grip on its 1 pt line cannot be centred on whole pixels at
/// 1x; there it is drawn 5 pixels across.
fn centered_across<A>(
    b: &Builder<'_, '_, A>,
    (line, grip): (&crate::Tw, &crate::Tw),
    axis: Axis,
) -> f32 {
    let spacing = b.look().tokens.spacing;
    let across = |classes: &crate::Tw| {
        let size = classes.layout_at(spacing).size;
        let side = match axis {
            Axis::X => size.width,
            Axis::Y => size.height,
        };
        crate::builder::length_px(side.into_raw())
    };
    centered_on(across(grip), across(line), b.ctx().pixels_per_point())
}

/// `across` points, made `line` points with a whole number of pixels on
/// each side.
pub(crate) fn centered_on(across: f32, line: f32, pixels_per_point: f32) -> f32 {
    let side = ((across - line) / 2.0 * pixels_per_point).round().max(0.0);
    line + 2.0 * side / pixels_per_point
}

/// The arrow keys' steps, in points.
const STEP: f32 = 10.0;
const SHIFT_STEP: f32 = 50.0;

/// TODO(prose): a splitter that does not yet know which pane it sizes. Start
/// one with [`Builder::splitter`].
///
/// ```compile_fail
/// # use eggshell_ui::Builder;
/// # fn view(b: &mut Builder<'_, '_, f32>) {
/// b.splitter("left").on_resize(|_: &mut f32, _| {});
/// # }
/// ```
///
/// ```compile_fail
/// # use eggshell_ui::Builder;
/// # use eggshell_ui::owned::splitter::PaneSize;
/// # fn view(b: &mut Builder<'_, '_, f32>) {
/// b.splitter("left")
///     .before(PaneSize::new(240.0))
///     .after(PaneSize::new(240.0))
///     .on_resize(|_: &mut f32, _| {});
/// # }
/// ```
///
/// ```compile_fail
/// #![deny(unused_must_use)]
/// # use eggshell_ui::Builder;
/// # use eggshell_ui::owned::splitter::PaneSize;
/// # fn view(b: &mut Builder<'_, '_, f32>) {
/// b.splitter("left").before(PaneSize::new(240.0)).range(160.0..=480.0);
/// # }
/// ```
#[must_use = "a splitter is not added until you call `.before(..)` or `.after(..)`, then `.on_resize(..)`"]
pub struct Start<'a, 'f, A> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
}

impl<'a, 'f, A: 'static> Start<'a, 'f, A> {
    pub(super) fn new<K: crate::Key>(b: Builder<'a, 'f, A>, key: K) -> Self {
        Self {
            slot: b.slot(&key),
            b,
        }
    }

    /// TODO(prose): sizes the sibling before the splitter, now `size`.
    pub fn before(self, size: PaneSize) -> Chain<'a, 'f, A> {
        Chain::new(self, Side::Before, size)
    }

    /// TODO(prose): sizes the sibling after the splitter, now `size`.
    pub fn after(self, size: PaneSize) -> Chain<'a, 'f, A> {
        Chain::new(self, Side::After, size)
    }
}

/// TODO(prose): a splitter sizing one of its neighbours. Finish it with
/// [`on_resize`](Self::on_resize).
///
/// ```
/// use eggshell_ui::prelude::*;
/// use eggshell_ui::owned::splitter::PaneSize;
/// use eggshell_ui::{Builder, tw};
///
/// struct App {
///     sidebar: PaneSize,
/// }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.div(tw().flex().size_full(), |b| {
///         b.div(tw().w_px(app.sidebar.into()).shrink_0(), |_| {});
///         b.splitter("left")
///             .before(app.sidebar)
///             .range(160.0..=480.0)
///             .reset_to(240.0)
///             .named("Sidebar")
///             .on_resize(|app: &mut App, size| app.sidebar = size);
///         b.div(tw().flex_1(), |_| {});
///     });
/// }
/// ```
///
/// Its shared options come from [`Configure`](crate::owned::options::Configure),
/// [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond), in scope through the
/// [`prelude`](crate::prelude).
#[must_use = "a splitter is not added until you call `.on_resize(..)`"]
pub struct Chain<'a, 'f, A> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    side: Side,
    size: PaneSize,
    limits: Limits,
    reset: Option<PaneSize>,
    grip: Grip,
    opts: Options,
    on_response: OnResponse<A>,
}

/// Whether a splitter draws a grip on its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grip {
    None,
    Shown,
}

impl<'a, 'f, A: 'static> Chain<'a, 'f, A> {
    fn new(start: Start<'a, 'f, A>, side: Side, size: PaneSize) -> Self {
        Self {
            b: start.b,
            slot: start.slot,
            side,
            size,
            limits: Limits::ANY,
            reset: None,
            grip: Grip::None,
            opts: Options::new(),
            on_response: OnResponse::default(),
        }
    }

    /// TODO(prose): the sizes the pane may take, in points: `a..=b`, `a..`
    /// or `..=b`.
    #[track_caller]
    pub fn range(mut self, range: impl RangeBounds<f32>) -> Self {
        let bounds = (range.start_bound().cloned(), range.end_bound().cloned());
        let limits = Limits::of(bounds).unwrap_or_else(|ended| {
            crate::report::report(
                self.b.ctx(),
                crate::Problem::BadRange,
                Some(self.slot.id),
                || {
                    format!(
                        "the splitter range {bounds:?} ends before it starts; it ends at its start"
                    )
                },
            );
            ended
        });
        self.limits = limits;
        self
    }

    /// TODO(prose): the size a double-click puts the pane back to.
    pub fn reset_to(mut self, size: impl Into<PaneSize>) -> Self {
        self.reset = Some(size.into());
        self
    }

    /// TODO(prose): a grip on the line, as shadcn's `withHandle` draws:
    /// [`Part::HandleIcon`].
    pub fn with_handle(mut self) -> Self {
        self.grip = Grip::Shown;
        self
    }

    /// TODO(prose): adds the splitter; `set` runs with the pane's new size.
    #[track_caller]
    pub fn on_resize(self, set: impl Fn(&mut A, PaneSize) + 'static) {
        self.on_resize_with(move |app, _, size| set(app, size));
    }

    /// Like [`on_resize`](Self::on_resize), with a handler that also gets
    /// the egui context, for an effect the context performs.
    #[track_caller]
    pub fn on_resize_with(self, set: impl Fn(&mut A, &egui::Context, PaneSize) + 'static) {
        let Self {
            mut b,
            slot,
            side,
            size,
            limits,
            reset,
            grip,
            opts,
            on_response,
        } = self;
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(&mut b, slot.id);
        let direction = b.flex();
        if direction.is_none() {
            crate::report::report(
                b.ctx(),
                crate::Problem::MisplacedSplitter,
                Some(slot.id),
                || {
                    format!(
                        "the splitter {} is not in a flex container; it travels as in a row",
                        slot.readable()
                    )
                },
            );
        }
        let travel = Travel::of(direction.unwrap_or(FlexDirection::Row), side);
        let dragged = b.ctx().is_being_dragged(slot.id);
        let mut keys = vec![match travel.axis {
            Axis::X => SheetKey::Attr("orientation", "vertical"),
            Axis::Y => SheetKey::Attr("orientation", "horizontal"),
        }];
        if dragged {
            keys.push(SheetKey::Attr(DRAGGING.0, DRAGGING.1));
        }
        if b.ctx().memory(|memory| memory.has_focus(slot.id)) {
            keys.push(SheetKey::Attr(FOCUS_VISIBLE.0, FOCUS_VISIBLE.1));
        }
        let own = enablement.apply(tw().sense_click_drag());
        let classes = b.part(Part::Area, &keys, own.merge(caller));
        let band = b.part(Part::Band, &keys, tw());
        let line = b.part(Part::Handle, &keys, tw());
        let grip = match grip {
            Grip::Shown => {
                let declared = (
                    b.resolved_part(Part::Handle, &keys),
                    b.resolved_part(Part::HandleIcon, &keys),
                );
                let across = centered_across(&b, (&declared.0, &declared.1), travel.axis);
                let grip = b.part(Part::HandleIcon, &keys, tw());
                Some(grip.merge(match travel.axis {
                    Axis::X => tw().w_px(across),
                    Axis::Y => tw().h_px(across),
                }))
            }
            Grip::None => None,
        };
        let set = Rc::new(set);
        let handle = Handle {
            travel,
            size,
            limits,
            reset,
        };
        if dragged {
            b.size_in_flight();
        }
        let node = b
            .div_in(&slot, classes, |b| {
                b.div_with_key("band", band, |b| {
                    b.div_with_key("line", line, |b| {
                        if let Some(grip) = grip {
                            b.div_with_key("grip", grip, |_| {});
                        }
                    });
                });
            })
            .role(Role::Splitter)
            .sizes_pane(side)
            .finger_sized()
            .open_focus(autofocus.open_focus());
        let node = match name {
            Some(name) => node.named(name),
            None => node,
        };
        node.draw(move |app, ui| {
            let response = tipped(ui, ui.node_response(), &tooltip);
            autofocus.apply(ui.ctx(), &response);
            handle.draw(ui, |size| set(app, ui.ctx(), size));
            on_response.run(app, &response);
        });
    }
}

impl<A> crate::owned::options::sealed::HasOptions for Chain<'_, '_, A> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A> crate::owned::options::Configure for Chain<'_, '_, A> {}

impl<A> Interactive for Chain<'_, '_, A> {}

impl<A> crate::owned::options::sealed::HasResponses for Chain<'_, '_, A> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

/// What a splitter's draw closure needs.
struct Handle {
    travel: Travel,
    size: PaneSize,
    limits: Limits,
    reset: Option<PaneSize>,
}

impl Handle {
    fn draw(&self, ui: &Ui, set: impl FnOnce(PaneSize)) {
        let response = ui.node_response();
        let axis = self.travel.axis;
        let laid = pane_rect(ui).map_or(f32::from(self.size), |pane| axis.of(pane.size()));
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(cursor(axis));
        }
        let wanted = self
            .dragged_to(ui, &response, laid)
            .or_else(|| {
                response
                    .double_clicked()
                    .then_some(self.reset)
                    .flatten()
                    .map(f32::from)
            })
            .or_else(|| {
                response
                    .has_focus()
                    .then(|| self.keyed_to(ui, laid))
                    .flatten()
            });
        if let Some(size) = wanted.map(|points| self.limits.clamp(points))
            && size != self.size
        {
            set(size);
        }
        let (min, max) = (self.limits.min, self.limits.max);
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_numeric_value(f64::from(f32::from(self.size)));
            node.set_min_numeric_value(f64::from(f32::from(min)));
            if let Some(max) = max {
                node.set_max_numeric_value(f64::from(f32::from(max)));
            }
            node.set_orientation(match axis {
                Axis::X => egui::accesskit::Orientation::Vertical,
                Axis::Y => egui::accesskit::Orientation::Horizontal,
            });
        });
    }

    /// Where a drag puts the pane: its size at the press plus the pointer's
    /// travel since, so that clamping never accumulates drift.
    fn dragged_to(&self, ui: &Ui, response: &egui::Response, laid: f32) -> Option<f32> {
        let id = response.id.with("press");
        let along = |at: Pos2| self.travel.axis.at(at);
        if response.drag_started() {
            let origin = ui.input(|input| input.pointer.press_origin());
            if let Some(origin) = origin.or(response.interact_pointer_pos()) {
                let press = Press {
                    pointer: along(origin),
                    size: laid,
                };
                ui.data_mut(|data| data.insert_temp(id, press));
            }
        }
        let press = ui.data(|data| data.get_temp::<Press>(id));
        if response.drag_stopped() {
            ui.data_mut(|data| data.remove::<Press>(id));
        }
        let (press, at) = press.zip(response.interact_pointer_pos())?;
        response
            .dragged()
            .then(|| press.size + self.travel.growth(along(at) - press.pointer))
    }

    /// Where the keys pressed this frame put the pane.
    fn keyed_to(&self, ui: &Ui, laid: f32) -> Option<f32> {
        number::hold_arrows(ui);
        let (start, end) = keys(self.travel.axis);
        let consume = |modifiers, key| ui.input_mut(|input| input.consume_key(modifiers, key));
        let stepped = [(Modifiers::SHIFT, SHIFT_STEP), (Modifiers::NONE, STEP)]
            .into_iter()
            .find_map(|(modifiers, step)| {
                let by = if consume(modifiers, end) {
                    step
                } else if consume(modifiers, start) {
                    -step
                } else {
                    return None;
                };
                Some(laid + self.travel.growth(by))
            });
        let home = number::pressed(ui, Key::Home).then_some(f32::from(self.limits.min));
        let end = number::pressed(ui, Key::End)
            .then_some(self.limits.max)
            .flatten()
            .map(f32::from);
        stepped.or(home).or(end)
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// TODO(prose): a splitter between two panes of the flex container it is
    /// built in.
    pub fn splitter<K: crate::Key>(&mut self, key: K) -> Start<'_, 'f, A> {
        Start::new(self.reborrow(), key)
    }
}

#[cfg(test)]
mod tests {
    use super::centered_on;

    #[test]
    fn the_grip_is_the_line_and_whole_pixels_each_side() {
        assert_eq!(centered_on(4.0, 1.0, 1.0), 5.0, "1 px line, 2 px a side");
        assert_eq!(centered_on(4.0, 1.0, 2.0), 4.0, "2 px line, 3 px a side");
        let at_one_and_a_half = centered_on(4.0, 1.0, 1.5) * 1.5;
        assert!(
            (at_one_and_a_half - 5.5).abs() < 1e-4,
            "1.5 px line, 2 px a side"
        );
        assert_eq!(centered_on(3.0, 1.0, 1.0), 3.0);
    }
}
