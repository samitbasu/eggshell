//! What a [`LayoutState`](crate::LayoutState) remembers between frames.
//!
//! Eggshell's own state lives in the `LayoutState` that the app holds, so it
//! is per layout by construction: an app that lays out a bar and a page in
//! one egui context cannot have one overwrite the other's. egui keeps egui's
//! own (focus, text-edit memory, the clock) in its context, and diagnostics
//! (the debug overlay, the continuity recorder) are context-wide by design.

use std::sync::{Arc, Mutex};

use std::collections::HashMap;

use egui::{Rect, Vec2, ViewportId};

use crate::nav::Active;
use crate::overlay_input::Typing;
use crate::owned::menu::Menus;
use crate::owned::tooltip::Tooltips;
use crate::presence::Presences;
use crate::stack::Stack;
use crate::transition::Tracking;

pub(crate) struct Kept {
    pub(crate) listbox: Active,
    pub(crate) menus: Menus,
    pub(crate) animation: Tracking,
    pub(crate) presences: Presences,
    pub(crate) lists: crate::vlist::Lists,
    pub(crate) scrolls: crate::scroll::Scrolls,
    /// The pop-outs' windows, by the pop-out's id.
    pub(crate) windows: HashMap<egui::Id, crate::window::Seen>,
    /// The size each pop-out's subtree was last laid out at inline: the size
    /// its window opens at when the application gives no frame.
    pub(crate) inline: HashMap<egui::Id, Vec2>,
    /// Where each pop-out's subtree was last drawn, and its focus there.
    pub(crate) carried: HashMap<egui::Id, crate::window::Carried>,
    /// What an embedded pop-out window draws around its content, once one
    /// has been drawn.
    pub(crate) chrome: Option<crate::window::Chrome>,
    pub(crate) mounts: crate::mount::Selection,
    /// The application's menu bar the build declared, until the draw takes
    /// it.
    #[cfg(feature = "native-menubar")]
    pub(crate) app_bar: Option<crate::owned::menubar::declared::Shape>,
    /// The application's menu bar items chosen outside the window (a test's
    /// stand-in for the system bar), by what they run, until the draw runs
    /// them.
    #[cfg(feature = "native-menubar")]
    pub(crate) system_chosen: Vec<crate::owned::menubar::declared::Target>,
    /// The system bar's model as the last dispatch made it, for a test.
    #[cfg(all(feature = "native-menubar", feature = "driver"))]
    pub(crate) system_model: Option<crate::owned::menubar::declared::Model>,
    viewports: HashMap<ViewportId, Viewport>,
    /// Where clipboard reads and writes go; the system's when unset.
    pub(crate) clipboard: Option<std::sync::Arc<dyn crate::ClipboardSource>>,
    /// Whether the clipboard held text, and the pass that asked.
    pub(crate) clipboard_text: Option<(u64, bool)>,
    /// The layout's look: the handle it was made from.
    pub(crate) look: crate::SharedLook,
    /// Where the text menu was asked to open, until the layout's draw opens
    /// it.
    pub(crate) text_menu_at: Option<egui::Pos2>,
    /// The layout's look as it was last given to egui.
    pub(crate) egui_applied: Option<crate::contract::Themed<std::sync::Arc<crate::Look>>>,
    #[cfg(all(
        feature = "window-shots",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    pub(crate) shots: crate::window_shot::Shots,
}

impl Kept {
    fn new(look: crate::SharedLook) -> Self {
        Self {
            listbox: Default::default(),
            menus: Default::default(),
            animation: Default::default(),
            presences: Default::default(),
            lists: Default::default(),
            scrolls: Default::default(),
            windows: Default::default(),
            inline: Default::default(),
            carried: Default::default(),
            chrome: Default::default(),
            mounts: Default::default(),
            #[cfg(feature = "native-menubar")]
            app_bar: None,
            #[cfg(feature = "native-menubar")]
            system_chosen: Vec::new(),
            #[cfg(all(feature = "native-menubar", feature = "driver"))]
            system_model: None,
            viewports: Default::default(),
            clipboard: Default::default(),
            clipboard_text: None,
            text_menu_at: None,
            look,
            egui_applied: Default::default(),
            #[cfg(all(
                feature = "window-shots",
                any(target_os = "linux", target_os = "macos", target_os = "windows")
            ))]
            shots: Default::default(),
        }
    }

    /// What the layout keeps of the input of `viewport`.
    pub(crate) fn viewport(&mut self, viewport: ViewportId) -> &mut Viewport {
        self.viewports.entry(viewport).or_default()
    }
}

/// What a layout keeps per egui viewport: each viewport has its own input,
/// focus and overlays. What belongs to a node is kept in [`Kept`] whichever
/// viewport the node is drawn in.
#[derive(Default)]
pub(crate) struct Viewport {
    pub(crate) stack: Stack,
    pub(crate) typing: Typing,
    pub(crate) edits: crate::commands::TextEdits,
    pub(crate) origin: crate::origin::Origin,
    pub(crate) tooltips: Tooltips,
    pub(crate) hover_cards: crate::hover::Cards,
    pub(crate) drags: crate::dnd::Drags,
    pub(crate) focus: crate::focus::Held,
    pub(crate) navigation: crate::nav::Navigation,
    pub(crate) scroll_keys: crate::scroll_keys::Keys,
    /// The buttons that dismiss their overlay pressed this pass, until the
    /// pass's dismissal takes them.
    pub(crate) closers: Vec<egui::Id>,
    /// The area the last layout placed things in.
    pub(crate) area: Option<Rect>,
}

/// Shared by a `LayoutState` and the frames it builds, which outlive a borrow
/// of it.
#[derive(Clone)]
pub(crate) struct Handle(Arc<Mutex<Kept>>);

impl Handle {
    /// What a layout of `look` keeps, before its first frame.
    pub(crate) fn new(look: crate::SharedLook) -> Self {
        Self(Arc::new(Mutex::new(Kept::new(look))))
    }

    /// Tells this layout's state from the others of a context.
    pub(crate) fn identity(&self) -> egui::Id {
        egui::Id::NULL.with(Arc::as_ptr(&self.0) as usize)
    }

    pub(crate) fn with<R>(&self, f: impl FnOnce(&mut Kept) -> R) -> R {
        f(&mut crate::sync::lock(&self.0))
    }

    /// [`with`](Self::with) what is kept for `viewport`.
    pub(crate) fn viewport<R>(
        &self,
        viewport: ViewportId,
        f: impl FnOnce(&mut Viewport) -> R,
    ) -> R {
        self.with(|kept| f(kept.viewport(viewport)))
    }
}
