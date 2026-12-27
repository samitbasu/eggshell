//! Controls built from eggshell nodes instead of wrapped egui widgets. A
//! control is an identified node with a sense, `hover`, `active` and `focus`
//! variants and text or paint children, drawn from [`Look`] and measured
//! by taffy, so there is no size estimate to drift.
//!
//! Every control sets its accessibility role, label and state, is a Tab stop
//! (Space and Enter activate it), and is drawn in the look's explicit
//! disabled colours when disabled. Each builder method names the role a test
//! queries the control by; [`testing`](crate::testing) has the table.
//!
//! The owned controls, each shown under a key like [`div_with_key`](Builder::div_with_key)
//! and [`widget`](Builder::widget).
//!
//! A control starts from the builder and ends in a terminating call that adds
//! it and says what the user's input changes in the application's state:
//!
//! ```
//! # use eggshell_ui::Builder;
//! # #[derive(Hash, Debug)]
//! # enum Part { Save, Terms }
//! # struct App { saves: u32, terms: bool }
//! # fn view(b: &mut Builder<'_, '_, App>, s: &App) {
//! b.button(Part::Save, "Save").on_click(|s: &mut App| s.saves += 1);
//! b.checkbox(Part::Terms, "I agree", s.terms).on_change(|s, agreed| s.terms = agreed);
//! # }
//! ```
//!
//! Configuration and hooks (`on_response`, and `when_submitted` and
//! `when_blurred` on a text field and a number field) come before the terminating
//! call. A control that is started and dropped without one is not added, and
//! the compiler warns. Anything that only triggers finishes with `on_click` (a button), and
//! anything that holds a value with `on_change`: it is passed the value
//! the user chose, and the control shows the value it was built with.
//!
//! # Classes and the look's states
//!
//! A control's `classes(..)` merge over the look's **base** classes, the
//! later winning ([`Tw::merge`]). What the look gives a state (hover,
//! pressed, focus) is a variant: it applies on top of the base, and so on
//! top of the caller's classes, while the control is in that state. A
//! caller's `border_color` therefore holds at rest but gives way to a hover
//! look that sets a border, as in CSS, where shadcn's
//! `cn(buttonVariants(..), "border-red-500")` keeps the variant's
//! `hover:border-transparent`. To hold a colour in a state, say it for that
//! state as well:
//!
//! ```html
//! <button class="border border-red-500 hover:border-red-500">Card</button>
//! ```
//!
//! ```
//! use eggshell_ui::prelude::*;
//! use eggshell_ui::{Builder, tw};
//! use egui::Color32;
//!
//! fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
//!     let edge = Color32::from_rgb(0xef, 0x44, 0x44);
//!     b.button("card", "Card")
//!         .classes(tw().border(1.0).border_color(edge).hover(|p| p.border_color(edge)))
//!         .on_click(|_| {});
//! }
//! ```
//!
//! When the colour follows only whether the control is chosen, carry it in
//! the on and off looks of the look's variant instead.

// keep sorted
#[cfg(feature = "disclosure")]
pub mod accordion;
#[cfg(feature = "alert")]
pub mod alert;
#[cfg(feature = "badge")]
pub mod badge;
pub mod button;
pub mod button_group;
pub mod checkbox;
pub mod choice;
#[cfg(feature = "command")]
pub mod command;
pub mod custom;
#[cfg(feature = "dialog")]
pub mod dialog;
#[cfg(feature = "disclosure")]
pub mod disclosure;
pub mod drag_chip;
pub mod field;
pub mod field_box;
#[cfg(feature = "form")]
pub mod form;
#[cfg(feature = "hover-card")]
pub mod hover_card;
pub mod input;
#[cfg(any(
    feature = "badge",
    feature = "command",
    feature = "form",
    feature = "hover-card",
    feature = "markdown",
    feature = "notify",
    feature = "skeleton",
    feature = "spinner",
    feature = "tabs"
))]
mod looks;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod menu;
#[cfg(feature = "menubar")]
pub mod menubar;
#[cfg(feature = "navigation-menu")]
pub mod navigation_menu;
#[cfg(feature = "notify")]
pub mod notify;
pub mod number;
pub mod number_field;
pub mod number_readout;
pub mod options;
pub mod progress;
pub mod radio;
pub mod segmented;
pub mod select;
pub mod separator;
#[cfg(feature = "sidebar")]
pub mod sidebar;
#[cfg(feature = "skeleton")]
pub mod skeleton;
pub mod slider;
#[cfg(feature = "spinner")]
pub mod spinner;
pub mod splitter;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text_field;
pub mod toggle;
pub mod toggle_group;
pub mod tooltip;
pub mod two_valued;

use crate::overlay_input::Blur;
use crate::widget::Enter;
use std::fmt::Debug;
use std::hash::Hash;
use std::rc::Rc;
use std::time::Duration;

use egui::{Context, Id, Response, Role, Ui, WidgetInfo};

/// What `look` draws a text field of `size` with.
pub(crate) fn input_frame(look: &Look, size: Size) -> Frame {
    look.input_frame_as(input::FramePart::Input, size, None)
}

use crate::contract::{BoxLook, Colors, Focus, Look, Paint, Size, States};
use crate::owned::tooltip::{Content, Tooltip};
use crate::{Builder, Icon, NodeUi as _, TextSpec, Tw, icons, tw};
use input::{Frame, keys as input_keys};
use options::Validity;

/// Whether a checkbox is ticked, a radio button chosen or a selectable
/// button selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: on or off.
pub enum Mark {
    /// Unticked, unchosen or unselected.
    Off,
    /// Ticked, chosen or selected.
    On,
}

impl Mark {
    /// Announces the mark on `node` as its role says it: checked on a
    /// checkbox, switch, radio button, toggle button or their menu items;
    /// selected on anything else, such as a tab. The macOS adapter reads a
    /// checked state as the value, which would hide an option's name, and
    /// Windows reads it as a toggle, not a selection.
    ///
    /// A listbox option takes no mark: its selected state is its listbox's
    /// highlight ([`announce_highlight`](crate::nav::announce_highlight)).
    /// VoiceOver selects each selectable option its cursor passes, and
    /// AccessKit turns that selection into a click, which would choose it.
    pub(crate) fn announce(self, node: &mut egui::accesskit::Node) {
        let on = self == Self::On;
        match node.role() {
            Role::ListBoxOption => {}
            Role::CheckBox
            | Role::Switch
            | Role::RadioButton
            | Role::Button
            | Role::MenuItemCheckBox
            | Role::MenuItemRadio => node.set_toggled(if on {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            }),
            _ => node.set_selected(on),
        }
    }
}

impl From<bool> for Mark {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// The two values of a checkbox or switch, set with `values(off, on)`. A
/// control over a `bool` that has not set them has [`BoolValues`] and means
/// `false` and `true`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoolValues;

/// A chain whose handler (`on_change`, `on_click`, `on_remove`) is not
/// given yet. Giving it moves the chain on to the state that holds it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct NoHandler;

/// The state of a [`checkbox`](crate::Builder::checkbox) or
/// [`switch`](crate::Builder::switch) chain drawn as a row: the control
/// beside its label. [`card`](two_valued::TwoValued::card) leaves it for
/// [`CardForm`].
#[derive(Debug)]
pub enum RowForm {}

/// The state of a [`checkbox`](crate::Builder::checkbox) or
/// [`switch`](crate::Builder::switch) chain drawn as a choice card, which
/// alone takes a description: [`TwoValued::description`](two_valued::TwoValued::description).
///
/// ```
/// use eggshell_ui::Builder;
///
/// struct App { backups: bool, focus: bool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.checkbox("backups", "Nightly backups", app.backups)
///         .card()
///         .description("Keep a snapshot of every volume for seven days.")
///         .on_change(|app, on| app.backups = on);
///     b.switch("focus", "Focus mode", app.focus)
///         .card()
///         .description("Shared across devices.")
///         .on_change(|app, on| app.focus = on);
/// }
/// ```
///
/// A row shows no description, so neither control takes one without
/// `card`:
///
/// ```compile_fail
/// use eggshell_ui::Builder;
///
/// struct App { backups: bool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.checkbox("backups", "Nightly backups", app.backups)
///         .description("Keep a snapshot of every volume for seven days.")
///         .on_change(|app, on| app.backups = on);
/// }
/// ```
///
/// ```compile_fail
/// use eggshell_ui::Builder;
///
/// struct App { focus: bool }
///
/// fn view(b: &mut Builder<'_, '_, App>, app: &App) {
///     b.switch("focus", "Focus mode", app.focus)
///         .description("Shared across devices.")
///         .on_change(|app, on| app.focus = on);
/// }
/// ```
#[derive(Debug)]
pub enum CardForm {}

/// Whether a control takes input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
// Exhaustive: enabled or disabled.
pub enum Enablement {
    /// Responds to the pointer and the keyboard.
    #[default]
    Enabled,
    /// Inert, and drawn in the look's explicit disabled colours.
    Disabled,
}

/// TODO(prose): `true` is [`Enabled`](Enablement::Enabled).
///
/// ```
/// use eggshell_ui::owned::Enablement;
///
/// assert_eq!(Enablement::from(true), Enablement::Enabled);
/// assert_eq!(Enablement::from(false), Enablement::Disabled);
/// ```
impl From<bool> for Enablement {
    fn from(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

impl Enablement {
    /// What a control's own node senses: a click, or nothing at all while
    /// disabled. A generated look sets paint only, so the control says this
    /// at its call site.
    pub(crate) fn senses(self) -> Tw {
        match self {
            Self::Enabled => tw().sense_click(),
            Self::Disabled => tw().inert(),
        }
    }

    /// `classes`, inert when disabled. Apply it to the root of a control.
    pub(crate) fn apply(self, classes: Tw) -> Tw {
        match self {
            Self::Enabled => classes,
            Self::Disabled => classes.inert(),
        }
    }

    /// TODO(prose): disabled if either is.
    ///
    /// ```
    /// use eggshell_ui::owned::Enablement;
    ///
    /// assert_eq!(Enablement::Enabled.and(Enablement::Enabled), Enablement::Enabled);
    /// assert_eq!(Enablement::Enabled.and(Enablement::Disabled), Enablement::Disabled);
    /// assert_eq!(Enablement::Disabled.and(Enablement::Enabled), Enablement::Disabled);
    /// ```
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Enabled, Self::Enabled) => Self::Enabled,
            _ => Self::Disabled,
        }
    }

    /// The colours of `states` at rest, or their disabled ones.
    fn colors(self, states: States) -> Colors {
        match self {
            Self::Disabled => states.disabled,
            Self::Enabled => states.rest,
        }
    }
}

/// What a control's [`on_response`](options::Respond::on_response) runs with
/// its response each frame, if it has one.
pub struct OnResponse<A>(Option<Rc<ResponseFn<A>>>);

type ResponseFn<A> = dyn Fn(&mut A, &Response);
type Hook<A> = Option<Rc<dyn Fn(&mut A)>>;
type BlurHook<A> = Option<Rc<dyn Fn(&mut A, Blur)>>;

impl<A> Clone for OnResponse<A> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A> Default for OnResponse<A> {
    fn default() -> Self {
        Self(None)
    }
}

impl<A> OnResponse<A> {
    pub(crate) fn set(&mut self, then: impl Fn(&mut A, &Response) + 'static) {
        self.0 = Some(Rc::new(then));
    }

    pub(crate) fn run(&self, app: &mut A, response: &Response) {
        if let Some(then) = &self.0 {
            then(app, response);
        }
    }
}

/// The hooks of a control that holds text, run after its field is shown.
pub(crate) struct FieldHooks<A> {
    pub(crate) response: OnResponse<A>,
    submitted: Hook<A>,
    blurred: BlurHook<A>,
}

impl<A> Clone for FieldHooks<A> {
    fn clone(&self) -> Self {
        Self {
            response: self.response.clone(),
            submitted: self.submitted.clone(),
            blurred: self.blurred.clone(),
        }
    }
}

impl<A> Default for FieldHooks<A> {
    fn default() -> Self {
        Self {
            response: OnResponse::default(),
            submitted: None,
            blurred: None,
        }
    }
}

impl<A> FieldHooks<A> {
    pub(crate) fn submitted(&mut self, then: impl Fn(&mut A) + 'static) {
        self.submitted = Some(Rc::new(then));
    }

    pub(crate) fn blurred(&mut self, then: impl Fn(&mut A, Blur) + 'static) {
        self.blurred = Some(Rc::new(then));
    }

    /// Runs the hooks for the frame in which `response`, the field's, was
    /// shown. On Enter `submitted` runs before `blurred`. egui reports a lost focus for two frames, so a blur is the
    /// frame in which the focus the field had last frame is gone.
    pub(crate) fn run(&self, app: &mut A, ui: &Ui, response: &Response, enter: Enter) {
        self.response.run(app, response);
        if let Some(then) = &self.submitted
            && entered(ui, response, enter)
        {
            then(app);
        }
        let has_focus = response.has_focus();
        let had_focus = ui.data_mut(|data| {
            let slot = data.get_temp_mut_or_default::<bool>(response.id.with("had-focus"));
            std::mem::replace(slot, has_focus)
        });
        if let Some(then) = &self.blurred
            && had_focus
            && !has_focus
        {
            then(app, crate::draw::blur_cause(ui));
        }
    }
}

/// Whether the frame's Enter submitted `response`'s field. Under
/// `KeepFocus` the field still has focus, and an Enter that comes in the frame
/// of IME input or the one after belongs to the IME: some platforms send the
/// Enter that confirms a composition after its commit.
fn entered(ui: &Ui, response: &Response, enter: Enter) -> bool {
    let settled = match enter {
        Enter::Submit => response.lost_focus(),
        Enter::KeepFocus => response.has_focus(),
    };
    let ime = enter == Enter::KeepFocus && after_ime(ui, response);
    let pressed = ui.input(|input| input.key_pressed(egui::Key::Enter));
    settled && pressed && !ime
}

/// Whether IME input came in this frame or the last, noting this frame's.
fn after_ime(ui: &Ui, response: &Response) -> bool {
    let now = ui.ctx().cumulative_frame_nr();
    let slot = response.id.with("eggshell-ime");
    let last = ui.data(|data| data.get_temp::<u64>(slot));
    if ui.input(|input| {
        input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::Ime(_)))
    }) {
        ui.data_mut(|data| data.insert_temp(slot, now));
        return true;
    }
    last.is_some_and(|last| now <= last.saturating_add(1))
}

/// What a control's tooltip shows, if it has one, until the control is
/// built.
pub(crate) type TipContent = Option<Content>;

/// A built control's tooltip, if it has one.
pub(crate) type Tip = Option<Tooltip>;

/// The tooltip of the control `trigger` that `b` builds, showing `content`.
pub(crate) fn tip<A: 'static>(b: &mut Builder<'_, '_, A>, trigger: Id, content: TipContent) -> Tip {
    content.map(|content| Tooltip::new(b, trigger, content))
}

/// `response` with `tip` shown on hover, also when the control is disabled.
pub(crate) fn tipped(ui: &Ui, response: Response, tip: &Tip) -> Response {
    if let Some(tip) = tip {
        crate::owned::tooltip::register(ui, &response, tip);
    }
    response
}

/// The draw of a control's one focusable node: its tooltip, its focus
/// request and its response hook.
#[cfg_attr(
    not(feature = "disclosure"),
    expect(dead_code, reason = "only the disclosure and the section draw with it")
)]
pub(crate) fn hooked<A: 'static>(
    tooltip: Tip,
    autofocus: crate::focus::Autofocus,
    on_response: OnResponse<A>,
) -> impl FnOnce(&mut A, &mut Ui) + 'static {
    move |app, ui| {
        let response = tipped(ui, ui.node_response(), &tooltip);
        autofocus.apply(ui.ctx(), &response);
        on_response.run(app, &response);
    }
}

/// `tip` shown while the pointer is anywhere over the node of `ui` or focus
/// is on anything inside it, anchored to the node: a control's own tooltip,
/// whatever part of it is hovered or focused.
pub(crate) fn tipped_whole(ui: &Ui, tip: &Tip) {
    if let Some(tip) = tip {
        crate::owned::tooltip::register_whole(ui, tip);
    }
}

/// `response`, a part of a control [`tipped_whole`], described by the
/// control's `tip`, which it does not trigger.
pub(crate) fn tip_describes(response: &Response, tip: &Tip) {
    if let Some(tip) = tip {
        crate::owned::tooltip::describes(response, tip);
    }
}

/// The node's response, described to assistive technology as a `role` named
/// `name`, and as on or off when it is `selected`, with the tooltip `tip`.
fn described(ui: &Ui, role: Role, selected: Option<Mark>, name: &str, tip: &Tip) -> Response {
    let response = tipped(ui, ui.node_response(), tip);
    describe(&response, ui.is_enabled().into(), role, selected, name);
    response
}

/// Names the option `response` of the choice group `group` by the group's
/// name, then its own.
pub(crate) fn option_of(response: &Response, group: Id) {
    crate::relation::note(
        &response.ctx,
        crate::relation::Relation::OptionOf {
            node: response.id,
            target: group,
        },
    );
}

/// Describes `response` to assistive technology as a `role` named `name`,
/// and as on or off when it is `selected`.
pub(crate) fn describe(
    response: &Response,
    enablement: Enablement,
    role: Role,
    selected: Option<Mark>,
    name: &str,
) {
    let enabled = enablement == Enablement::Enabled;
    response.widget_info(|| WidgetInfo::labeled(role, enabled, name));
    if let Some(mark) = selected {
        response
            .ctx
            .accesskit_node_builder(response.id, |node| mark.announce(node));
    }
}

/// The classes that paint a box with `colors`. A control's text is not
/// selectable: pressing it operates the control.
fn painted(classes: Tw, colors: Colors) -> Tw {
    classes
        .select_none()
        .bg(colors.fill)
        .border_color(colors.border)
        .text_color(colors.text)
}

impl BoxLook {
    /// The classes that draw a box of `radius` in this look, as the owned
    /// button does: the rest colours, the hover, pressed and focused looks
    /// over them, the focus ring and the shadow, or when `enablement` is
    /// disabled the disabled form. The box senses clicks and is a Tab stop.
    ///
    /// TODO(prose)
    ///
    /// ```
    /// use std::time::Duration;
    /// use eggshell_ui::owned::Enablement;
    /// use eggshell_ui::Builder;
    ///
    /// fn tile(b: &mut Builder<'_, '_, ()>) {
    ///     let page = b.look().clone();
    ///     let look = eggshell_ui::contract::BoxLook::new(eggshell_ui::contract::States::still(
    ///         eggshell_ui::contract::Colors {
    ///             fill: page.tokens.secondary,
    ///             border: page.tokens.border,
    ///             text: page.tokens.secondary_foreground,
    ///         },
    ///         page.tokens.background,
    ///     ));
    ///     let classes = look.classes(&page, 6, b.enablement(), Duration::from_millis(150));
    ///     b.div_with_key("tile", classes.p(2.0), |b| b.text(eggshell_ui::tw(), "Tile"))
    ///         .role(egui::Role::Button)
    ///         .clickable()
    ///         .on_click(|_| {});
    /// }
    /// ```
    pub fn classes(
        &self,
        look: &Look,
        radius: u8,
        enablement: Enablement,
        transition: Duration,
    ) -> Tw {
        self.paint.classes(
            self.border_width.into(),
            look,
            radius,
            enablement,
            transition,
        )
    }
}

impl Paint {
    /// The classes that draw a box of `radius` with a border `border_width`
    /// wide in this paint: [`BoxLook::classes`] for a paint and a border width
    /// apart. A disabled box is inert and has no variants: its colours are
    /// the look's, not an opacity.
    ///
    /// TODO(prose)
    ///
    /// ```
    /// use std::time::Duration;
    /// use eggshell_ui::owned::Enablement;
    /// use eggshell_ui::Builder;
    ///
    /// fn cell(b: &mut Builder<'_, '_, ()>) {
    ///     let page = b.look().clone();
    ///     let paint = eggshell_ui::contract::Paint::new(eggshell_ui::contract::States::still(
    ///         eggshell_ui::contract::Colors {
    ///             fill: page.tokens.muted,
    ///             border: page.tokens.border,
    ///             text: page.tokens.foreground,
    ///         },
    ///         page.tokens.background,
    ///     ));
    ///     let classes = paint.classes(1.0, &page, 4, Enablement::Enabled, Duration::ZERO);
    ///     b.div_with_key("cell", classes.size_px(16.0), |_| {});
    /// }
    /// ```
    pub fn classes(
        &self,
        border_width: f32,
        look: &Look,
        radius: u8,
        enablement: Enablement,
        transition: Duration,
    ) -> Tw {
        self.classes_in(
            border_width,
            look.tokens.focus(),
            radius,
            enablement,
            transition,
        )
    }

    /// [`classes`](Self::classes) with the look's focus ring given apart,
    /// for a sheet rule, which has no look to read.
    pub(crate) fn classes_in(
        &self,
        border_width: f32,
        focus: Focus,
        radius: u8,
        enablement: Enablement,
        transition: Duration,
    ) -> Tw {
        let base = tw()
            .border(border_width)
            .rounded_px(f32::from(radius))
            .sense_click();
        let shadow = |classes: Tw, fade: f32| match self.shadow {
            Some(shadow) => classes.shadow(egui::Shadow {
                color: shadow.color.gamma_multiply(fade),
                ..shadow
            }),
            None => classes,
        };
        let states = self.states;
        match enablement {
            Enablement::Disabled => shadow(painted(base, enablement.colors(states)).inert(), 0.5),
            Enablement::Enabled => {
                let ring = self.focus.unwrap_or(focus);
                let (rest, focused) = (states.rest, states.focused);
                let halo = |p: crate::tw::Paint| match self.hover_ring {
                    Some(ring) => p.ring(ring.width.into()).ring_color(ring.color),
                    None => p,
                };
                let classes = painted(base, rest)
                    .hover(|p| {
                        halo(
                            p.bg(states.hover.fill)
                                .border_color(states.hover.border)
                                .text_color(states.hover.text),
                        )
                    })
                    .active(|p| {
                        halo(
                            p.bg(states.pressed.fill)
                                .border_color(states.pressed.border)
                                .text_color(states.pressed.text),
                        )
                    })
                    .focus(|p| {
                        let p = if focused.fill == rest.fill {
                            p
                        } else {
                            p.bg(focused.fill)
                        };
                        let p = if focused.border == rest.border {
                            p
                        } else {
                            p.border_color(focused.border)
                        };
                        let p = if focused.text == rest.text {
                            p
                        } else {
                            p.text_color(focused.text)
                        };
                        p.ring(ring.width.into()).ring_color(ring.color)
                    })
                    .transition(transition);
                shadow(classes, 1.0)
            }
        }
    }
}

/// `size`'s text laid over the role the subtree inherits.
pub(crate) fn text_sized<A>(b: &Builder<'_, '_, A>, size: Option<crate::contract::TextSize>) -> Tw {
    match size {
        Some(crate::contract::TextSize { size, line_height }) => tw().role(TextSpec {
            size: size.into(),
            line_height: line_height.into(),
            ..b.text_style().spec.clone()
        }),
        None => tw(),
    }
}

/// The key of a trigger whose popup is `open`, the web's `aria-expanded`:
/// for its own open look, and for its containers' `has-aria-expanded`.
pub(crate) fn expanded_key(open: bool) -> Option<crate::sheet::Key> {
    open.then_some(crate::sheet::Key::Aria(crate::Aria::Expanded))
}

/// The classes of a text field's leaf framed by `frame` at `size` in the
/// ARIA state `aria`, if any: the ring around the box the field's own frame draws, from the
/// field's rules, at rest (an invalid field's) and on focus. The frame's
/// border is egui's, set by [`Look::map_input`].
pub(crate) fn text_field_classes<A: 'static>(
    b: &mut Builder<'_, '_, A>,
    (frame, size): (input::FramePart, Size),
    aria: Option<crate::Aria>,
) -> Tw {
    let look = b.look().clone();
    let mut keys = input_keys(look.input.sizes.key_for(size), Enablement::Enabled);
    keys.extend(aria.map(crate::sheet::Key::Aria));
    let root = frame.resolved(b, &keys);
    let leaf = tw().rounded_px(f32::from(root.paint_at(look.tokens.radius).radius.nw));
    let own_text = look.input.sizes.get(look.input.sizes.key_for(size)).text;
    let leaf = match (own_text, root.text.size, root.text.line_height) {
        (None, Some(size), Some(line_height)) => {
            let scale = &look.tokens.text;
            let size = size.at(scale);
            leaf.text_px(size).leading_px(line_height.at(size, scale))
        }
        _ => leaf,
    };
    let leaf = match aria {
        Some(aria) => leaf.aria(aria),
        None => leaf,
    };
    let leaf = match root.paint.ring_width {
        Some(width) => leaf.ring(width),
        None => leaf,
    };
    let leaf = match root.paint.ring_color {
        Some(color) => leaf.ring_color(color),
        None => leaf,
    };
    match root.variant_ring(crate::tw::State::Focus) {
        (None, None) => leaf,
        (width, color) => leaf.focus_within(|p| {
            let p = width.map_or(p, |width| p.ring(width));
            color.map_or(p, |color| p.ring_color(color))
        }),
    }
}

fn check() -> Icon {
    Icon::new(icons::CHECK)
}

/// Which way a chevron points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chevron {
    Up,
    Down,
    Right,
}

impl Chevron {
    fn icon(self) -> Icon {
        Icon::new(match self {
            Self::Up => icons::CHEVRON_UP,
            Self::Down => icons::CHEVRON_DOWN,
            Self::Right => icons::CHEVRON_RIGHT,
        })
    }
}

/// The classes of the row that holds a checkbox, radio button or switch and
/// its label: the field's, with `gap` over its gap if given.
///
/// TODO(#446): the text role, and the gap at eggshell's own sizes, are the
/// control's own section's, given here until the field's rules hold them.
fn choice_row<A>(
    b: &mut Builder<'_, '_, A>,
    text: &TextSpec,
    (enablement, validity): (Enablement, &Validity),
    gap: Option<f32>,
) -> Tw {
    let own = match gap {
        Some(gap) => tw().gap_px(gap),
        None => tw(),
    };
    let own = own.role(TextSpec {
        line_height: text.size,
        ..text.clone()
    });
    let own = enablement.apply(own);
    let mut keys = field::Part::keys(enablement);
    keys.extend(validity.field_key(enablement));
    b.part(field::Part::Root, &keys, own)
}

/// How far past its box a checkbox, radio button or switch takes the
/// pointer: shadcn's unpainted `after:absolute after:-inset-x-3
/// after:-inset-y-2`, which covers the gap before its label.
fn choice_hit_outset(look: &Look) -> egui::Vec2 {
    egui::vec2(3.0, 2.0) * f32::from(look.tokens.spacing)
}

/// The visible label of the control `control`: clicking it runs `on_click`,
/// and assistive technology names the control by it.
fn choice_label<A: 'static, K: crate::Key>(
    b: &mut Builder<'_, '_, A>,
    key: K,
    control: Id,
    text: String,
    enablement: Enablement,
    on_click: impl FnOnce(&mut A, &Context) + 'static,
) {
    let classes = b.part(
        field::Part::Label,
        &field::Part::keys(enablement),
        tw().sense_click().focusable_none(),
    );
    let name = text.clone();
    b.text_with_key(key, classes, text).draw(move |app, ui| {
        if ui.label_for(control, &name) {
            on_click(app, ui.ctx());
        }
    });
}

/// How a choice control is laid out with its label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Form {
    /// The control beside its label.
    #[default]
    Row,
    /// A card: the label holds the field, the control after the title and
    /// description, and the whole card toggles it.
    Card,
}

impl Form {
    /// `keys` with the card's, for a control in a card.
    fn keys(self, mut keys: Vec<crate::sheet::Key>) -> Vec<crate::sheet::Key> {
        if self == Self::Card {
            keys.push(crate::sheet::Key::Attr(field::CARD.0, field::CARD.1));
        }
        keys
    }
}

/// What a choice card says of the control it holds.
struct Card {
    /// The control the card names and toggles.
    control: Id,
    title: String,
    description: Option<String>,
    enablement: Enablement,
    /// The caller's classes, over the card's.
    classes: Tw,
}

/// A choice card under `key`: a label that holds the field `row`, with the
/// content and then what `build_control` builds. Clicking the card runs
/// `on_click`.
fn choice_card<A: 'static, K: crate::Key>(
    b: &mut Builder<'_, '_, A>,
    key: K,
    card: Card,
    row: Tw,
    on_click: impl FnOnce(&mut A, &Context) + 'static,
    build_control: impl FnOnce(&mut Builder<'_, '_, A>),
) {
    let Card {
        control,
        title,
        description,
        enablement,
        classes,
    } = card;
    let keys = field::Part::card_keys(enablement);
    let own = enablement.senses();
    let label = b.part(
        field::Part::Label,
        &keys,
        own.focusable_none().merge(classes),
    );
    let name = title.clone();
    b.div_with_key(key, label, |b| {
        b.div(row, |b| {
            let content = b.part(field::Part::Content, &[], tw());
            let keys = field::Part::keys(enablement);
            b.div(content, |b| {
                let title_classes = b.part(field::Part::Title, &keys, tw());
                b.text(title_classes, title);
                if let Some(description) = description {
                    let classes = b.part(field::Part::Description, &keys, tw());
                    b.text(classes, description);
                }
            });
            build_control(b);
        });
    })
    .draw(move |app, ui| {
        if ui.label_for(control, &name) {
            on_click(app, ui.ctx());
        }
    });
}

/// Builds an open overlay's rows in a box of `classes`, the node `boxed`.
/// When the last layout cut the overlay short, the rows are in a scroll
/// container keyed `scroller` below the box, as tall as they want, which the
/// box shrinks to its room: shadcn's `max-h-(--available-height)
/// overflow-y-auto`. Both are the component's own nodes: the rows are scoped
/// where the box is, the same whether the overlay was cut short or not.
pub(crate) fn fitted_box<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    fit: crate::overlay::Fit,
    (boxed, scroller): (crate::builder::Slot, impl crate::Key),
    classes: Tw,
    rows: impl FnOnce(&mut Builder<'_, 'f, A>),
) {
    let scroller = s.internal_slot_in(&boxed, &scroller);
    fitted_box_in(
        s,
        fit,
        (boxed, scroller),
        (classes, tw()),
        |s, _| rows(s),
        |_, _| {},
    );
}

/// [`fitted_box`] under `key`, with its rows scoped under the box (and the
/// scroll container when there is one), with `viewport`'s classes on the
/// scroll container, and `ends` built in the box after it. `rows` and
/// `ends` are given the scroll container's id when there is one.
pub(crate) fn fitted_box_with<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    fit: crate::overlay::Fit,
    (key, scroller): (impl crate::Key, impl crate::Key),
    classes: (Tw, Tw),
    rows: impl FnOnce(&mut Builder<'_, 'f, A>, Option<egui::Id>),
    ends: impl FnOnce(&mut Builder<'_, 'f, A>, Option<egui::Id>),
) {
    let boxed = s.slot(&key);
    let scroller = s.slot_of(
        crate::key::child_id_ref(boxed.id, &scroller),
        format!("{scroller:?}"),
    );
    fitted_box_in(s, fit, (boxed, scroller), classes, rows, ends);
}

fn fitted_box_in<'f, A: 'static>(
    s: &mut Builder<'_, 'f, A>,
    fit: crate::overlay::Fit,
    (boxed, scroller): (crate::builder::Slot, crate::builder::Slot),
    (classes, viewport): (Tw, Tw),
    rows: impl FnOnce(&mut Builder<'_, 'f, A>, Option<egui::Id>),
    ends: impl FnOnce(&mut Builder<'_, 'f, A>, Option<egui::Id>),
) {
    use crate::overlay::Fit;
    use crate::scroll::{Axis, Focusable, ScrollChain};
    match fit {
        Fit::Short { natural, .. } => {
            let height = natural.y - crate::builder::block_insets(&s.layout_of(&classes));
            s.div_in(&boxed, classes.flex().flex_col().min_h_0(), |s| {
                let id = scroller.id;
                let viewport = tw().h_px(height).min_h_0().focusable_none().merge(viewport);
                ScrollChain::with_slot(s.reborrow(), scroller, viewport)
                    .axis(Axis::Y)
                    .focusable(Focusable::Auto)
                    .children(|s| rows(s, Some(id)));
                ends(s, Some(id));
            });
        }
        Fit::Measuring | Fit::Fits => {
            s.div_in(&boxed, classes, |s| {
                rows(s, None);
                ends(s, None);
            });
        }
    }
}
