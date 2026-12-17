//! The chain `Builder::overlay` starts.

use core::marker::PhantomData;
use core::time::Duration;

use egui::{Id, Role};

use crate::builder::{Builder, Slot};
use crate::overlay::{
    Anchor, Band, Behavior, DismissOn, Dismissed, Fit, Focus, HoverIntent, ItemAligned, MatchWidth,
    Modal, Nav, Outside, Placement, PointerOpen, ReturnsTo, Showing, Wrap,
};
use crate::pipeline::DismissFn;
use crate::presence::{Entrance, ExitedFn, Motion, Shown, Staged};
use crate::roots::{OverlayDecl, Presentation};
use crate::scroll::Description;
use crate::tw::Easing;

/// An overlay chain that has no anchor yet.
#[derive(Clone, Copy, Debug)]
pub struct Unplaced;

/// An overlay chain placed next to its anchor.
#[derive(Clone, Copy, Debug)]
pub struct Anchored {
    anchor: Anchor,
    placement: Placement,
    match_width: MatchWidth,
    aligned: Option<ItemAligned>,
}

/// An overlay chain that covers the screen with a scrim and holds a dialog
/// box or a sheet, which the content's classes size.
#[derive(Clone, Copy, Debug)]
pub struct Modally {
    modal: Modal,
}

/// TODO(prose): an overlay chain not given [`shown`](OverlayChain::shown): the
/// overlay is open exactly in the frames that declare it, and has no motion.
///
/// ```
/// use eggshell_ui::overlay::{Anchor, OverlayChain, Static, Unplaced};
/// use eggshell_ui::Builder;
///
/// fn start<'b, 'f>(b: &'b mut Builder<'_, 'f, ()>) -> OverlayChain<'b, 'f, (), Unplaced, Static> {
///     b.overlay("popover")
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Static;

/// TODO(prose): an overlay chain given [`shown`](OverlayChain::shown), which
/// alone takes the motion setters.
///
/// ```
/// use core::time::Duration;
/// use eggshell_ui::overlay::{Anchor, Shown};
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, ()>, open: bool) {
///     b.overlay("popover")
///         .anchor(Anchor::Screen)
///         .shown(if open { Shown::Open } else { Shown::Closed })
///         .transition(Duration::from_millis(150))
///         .ease_out()
///         .children(|_| {});
/// }
/// ```
///
/// Motion without `shown` does not compile:
///
/// ```compile_fail
/// use core::time::Duration;
/// use eggshell_ui::overlay::Anchor;
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.overlay("popover")
///         .anchor(Anchor::Screen)
///         .transition(Duration::from_millis(150))
///         .children(|_| {});
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Animated;

/// TODO(prose): an overlay chain not given [`nav`](OverlayChain::nav).
///
/// ```
/// use eggshell_ui::overlay::{OverlayChain, Static, Unnavigated, Unplaced};
/// use eggshell_ui::Builder;
///
/// fn start<'b, 'f>(
///     b: &'b mut Builder<'_, 'f, ()>,
/// ) -> OverlayChain<'b, 'f, (), Unplaced, Static, Unnavigated> {
///     b.overlay("popover")
/// }
/// ```
#[derive(Debug)]
pub enum Unnavigated {}

/// An overlay chain given [`nav`](OverlayChain::nav), which alone takes
/// [`wrap`](OverlayChain::wrap). A chain takes one `nav`.
///
/// ```
/// use eggshell_ui::overlay::{Anchor, Nav, Wrap};
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.overlay("menu")
///         .anchor(Anchor::Screen)
///         .nav(Nav::Menu)
///         .wrap(Wrap::Stop)
///         .children(|_| {});
/// }
/// ```
///
/// A wrap before the nav does not compile:
///
/// ```compile_fail
/// use eggshell_ui::overlay::{Anchor, Nav, Wrap};
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.overlay("menu")
///         .anchor(Anchor::Screen)
///         .wrap(Wrap::Stop)
///         .nav(Nav::Menu)
///         .children(|_| {});
/// }
/// ```
///
/// Nor does a second nav:
///
/// ```compile_fail
/// use eggshell_ui::overlay::{Anchor, Nav};
/// use eggshell_ui::Builder;
///
/// fn view(b: &mut Builder<'_, '_, ()>) {
///     b.overlay("menu")
///         .anchor(Anchor::Screen)
///         .nav(Nav::Menu)
///         .nav(Nav::Listbox)
///         .children(|_| {});
/// }
/// ```
#[derive(Debug)]
pub enum Navigated {}

/// An overlay being declared: [`Builder::overlay`] starts it, and
/// [`children`](OverlayChain::children) builds its content and ends it.
///
/// ```
/// use eggshell_ui::overlay::{Anchor, Placement};
/// use eggshell_ui::{Builder, tw};
///
/// struct App { open: bool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.button("trigger", "Filters")
///         .on_click(|app| app.open = !app.open);
///     if app.open {
///         let trigger = b.id_of("trigger");
///         b.overlay("popover")
///             .anchor(Anchor::Node(trigger))
///             .placement(Placement::below())
///             .children(|s| s.text(tw().p(2.0), "Hello"));
///     }
/// }
/// ```
///
/// The state parameter says what is declared so far: `anchor` turns an
/// [`Unplaced`] chain into an [`Anchored`] one and `modal` into a [`Modally`]
/// one. Those are the only kinds that can build their content, so an overlay
/// without a place is a compile error, and one that is both modal and
/// anchored cannot be written. Likewise `shown` turns a [`Static`] chain into
/// an [`Animated`] one, the only kind with motion setters.
#[must_use = "an overlay is declared by `children`"]
pub struct OverlayChain<'b, 'f, A, State, Motion = Static, Keys = Unnavigated> {
    b: Builder<'b, 'f, A>,
    slot: Slot,
    band: Band,
    description: Description,
    behavior: Behavior,
    on_dismiss: Option<DismissFn<A>>,
    presence: Presence<A>,
    declared_at: &'static std::panic::Location<'static>,
    state: State,
    motion: Motion,
    keys: PhantomData<fn() -> Keys>,
}

impl<'b, 'f, A, State, Motion, K> OverlayChain<'b, 'f, A, State, Motion, K> {
    /// TODO(prose): the chain through `then`, when `condition` holds.
    pub fn when(self, condition: bool, then: impl FnOnce(Self) -> Self) -> Self {
        crate::owned::options::when(self, condition, then)
    }

    /// TODO(prose): the chain through `then` with the value, when there is one.
    pub fn when_some<U>(self, value: Option<U>, then: impl FnOnce(Self, U) -> Self) -> Self {
        crate::owned::options::when_some(self, value, then)
    }
}

/// What the chain said of the overlay's presence; the look fills in the
/// rest.
struct Presence<A> {
    shown: Option<Shown>,
    transition: Option<Duration>,
    exit: Option<Duration>,
    easing: Option<Easing>,
    entrance: Option<Entrance>,
    on_exited: Option<ExitedFn<A>>,
}

impl<A> Default for Presence<A> {
    fn default() -> Self {
        Self {
            shown: None,
            transition: None,
            exit: None,
            easing: None,
            entrance: None,
            on_exited: None,
        }
    }
}

impl<'b, 'f, A> OverlayChain<'b, 'f, A, Unplaced> {
    #[track_caller]
    pub(crate) fn new(b: Builder<'b, 'f, A>, slot: Slot) -> Self {
        Self {
            declared_at: std::panic::Location::caller(),
            b,
            slot,
            band: Band::default(),
            description: Description::default(),
            behavior: Behavior::default(),
            on_dismiss: None,
            presence: Presence::default(),
            state: Unplaced,
            motion: Static,
            keys: PhantomData,
        }
    }
}

impl<'b, 'f, A, M, K> OverlayChain<'b, 'f, A, Unplaced, M, K> {
    /// What the overlay is placed against.
    pub fn anchor(self, anchor: Anchor) -> OverlayChain<'b, 'f, A, Anchored, M, K> {
        self.with_state(Anchored {
            anchor,
            placement: Placement::default(),
            match_width: MatchWidth::default(),
            aligned: None,
        })
    }

    /// Makes the overlay a modal: its root covers the screen with the
    /// look's scrim, which takes every press and the wheel, and the
    /// content's classes size the box inside it. [`Modal::Center`] centres
    /// the box, [`Modal::Edge`] docks it to a side of the screen. Focus is
    /// trapped in the modal (and in what is above it) while it is open, and
    /// a press on the scrim or Esc dismisses it, as [`DismissOn`] says.
    pub fn modal(self, modal: Modal) -> OverlayChain<'b, 'f, A, Modally, M, K> {
        self.with_state(Modally { modal })
    }
}

impl<'b, 'f, A, State, M, K> OverlayChain<'b, 'f, A, State, M, K> {
    fn with_state<To>(self, state: To) -> OverlayChain<'b, 'f, A, To, M, K> {
        self.with(|_, motion| (state, motion))
    }

    fn with<To, N, L>(
        self,
        change: impl FnOnce(State, M) -> (To, N),
    ) -> OverlayChain<'b, 'f, A, To, N, L> {
        let Self {
            b,
            slot,
            band,
            description,
            behavior,
            on_dismiss,
            presence,
            declared_at,
            state,
            motion,
            keys: _,
        } = self;
        let (state, motion) = change(state, motion);
        OverlayChain {
            b,
            slot,
            band,
            description,
            behavior,
            on_dismiss,
            presence,
            declared_at,
            state,
            motion,
            keys: PhantomData,
        }
    }
}

impl<A, State, M, K> OverlayChain<'_, '_, A, State, M, K> {
    /// The layer family: how the overlay stacks against other layers.
    /// [`Band::Popup`] unless set.
    pub fn band(mut self, band: Band) -> Self {
        self.band = band;
        self
    }

    /// The overlay's role for assistive technology.
    pub fn role(mut self, role: Role) -> Self {
        self.description.role = Some(role);
        self
    }

    /// The overlay's accessible name. Name every overlay that has a role.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.description.name = Some(name.into());
        self
    }

    /// Names the overlay to assistive technology by what `by` shows, in
    /// place of a name of its own: a dialog by its title.
    #[cfg(feature = "dialog")]
    pub(crate) fn named_by(mut self, by: crate::relation::NamedBy) -> Self {
        self.description.named_by = Some(by);
        self
    }

    /// The overlay's id, which the paths of its content start from.
    #[cfg(feature = "dialog")]
    pub(crate) fn id(&self) -> egui::Id {
        self.slot.id
    }

    /// The overlay's accessible description, read after its name: a
    /// dialog's explanatory sentence.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description.description = Some(description.into());
        self
    }

    /// What dismisses the overlay. [`DismissOn::Default`] unless set.
    pub fn dismiss_on(mut self, dismiss_on: DismissOn) -> Self {
        self.behavior.dismiss_on = dismiss_on;
        self
    }

    /// What becomes of the press that dismisses the overlay. A menu (an
    /// overlay with [`Nav::Menu`] or [`Nav::Submenu`]) swallows it, anything
    /// else lets it through, unless set.
    pub fn outside(mut self, outside: Outside) -> Self {
        self.behavior.outside = Some(outside);
        self
    }

    /// Where focus goes when the overlay opens, and comes back from when it
    /// closes. [`Focus::Enter`] unless set.
    pub fn focus(mut self, focus: Focus) -> Self {
        self.behavior.focus = focus;
        self
    }

    pub(crate) fn pointer_open(mut self, pointer_open: PointerOpen) -> Self {
        self.behavior.pointer_open = pointer_open;
        self
    }

    pub(crate) fn returns_to(mut self, returns_to: ReturnsTo) -> Self {
        self.behavior.returns_to = returns_to;
        self
    }

    /// Runs `then` when the library dismisses the overlay (see
    /// [`DismissOn`]): close it. The library never changes the application's
    /// state itself, and an overlay no handler closes stays open.
    ///
    /// Replaces a handler [`on_dismiss_with`](Self::on_dismiss_with) set.
    pub fn on_dismiss(self, then: impl FnOnce(&mut A) + 'static) -> Self {
        self.on_dismiss_with(move |app, _| then(app))
    }

    /// TODO(prose): as [`on_dismiss`](Self::on_dismiss), and told why the
    /// library dismissed the overlay: an application that reverts edits on
    /// Esc and keeps them on a press outside. Replaces a handler `on_dismiss`
    /// set.
    pub fn on_dismiss_with(mut self, then: impl FnOnce(&mut A, Dismissed) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(then));
        self
    }
}

impl<'b, 'f, A, State, M> OverlayChain<'b, 'f, A, State, M, Unnavigated> {
    /// The keyboard pattern of the overlay's items. [`Nav::None`] unless set.
    /// It returns the chain as [`Navigated`], which takes
    /// [`wrap`](OverlayChain::wrap).
    pub fn nav(mut self, nav: Nav) -> OverlayChain<'b, 'f, A, State, M, Navigated> {
        self.behavior.nav = nav;
        self.with(|state, motion| (state, motion))
    }
}

impl<A, State, M> OverlayChain<'_, '_, A, State, M, Navigated> {
    /// What the arrow keys do at the first or last item of the
    /// [`nav`](OverlayChain::nav). [`Wrap::Around`] unless set. On a [`Nav`]
    /// with no ends, [`Grid`](Nav::Grid) or [`None`](Nav::None), it is
    /// reported as [`WrapWithoutEnds`](crate::Problem::WrapWithoutEnds) and
    /// does nothing.
    ///
    /// ```
    /// use eggshell_ui::overlay::{Anchor, Nav, Wrap};
    /// use eggshell_ui::{Builder, tw};
    ///
    /// fn view(b: &mut Builder<'_, '_, ()>) {
    ///     let trigger = b.id_of("trigger");
    ///     b.overlay("options")
    ///         .anchor(Anchor::Node(trigger))
    ///         .nav(Nav::Listbox)
    ///         .wrap(Wrap::Stop)
    ///         .children(|s| s.text(tw(), "One"));
    /// }
    /// ```
    #[track_caller]
    pub fn wrap(mut self, wrap: Wrap) -> Self {
        let nav = self.behavior.nav;
        if nav.has_ends() {
            self.behavior.wrap = wrap;
        } else {
            crate::report::report_at(
                self.b.ctx(),
                crate::Problem::WrapWithoutEnds,
                Some(self.slot.id),
                std::panic::Location::caller(),
                || format!("wrap({wrap:?}) on an overlay of nav({nav:?}), which has no ends"),
            );
        }
        self
    }
}

impl<'b, 'f, A, K> OverlayChain<'b, 'f, A, Unplaced, Static, K> {
    /// TODO(prose): anchors the overlay to the identified node `trigger` and
    /// lets hover intent open and close it, as a hover card: it supplies
    /// both [`anchor`](Self::anchor) and [`shown`](Self::shown). Declare it
    /// every frame.
    ///
    /// - The pointer resting anywhere over `trigger`, or keyboard focus on
    ///   anything inside it, opens it after `intent.open`. Touch never does.
    /// - The overlay's box, and the overlays nested in it, count as the
    ///   trigger: the pointer may cross into it, and a press that started in
    ///   it holds it open until release. It closes `intent.close` after
    ///   nothing holds it.
    /// - Esc, a press outside the box (the trigger's included), focus
    ///   leaving and the window losing focus close it, and keep it closed
    ///   until the trigger is left.
    /// - Focus does not move into it, and Tab never stops in it: what it
    ///   holds must be reachable some other way. `intent`'s
    ///   [`description`](HoverIntent::description) describes the trigger's
    ///   widgets to assistive technology.
    /// - It replaces the tooltip of `trigger` and of anything inside it.
    /// - With a [`group`](HoverIntent::group), it is one of a row of
    ///   triggers that open one at a time and behave as a navigation menu's
    ///   do: see [`TriggerGroup`](crate::overlay::TriggerGroup).
    ///
    /// A hover card declared inside another is reported
    /// ([`Problem::NestedHoverCard`](crate::Problem::NestedHoverCard)) and
    /// never opens.
    ///
    /// ```
    /// use core::time::Duration;
    /// use eggshell_ui::overlay::HoverIntent;
    /// use eggshell_ui::{Builder, tw};
    ///
    /// struct App { follows: u32 }
    ///
    /// fn view(b: &mut Builder<'_, '_, App>) {
    ///     b.div_with_key("trigger", tw().flex(), |t| {
    ///         t.text(tw(), "@nextjs");
    ///     });
    ///     let trigger = b.id_of("trigger");
    ///     let intent = HoverIntent::new(Duration::from_millis(700), Duration::from_millis(300));
    ///     b.overlay("card")
    ///         .hover_anchored(trigger, intent)
    ///         .children(|c| {
    ///             c.div(tw().w(64.0).p(4.0).rounded_md().border(1.0), |c| {
    ///                 c.text(tw(), "The React Framework");
    ///                 c.button("follow", "Follow").on_click(|app: &mut App| app.follows += 1);
    ///             });
    ///         });
    /// }
    /// ```
    pub fn hover_anchored(
        mut self,
        trigger: Id,
        intent: HoverIntent,
    ) -> OverlayChain<'b, 'f, A, Anchored, Animated, K> {
        self.band = Band::Popup;
        self.behavior.focus = Focus::None;
        self.behavior.outside = Some(Outside::PassThrough);
        let group = intent.group.map(|group| group.id);
        let shown =
            crate::hover::declare(&self.b, (self.slot.id, trigger), intent, self.declared_at);
        self.behavior.hover = shown.map(|_| crate::overlay::Hovered { trigger, group });
        self.anchor(Anchor::Node(trigger))
            .shown(shown.unwrap_or(Shown::Closed))
    }
}

impl<'b, 'f, A, State, K> OverlayChain<'b, 'f, A, State, Static, K> {
    /// Declares the overlay every frame, whether it is shown or not, and
    /// lets the library keep it on screen while it leaves. Without
    /// `shown` the overlay is open exactly in the frames that declare it,
    /// and has no motion; the motion setters come after it.
    ///
    /// `children` is not called while the overlay is fully closed. While it
    /// exits it is built as usual, takes no input, still blocks the page, and
    /// is not dismissed again. Reopening mid-exit reverses from where the
    /// box is.
    pub fn shown(mut self, shown: impl Into<Shown>) -> OverlayChain<'b, 'f, A, State, Animated, K> {
        self.presence.shown = Some(shown.into());
        self.with(|state, Static| (state, Animated))
    }
}

impl<A, State, K> OverlayChain<'_, '_, A, State, Animated, K> {
    /// How long the overlay takes to enter and to leave. The look's
    /// [`motion`](crate::contract::Look::motion) for the kind of overlay
    /// unless set.
    pub fn transition(mut self, duration: Duration) -> Self {
        self.presence.transition = Some(duration);
        self
    }

    /// How long the overlay takes to leave, if that is not how long it takes
    /// to enter.
    pub fn exit_transition(mut self, duration: Duration) -> Self {
        self.presence.exit = Some(duration);
        self
    }

    /// The timing function of the enter and the exit.
    pub fn easing(mut self, easing: Easing) -> Self {
        self.presence.easing = Some(easing);
        self
    }

    /// [`Easing::Linear`].
    pub fn ease_linear(self) -> Self {
        self.easing(Easing::Linear)
    }

    /// [`Easing::In`].
    pub fn ease_in(self) -> Self {
        self.easing(Easing::In)
    }

    /// [`Easing::Out`].
    pub fn ease_out(self) -> Self {
        self.easing(Easing::Out)
    }

    /// [`Easing::InOut`].
    pub fn ease_in_out(self) -> Self {
        self.easing(Easing::InOut)
    }

    /// How the overlay arrives and leaves. The look's entry for the kind of
    /// overlay unless set.
    pub fn entrance(mut self, entrance: Entrance) -> Self {
        self.presence.entrance = Some(entrance);
        self
    }

    /// Runs `then` once, in the frame the overlay has finished leaving and
    /// is no longer built: clear what the content needed during the exit.
    pub fn on_exited(mut self, then: impl FnOnce(&mut A) + 'static) -> Self {
        self.presence.on_exited = Some(Box::new(then));
        self
    }
}

impl<A, M, K> OverlayChain<'_, '_, A, Anchored, M, K> {
    /// Which side of the anchor the overlay goes on, and how it flips and
    /// shifts to stay on screen. [`Placement::below`] unless set.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.state.placement = placement;
        self
    }

    /// How the overlay's width relates to its anchor's.
    /// [`MatchWidth::Content`] unless set.
    pub fn match_width(mut self, match_width: MatchWidth) -> Self {
        self.state.match_width = match_width;
        self
    }

    /// Lays the overlay over its anchor with an item over the anchor's text,
    /// in place of the [`placement`](Self::placement)'s side; the placement
    /// still keeps it inside its boundary and margin.
    pub(crate) fn item_aligned(mut self, aligned: ItemAligned) -> Self {
        self.state.aligned = Some(aligned);
        self
    }
}

impl<'f, A, State, M, K> OverlayChain<'_, 'f, A, State, M, K> {
    fn declare(
        self,
        (presentation, showing): (Presentation, Showing),
        body: impl FnOnce(&mut Builder<'_, 'f, A>),
    ) {
        let Self {
            b,
            slot,
            band,
            description,
            behavior,
            on_dismiss,
            presence,
            declared_at,
            state: _,
            motion: _,
            keys: _,
        } = self;
        let motion = presence.resolve(b.look(), &presentation, (band, behavior.nav));
        let decl = OverlayDecl {
            id: slot.id,
            presentation,
            band,
            description,
            behavior,
            declared_at,
            staged: Staged::STEADY,
            showing,
        };
        b.overlay_with(&slot, decl, on_dismiss, (motion, presence.on_exited), body);
    }
}

impl<'f, A, M, K> OverlayChain<'_, 'f, A, Anchored, M, K> {
    /// Builds the overlay's content: an ordinary builder body that takes the
    /// text style in effect here, like the content of a scroll container.
    /// Overlays declared in the body are nested in this one.
    ///
    /// Declare the overlay every frame it is open. It closes when a frame
    /// does not declare it; the library holds no open state of its own.
    pub fn children(self, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        self.floating(Showing::Drawn, body);
    }

    /// [`children`](Self::children), told what the last layout found of the
    /// overlay's room, for content that scrolls only when it is cut short.
    /// Until the overlay has been laid out once it is measured and not shown.
    pub(crate) fn children_fitted(self, body: impl FnOnce(&mut Builder<'_, 'f, A>, Fit)) {
        let fit = self
            .b
            .kept()
            .viewport(self.b.viewport(), |here| here.stack.fit_of(self.slot.id));
        let showing = match fit {
            Fit::Measuring => Showing::Measuring,
            Fit::Fits | Fit::Short { .. } => Showing::Drawn,
        };
        self.floating(showing, move |s| body(s, fit));
    }

    fn floating(self, showing: Showing, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        let Anchored {
            anchor,
            placement,
            match_width,
            aligned,
        } = self.state;
        let presentation = Presentation::Floating {
            anchor,
            placement,
            match_width,
            aligned,
        };
        self.declare((presentation, showing), body);
    }
}

impl<A, M, K> OverlayChain<'_, '_, A, Modally, M, K> {
    /// How the modal is presented: centred, or docked to which side.
    #[cfg_attr(
        not(feature = "dialog"),
        expect(dead_code, reason = "only the dialogs read it")
    )]
    pub(crate) fn presentation(&self) -> Modal {
        self.state.modal
    }
}

impl<'f, A, M, K> OverlayChain<'_, 'f, A, Modally, M, K> {
    /// Builds the modal's content: the dialog box or the sheet, a child of
    /// the screen-sized root. Size it with the box's own classes; nothing
    /// places it but the [`Modal`] the chain was given.
    ///
    /// Declare the overlay every frame it is open, as for a floating one. A
    /// modal opened from inside another is above it, and the lower one takes
    /// no input until it closes.
    pub fn children(self, body: impl FnOnce(&mut Builder<'_, 'f, A>)) {
        let Modally { modal } = self.state;
        self.declare((Presentation::Modal(modal), Showing::Drawn), body);
    }
}

impl<A> Presence<A> {
    /// The motion the overlay declared, over the look's for its kind.
    fn resolve(
        &self,
        look: &crate::Look,
        presentation: &Presentation,
        (band, nav): (Band, Nav),
    ) -> Option<Motion> {
        let shown = self.shown?;
        let motion = &look.motion;
        let (kind, edge) = match presentation {
            Presentation::Floating { .. } if band == Band::Tooltip => (motion.tooltip, None),
            Presentation::Floating { .. } if nav.is_menu() || nav.is_listbox() => {
                (motion.menu, None)
            }
            Presentation::Floating { .. } => (motion.popover, None),
            Presentation::Modal(Modal::Center) => (motion.dialog, None),
            Presentation::Modal(Modal::Edge(side)) => (motion.sheet, Some(*side)),
        };
        Some(Motion {
            shown,
            enter: self.transition.unwrap_or(kind.enter),
            exit: self.exit.or(self.transition).unwrap_or(kind.exit),
            easing: self.easing.unwrap_or(kind.easing),
            entrance: self.entrance.unwrap_or_else(|| kind.entry.entrance(edge)),
        })
    }
}
