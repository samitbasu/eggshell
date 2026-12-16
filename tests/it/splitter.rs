//! Splitters through kittest's real pointer and key events: the drag, the
//! keys, the reset, the accessibility tree and how layout squeezes a pane.

use eggshell_ui::prelude::*;
use eggshell_ui::theme::ShadcnStyle;
use std::time::Duration;

use eggshell_ui::owned::splitter::PaneSize;
use eggshell_ui::refine::{Refinement, Refinements};
use eggshell_ui::testing::{Driver, Target};
use eggshell_ui::theme::{Shadcn, Tokens};
use eggshell_ui::{Builder, TextStyle, tw};
use egui::epaint::Shape;
use egui::{Color32, CursorIcon, Key, Modifiers, Pos2, Role, Theme, Vec2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::support::{self, focused_path, press_and_release};

#[allow(dead_code, reason = "the example's main is not run here")]
#[path = "../../examples/split_panes.rs"]
mod split_panes;

const WINDOW: Vec2 = vec2(900.0, 600.0);
const EDITOR: Color32 = Color32::from_rgb(10, 20, 30);

struct App {
    sidebar: PaneSize,
    inspector: PaneSize,
    terminal: PaneSize,
    resizes: u32,
}

impl Default for App {
    fn default() -> Self {
        Self {
            sidebar: PaneSize::new(240.0),
            inspector: PaneSize::new(200.0),
            terminal: PaneSize::new(150.0),
            resizes: 0,
        }
    }
}

/// ```html
/// <div class="flex size-full">
///   <div style="width: 240px"/> <splitter/>
///   <div class="flex flex-col flex-1"> <div class="flex-1"/> <splitter/> <div style="height: 150px"/> </div>
///   <splitter/> <div style="width: 200px"/>
/// </div>
/// ```
fn view(b: &mut Builder<'_, '_, App>, app: &App) {
    b.div_with_key("frame", tw().flex().size_full(), |b| {
        b.div_with_key("sidebar", tw().w_px(app.sidebar.into()), |_| {});
        b.splitter("left")
            .before(app.sidebar)
            .range(160.0..=480.0)
            .reset_to(240.0)
            .named("Sidebar")
            .on_resize(|app: &mut App, size| {
                app.sidebar = size;
                app.resizes += 1;
            });
        b.div_with_key(
            "editor",
            tw().flex()
                .flex_col()
                .flex_1()
                .bg(EDITOR)
                .animate_layout(Duration::from_millis(200)),
            |b| {
                b.div_with_key("code", tw().flex_1(), |_| {});
                b.splitter("bottom")
                    .after(app.terminal)
                    .range(..=400.0)
                    .named("Terminal")
                    .on_resize(|app: &mut App, size| app.terminal = size);
                b.div_with_key("terminal", tw().h_px(app.terminal.into()), |_| {});
            },
        );
        b.splitter("right")
            .after(app.inspector)
            .range(120.0..)
            .named("Inspector")
            .on_resize(|app: &mut App, size| app.inspector = size);
        b.div_with_key("inspector", tw().w_px(app.inspector.into()), |_| {});
    });
}

fn harness() -> Driver<App> {
    harness_with(Refinements::NONE)
}

/// The harness in a look that draws `refinements`.
fn harness_with(refinements: Refinements) -> Driver<App> {
    let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
    let preset = |theme| {
        std::sync::Arc::new(
            Shadcn::for_theme(theme, ShadcnStyle::Vega)
                .refinements(refinements.clone())
                .build(),
        )
    };
    let look = eggshell_ui::contract::Themed {
        light: preset(Theme::Light),
        dark: preset(Theme::Dark),
    };
    let mut d = support::driver(
        WINDOW,
        TextStyle::new(tokens.text_role(), tokens.foreground),
        App::default(),
        view,
    )
    .look(&eggshell_ui::SharedLook::new(look))
    .build();
    d.ctx().set_theme(Theme::Light);
    d.frames(4);
    d
}

fn refined() -> Driver<App> {
    harness_with(Refinements::NONE.with(Refinement::SplitterBand))
}

const LEFT: &str = "/\"frame\"/\"left\"";
const RIGHT: &str = "/\"frame\"/\"right\"";
const BOTTOM: &str = "/\"frame\"/\"editor\"/\"bottom\"";
const SIDEBAR: &str = "/\"frame\"/\"sidebar\"";
const INSPECTOR: &str = "/\"frame\"/\"inspector\"";
const TERMINAL: &str = "/\"frame\"/\"editor\"/\"terminal\"";
const EDITOR_PATH: &str = "/\"frame\"/\"editor\"";

fn sidebar(d: &Driver<App>) -> f32 {
    d.app().sidebar.into()
}

fn inspector(d: &Driver<App>) -> f32 {
    d.app().inspector.into()
}

fn terminal(d: &Driver<App>) -> f32 {
    d.app().terminal.into()
}

fn centre(d: &Driver<App>, path: &str) -> Pos2 {
    d.rect(Target::suffix(path)).center()
}

/// Presses at `from` and moves the pointer through `to`, one frame a point,
/// without releasing.
fn press_and_move(d: &mut Driver<App>, from: Pos2, to: &[Pos2]) {
    d.hover(from);
    d.harness().drag_at(from);
    d.frames(1);
    for &at in to {
        d.harness().hover_at(at);
        d.frames(1);
    }
}

fn release(d: &mut Driver<App>, at: Pos2) {
    d.harness().drop_at(at);
    d.frames(3);
}

fn tab_to(d: &mut Driver<App>, path: &str) {
    for _ in 0..12 {
        if focused_path(d).as_deref() == Some(path) {
            return;
        }
        d.press(Key::Tab).frames(1);
    }
    panic!("Tab never reached {path}: {:?}", focused_path(d));
}

fn press(d: &mut Driver<App>, modifiers: Modifiers, key: Key) {
    d.harness().key_press_modifiers(modifiers, key);
    d.frames(3);
}

/// The fill of the 1 pt line down the middle of the splitter at `path`.
fn line_fill(d: &Driver<App>, path: &str) -> Option<Color32> {
    let area = d.rect(Target::suffix(path));
    support::shapes(d)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Rect(line)
                if area.contains_rect(line.rect)
                    && line.rect.width() == 1.0
                    && line.rect.height() == area.height() =>
            {
                Some(line.fill)
            }
            _ => None,
        })
}

fn tokens() -> Tokens {
    Shadcn::for_theme(Theme::Light, ShadcnStyle::Vega)
        .build()
        .tokens
        .clone()
}

mod pointer {
    use super::*;

    #[test]
    fn dragging_a_splitter_sizes_the_pane_before_it() {
        let mut d = harness();
        assert_eq!(
            d.rect(Target::suffix(SIDEBAR)).width(),
            240.0,
            "precondition"
        );
        let from = centre(&d, LEFT);
        d.drag(from, from + vec2(40.0, 0.0));
        assert_eq!(sidebar(&d), 280.0);
        assert_eq!(d.rect(Target::suffix(SIDEBAR)).width(), 280.0);
        assert_eq!(
            d.rect(Target::suffix(LEFT)).center().x,
            from.x + 40.0,
            "the handle follows"
        );
    }

    #[test]
    fn a_splitter_after_its_pane_grows_it_towards_the_start() {
        let mut d = harness();
        let from = centre(&d, RIGHT);
        d.drag(from, from - vec2(50.0, 0.0));
        assert_eq!(inspector(&d), 250.0);
        assert_eq!(d.rect(Target::suffix(INSPECTOR)).width(), 250.0);
    }

    #[test]
    fn a_splitter_in_a_column_moves_vertically() {
        let mut d = harness();
        let from = centre(&d, BOTTOM);
        d.drag(from, from - vec2(0.0, 30.0));
        assert_eq!(terminal(&d), 180.0);
        assert_eq!(d.rect(Target::suffix(TERMINAL)).height(), 180.0);
    }

    #[test]
    fn a_drag_past_the_range_clamps_and_coming_back_does_not_drift() {
        let mut d = harness();
        let from = centre(&d, LEFT);
        let far = from + vec2(600.0, 200.0);
        press_and_move(&mut d, from, &[far]);
        assert!(
            !d.rect(Target::suffix(LEFT)).contains(far),
            "precondition: the pointer left the handle"
        );
        assert_eq!(sidebar(&d), 480.0, "held at the max");
        let back = from + vec2(-500.0, 0.0);
        d.harness().hover_at(back);
        d.frames(1);
        assert_eq!(sidebar(&d), 160.0, "held at the min");
        let near = from + vec2(20.0, 0.0);
        d.harness().hover_at(near);
        d.frames(1);
        release(&mut d, near);
        assert_eq!(sidebar(&d), 260.0, "measured from the press");
    }

    /// shadcn's handle does not change while dragged.
    #[test]
    fn a_dragged_splitter_keeps_its_line() {
        let mut d = harness();
        let k = tokens();
        let from = centre(&d, LEFT);
        press_and_move(&mut d, from, &[from + vec2(40.0, 0.0)]);
        d.frames(12);
        assert_eq!(line_fill(&d, LEFT), Some(k.border));
    }

    #[test]
    fn a_dragged_splitter_with_the_band_stays_hot_off_its_handle_and_cools_on_release() {
        let mut d = refined();
        let k = tokens();
        assert_eq!(line_fill(&d, LEFT), Some(k.border), "precondition: at rest");
        let from = centre(&d, LEFT);
        let far = from + vec2(600.0, 200.0);
        press_and_move(&mut d, from, &[far]);
        d.frames(12);
        assert_eq!(line_fill(&d, LEFT), Some(k.primary), "hot while dragged");
        let band = d.rect(Target::suffix(&format!("{LEFT}/\"band\"")));
        assert!(
            support::shapes(&d).into_iter().any(|shape| matches!(
                shape,
                Shape::Rect(fill) if fill.rect == band && fill.fill == k.primary.gamma_multiply(0.15)
            )),
            "the band fills the hit area"
        );
        release(&mut d, far);
        d.frames(12);
        assert_eq!(line_fill(&d, LEFT), Some(k.border), "at rest again");
    }

    #[test]
    fn a_double_click_resets_the_pane() {
        let mut d = harness();
        let from = centre(&d, LEFT);
        d.drag(from, from + vec2(100.0, 0.0));
        assert_eq!(sidebar(&d), 340.0, "precondition");
        let at = centre(&d, LEFT);
        d.hover(at);
        for _ in 0..2 {
            press_and_release(&mut d, at);
        }
        d.frames(2);
        assert_eq!(sidebar(&d), 240.0);
    }

    #[test]
    fn a_click_without_a_move_reports_nothing() {
        let mut d = harness();
        let at = centre(&d, LEFT);
        d.hover(at);
        press_and_release(&mut d, at);
        d.frames(2);
        assert_eq!(d.app().resizes, 0);
    }

    #[test]
    fn the_pointer_shows_a_resize_cursor_over_the_handle() {
        let mut d = harness();
        let left = centre(&d, LEFT);
        d.hover(left);
        assert_eq!(
            d.harness().output().platform_output.cursor_icon,
            CursorIcon::ResizeColumn
        );
        let bottom = centre(&d, BOTTOM);
        d.hover(bottom);
        assert_eq!(
            d.harness().output().platform_output.cursor_icon,
            CursorIcon::ResizeRow
        );
    }

    /// The editor slides when its place changes, but a drag moves it smoothly
    /// already, so it follows the handle frame by frame.
    #[test]
    fn a_drag_starts_no_slide_on_a_neighbour_that_animates_its_layout() {
        let mut d = harness();
        let from = centre(&d, LEFT);
        let steps: Vec<Pos2> = (1..=4).map(|i| from + vec2(20.0 * i as f32, 0.0)).collect();
        press_and_move(&mut d, from, &steps);
        d.frames(1);
        let laid = d.rect(Target::suffix(EDITOR_PATH));
        assert_ne!(laid.min.x, 241.0 + 6.0, "precondition: the editor moved");
        assert_eq!(painted_left(&d, EDITOR), laid.min.x);
        release(&mut d, *steps.last().expect("steps"));
    }

    fn painted_left(d: &Driver<App>, fill: Color32) -> f32 {
        support::shapes(d)
            .into_iter()
            .find_map(|shape| match shape {
                Shape::Rect(rect) if rect.fill == fill => Some(rect.rect.min.x),
                _ => None,
            })
            .unwrap_or_else(|| panic!("nothing is painted in {fill:?}"))
    }
}

mod keys {
    use super::*;

    #[test]
    fn tab_reaches_each_splitter() {
        let mut d = harness();
        for path in [LEFT, BOTTOM, RIGHT] {
            tab_to(&mut d, path);
        }
    }

    /// The focus ring a splitter paints around `rect`, outside it.
    fn ring_around(d: &Driver<App>, rect: egui::Rect) -> Option<(usize, egui::epaint::RectShape)> {
        d.harness()
            .output()
            .shapes
            .iter()
            .enumerate()
            .find_map(|(at, clipped)| match &clipped.shape {
                Shape::Rect(ring)
                    if support::same(ring.rect, rect)
                        && ring.stroke.width > 0.0
                        && ring.stroke_kind == egui::StrokeKind::Outside =>
                {
                    Some((at, ring.clone()))
                }
                _ => None,
            })
    }

    fn line_rect(d: &Driver<App>) -> egui::Rect {
        d.rect(Target::suffix(&format!("{LEFT}/\"band\"/\"line\"")))
    }

    /// shadcn's handle: `focus-visible:ring-1 focus-visible:ring-ring` on
    /// the 1 pt line, and nothing on the hit area around it.
    #[test]
    fn a_focused_splitter_rings_its_line() {
        let mut d = harness();
        let (area, line) = (d.rect(Target::suffix(LEFT)), line_rect(&d));
        assert!(
            ring_around(&d, line).is_none(),
            "precondition: no ring at rest"
        );
        tab_to(&mut d, LEFT);
        d.frames(12);
        let (_, ring) = ring_around(&d, line).expect("a ring outside the line");
        assert_eq!((ring.stroke.width, ring.stroke.color), (1.0, tokens().ring));
        assert!(ring_around(&d, area).is_none(), "none around the hit area");
        assert_eq!(
            line_fill(&d, LEFT),
            Some(tokens().border),
            "the line keeps its fill"
        );
    }

    #[test]
    fn a_focused_splitter_with_the_band_lights_its_band_and_line() {
        let mut d = refined();
        let rect = d.rect(Target::suffix(LEFT));
        let k = tokens();
        assert_eq!(line_fill(&d, LEFT), Some(k.border), "precondition: at rest");
        tab_to(&mut d, LEFT);
        d.frames(12);
        assert_eq!(line_fill(&d, LEFT), Some(k.primary));
        let hot = k.primary.gamma_multiply(0.15);
        assert!(
            support::shapes(&d).into_iter().any(|shape| matches!(
                shape,
                Shape::Rect(band) if band.rect == rect && band.fill == hot
            )),
            "the band fills the hit area"
        );
    }

    #[test]
    fn the_next_panes_fill_does_not_cover_the_ring() {
        let mut d = harness();
        let line = line_rect(&d);
        let editor = d.rect(Target::suffix(EDITOR_PATH));
        tab_to(&mut d, LEFT);
        d.frames(12);
        let (ring_at, _) = ring_around(&d, line).expect("a ring outside the line");
        let fill_at = d
            .harness().output()
            .shapes
            .iter()
            .position(|clipped| {
                matches!(&clipped.shape, Shape::Rect(pane) if pane.fill == EDITOR && support::same(pane.rect, editor))
            })
            .expect("precondition: the editor pane is filled");
        assert!(fill_at < ring_at, "the ring is painted after the next pane");
    }

    #[test]
    fn a_callers_focus_ring_rings_the_hit_area() {
        const OWN: Color32 = Color32::from_rgb(220, 30, 60);
        fn view(b: &mut Builder<'_, '_, App>, app: &App) {
            b.div_with_key("frame", tw().flex().size_full(), |b| {
                b.div_with_key("sidebar", tw().w_px(app.sidebar.into()), |_| {});
                b.splitter("left")
                    .before(app.sidebar)
                    .named("Sidebar")
                    .classes(tw().focus(|p| p.ring(2.0).ring_color(OWN)))
                    .on_resize(|app: &mut App, size| app.sidebar = size);
                b.div_with_key("editor", tw().flex_1().bg(EDITOR), |_| {});
            });
        }
        let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::default(),
            view,
        )
        .build();
        d.ctx().set_theme(Theme::Light);
        d.frames(4);
        let rect = d.rect(Target::suffix(LEFT));
        tab_to(&mut d, LEFT);
        d.frames(12);
        let (_, ring) = ring_around(&d, rect).expect("a ring outside the hit area");
        assert_eq!((ring.stroke.width, ring.stroke.color), (2.0, OWN));
    }

    #[test]
    fn arrows_step_ten_points_and_shift_fifty() {
        let mut d = harness();
        tab_to(&mut d, LEFT);
        press(&mut d, Modifiers::NONE, Key::ArrowRight);
        assert_eq!(sidebar(&d), 250.0);
        press(&mut d, Modifiers::SHIFT, Key::ArrowRight);
        assert_eq!(sidebar(&d), 300.0);
        press(&mut d, Modifiers::NONE, Key::ArrowLeft);
        assert_eq!(sidebar(&d), 290.0);
        press(&mut d, Modifiers::NONE, Key::ArrowDown);
        assert_eq!(sidebar(&d), 290.0, "the other axis's arrows do nothing");
        assert_eq!(
            focused_path(&d).as_deref(),
            Some(LEFT),
            "and do not move focus"
        );
    }

    #[test]
    fn an_arrow_towards_a_pane_after_the_splitter_shrinks_it() {
        let mut d = harness();
        tab_to(&mut d, RIGHT);
        press(&mut d, Modifiers::NONE, Key::ArrowRight);
        assert_eq!(inspector(&d), 190.0);
        tab_to(&mut d, BOTTOM);
        press(&mut d, Modifiers::NONE, Key::ArrowUp);
        assert_eq!(terminal(&d), 160.0);
    }

    #[test]
    fn home_and_end_go_to_the_ends_of_the_range() {
        let mut d = harness();
        tab_to(&mut d, LEFT);
        press(&mut d, Modifiers::NONE, Key::End);
        assert_eq!(sidebar(&d), 480.0);
        press(&mut d, Modifiers::NONE, Key::Home);
        assert_eq!(sidebar(&d), 160.0);
    }

    #[test]
    fn end_does_nothing_without_a_max_and_home_goes_to_zero_without_a_min() {
        let mut d = harness();
        tab_to(&mut d, RIGHT);
        press(&mut d, Modifiers::NONE, Key::End);
        assert_eq!(inspector(&d), 200.0);
        tab_to(&mut d, BOTTOM);
        press(&mut d, Modifiers::NONE, Key::Home);
        assert_eq!(terminal(&d), 0.0);
    }
}

mod squeeze {
    use super::*;

    #[test]
    fn a_narrow_window_squeezes_the_pane_and_keeps_its_size() {
        let mut d = harness();
        d.harness_mut().set_size(vec2(400.0, 600.0));
        d.frames(3);
        let squeezed = d.rect(Target::suffix(SIDEBAR)).width();
        assert!(squeezed < 240.0, "precondition: squeezed to {squeezed}");
        assert_eq!(sidebar(&d), 240.0, "the stored size stays");
        d.harness_mut().set_size(WINDOW);
        d.frames(3);
        assert_eq!(
            d.rect(Target::suffix(SIDEBAR)).width(),
            240.0,
            "and comes back"
        );
    }

    /// The editor is squeezed to nothing between the two squeezed panes,
    /// so the splitters' hit areas overlap and the later one, the
    /// inspector's, is on top, as shadcn's absolutely placed `after:`s are.
    #[test]
    fn a_drag_on_a_squeezed_pane_starts_from_its_laid_out_size() {
        let mut d = harness();
        d.harness_mut().set_size(vec2(340.0, 600.0));
        d.frames(3);
        let squeezed = d.rect(Target::suffix(INSPECTOR)).width();
        assert!(
            (130.0..200.0).contains(&squeezed),
            "precondition: squeezed to {squeezed}, clear of the min"
        );
        let from = centre(&d, RIGHT);
        d.drag(from, from + vec2(10.0, 0.0));
        assert_eq!(inspector(&d), squeezed - 10.0);
    }
}

mod access {
    use super::*;

    #[test]
    fn each_splitter_is_a_named_splitter_with_its_size_and_range() {
        let d = harness();
        let node = d.harness().get_by_label("Sidebar");
        let node = node.accesskit_node();
        assert_eq!(node.role(), Role::Splitter);
        assert_eq!(node.numeric_value(), Some(240.0));
        assert_eq!(node.min_numeric_value(), Some(160.0));
        assert_eq!(node.max_numeric_value(), Some(480.0));
        assert_eq!(d.harness().query_all_by_role(Role::Splitter).count(), 3);
    }
}

mod misuse {
    use eggshell_ui::Problem;

    use super::*;

    fn outside_flex(b: &mut Builder<'_, '_, App>, app: &App) {
        b.div(tw().size_full(), |b| {
            b.splitter("loose")
                .before(app.sidebar)
                .named("Sidebar")
                .on_resize(|app: &mut App, size| app.sidebar = size);
        });
    }

    #[test]
    fn a_splitter_outside_a_flex_container_is_still_drawn() {
        let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::default(),
            outside_flex,
        )
        .build();
        d.frames(2);
        assert_eq!(d.harness().query_all_by_role(Role::Splitter).count(), 1);
        let report = d.expect_reported(Problem::MisplacedSplitter);
        assert!(report.message.contains("\"loose\""), "{}", report.message);
    }

    fn backwards(b: &mut Builder<'_, '_, App>, app: &App) {
        b.div(tw().flex().size_full(), |b| {
            b.splitter("backwards")
                .before(app.sidebar)
                .named("Sidebar")
                .range(300.0..=100.0)
                .on_resize(|app: &mut App, size| app.sidebar = size);
        });
    }

    #[test]
    fn a_range_that_ends_before_it_starts_ends_at_its_start() {
        let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::default(),
            backwards,
        )
        .build();
        d.frames(2);
        let node = d.harness().get_by_role(Role::Splitter);
        let node = node.accesskit_node();
        assert_eq!(
            (node.min_numeric_value(), node.max_numeric_value()),
            (Some(300.0), Some(300.0))
        );
        let report = d.expect_reported(Problem::BadRange);
        assert!(
            report.message.contains("ends before it starts"),
            "{}",
            report.message
        );
    }

    #[test]
    fn splitters_in_flex_containers_with_ranges_report_nothing() {
        let mut d = harness();
        d.frames(2);
    }
}

mod example {
    use super::*;

    #[test]
    fn the_example_resizes_all_three_panes_and_says_their_sizes() {
        let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            split_panes::Panes::default(),
            split_panes::view,
        )
        .build();
        d.frames(4);
        let moves = [
            ("/Frame/Left", vec2(30.0, 0.0)),
            ("/Frame/Editor/Bottom", vec2(0.0, -40.0)),
            ("/Frame/Right", vec2(-20.0, 0.0)),
        ];
        for (path, by) in moves {
            let from = d.rect(Target::suffix(path)).center();
            d.drag(from, from + by);
        }
        let panes = &d.app();
        let sizes = [panes.sidebar, panes.terminal, panes.inspector].map(f32::from);
        assert_eq!(sizes, [250.0, 200.0, 260.0]);
        for said in ["250 pt", "200 pt", "260 pt"] {
            d.harness().get_by_label(said);
        }
    }
}

mod grip {
    use super::*;

    fn view(b: &mut Builder<'_, '_, App>, app: &App) {
        b.div_with_key("frame", tw().flex().size_full(), |b| {
            b.div_with_key("sidebar", tw().w_px(app.sidebar.into()), |_| {});
            b.splitter("left")
                .before(app.sidebar)
                .with_handle()
                .named("Sidebar")
                .on_resize(|app: &mut App, size| app.sidebar = size);
            b.div_with_key("editor", tw().flex().flex_col().flex_1(), |b| {
                b.div_with_key("code", tw().flex_1(), |_| {});
                b.splitter("bottom")
                    .after(app.terminal)
                    .with_handle()
                    .named("Terminal")
                    .on_resize(|app: &mut App, size| app.terminal = size);
                b.div_with_key("terminal", tw().h_px(app.terminal.into()), |_| {});
            });
        });
    }

    const LEFT_LINE: &str = "/\"frame\"/\"left\"/\"band\"/\"line\"";
    const BOTTOM_LINE: &str = "/\"frame\"/\"editor\"/\"bottom\"/\"band\"/\"line\"";

    fn driver() -> Driver<App> {
        driver_in(Theme::Light)
    }

    fn driver_in(theme: Theme) -> Driver<App> {
        let tokens = Tokens::for_theme(theme, ShadcnStyle::Vega);
        let mut d = support::driver(
            WINDOW,
            TextStyle::new(tokens.text_role(), tokens.foreground),
            App::default(),
            view,
        )
        .build();
        d.ctx().set_theme(theme);
        d.frames(4);
        d
    }

    /// In dark, where shadcn's `bg-border` is translucent, the grip is
    /// `border` composited over `background`, opaque, and painted over its
    /// line: the line does not show under it.
    #[test]
    fn in_dark_the_grip_is_opaque_and_hides_its_line() {
        let tokens = Tokens::for_theme(Theme::Dark, ShadcnStyle::Vega);
        assert!(
            tokens.border.a() < 255,
            "precondition: a translucent border"
        );
        let [r, g, b, a] = tokens.border.to_srgba_unmultiplied();
        let over = |c: u8, under: u8| {
            let a = f32::from(a) / 255.0;
            (f32::from(c) * a + f32::from(under) * (1.0 - a)).round() as u8
        };
        let [br, bg, bb, _] = tokens.background.to_srgba_unmultiplied();
        let composited = Color32::from_rgb(over(r, br), over(g, bg), over(b, bb));
        let d = driver_in(Theme::Dark);
        let shapes = support::shapes(&d);
        for (path, across) in [(LEFT_LINE, 0), (BOTTOM_LINE, 1)] {
            let painted = |node: egui::Rect| {
                shapes
                    .iter()
                    .position(|shape| matches!(shape, Shape::Rect(drawn) if support::same(drawn.rect, node)))
                    .unwrap_or_else(|| panic!("{path}: nothing painted at {node:?}"))
            };
            let line = d.rect(Target::suffix(path));
            let grip = d.rect(Target::suffix(&format!("{path}/\"grip\"")));
            let (under, over_it) = (painted(line), painted(grip));
            let Shape::Rect(drawn) = shapes[over_it] else {
                unreachable!()
            };
            assert_eq!(drawn.fill, composited, "{path}: border over background");
            assert_eq!(drawn.fill.a(), 255, "{path}: opaque");
            assert!(under < over_it, "{path}: the grip is painted over the line");
            assert!(
                grip.min[across] < line.min[across] && line.max[across] < grip.max[across],
                "{path}: the grip covers the line across"
            );
        }
    }

    /// shadcn's `withHandle`: `h-6 w-1 rounded-lg bg-border` centred on the
    /// line, turned on a splitter between stacked panes. At 1x the 4 pt
    /// grip is drawn a pixel wider, so that it and the 1 pt line share a
    /// centre.
    #[test]
    fn a_splitter_with_a_handle_draws_shadcns_grip_on_its_line() {
        let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
        let d = driver();
        for (line, size) in [(LEFT_LINE, vec2(5.0, 24.0)), (BOTTOM_LINE, vec2(24.0, 5.0))] {
            let grip = d.rect(Target::suffix(&format!("{line}/\"grip\"")));
            let line = d.rect(Target::suffix(line));
            assert_eq!(grip.size(), size, "{line:?}");
            assert_eq!(grip.center(), line.center(), "centred on the line");
            assert!(
                support::shapes(&d).into_iter().any(|shape| matches!(
                    shape,
                    Shape::Rect(drawn) if support::same(drawn.rect, grip) && drawn.fill == tokens.border
                )),
                "bg-border"
            );
        }
    }

    /// The painted line and grip, snapped to the display's pixels, share
    /// one centre across the line at 1x, 1.5x and 2x, between side-by-side
    /// panes and between stacked ones: the grip is the line with whole
    /// pixels on each side. At 1.5x the 1 pt line is 2 px or 1 px across,
    /// by where it falls; here the side-by-side one is 2 and the stacked one
    /// 1, on a half pixel.
    #[test]
    fn the_grip_and_its_line_share_one_centre_in_physical_pixels() {
        let tokens = Tokens::for_theme(Theme::Light, ShadcnStyle::Vega);
        for (pixels_per_point, lines_px, side_px) in [
            (1.0, [1.0, 1.0], 2.0),
            (1.5, [2.0, 1.0], 2.0),
            (2.0, [2.0, 2.0], 3.0),
        ] {
            let mut harness = support::harness_at(
                WINDOW,
                pixels_per_point,
                TextStyle::new(tokens.text_role(), tokens.foreground),
                App::default(),
                view,
            );
            harness.ctx.set_theme(Theme::Light);
            harness.run_steps(4);
            for ((path, across), line_px) in
                [(LEFT_LINE, 0), (BOTTOM_LINE, 1)].into_iter().zip(lines_px)
            {
                let at = format!("{path} at {pixels_per_point}x");
                let painted = |node: &str| {
                    let near = support::rect_of(&harness, node);
                    let found: Vec<egui::Rect> = support::shapes(&harness)
                        .into_iter()
                        .filter_map(|shape| match shape {
                            Shape::Rect(drawn)
                                if drawn.fill == tokens.border
                                    && (drawn.rect.center() - near.center()).length() < 1.0
                                    && (drawn.rect.size() - near.size()).length() < 2.0 =>
                            {
                                Some(drawn.rect)
                            }
                            _ => None,
                        })
                        .collect();
                    assert_eq!(
                        found.len(),
                        1,
                        "{node} painted once near {near:?}: {found:?}"
                    );
                    found[0]
                };
                let (line, grip) = (painted(path), painted(&format!("{path}/\"grip\"")));
                let px = |points: f32| points * pixels_per_point;
                let edges = |rect: egui::Rect| (px(rect.min[across]), px(rect.max[across]));
                let whole = |value: f32| (value - value.round()).abs() < 1e-3;
                let ((line_min, line_max), (grip_min, grip_max)) = (edges(line), edges(grip));
                for edge in [line_min, line_max, grip_min, grip_max] {
                    assert!(
                        whole(edge),
                        "{at}: {edge} is on a pixel edge: {line:?} {grip:?}"
                    );
                }
                assert!(
                    whole(line_max - line_min - line_px),
                    "{at}: the line is {line_px} px: {line:?}"
                );
                assert!(
                    whole(line_min - grip_min - side_px),
                    "{at}: {grip:?} on {line:?}"
                );
                assert!(
                    whole(grip_max - line_max - side_px),
                    "{at}: {grip:?} on {line:?}"
                );
            }
        }
    }

    /// The hit area takes only the line's room: the panes meet the line,
    /// and a splitter's line runs up to the line of the one it sits beside,
    /// as in shadcn's nested groups.
    #[test]
    fn the_panes_and_the_lines_meet_the_line() {
        let d = driver();
        let (left, bottom) = (
            d.rect(Target::suffix(LEFT_LINE)),
            d.rect(Target::suffix(BOTTOM_LINE)),
        );
        let sidebar = d.rect(Target::suffix(SIDEBAR));
        let editor = d.rect(Target::suffix(EDITOR_PATH));
        assert_eq!(left.width(), 1.0, "precondition: the 1 pt line");
        assert_eq!(sidebar.right(), left.left(), "the sidebar meets the line");
        assert_eq!(editor.left(), left.right(), "the editor meets the line");
        assert_eq!(bottom.left(), left.right(), "the lines meet");
        let code = d.rect(Target::suffix("/\"frame\"/\"editor\"/\"code\""));
        assert_eq!(code.bottom(), bottom.top());
    }

    /// The hit area reaches 3 points over the panes on each side, above
    /// them: a press there drags the splitter.
    #[test]
    fn the_hit_area_reaches_over_the_panes_on_both_sides() {
        let mut d = driver();
        let line = d.rect(Target::suffix(LEFT_LINE));
        for dx in [-3.0, 3.0] {
            let at = line.center() + vec2(dx, 0.0);
            d.hover(at);
            assert_eq!(
                d.harness().output().platform_output.cursor_icon,
                CursorIcon::ResizeColumn,
                "{dx} pt from the line"
            );
        }
        let before = sidebar(&d);
        let from = line.center() + vec2(3.0, 0.0);
        press_and_move(&mut d, from, &[from + vec2(20.0, 0.0)]);
        release(&mut d, from + vec2(20.0, 0.0));
        assert_eq!(sidebar(&d), before + 20.0, "dragged from over the editor");
    }
}
