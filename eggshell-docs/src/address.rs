//! Where the site's route is shown and where back and forward come from:
//! the browser's address bar and session history on the web; nothing
//! natively, where the site keeps its own history.
//!
//! What happens outside a frame (the browser going back, a command, a
//! mouse button) reaches the site as a [`Request`] in its [`Inbox`], which
//! the site reads while it draws, where it can scroll its pages.

use std::cell::RefCell;
use std::rc::Rc;

use crate::route::{Route, Step, Visit};

/// Something for the site to do when it next draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Show `visit` as it is: the deep link the site opened at.
    Show(Visit),
    /// Go back or forward.
    Step(Step),
    /// The browser has moved through its history to the entry `index`, at
    /// the location hash `hash`: an entry the site made, or `None` for one
    /// the browser made, when the reader edited the address.
    Popped { index: Option<usize>, hash: String },
}

/// The site's requests; shared with the browser's history listener.
pub type Inbox = Rc<RefCell<Vec<Request>>>;

/// How an entry of the history comes to show a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A new entry, after the current one, at the route's address.
    New,
    /// The current entry, at the address it has.
    Current,
}

/// Who moves through the history on back and forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stepping {
    /// The site, through its own history.
    Here,
    /// The browser, which then sends [`Request::Popped`].
    Browser,
}

/// Where the site shows its route.
pub trait Address {
    /// The entry `index` of the history shows `route`.
    fn record(&self, index: usize, route: &Route, entry: Entry);

    /// The page shown is titled `title`.
    fn title(&self, title: &str);

    /// Asks to go back or forward.
    fn step(&self, step: Step) -> Stepping;
}

/// A native window: no address bar, and the site's own history.
pub struct Window;

impl Address for Window {
    fn record(&self, _: usize, _: &Route, _: Entry) {}

    fn title(&self, _: &str) {}

    fn step(&self, _: Step) -> Stepping {
        Stepping::Here
    }
}

#[cfg(target_arch = "wasm32")]
pub use browser::Browser;

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::JsCast as _;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    use super::{Address, Entry, Inbox, Request, Stepping};
    use crate::route::{Route, Step};

    /// The page's location and session history. Each entry the site makes
    /// holds its index in the site's history as its state.
    pub struct Browser {
        window: web_sys::Window,
        _on_pop: Closure<dyn FnMut(web_sys::PopStateEvent)>,
    }

    impl Browser {
        /// Listens to the browser's moves through its history, into
        /// `inbox`, waking `ctx`.
        pub fn connect(inbox: Inbox, ctx: egui::Context) -> Result<Self, JsValue> {
            let window = web_sys::window().ok_or("no window")?;
            let on_pop = Closure::<dyn FnMut(web_sys::PopStateEvent)>::new(
                move |event: web_sys::PopStateEvent| {
                    let index = event
                        .state()
                        .as_f64()
                        .filter(|index| index.fract() == 0.0 && *index >= 0.0)
                        .map(|index| index as usize);
                    inbox.borrow_mut().push(Request::Popped {
                        index,
                        hash: hash(),
                    });
                    ctx.request_repaint();
                },
            );
            window.add_event_listener_with_callback("popstate", on_pop.as_ref().unchecked_ref())?;
            Ok(Self {
                window,
                _on_pop: on_pop,
            })
        }
    }

    /// The page's location hash, `""` when it has none.
    pub fn hash() -> String {
        web_sys::window()
            .and_then(|window| window.location().hash().ok())
            .unwrap_or_default()
    }

    impl Address for Browser {
        fn record(&self, index: usize, route: &Route, entry: Entry) {
            let state = JsValue::from(index as f64);
            let recorded = match (self.window.history(), entry) {
                (Ok(history), Entry::New) => {
                    history.push_state_with_url(&state, "", Some(&route.href()))
                }
                (Ok(history), Entry::Current) => history.replace_state(&state, ""),
                (Err(error), _) => Err(error),
            };
            if let Err(error) = recorded {
                log::warn!("the address does not show {route}: {error:?}");
            }
        }

        fn title(&self, title: &str) {
            if let Some(document) = self.window.document() {
                document.set_title(&format!("{title} - eggshell"));
            }
        }

        fn step(&self, step: Step) -> Stepping {
            let stepped = self.window.history().and_then(|history| match step {
                Step::Back => history.back(),
                Step::Forward => history.forward(),
            });
            if let Err(error) = stepped {
                log::warn!("the browser did not go {step:?}: {error:?}");
            }
            Stepping::Browser
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use browser::hash;
