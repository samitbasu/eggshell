//! The owned select: an input-like trigger that opens a list of options.
//! The list is an overlay anchored to the trigger, and the select owns whether
//! it is open: in egui's temp data, keyed by the trigger.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use egui::accesskit::HasPopup;
use egui::{Context, Id, Key, Role, WidgetInfo, vec2};

use super::choice::{self, Choice, IntoChoice};
use super::number::{hold_arrows, pressed};
use super::options::Refused;
use super::options::{Interactive, Options, Resolved, Validity};
use super::{Chevron, Enablement, OnResponse, check, describe, tipped};
use crate::Aria;
use crate::builder::Slot;
use crate::contract::{SelectLook, Size};
use crate::nav::Reveal;
use crate::overlay::{
    Among, Anchor, Distance, Entrance, Fit, Focus, ItemAligned, MatchWidth, Nav, Outside,
    Placement, Shown, Wrap,
};
use crate::overlay_chain::OverlayChain;
use crate::sheet::{Key as SheetKey, Part as SheetPart, Sheet, when};
use crate::{Builder, NodeUi as _, nav, tw};

/// The parts of a select's list.
#[derive(Hash, Debug, Clone, Copy)]
enum Node {
    List,
    Box,
    Rows,
    Group,
    Option(usize),
}

/// TODO(prose): a select's anatomy for the [`Sheet`],
/// as shadcn's `select.tsx` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Part {
    /// TODO(prose): the box that shows the chosen option.
    Trigger,
    /// TODO(prose): the chosen option's label in the trigger.
    Value,
    /// TODO(prose): the chevron in the trigger.
    TriggerIcon,
    /// TODO(prose): the box of the open list.
    Content,
    /// TODO(prose): the options of the list, together.
    Group,
    /// TODO(prose): one option of the list.
    Item,
    /// TODO(prose): the room an option keeps for its check mark.
    ItemIndicator,
    /// TODO(prose): the check mark of the chosen option.
    ItemIndicatorIcon,
    /// The bar over the top of a list that can scroll up, which scrolls it up
    /// while the pointer rests on it.
    ScrollUpButton,
    /// The bar under the bottom of a list that can scroll down, which scrolls
    /// it down while the pointer rests on it.
    ScrollDownButton,
}

impl SheetPart for Part {
    const SOURCE: &'static str = "select.tsx";

    fn slot(self) -> &'static str {
        match self {
            Self::Trigger => "select-trigger",
            Self::Value => "select-value",
            Self::TriggerIcon => "select-trigger-icon",
            Self::Content => "select-content",
            Self::Group => "select-group",
            Self::Item => "select-item",
            Self::ItemIndicator => "select-item-indicator",
            Self::ItemIndicatorIcon => "select-item-indicator-icon",
            Self::ScrollUpButton => "select-scroll-up-button",
            Self::ScrollDownButton => "select-scroll-down-button",
        }
    }
}

/// Writes the select's recorded exception over the rules at the sheet's
/// current layer: a size the trigger's rules leave out keeps its metrics.
pub(crate) fn write_select_exceptions(sheet: &mut Sheet, select: &SelectLook) {
    for size in select.sizes.keys() {
        if sheet
            .unnamed(Part::Trigger, &[SheetKey::Size(size)])
            .is_none()
        {
            continue;
        }
        let m = *select.sizes.get(size);
        sheet.rule_when(Part::Trigger, when().size(size), move |t| {
            let t = t
                .h_px(f32::from(m.height))
                .px_px(f32::from(m.padding_x))
                .gap_px(f32::from(m.gap))
                .rounded_px(f32::from(m.radius.corner()));
            match m.text {
                Some(text) => t
                    .text_px(f32::from(text.size))
                    .leading_px(f32::from(text.line_height)),
                None => t,
            }
        });
    }
}

/// Where a select's list opens: the `position` of shadcn's `SelectContent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// Exhaustive: Radix Select's `position`: item-aligned or popper.
pub enum Position {
    /// Over the trigger, with the chosen option's label where the trigger
    /// shows it, or the first enabled option's when none is chosen: Radix's
    /// `item-aligned`. The list is at least as wide as the trigger and shifts
    /// to stay 10 points inside the window, keeping five rows; a longer list
    /// scrolls, opened with the chosen option in view. It opens and closes
    /// without motion. A list with no enabled option opens as
    /// [`Popper`](Self::Popper).
    #[default]
    ItemAligned,
    /// Below the trigger, at least as wide, flipping above it for want of
    /// room: Radix's `popper`.
    Popper,
}

/// How far an open list keeps from the window's edges: Radix's
/// `CONTENT_MARGIN`.
const CONTENT_MARGIN: f32 = 10.0;

/// How often a scroll button scrolls the list by a row while the pointer
/// rests on it.
const AUTO_SCROLL: Duration = Duration::from_millis(50);

/// Whether the list is shown.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Listing {
    #[default]
    Closed,
    Open,
}

impl Listing {
    fn of(ctx: &Context, trigger: Id) -> Self {
        ctx.data(|data| data.get_temp(trigger.with("select-listing")))
            .unwrap_or_default()
    }

    fn store(self, ctx: &Context, trigger: Id) {
        ctx.data_mut(|data| data.insert_temp(trigger.with("select-listing"), self));
        ctx.request_repaint();
    }

    fn toggled(self) -> Self {
        match self {
            Self::Closed => Self::Open,
            Self::Open => Self::Closed,
        }
    }
}

/// A trigger that shows the chosen option and opens the list of `options`,
/// drawn from the [`Look`](crate::Look). Start one with [`Builder::select`] and finish it
/// with [`on_change`](Self::on_change).
///
/// With the trigger focused, Space, Enter, ArrowDown and ArrowUp open the
/// list. While it is open the arrows (and Home and End) move the highlight,
/// Enter or Space choose the highlighted option, and Escape closes it.
/// Clicking an option chooses it. The list opens over the trigger unless
/// [`position`](Self::position) says otherwise. A list taller than the room
/// it has scrolls, with a button at each end it can scroll past.
///
/// ```html
/// <button role="combobox" class="flex items-center justify-between gap-2 h-9 w-fit px-3 rounded-md
///   border border-input shadow-xs focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50">
///   Europe <svg class="size-4 opacity-50">chevron-down</svg>
/// </button>
/// ```
///
/// Its shared options come from [`Configure`](crate::owned::options::Configure),
/// [`Interactive`] and
/// [`Respond`](crate::owned::options::Respond), in scope through the
/// [`prelude`](crate::prelude). Its classes are the trigger's,
/// which is `w-fit` until then.
#[must_use = "a select is not added until you call `.on_change(..)`"]
pub struct Chain<'a, 'f, A, T> {
    b: Builder<'a, 'f, A>,
    slot: Slot,
    list: Slot,
    current: T,
    options: Vec<Choice<T>>,
    opts: Options,
    gap: Option<Distance>,
    position: Position,
    size: Option<Size>,
    placeholder: String,
    on_response: OnResponse<A>,
    validity: Validity,
}

impl<'a, 'f, A: 'static, T: Copy + PartialEq + 'static> Chain<'a, 'f, A, T> {
    /// A select over `options` of which `current` is chosen.
    pub(super) fn new<K: crate::Key, O: IntoChoice<T>>(
        b: Builder<'a, 'f, A>,
        key: K,
        current: T,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        Self {
            slot: b.slot(&key),
            list: b.slot(&(key, Node::List)),
            b,
            current,
            options: choice::collect(options),
            opts: Options::new(),
            gap: None,
            position: Position::default(),
            size: None,
            placeholder: String::new(),
            on_response: OnResponse::default(),
            validity: Validity::Valid,
        }
    }

    /// The text the trigger shows, in the muted colour, while no option is
    /// `current`: shadcn's `<SelectValue placeholder>`. For a select that
    /// starts with nothing chosen, make the value an `Option`: `None` matches
    /// no option, and each option is `Some` of its value.
    ///
    /// ```
    /// use eggshell_ui::prelude::*;
    /// use eggshell_ui::Builder;
    ///
    /// struct App { region: Option<usize> }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    ///     let regions = ["Europe", "Asia"].into_iter().enumerate();
    ///     b.select("region", app.region, regions)
    ///         .placeholder("Pick a region")
    ///         .named("Region")
    ///         .on_change(|app, region| app.region = region);
    /// }
    /// ```
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// TODO(prose): marks the select invalid while `error` is `Some`, as
    /// [`text_field::Chain::invalid`](crate::owned::text_field::Chain::invalid)
    /// does: its trigger's border and ring turn destructive.
    pub fn invalid(mut self, error: Option<impl Into<String>>) -> Self {
        self.validity = Validity::of(error);
        self
    }

    /// The gap between the trigger and its list, in place of the look's
    /// [`MenuLook::gap`](crate::contract::MenuLook::gap), when the list
    /// opens as [`Position::Popper`].
    pub fn gap(mut self, gap: Distance) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Where the list opens. [`Position::ItemAligned`] unless set.
    pub fn position(mut self, position: Position) -> Self {
        self.position = position;
        self
    }

    /// TODO(prose): draws at the style's size `size`, over the one the subtree inherits.
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Adds the select. `choose` runs with the chosen value.
    #[track_caller]
    pub fn on_change(self, choose: impl Fn(&mut A, T) + 'static) {
        self.on_change_with(move |app, _, value| choose(app, value));
    }

    /// Adds the select. `choose` gets the application and the egui context,
    /// for a value the context holds.
    #[track_caller]
    pub fn on_change_with(self, choose: impl Fn(&mut A, &Context, T) + 'static) {
        let Self {
            mut b,
            slot,
            list,
            current: chosen,
            options,
            opts,
            gap,
            position,
            size,
            placeholder,
            on_response,
            validity,
        } = self;
        let Resolved {
            name,
            classes: caller,
            enablement,
            tooltip,
            autofocus,
            ..
        } = opts.resolve(&mut b, slot.id);
        let ctx = b.ctx().clone();
        let trigger = slot.id;
        if enablement == Enablement::Disabled && Listing::of(&ctx, trigger) == Listing::Open {
            Listing::Closed.store(&ctx, trigger);
        }
        let look = b.look().clone();
        let gap = gap.unwrap_or(look.menu.gap);
        let mut keys = vec![SheetKey::Size(b.size_of(size))];
        if enablement == Enablement::Disabled {
            keys.push(SheetKey::Aria(Aria::Disabled));
        }
        keys.extend(validity.key(enablement));
        keys.extend(super::expanded_key(
            Listing::of(&ctx, trigger) == Listing::Open,
        ));
        let current = options.iter().position(|option| option.value == chosen);
        if current.is_none() {
            keys.push(SheetKey::Attr("placeholder", "true"));
        }
        let own = enablement.apply(tw().sense_click());
        let classes = b.part(Part::Trigger, &keys, own.merge(caller));
        let value_classes = b.part(Part::Value, &[], tw());
        let icon = b.part(Part::TriggerIcon, &[], tw());
        let value = current
            .and_then(|at| options.get(at))
            .map_or_else(String::new, |option| option.label.clone());
        let shown = match current {
            Some(_) => value.clone(),
            None => placeholder.clone(),
        };
        let name = name.unwrap_or_default();
        let label = name.clone();
        let value_slot = b.slot_of(trigger.with("select-value"), "select-value".to_owned());
        let value_id = value_slot.id;
        b.div_in(&slot, classes, |b| {
            b.text_in(&value_slot, value_classes, shown);
            b.icon(icon, Chevron::Down.icon());
        })
        .open_focus(autofocus.open_focus())
        .draw(move |app, ui| {
            let response = tipped(ui, ui.node_response(), &tooltip);
            validity.describe(ui.ctx(), response.id);
            autofocus.apply(ui.ctx(), &response);
            let ctx = ui.ctx();
            hold_arrows(ui);
            let listing = Listing::of(ctx, trigger);
            let arrowed = response.has_focus()
                && listing == Listing::Closed
                && (pressed(ui, Key::ArrowDown) | pressed(ui, Key::ArrowUp));
            if response.clicked() || arrowed {
                listing.toggled().store(ctx, trigger);
            }
            on_response.run(app, &response);
            response.widget_info(|| WidgetInfo {
                current_text_value: Some(value.clone()),
                ..WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &label)
            });
            let open = Listing::of(ctx, trigger) == Listing::Open;
            ctx.accesskit_node_builder(response.id, |node| {
                node.set_expanded(open);
                node.set_has_popup(HasPopup::Listbox);
                if !placeholder.is_empty() {
                    node.set_placeholder(placeholder.clone());
                }
            });
        });
        {
            let shown = match Listing::of(&ctx, trigger) {
                Listing::Open => Shown::Open,
                Listing::Closed => Shown::Closed,
            };
            let first_enabled = (0..options.len()).find(|&at| enabled(&options, at));
            let aligned = match position {
                Position::ItemAligned => first_enabled.map(|first| current.unwrap_or(first)),
                Position::Popper => None,
            };
            let options = List {
                options,
                current,
                aligned,
                trigger,
                list: list.id,
                gap,
            };
            let choose: Choose<A, T> = Rc::new(choose);
            let close = ctx.clone();
            let chain = OverlayChain::new(b.reborrow(), list)
                .anchor(Anchor::Node(trigger))
                .placement(options.placement())
                .shown(shown);
            let chain = match aligned {
                Some(at) => chain
                    .match_width(MatchWidth::Content)
                    .item_aligned(ItemAligned {
                        value: value_id,
                        text: options.text_id(),
                        among: Among::of(at, options.options.len()),
                        cover: options.end_id(End::Up),
                    })
                    .entrance(Entrance::Fade)
                    .transition(Duration::ZERO),
                None => chain.match_width(MatchWidth::Anchor),
            };
            chain
                .focus(Focus::Stay)
                .nav(Nav::Listbox)
                .wrap(Wrap::Stop)
                .outside(Outside::Swallow)
                .role(Role::ListBox)
                .named(name)
                .on_dismiss(move |_| Listing::Closed.store(&close, trigger))
                .children_fitted(|s, fit| options.show(s, &choose, fit));
        }
    }
}

type Choose<A, T> = Rc<dyn Fn(&mut A, &Context, T)>;

fn enabled<T>(options: &[Choice<T>], at: usize) -> bool {
    options.get(at).is_some_and(|option| {
        option.gated(Enablement::Enabled, Refused::No).0 == Enablement::Enabled
    })
}

/// An end of the list, which a scroll button covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Up,
    Down,
}

/// The options of an open list.
struct List<T> {
    options: Vec<Choice<T>>,
    current: Option<usize>,
    /// The option laid over the trigger, when the list opens item-aligned.
    aligned: Option<usize>,
    trigger: Id,
    list: Id,
    gap: Distance,
}

impl<T: Copy + 'static> List<T> {
    /// Where the list goes: under the trigger, flipping above it for want of
    /// room, unless it is laid over it.
    fn placement(&self) -> Placement {
        Placement::below()
            .gap(self.gap)
            .margin(Distance::new(CONTENT_MARGIN))
    }

    /// The label of the option laid over the trigger.
    fn text_id(&self) -> Id {
        self.list.with("select-item-text")
    }

    fn end_id(&self, end: End) -> Id {
        self.list.with(("select-scroll-button", end as u8))
    }

    fn show<'f, A: 'static>(&self, s: &mut Builder<'_, 'f, A>, choose: &Choose<A, T>, fit: Fit) {
        let content = s.part(Part::Content, &[], tw().flex().flex_col().min_h_0());
        let group = s.part(Part::Group, &[], tw().flex().flex_col());
        let bars = match fit {
            Fit::Short { .. } => tw().scrollbar_none(),
            Fit::Measuring | Fit::Fits => tw(),
        };
        let opening = !nav::has_highlight(s.kept(), self.list);
        let row = Cell::new(None);
        super::fitted_box_with(
            s,
            fit,
            (Node::Box, Node::Rows),
            (content, bars),
            |s, scroller| {
                s.div_with_key(Node::Group, group, |s| {
                    row.set(self.rows(s, choose, (fit, scroller)));
                });
            },
            |s, scroller| self.ends(s, (fit, scroller), opening, row.get()),
        );
    }

    /// The scroll buttons at the ends the list can scroll past. While the
    /// list is measured, the top one is built for the room it covers.
    fn ends<'f, A: 'static>(
        &self,
        s: &mut Builder<'_, 'f, A>,
        (fit, scroller): (Fit, Option<Id>),
        opening: bool,
        row: Option<Id>,
    ) {
        let (up, down) = match (fit, scroller) {
            (Fit::Measuring, _) => (self.aligned.is_some(), false),
            (
                Fit::Short {
                    natural,
                    height,
                    scrolled,
                },
                Some(scroller),
            ) => {
                let viewport = s.shell().viewport(scroller).filter(|_| !opening);
                let (offset, max) = match viewport {
                    Some(viewport) => (
                        viewport.offset().y,
                        viewport.content.height() - viewport.rect.height(),
                    ),
                    None => (scrolled, natural.y - height),
                };
                (offset > 0.5, offset < max - 0.5)
            }
            _ => (false, false),
        };
        for (end, shown) in [(End::Up, up), (End::Down, down)] {
            if shown {
                self.scroll_button(s, end, scroller, row);
            }
        }
    }

    fn scroll_button<'f, A: 'static>(
        &self,
        s: &mut Builder<'_, 'f, A>,
        end: End,
        scroller: Option<Id>,
        row: Option<Id>,
    ) {
        let (part, edge, chevron, sign) = match end {
            End::Up => (Part::ScrollUpButton, tw().top(0.0), Chevron::Up, -1.0),
            End::Down => (Part::ScrollDownButton, tw().bottom(0.0), Chevron::Down, 1.0),
        };
        let own = tw().absolute().inset_x(0.0).sense_hover().merge(edge);
        let classes = s.part(part, &[], own);
        let slot = s.slot_of(self.end_id(end), part.slot().to_owned());
        s.div_in(&slot, classes, |s| s.icon(tw(), chevron.icon()))
            .draw(move |_, ui| {
                let response = ui.node_response();
                let since = response.id.with("auto-scroll");
                let (Some(scroller), true) = (scroller, response.hovered()) else {
                    ui.data_mut(|data| data.remove::<f64>(since));
                    return;
                };
                let now = ui.input(|input| input.time);
                // A pointer that only rests where the list opened over it does
                // not scroll, as in Radix, which starts on a move or a press.
                let stirred = ui.input(|input| {
                    input.pointer.delta() != egui::Vec2::ZERO || input.pointer.any_down()
                });
                let from = match ui.data(|data| data.get_temp::<f64>(since)) {
                    Some(from) => from,
                    None if stirred => {
                        ui.data_mut(|data| data.insert_temp(since, now));
                        now
                    }
                    None => return,
                };
                if now - from >= AUTO_SCROLL.as_secs_f64()
                    && let Some(shell) =
                        crate::shell::shell_or_report(ui, "a select's scroll button")
                {
                    let step = row
                        .and_then(|row| ui.ctx().read_response(row))
                        .map_or(0.0, |row| row.rect.height());
                    shell.scroll_by(scroller, vec2(0.0, sign * step));
                    ui.data_mut(|data| data.insert_temp(since, now));
                }
                ui.ctx().request_repaint_after(AUTO_SCROLL);
            });
    }

    /// Builds the rows, and returns the id of the one a scroll button steps
    /// by.
    fn rows<'f, A: 'static>(
        &self,
        s: &mut Builder<'_, 'f, A>,
        choose: &Choose<A, T>,
        (fit, scroller): (Fit, Option<Id>),
    ) -> Option<Id> {
        let start = self
            .current
            .filter(|&at| enabled(&self.options, at))
            .or_else(|| (0..self.options.len()).find(|&at| enabled(&self.options, at)));
        // Scrolled to once the list is drawn, in the container it is drawn in.
        if let Some(at) = start.filter(|_| fit != Fit::Measuring) {
            let item = s.id_of(Node::Option(at));
            let reveal = match (self.aligned, fit) {
                (None, _) => Reveal::Center,
                (Some(_), Fit::Short { scrolled, .. }) => {
                    Reveal::At(scroller.map(|scroller| (scroller, scrolled)))
                }
                (Some(_), Fit::Measuring | Fit::Fits) => Reveal::At(None),
            };
            nav::highlight_initially(s.ctx(), s.kept(), (self.list, item, self.trigger), reveal);
        }
        let ctx = s.ctx().clone();
        for (index, option) in self.options.iter().enumerate() {
            let (enablement, tooltip) = option.gated(Enablement::Enabled, Refused::No);
            let marked = Some(index) == self.current;
            let (label, value) = (option.label.clone(), option.value);
            let keys: &[SheetKey] = match enablement {
                Enablement::Enabled => &[],
                Enablement::Disabled => &[SheetKey::Aria(Aria::Disabled)],
            };
            let own = enablement.senses();
            let item = s.part(Part::Item, keys, own.focusable_none());
            let indicator = s.part(Part::ItemIndicator, &[], tw());
            let mark = s.part(Part::ItemIndicatorIcon, &[], tw());
            let text = (Some(index) == self.aligned)
                .then(|| s.slot_of(self.text_id(), "select-item-text".to_owned()));
            let row = s
                .div_with_key(Node::Option(index), item, |s| {
                    match &text {
                        Some(text) => s.text_in(text, tw(), label.clone()),
                        None => s.text(tw(), label.clone()),
                    }
                    s.div(indicator, |s| {
                        if marked {
                            s.icon(mark, check());
                        }
                    });
                })
                .role(Role::ListBoxOption)
                .named(label.clone());
            let mut row = row.draw(move |_, ui| {
                let response = ui.node_response();
                describe(&response, enablement, Role::ListBoxOption, None, &label);
                if let Some(shell) = crate::shell::shell_or_report(ui, "a select's option") {
                    crate::nav::announce_highlight(ui.ctx(), &shell.kept, response.id);
                }
            });
            if let Some(tip) = tooltip {
                row = row.tip(tip);
            }
            if enablement == Enablement::Enabled {
                let (choose, close) = (Rc::clone(choose), ctx.clone());
                let trigger = self.trigger;
                row.clickable().on_click(move |app| {
                    choose(app, &close, value);
                    Listing::Closed.store(&close, trigger);
                });
            }
        }
        self.aligned.or(start).map(|at| s.id_of(Node::Option(at)))
    }
}

impl<A, T> crate::owned::options::sealed::HasOptions for Chain<'_, '_, A, T> {
    fn options(&mut self) -> &mut Options {
        &mut self.opts
    }
}

impl<A, T> crate::owned::options::Configure for Chain<'_, '_, A, T> {}

impl<A, T> Interactive for Chain<'_, '_, A, T> {}

impl<A, T> crate::owned::options::sealed::HasResponses for Chain<'_, '_, A, T> {
    type App = A;

    fn responses(&mut self) -> &mut OnResponse<A> {
        &mut self.on_response
    }
}

impl<'b, 'f, A: 'static> crate::Builder<'b, 'f, A> {
    /// A select over `options` (anything [`IntoChoice`]), of which `current`
    /// is chosen; the trigger shows the label of the chosen one. Assistive
    /// technology sees the trigger as a `Role::ComboBox`, the open list as a
    /// `Role::ListBox` and each option as a `Role::ListBoxOption`.
    pub fn select<K: crate::Key, T: Copy + PartialEq + 'static, O: IntoChoice<T>>(
        &mut self,
        key: K,
        current: T,
        options: impl IntoIterator<Item = O>,
    ) -> Chain<'_, 'f, A, T> {
        Chain::new(self.reborrow(), key, current, options)
    }
}
