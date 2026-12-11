//! A touch the browser cancels (`touchcancel`, as iOS Safari sends when it
//! takes a gesture over) lets go of what it held, as a lifted finger does:
//! the next touch starts afresh, and the cancelled one clicks nothing.

use eggshell_ui::{Builder, tw};
use egui::{Color32, Pos2, Rect, TouchPhase, Vec2, pos2, vec2};
use egui_kittest::Harness;

use crate::gallery::controls_gallery::{self, PaneContent, Section, Splitters, State};
use crate::support::{self, Rig};
use crate::touch_scroll::{finger_down, finger_move, finger_up, frame, touch_event};

/// `touchcancel`, as eframe web sends it: the touch alone, with no release.
fn finger_cancelled<A>(h: &mut Harness<'static, Rig<A>>, pos: Pos2) {
    frame(h, [touch_event(TouchPhase::Cancel, pos)]);
    h.step();
}

fn pointer_down<A>(h: &Harness<'static, Rig<A>>) -> bool {
    h.ctx.input(|input| input.pointer.primary_down())
}

/// Drags with a finger from `from` by `by`, in six moves, and leaves it down.
fn drag<A>(h: &mut Harness<'static, Rig<A>>, from: Pos2, by: Vec2) -> Pos2 {
    finger_down(h, from);
    for step in 1..=6u8 {
        finger_move(h, from + by * f32::from(step) / 6.0);
    }
    from + by
}

mod gallery {
    use super::*;

    const WINDOW: Vec2 = vec2(844.0, 390.0);

    fn harness() -> Harness<'static, Rig<State>> {
        let state = State {
            section: Section::Splitters,
            splitters: Splitters {
                content: PaneContent::Muted,
                grip: true,
                ..Splitters::default()
            },
            ..State::default()
        };
        let mut h = support::harness_scaled(
            WINDOW,
            3.0,
            controls_gallery::base_text(),
            state,
            controls_gallery::view,
            controls_gallery::prepare,
        );
        h.run_steps(4);
        h
    }

    fn splitter(h: &Harness<'static, Rig<State>>, key: &str) -> Rect {
        let suffix = format!("\"{key}\"");
        let nodes = support::nodes(h);
        let mut found = nodes.iter().filter(|(path, _)| path.ends_with(&suffix));
        let (_, rect) = found
            .next()
            .unwrap_or_else(|| panic!("no splitter {key}: {nodes:?}"));
        assert!(found.next().is_none(), "one splitter {key}");
        *rect
    }

    fn sizes(h: &Harness<'static, Rig<State>>) -> (f32, f32) {
        let panes = &h.state().app.splitters;
        (panes.side.into(), panes.top.into())
    }

    /// Where a finger takes the splitter `key`: the middle of the part of it
    /// on screen.
    fn grab(h: &Harness<'static, Rig<State>>, key: &str) -> Pos2 {
        let shown = splitter(h, key).intersect(Rect::from_min_size(Pos2::ZERO, WINDOW));
        assert!(shown.is_positive(), "{key} is on screen: {shown:?}");
        shown.center()
    }

    #[test]
    fn after_a_cancelled_drag_of_one_splitter_the_next_touch_drags_the_other() {
        let mut h = harness();
        let (side, top) = sizes(&h);

        let from = grab(&h, "side");
        let at = drag(&mut h, from, vec2(24.0, 0.0));
        assert_eq!(
            sizes(&h),
            (side + 24.0, top),
            "the side splitter took the drag"
        );
        finger_cancelled(&mut h, at);
        assert!(!pointer_down(&h), "the cancel released the pointer");
        assert_eq!(h.ctx.dragged_id(), None);
        h.run_steps(2);

        let from = grab(&h, "top");
        assert!(!splitter(&h, "side").expand(8.0).contains(from));
        let at = drag(&mut h, from, vec2(0.0, 12.0));
        finger_up(&mut h, at);
        h.run_steps(2);
        assert_eq!(sizes(&h), (side + 24.0, top + 12.0));
    }
}

mod scroll {
    use super::*;

    const VIEWPORT: Vec2 = vec2(200.0, 300.0);
    const LEAD: f32 = 60.0;

    struct App {
        clicks: u32,
    }

    fn view(b: &mut Builder<'_, '_, App>, _: &App) {
        b.scroll("list", tw().w_px(VIEWPORT.x).h_px(VIEWPORT.y))
            .children(|s| {
                s.div(tw().flex().flex_col().items_stretch(), |s| {
                    s.div(tw().h_px(LEAD).shrink_0().bg(Color32::LIGHT_GRAY), |_| {});
                    s.button("ctl", "Button")
                        .on_click(|app: &mut App| app.clicks += 1);
                    s.div(tw().h_px(2000.0).shrink_0().bg(Color32::GRAY), |_| {});
                });
            });
    }

    fn harness() -> Harness<'static, Rig<App>> {
        let mut h = support::harness_stepped(
            vec2(300.0, 400.0),
            1.0 / 120.0,
            crate::touch_scroll::base(),
            App { clicks: 0 },
            view,
        );
        h.run_steps(4);
        h
    }

    fn offset(h: &Harness<'static, Rig<App>>) -> f32 {
        let id = support::id_of(h, "/\"list\"");
        support::shell(h)
            .viewport(id)
            .map_or(f32::NAN, |viewport| viewport.offset().y)
    }

    fn button(h: &Harness<'static, Rig<App>>) -> Rect {
        support::rect_of(h, "/\"list\"/\"ctl\"")
    }

    #[test]
    fn after_a_cancelled_scroll_a_tap_clicks() {
        let mut h = harness();
        let at = drag(&mut h, pos2(100.0, 250.0), vec2(0.0, -40.0));
        assert!(offset(&h) > 0.0, "the drag scrolled: {}", offset(&h));
        finger_cancelled(&mut h, at);
        assert!(!pointer_down(&h), "the cancel released the pointer");
        h.run_steps(120);

        let tap = button(&h).center();
        assert!(
            Rect::from_min_size(Pos2::ZERO, VIEWPORT).contains(tap),
            "the button is in view: {tap:?}"
        );
        finger_down(&mut h, tap);
        finger_up(&mut h, tap);
        h.run_steps(2);
        assert_eq!(h.state().app.clicks, 1);
    }

    #[test]
    fn a_cancelled_touch_clicks_nothing() {
        let mut h = harness();
        let at = button(&h).center();
        finger_down(&mut h, at);
        assert!(pointer_down(&h), "the finger pressed");
        finger_cancelled(&mut h, at);
        h.run_steps(4);
        assert!(!pointer_down(&h), "the cancel released the pointer");
        assert_eq!(h.state().app.clicks, 0);

        finger_down(&mut h, at);
        finger_up(&mut h, at);
        h.run_steps(2);
        assert_eq!(h.state().app.clicks, 1, "a tap there clicks the button");
    }
}
