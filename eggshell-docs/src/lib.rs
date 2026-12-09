//! eggshell's documentation site, built with eggshell: an outline of the
//! pages on the left, the page in the centre, and its headings on the
//! right, under a bar with the theme switch. The pages are the Markdown
//! files under `content/`, in the order `content/outline.md` lists them.

pub mod address;
pub mod content;
#[cfg(test)]
mod driven;
pub mod index;
pub mod outline;
pub mod route;
mod search;
mod site;

use eggshell_examples::common;
use eggshell_ui::LayoutState;

pub use site::{Columns, Part, State, view};

/// One frame of the site over the whole window, as
/// [`launch`](common::launch) runs it: on the web at the page's location,
/// which follows the route shown.
pub fn frame() -> impl FnMut(&mut egui::Ui) + 'static {
    let shared = common::shared_style();
    let mut layout_state = LayoutState::new(&shared);
    let mut state = None;
    move |ui| {
        let ctx = ui.ctx().clone();
        let state = state.get_or_insert_with(|| opened(&ctx));
        common::adopt(&ctx, &shared);
        layout_state.set_base_text(Some(common::base_text_in(&ctx)));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(common::tokens(&ctx).background))
            .show(ui, |ui| {
                let area = ui.max_rect();
                layout_state
                    .build(&ctx, |b| view(b, state))
                    .layout(area)
                    .draw(state, ui);
            });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn opened(_: &egui::Context) -> State {
    State::new()
}

#[cfg(target_arch = "wasm32")]
fn opened(ctx: &egui::Context) -> State {
    let inbox = address::Inbox::default();
    match address::Browser::connect(inbox.clone(), ctx.clone()) {
        Ok(browser) => State::opened(&address::hash(), Box::new(browser), inbox),
        Err(error) => {
            log::warn!("the address bar will not follow the page: {error:?}");
            State::opened(&address::hash(), Box::new(address::Window), inbox)
        }
    }
}
