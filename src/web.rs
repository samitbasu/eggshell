//! The web build: starting an app on the page's canvas, keeping the browser
//! off the chords the application's commands take, letting a tap bring back
//! the window's focus, and keeping the field being edited above the
//! on-screen keyboard. Everything here but [`ClaimedChords`] and
//! [`PageFocus`] is wasm32 only, so the examples' wasm-only parts are behind
//! `#[cfg(target_arch = "wasm32")]`.
//!
//! ## Starting
//!
//! `start` starts eframe on a canvas of the page and takes every step
//! below, logging each one that fails with what it costs the user:
//!
#![doc = concat!("```no_run\n", include_str!("web/examples/start.rs"), "```")]
//!
//! The steps, each of which stays public for an app with its own rules:
//!
//! - `should_prevent_default`, as eframe's `WebOptions::should_prevent_default`
//!   ([Window focus](#window-focus));
//! - `prevent_claimed_chords` ([Chords](#chords));
//! - `repaint_on_window_focus` ([Window focus](#window-focus));
//! - `reveal_text_input` and `paint_page_background` ([Keyboard](#keyboard));
//! - `leave_long_press_to_the_app` ([Long press](#long-press));
//! - `remove_loader_on_first_frame` ([Loading indicator](#loading-indicator)).
//!
//! An app that runs eframe itself sets the first in its `WebOptions` and
//! calls `install` where it makes its app, which takes every other step:
//!
#![doc = concat!("```no_run\n", include_str!("web/examples/install.rs"), "```")]
//!
//! ## Chords
//!
//! eframe 0.37 asks its `WebOptions::should_prevent_default` hook about
//! text, but never about a key press, so a browser shortcut on a chord a
//! command claims (`Cmd+G`, find next) runs as well as the command.
//! `prevent_claimed_chords` listens to the canvas's key presses alongside
//! eframe and prevents the browser's default for every chord an enabled
//! command claims, and for Cmd+A while it selects the page's text, read from
//! a [`ClaimedChords`] that each pass refreshes.
//!
//! ## Window focus
//!
//! TODO(prose): why a page that has lost the window's focus (Safari's address
//! bar, for one) stays without a keyboard: eframe cancels every touch on the
//! canvas, and Safari returns the window's focus only for a tap it handles
//! itself. `should_prevent_default` leaves a touch to the browser while the
//! page lacks the window's focus, so the first tap brings the focus back and
//! the next one the keyboard.
//!
//! TODO(prose): an app with its own rule combines it with
//! [`PageFocus::prevents_default`].
//!
//! A selection turns grey while another window has the focus, as a
//! browser's does. eframe repaints only when its canvas loses the page's
//! focus, so `repaint_on_window_focus` repaints when the window's focus
//! comes or goes.
//!
//! ## Keyboard
//!
//! TODO(prose): on a phone the keyboard covers the lower part of the page,
//! and the browser does not move the field being edited into view, because
//! the browser never sees the field: it sees eframe's hidden text input,
//! which eframe keeps at the caret and focuses without scrolling.
//! `reveal_text_input` scrolls the page so that input, and so the caret, is
//! in view when the keyboard opens and whenever the caret moves out of view
//! while it is open. Like any HTML page on a phone, the page slides up while
//! the keyboard is open.
//!
//! The page must be able to scroll: `html` and `body` without
//! `overflow: hidden`. `reveal_text_input` refuses to install otherwise.
//!
//! TODO(prose): the keyboard is translucent and shows the page behind the
//! canvas. `paint_page_background`, at the end of every pass (`install`
//! hooks it there), paints the page in egui's panel colour, so it matches
//! the canvas and follows a change of theme.
//!
//! ## Long press
//!
//! A finger held on text selects a word and shows eggshell's Copy bubble.
//! While the page lacks the window's focus, `should_prevent_default` leaves
//! touches to the browser, and iOS Safari would answer a long press with its
//! own selection and callout. `leave_long_press_to_the_app` turns those off
//! on the canvas.
//!
//! ## Loading indicator
//!
//! While the wasm downloads and starts, the page shows a spinner and the
//! app's name in the system's light or dark colours, so a dark page never
//! flashes white. It is plain HTML and CSS in the page, since nothing of the
//! app runs yet. If the wasm fails to load, or the app fails before its
//! first frame, it turns into an error message that asks for a reload.
//! `remove_loader_on_first_frame` removes it once the app's first frame is
//! on screen.
//!
//! `cargo xtask web` and `cargo xtask docs` write this page. An app that
//! writes its own `index.html` starts from it, with `%TITLE%` replaced by
//! the app's name. The page loads `app.js` beside it, `wasm-bindgen
//! --target web --out-name app`'s output, onto the canvas `eggshell_canvas`.
//!
#![doc = concat!("```html\n", include_str!("web/index.html"), "```")]

use std::sync::{Arc, Mutex};

use egui::{Context, Id, KeyboardShortcut};

use crate::commands::{is_clipboard_chord, presses};
use crate::sync::lock;

/// TODO(prose): the chords the enabled commands of a context's live tables
/// take, as the last pass left them. A cheap handle: clones share one
/// snapshot.
///
/// ```
/// use eggshell_ui::web::ClaimedChords;
/// use egui::{Key, KeyboardShortcut, Modifiers};
///
/// let ctx = egui::Context::default();
/// let claimed = ClaimedChords::of(&ctx);
/// assert!(!claimed.claims(KeyboardShortcut::new(Modifiers::COMMAND, Key::G)));
/// ```
#[derive(Clone, Default)]
pub struct ClaimedChords(Arc<Mutex<Snapshot>>);

#[derive(Default)]
struct Snapshot {
    pass: u64,
    chords: Vec<KeyboardShortcut>,
}

impl ClaimedChords {
    /// TODO(prose): the handle of `ctx`'s claimed chords.
    pub fn of(ctx: &Context) -> Self {
        ctx.data_mut(|data| {
            data.get_temp_mut_or_default::<Self>(Id::NULL.with("eggshell-claimed-chords"))
                .clone()
        })
    }

    /// TODO(prose): whether pressing `pressed` runs a command, so the
    /// browser's own action for it should be prevented. Cut, copy and paste
    /// are never claimed: the browser sends them as clipboard events only if
    /// their key press goes through.
    pub fn claims(&self, pressed: KeyboardShortcut) -> bool {
        lock(&self.0).chords.iter().any(|&chord| {
            !is_clipboard_chord(chord) && presses(chord, pressed.logical_key, pressed.modifiers)
        })
    }

    /// Adds the chords a layout's draw found armed. Every layout drawn in a
    /// pass adds to that pass's snapshot; the first to draw in a new pass
    /// starts it over.
    pub(crate) fn record(&self, ctx: &Context, chords: Vec<KeyboardShortcut>) {
        let pass = ctx.cumulative_pass_nr();
        let mut snapshot = lock(&self.0);
        if snapshot.pass == pass {
            snapshot.chords.extend(chords);
        } else {
            *snapshot = Snapshot { pass, chords };
        }
    }
}

/// A browser `keydown` as egui sees it.
///
/// This mirrors eframe 0.37 (`eframe-0.37.0/src/web/`): `input.rs`'s
/// `modifiers_from_kb_event` and `translate_key`, and `events.rs`'s
/// `on_keydown`, which falls back from the logical key to the physical one.
/// The chord here must be the `egui::Event::Key` eframe sends for the same
/// event, or a command would run while the browser acts too; check it again
/// when eframe is upgraded.
#[cfg(any(target_arch = "wasm32", test))]
struct KeyDown<'e> {
    key: &'e str,
    code: &'e str,
    alt: bool,
    ctrl: bool,
    shift: bool,
    meta: bool,
}

#[cfg(any(target_arch = "wasm32", test))]
impl KeyDown<'_> {
    fn chord(&self) -> Option<KeyboardShortcut> {
        let key = egui::Key::from_name(self.key).or_else(|| egui::Key::from_name(self.code))?;
        let modifiers = egui::Modifiers {
            alt: self.alt,
            ctrl: self.ctrl,
            shift: self.shift,
            mac_cmd: self.meta,
            command: self.ctrl || self.meta,
        };
        Some(KeyboardShortcut::new(modifiers, key))
    }
}

/// TODO(prose): prevents the browser's own action for a key press on
/// `canvas` that runs a command, as `claimed` says. Install it once, after
/// the runner has the canvas; the listener lives as long as the page.
///
/// It listens on the canvas's parent, before eframe does, for a press on the
/// canvas or on the text input eframe places right after it while a text
/// field has the keyboard. It never stops the press reaching eframe.
#[cfg(target_arch = "wasm32")]
pub fn prevent_claimed_chords(
    canvas: &web_sys::HtmlCanvasElement,
    claimed: ClaimedChords,
) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen::closure::Closure;

    let canvas = canvas.clone();
    let Some(parent) = canvas.parent_node() else {
        return Err(wasm_bindgen::JsValue::from_str(
            "the canvas has no parent to listen on",
        ));
    };
    let on_keydown =
        Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            let Some(target) = event.target() else {
                return;
            };
            let on_canvas = &target == AsRef::<web_sys::EventTarget>::as_ref(&canvas);
            let on_text_agent = canvas.next_sibling().is_some_and(|text_agent| {
                &target == AsRef::<web_sys::EventTarget>::as_ref(&text_agent)
            });
            if !(on_canvas || on_text_agent) {
                return;
            }
            let down = KeyDown {
                key: &event.key(),
                code: &event.code(),
                alt: event.alt_key(),
                ctrl: event.ctrl_key(),
                shift: event.shift_key(),
                meta: event.meta_key(),
            };
            if down.chord().is_some_and(|pressed| claimed.claims(pressed)) {
                event.prevent_default();
            }
        });
    parent.add_event_listener_with_callback_and_bool(
        "keydown",
        on_keydown.as_ref().unchecked_ref(),
        true,
    )?;
    // The listener is the page's for good: dropping the closure would detach it.
    on_keydown.forget();
    Ok(())
}

/// TODO(prose): whether the page has the window's focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Exhaustive: the page is focused or not.
pub enum PageFocus {
    /// TODO(prose): the page has the window's focus.
    Focused,
    /// TODO(prose): something outside the page has the window's focus.
    Unfocused,
}

impl PageFocus {
    /// TODO(prose): the page's focus as `document.hasFocus()` reports it;
    /// [`Focused`](Self::Focused) where the browser cannot say.
    #[cfg(target_arch = "wasm32")]
    pub fn now() -> Self {
        let has_focus = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.has_focus().ok());
        match has_focus {
            Some(false) => Self::Unfocused,
            Some(true) | None => Self::Focused,
        }
    }

    /// TODO(prose): whether an input event on the canvas should have the
    /// browser's own action prevented, as eframe does by default.
    pub fn prevents_default(self) -> bool {
        match self {
            Self::Focused => true,
            Self::Unfocused => false,
        }
    }
}

/// Repaints when the page gains or loses the window's focus, so that
/// selected text turns grey, as a browser's does, when the user goes to
/// another window. eframe repaints only when its canvas loses the page's
/// focus, which a window switch leaves alone.
#[cfg(target_arch = "wasm32")]
pub fn repaint_on_window_focus(ctx: &Context) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen::closure::Closure;

    let window = web_sys::window().ok_or_else(|| wasm_bindgen::JsValue::from_str("no window"))?;
    let ctx = ctx.clone();
    let repaint = Closure::<dyn Fn()>::new(move || ctx.request_repaint());
    for event in ["focus", "blur"] {
        window.add_event_listener_with_callback(event, repaint.as_ref().unchecked_ref())?;
    }
    // The listeners are the page's for good: dropping the closure would detach them.
    repaint.forget();
    Ok(())
}

/// TODO(prose): eframe's `WebOptions::should_prevent_default`: prevents the
/// browser's own action for every input event, as eframe's default does,
/// except while the page lacks the window's focus.
#[cfg(target_arch = "wasm32")]
pub fn should_prevent_default(_: &egui::Event) -> bool {
    PageFocus::now().prevents_default()
}

/// Whether eframe's text input lies outside the part of the page the
/// keyboard leaves visible.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reveal {
    Needed,
    NotNeeded,
}

/// `agent` and `visible` in the page's layout-viewport coordinates.
#[cfg(any(target_arch = "wasm32", test))]
fn reveal(agent: egui::Rect, visible: egui::Rect) -> Reveal {
    if visible.contains_rect(agent) {
        Reveal::NotNeeded
    } else {
        Reveal::Needed
    }
}

/// A colour as CSS reads it.
#[cfg(any(target_arch = "wasm32", test))]
fn css_color(color: egui::Color32) -> String {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    format!("rgba({r}, {g}, {b}, {:.3})", f32::from(a) / 255.0)
}

#[cfg(target_arch = "wasm32")]
fn element_rect(rect: &web_sys::DomRect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(rect.left() as f32, rect.top() as f32),
        egui::vec2(rect.width() as f32, rect.height() as f32),
    )
}

#[cfg(target_arch = "wasm32")]
fn visible_rect(viewport: &web_sys::VisualViewport) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(viewport.offset_left() as f32, viewport.offset_top() as f32),
        egui::vec2(viewport.width() as f32, viewport.height() as f32),
    )
}

#[cfg(target_arch = "wasm32")]
fn locks_scrolling(window: &web_sys::Window, element: &web_sys::Element) -> bool {
    window
        .get_computed_style(element)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value("overflow-y").ok())
        .is_some_and(|overflow| overflow == "hidden")
}

/// TODO(prose): scrolls the page, smoothly, so eframe's text input, which
/// eframe keeps at the caret, is in view while it has the focus: when the
/// on-screen keyboard (or anything else) shrinks the visible part of the
/// page, and when the caret moves, as it does in a field that moves while
/// it is edited or in a multi-line field. Install it once, after the runner
/// has the canvas; the listeners live as long as the page.
///
/// # Errors
///
/// If the page has no visual viewport, if the canvas has no parent, or if
/// `html` or `body` is `overflow: hidden`, which stops the page scrolling.
#[cfg(target_arch = "wasm32")]
pub fn reveal_text_input(canvas: &web_sys::HtmlCanvasElement) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen::closure::Closure;

    let error = |message: &str| wasm_bindgen::JsValue::from_str(message);
    let window = web_sys::window().ok_or_else(|| error("no window"))?;
    let document = window.document().ok_or_else(|| error("no document"))?;
    let viewport = window
        .visual_viewport()
        .ok_or_else(|| error("the browser has no visual viewport"))?;
    let parent = canvas
        .parent_node()
        .ok_or_else(|| error("the canvas has no parent"))?;
    let locked = [document.document_element(), document.body().map(Into::into)]
        .into_iter()
        .flatten()
        .any(|element| locks_scrolling(&window, &element));
    if locked {
        return Err(error(
            "`html` or `body` is `overflow: hidden`, so the page cannot scroll the field into view",
        ));
    }
    let canvas = canvas.clone();
    let watched = viewport.clone();
    let check = Closure::<dyn Fn()>::new(move || {
        let Some(agent) = canvas
            .next_sibling()
            .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let focused = document
            .active_element()
            .is_some_and(|active| AsRef::<web_sys::Element>::as_ref(&agent) == &active);
        if !focused {
            return;
        }
        let at = element_rect(&agent.get_bounding_client_rect());
        if reveal(at, visible_rect(&watched)) == Reveal::Needed {
            let options = web_sys::ScrollIntoViewOptions::new();
            options.set_behavior(web_sys::ScrollBehavior::Smooth);
            options.set_block(web_sys::ScrollLogicalPosition::Center);
            agent.scroll_into_view_with_scroll_into_view_options(&options);
        }
    });
    let callback = check.as_ref().unchecked_ref();
    viewport.add_event_listener_with_callback("resize", callback)?;
    // eframe moves its text input with the caret by rewriting its `style`.
    let moves = web_sys::MutationObserverInit::new();
    moves.set_attributes(true);
    moves.set_subtree(true);
    web_sys::MutationObserver::new(callback)?.observe_with_options(&parent, &moves)?;
    // The listeners are the page's for good: dropping the closure would
    // detach them. The observer stays registered on `parent` without a handle.
    check.forget();
    Ok(())
}

/// Turns off the browser's own answer to a long press on the canvas, its
/// text selection and iOS Safari's callout, so that eggshell's long press
/// (the word under the finger selected, then a Copy bubble) is the only one.
///
/// eframe prevents the browser's default for touches on the canvas, which
/// already stops both while the page has the window's focus. Without the
/// focus, [`should_prevent_default`] leaves touches to the browser, and the
/// canvas then needs `-webkit-touch-callout`, `-webkit-user-select` and
/// `user-select` set to `none`, which this sets on its inline style. Install
/// it once, after the runner has the canvas, as `install` does. It
/// changes nothing on desktop.
///
/// # Errors
///
/// If the browser refuses the canvas's style.
#[cfg(target_arch = "wasm32")]
pub fn leave_long_press_to_the_app(
    canvas: &web_sys::HtmlCanvasElement,
) -> Result<(), wasm_bindgen::JsValue> {
    let style = canvas.style();
    for property in [
        "-webkit-touch-callout",
        "-webkit-user-select",
        "user-select",
    ] {
        style.set_property(property, "none")?;
    }
    Ok(())
}

/// TODO(prose): paints the page behind the canvas in `ctx`'s panel colour,
/// which the on-screen keyboard shows through. Call it every frame, as
/// `install` has it called at the end of every pass: it
/// writes to the page only when the colour changes.
#[cfg(target_arch = "wasm32")]
pub fn paint_page_background(ctx: &Context) {
    let color = ctx.global_style().visuals.panel_fill;
    let painted = Id::NULL.with("eggshell-page-background");
    if ctx.data(|data| data.get_temp::<egui::Color32>(painted)) == Some(color) {
        return;
    }
    let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    else {
        return;
    };
    if body
        .style()
        .set_property("background-color", &css_color(color))
        .is_ok()
    {
        ctx.data_mut(|data| data.insert_temp(painted, color));
    }
}

/// The id of the page's loading indicator, which
/// `remove_loader_on_first_frame` (wasm32 only) removes.
pub const LOADER_ID: &str = "eggshell_loader";

/// Removes the page's loading indicator, the element with id [`LOADER_ID`],
/// once `ctx`'s first frame is on screen, and clears `canvas`'s
/// `aria-busy`. Install it once, where the app is made. A page without the
/// indicator is left as it is.
#[cfg(target_arch = "wasm32")]
pub fn remove_loader_on_first_frame(ctx: &Context, canvas: &web_sys::HtmlCanvasElement) {
    use wasm_bindgen::JsCast as _;

    let canvas_id = Mutex::new(Some(canvas.id()));
    ctx.on_end_pass(
        "eggshell-remove-loader",
        Arc::new(move |_| {
            let Some(canvas_id) = lock(&canvas_id).take() else {
                return;
            };
            let Some(window) = web_sys::window() else {
                return;
            };
            // eframe paints in the animation frame that ran the pass, so the next
            // animation frame comes after the first frame is on screen.
            let remove =
                wasm_bindgen::closure::Closure::once_into_js(move || remove_loader(&canvas_id));
            if window
                .request_animation_frame(remove.unchecked_ref())
                .is_err()
            {
                log::warn!("the loading indicator stays: no animation frame");
            }
        }),
    );
}

#[cfg(target_arch = "wasm32")]
fn remove_loader(canvas_id: &str) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if let Some(canvas) = document.get_element_by_id(canvas_id) {
        let _ = canvas.remove_attribute("aria-busy");
    }
    if let Some(loader) = document.get_element_by_id(LOADER_ID) {
        loader.remove();
    }
}

/// Starts eframe on the page's canvas `canvas_id` with `app`, as
/// `eframe::WebRunner::start` does, and takes every step of
/// [the module](self): eggshell's `should_prevent_default` in `options`, and
/// [`install`] where the app is made. A step that fails is logged with what
/// it costs the user; a runner that fails to start throws, which the page's
/// loading indicator shows as an error.
#[cfg(target_arch = "wasm32")]
pub fn start(canvas_id: &str, options: eframe::WebOptions, app: eframe::AppCreator<'static>) {
    use wasm_bindgen::JsCast as _;

    let canvas = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(canvas_id))
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok());
    let Some(canvas) = canvas else {
        wasm_bindgen::throw_str(&format!("the page has no canvas with id `{canvas_id}`"));
    };
    let options = eframe::WebOptions {
        should_prevent_default: Box::new(should_prevent_default),
        ..options
    };
    wasm_bindgen_futures::spawn_local(async move {
        let started = eframe::WebRunner::new()
            .start(
                canvas.clone(),
                options,
                Box::new(move |cc| {
                    install(&cc.egui_ctx, &canvas);
                    app(cc)
                }),
            )
            .await;
        if let Err(error) = started {
            wasm_bindgen::throw_val(error);
        }
    });
}

/// Takes every step of [the module](self) but `should_prevent_default`,
/// which goes in the runner's options, for an app that runs eframe itself:
/// call it once, where the app is made, with the canvas the runner has. A
/// step that fails is logged with what it costs the user. The page's
/// background is painted at the end of every pass from then on.
#[cfg(target_arch = "wasm32")]
pub fn install(ctx: &Context, canvas: &web_sys::HtmlCanvasElement) {
    if let Err(error) = prevent_claimed_chords(canvas, ClaimedChords::of(ctx)) {
        log::warn!("chords stay the browser's too: {error:?}");
    }
    if let Err(error) = leave_long_press_to_the_app(canvas) {
        log::warn!("the browser may answer a long press too: {error:?}");
    }
    if let Err(error) = repaint_on_window_focus(ctx) {
        log::warn!("selected text may stay blue in a blurred window: {error:?}");
    }
    if let Err(error) = reveal_text_input(canvas) {
        log::warn!("the keyboard may cover the field being edited: {error:?}");
    }
    remove_loader_on_first_frame(ctx, canvas);
    ctx.on_end_pass(
        "eggshell-page-background",
        Arc::new(|ui: &mut egui::Ui| paint_page_background(ui.ctx())),
    );
}

/// The module docs' examples, compiled as the web build is.
#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
mod examples {
    mod start {
        use crate as eggshell_ui;
        include!("web/examples/start.rs");
    }

    mod install {
        use crate as eggshell_ui;
        include!("web/examples/install.rs");
    }
}

#[cfg(test)]
mod tests {
    use egui::{Key, Modifiers};

    use super::*;

    const PAGE: &str = include_str!("web/index.html");

    #[test]
    fn the_page_has_the_loader_the_app_removes() {
        assert!(PAGE.contains(&format!("<div id=\"{LOADER_ID}\"")));
        assert!(PAGE.contains("<canvas id=\"eggshell_canvas\" aria-busy=\"true\">"));
    }

    #[test]
    fn the_loader_follows_the_system_theme_and_motion_preferences() {
        assert!(PAGE.contains("@media (prefers-color-scheme: dark)"));
        assert!(PAGE.contains("@media (prefers-reduced-motion: reduce)"));
        assert!(PAGE.contains("role=\"status\""));
        assert!(PAGE.contains("role=\"alert\""));
    }

    /// A 390×781 phone page with the keyboard up, as a device trace saw it:
    /// 432 points visible above the keyboard.
    const VISIBLE: egui::Vec2 = egui::vec2(390.0, 432.0);

    fn text_input_at(caret: egui::Pos2) -> egui::Rect {
        egui::Rect::from_min_size(caret, egui::Vec2::splat(1.0))
    }

    #[test]
    fn an_input_under_the_keyboard_is_revealed_and_one_above_it_is_left_alone() {
        let visible = egui::Rect::from_min_size(egui::Pos2::ZERO, VISIBLE);
        let under = text_input_at(egui::pos2(34.0, 489.0));
        let above = text_input_at(egui::pos2(34.0, 189.0));
        assert!(!visible.contains_rect(under), "precondition: hidden");
        assert_eq!(reveal(under, visible), Reveal::Needed);
        assert_eq!(reveal(above, visible), Reveal::NotNeeded);
    }

    #[test]
    fn a_page_already_scrolled_to_the_input_needs_nothing() {
        let scrolled = egui::Rect::from_min_size(egui::pos2(0.0, 229.0), VISIBLE);
        let input = text_input_at(egui::pos2(34.0, 489.0));
        assert!(scrolled.contains_rect(input), "precondition: in view");
        assert_eq!(reveal(input, scrolled), Reveal::NotNeeded);
    }

    #[test]
    fn colors_read_as_css_rgba() {
        assert_eq!(
            css_color(egui::Color32::from_rgb(9, 9, 11)),
            "rgba(9, 9, 11, 1.000)"
        );
    }

    #[test]
    fn a_focused_page_prevents_as_eframe_does_and_an_unfocused_one_lets_the_browser_act() {
        assert!(PageFocus::Focused.prevents_default());
        assert!(!PageFocus::Unfocused.prevents_default());
    }

    fn down<'e>(key: &'e str, code: &'e str, [alt, ctrl, shift, meta]: [bool; 4]) -> KeyDown<'e> {
        KeyDown {
            key,
            code,
            alt,
            ctrl,
            shift,
            meta,
        }
    }

    const META: [bool; 4] = [false, false, false, true];
    const CTRL_ALT: [bool; 4] = [true, true, false, false];
    const CTRL_SHIFT: [bool; 4] = [false, true, true, false];

    fn alt_command() -> Modifiers {
        Modifiers::COMMAND | Modifiers::ALT
    }

    #[test]
    fn cmd_g_is_command_g() {
        let chord = down("g", "KeyG", META).chord();
        assert_eq!(
            chord,
            Some(KeyboardShortcut::new(
                Modifiers {
                    mac_cmd: true,
                    command: true,
                    ..Modifiers::NONE
                },
                Key::G
            ))
        );
    }

    #[test]
    fn ctrl_alt_g_is_ctrl_alt_g() {
        let chord = down("g", "KeyG", CTRL_ALT).chord();
        assert_eq!(
            chord,
            Some(KeyboardShortcut::new(
                Modifiers {
                    alt: true,
                    ctrl: true,
                    command: true,
                    ..Modifiers::NONE
                },
                Key::G
            ))
        );
    }

    #[test]
    fn a_key_alt_turns_into_a_symbol_falls_back_to_its_code() {
        let chord = down("©", "KeyG", [true, false, false, true]).chord();
        assert_eq!(chord.map(|chord| chord.logical_key), Some(Key::G));
    }

    #[test]
    fn a_shifted_key_is_the_key_it_types() {
        let bang = down("!", "Digit1", CTRL_SHIFT).chord();
        assert_eq!(
            bang.map(|chord| chord.logical_key),
            Some(Key::Exclamationmark)
        );
        let upper = down("G", "KeyG", CTRL_SHIFT).chord();
        assert_eq!(upper.map(|chord| chord.logical_key), Some(Key::G));
        let brace = down("{", "BracketLeft", [false, false, true, true]).chord();
        assert_eq!(
            brace.map(|chord| chord.logical_key),
            Some(Key::OpenCurlyBracket)
        );
    }

    #[test]
    fn a_key_egui_does_not_know_is_no_chord() {
        assert_eq!(down("Dead", "IntlRo", META).chord(), None);
    }

    fn claimed(chords: Vec<KeyboardShortcut>) -> ClaimedChords {
        let ctx = Context::default();
        let claimed = ClaimedChords::of(&ctx);
        claimed.record(&ctx, chords);
        claimed
    }

    #[test]
    fn a_browser_press_of_a_claimed_chord_is_claimed_on_either_platform() {
        let claimed = claimed(vec![KeyboardShortcut::new(alt_command(), Key::G)]);
        for held in [CTRL_ALT, [true, false, false, true]] {
            let pressed = down("g", "KeyG", held).chord();
            assert!(
                pressed.is_some_and(|pressed| claimed.claims(pressed)),
                "{held:?}"
            );
        }
        let plain = down("g", "KeyG", META).chord();
        assert!(plain.is_some_and(|pressed| !claimed.claims(pressed)));
    }

    #[test]
    fn a_claimed_find_chord_is_claimed_from_cmd_and_ctrl_and_no_other_f() {
        let claimed = claimed(vec![KeyboardShortcut::new(Modifiers::COMMAND, Key::F)]);
        let ctrl = [false, true, false, false];
        for held in [META, ctrl] {
            let pressed = down("f", "KeyF", held).chord();
            assert!(
                pressed.is_some_and(|pressed| claimed.claims(pressed)),
                "{held:?}"
            );
        }
        let shift_meta = [false, false, true, true];
        for held in [[false; 4], shift_meta, CTRL_ALT] {
            let pressed = down("f", "KeyF", held).chord();
            assert!(
                pressed.is_some_and(|pressed| !claimed.claims(pressed)),
                "{held:?}"
            );
        }
    }

    #[test]
    fn cut_copy_and_paste_are_never_claimed() {
        let claimed = claimed(
            [Key::X, Key::C, Key::V]
                .map(|key| KeyboardShortcut::new(Modifiers::COMMAND, key))
                .into(),
        );
        for key in ["x", "c", "v"] {
            let pressed = down(key, "", META).chord();
            assert!(
                pressed.is_some_and(|pressed| !claimed.claims(pressed)),
                "{key}"
            );
        }
    }

    #[test]
    fn a_new_pass_starts_the_snapshot_over_and_layouts_of_one_pass_add_up() {
        let ctx = Context::default();
        let claimed = ClaimedChords::of(&ctx);
        let g = KeyboardShortcut::new(Modifiers::COMMAND, Key::G);
        let k = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
        claimed.record(&ctx, vec![g]);
        claimed.record(&ctx, vec![k]);
        assert!(claimed.claims(g) && claimed.claims(k));
        ctx.run_ui(Default::default(), |_| {})
            .drop_without_applying_deltas();
        claimed.record(&ctx, vec![k]);
        assert!(!claimed.claims(g) && claimed.claims(k));
    }
}
