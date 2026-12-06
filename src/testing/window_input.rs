//! The input a [`Driver`](super::Driver) sends to a native pop-out window,
//! waiting for the window renderer of `testing::screenshot` to run the
//! window's next pass with it.

use std::cell::RefCell;
use std::collections::HashMap;

use egui::{Event, ViewportId};

thread_local! {
    static PENDING: RefCell<HashMap<ViewportId, Vec<Event>>> = RefCell::default();
}

/// Queues `events` for the next pass of the native window `viewport`.
#[cfg(feature = "driver")]
pub(crate) fn send(viewport: ViewportId, events: impl IntoIterator<Item = Event>) {
    PENDING.with_borrow_mut(|pending| pending.entry(viewport).or_default().extend(events));
}

/// The events queued for `viewport`, taken for its pass.
#[cfg(feature = "screenshots")]
pub(crate) fn take(viewport: ViewportId) -> Vec<Event> {
    PENDING.with_borrow_mut(|pending| pending.remove(&viewport).unwrap_or_default())
}

/// Whether events wait for `viewport`: no pass took them.
#[cfg(feature = "driver")]
pub(crate) fn waiting(viewport: ViewportId) -> bool {
    PENDING.with_borrow(|pending| {
        pending
            .get(&viewport)
            .is_some_and(|events| !events.is_empty())
    })
}

/// Drops what waits for `viewport`.
#[cfg(feature = "driver")]
pub(crate) fn forget(viewport: ViewportId) {
    PENDING.with_borrow_mut(|pending| pending.remove(&viewport));
}
