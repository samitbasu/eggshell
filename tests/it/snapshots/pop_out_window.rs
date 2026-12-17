//! A pop-out's native window with a menu open in it (#559): the window's own
//! pass draws the menu, painted by the screenshot renderer.

use eggshell_ui::owned::options::Configure as _;
use eggshell_ui::testing::screenshot::{self, Pixels, Scale};
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::Shadcn;
use eggshell_ui::theme::ShadcnStyle;
use eggshell_ui::window::{PopOutFrame, PopOutWindow, Popped};
use eggshell_ui::{Builder, tw};
use egui::{Pos2, Rect, Theme, Vec2, vec2};

use crate::support;

const PANE: &str = "/\"pane\"";
const MORE: &str = "/\"pane\"/\"more\"";
const CHOOSE: &str = "/\"pane\"/\"choose\"";
const WINDOW: PopOutFrame = PopOutFrame {
    position: Some(Pos2::new(40.0, 40.0)),
    size: Vec2::new(280.0, 240.0),
};

/// ```html
/// <div class="flex flex-col gap-3 p-4">
///   <p class="font-medium">The page</p>
///   <div id="pane" class="flex flex-col gap-3 p-4 rounded-lg border bg-card">  <!-- a native window -->
///     <p class="font-medium">Native window</p>
///     <div class="flex gap-2 items-center"> dropdown "Actions", select "Fruit" </div>
///   </div>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, ()>, _: &()) {
    let t = Shadcn::new(ShadcnStyle::Vega).tokens(Theme::Light);
    b.div(tw().flex().flex_col().gap(3.0).p(4.0), |b| {
        b.text(tw().font_medium(), "The page");
        b.pop_out("pane")
            .classes(
                tw().flex()
                    .flex_col()
                    .gap(3.0)
                    .p(4.0)
                    .rounded_lg()
                    .border(1.0)
                    .border_color(t.border)
                    .bg(t.card),
            )
            .popped(Popped::Out)
            .window(PopOutWindow::new("Pane").frame(Some(WINDOW)))
            .placeholder(|s| {
                s.text(tw().text_color(t.muted_foreground), "In its own window");
            })
            .children(|s| {
                s.text(tw().font_medium(), "Native window");
                s.div(tw().flex().gap(2.0).items_center(), |s| {
                    s.dropdown_menu("more", "Actions").items(|m| {
                        m.item("profile", "Profile").on_click(|_: &mut ()| {});
                        m.item("settings", "Settings").on_click(|_: &mut ()| {});
                        m.item("logout", "Log out").on_click(|_: &mut ()| {});
                    });
                    s.select(
                        "choose",
                        1u8,
                        [(1u8, "Apple"), (2, "Banana"), (3, "Cherry")],
                    )
                    .named("Fruit")
                    .on_change(|_: &mut (), _| {});
                });
            });
    });
}

fn driver() -> Driver<()> {
    super::report_renderer();
    let harness = screenshot::builder(Scale::X1, Theme::Light, Pixels::Exact)
        .expect("Mesa lavapipe, the goldens' renderer");
    Driver::builder((), view)
        .with_harness(harness)
        .size(vec2(420.0, 200.0))
        .theme(Theme::Light)
        .look(&eggshell_ui::SharedLook::new(support::shadcn()))
        .prepare(|ctx| ctx.set_embed_viewports(false))
        .build()
}

/// Where an overlay opens against its trigger.
#[derive(Clone, Copy, Debug)]
enum Opens {
    Below,
    Over,
}

/// Clicks `trigger` in the window and compares the window, with the overlay
/// it opens `opens` it and showing `shows`, with the golden `name`.
fn window_with_open(name: &str, (trigger, opens): (&str, Opens), shows: &str) {
    let mut d = driver();
    assert!(!d.ctx().embed_viewports(), "precondition: native windows");
    assert!(
        d.frame().overlays().is_empty(),
        "precondition: nothing open"
    );
    let window = Rect::from_min_size(Pos2::ZERO, WINDOW.size);
    let at = d.rect(Target::suffix(trigger));
    assert!(
        window.contains_rect(at),
        "precondition: the trigger is in the window: {at:?}"
    );
    d.click(Target::suffix(trigger));
    let overlays = d.frame().overlays();
    let paths: Vec<&str> = overlays.iter().map(|overlay| overlay.path()).collect();
    let [open] = overlays[..] else {
        panic!("the click opens one overlay: {paths:?}");
    };
    assert!(
        open.path().starts_with(PANE),
        "declared in the window: {paths:?}"
    );
    assert!(!open.is_exiting());
    let placed = match opens {
        Opens::Below => open.rect().min.y >= at.max.y,
        Opens::Over => open.rect().contains(at.center()),
    };
    assert!(
        window.contains_rect(open.rect()) && placed,
        "{opens:?} its trigger, in the window's coordinates: {:?}",
        open.rect()
    );
    assert!(!d.painted().shows(shows), "not drawn on the page");

    let shots = screenshot::render_windows(d.harness_mut()).expect("renders the window");
    let ids: Vec<egui::Id> = shots.iter().map(|(id, _)| *id).collect();
    assert_eq!(
        ids,
        vec![support::id_of(&d, PANE)],
        "one native window, the pane's"
    );
    let image = &shots[0].1;
    assert_eq!(image.dimensions(), (280, 240), "the window's size at 1x");
    egui_kittest::image_snapshot(image, name);
}

#[test]
fn pop_out_window_dropdown_open_light() {
    window_with_open(
        "pop_out_window_dropdown_open_light",
        (MORE, Opens::Below),
        "Settings",
    );
}

#[test]
fn pop_out_window_select_open_light() {
    window_with_open(
        "pop_out_window_select_open_light",
        (CHOOSE, Opens::Over),
        "Banana",
    );
}
