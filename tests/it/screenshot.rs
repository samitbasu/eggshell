use eggshell_ui::testing::screenshot::{self, Pixels, Scale, ScreenshotError};
use eggshell_ui::window::{PopOutWindow, Popped};
use eggshell_ui::{LayoutState, tw};
use egui::{Color32, Id, Rect, Theme, vec2};
use egui_kittest::Harness;
use image::RgbaImage;

const SIZE: egui::Vec2 = vec2(120.0, 80.0);
const FILL: Color32 = Color32::from_rgb(200, 30, 60);

struct Scene {
    layout: LayoutState,
    swatch: Option<Rect>,
}

fn harness(scale: Scale, theme: Theme) -> Harness<'static, Scene> {
    screenshot::builder(scale, theme, Pixels::Native)
        .expect("a renderer for screenshots")
        .with_size(SIZE)
        .build_ui_state(
            |ui, scene: &mut Scene| {
                let page = ui.max_rect();
                ui.painter().rect_filled(page, 0.0, ui.visuals().panel_fill);
                let placed = scene
                    .layout
                    .build(ui.ctx(), |b| {
                        b.div_with_key("swatch", tw().w_px(40.0).h_px(30.0).bg(FILL), |_| {});
                    })
                    .layout(page);
                scene.swatch = Some(placed.at("swatch").rect());
                placed.draw(&mut (), ui);
            },
            Scene {
                layout: LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn())),
                swatch: None,
            },
        )
}

fn shot(scale: Scale, theme: Theme) -> (RgbaImage, Rect) {
    let mut harness = harness(scale, theme);
    harness.run();
    let swatch = harness.state().swatch.expect("the swatch was laid out");
    (screenshot::render(&mut harness).expect("renders"), swatch)
}

fn pixel(image: &RgbaImage, at: egui::Pos2, scale: Scale) -> [u8; 4] {
    let at = at * scale.pixels_per_point();
    image.get_pixel(at.x as u32, at.y as u32).0
}

#[test]
fn screenshot_sizes_follow_the_scale() {
    for scale in Scale::ALL {
        let (image, _) = shot(scale, Theme::Light);
        let factor = scale.pixels_per_point();
        assert_eq!(
            image.dimensions(),
            ((SIZE.x * factor) as u32, (SIZE.y * factor) as u32),
            "{scale:?}"
        );
    }
}

#[test]
fn screenshot_draws_the_swatch_at_both_scales() {
    for scale in Scale::ALL {
        let (image, swatch) = shot(scale, Theme::Light);
        assert!(
            Rect::from_min_size(egui::Pos2::ZERO, SIZE).contains_rect(swatch),
            "the swatch is on screen: {swatch:?}"
        );
        assert_eq!(
            pixel(&image, swatch.center(), scale),
            FILL.to_array(),
            "{scale:?}"
        );
    }
}

#[test]
fn screenshot_exact_pixels_are_lavapipes_or_an_error() {
    let exact = screenshot::builder::<()>(Scale::X1, Theme::Light, Pixels::Exact);
    if cfg!(target_os = "windows") {
        assert!(matches!(exact, Err(ScreenshotError::NoRenderer { .. })));
    } else {
        assert!(exact.is_ok(), "lavapipe is installed");
    }
}

#[test]
fn screenshot_light_and_dark_differ() {
    let (light, swatch) = shot(Scale::X1, Theme::Light);
    let (dark, _) = shot(Scale::X1, Theme::Dark);
    assert_eq!(light.dimensions(), dark.dimensions());
    assert_eq!(
        pixel(&light, swatch.center(), Scale::X1),
        pixel(&dark, swatch.center(), Scale::X1)
    );
    assert_ne!(light, dark);
}

#[test]
fn screenshot_writes_both_themes_at_both_scales() {
    let dir = std::env::temp_dir().join(format!("eggshell-screenshot-{}", std::process::id()));
    let written = screenshot::write_shots(&dir, "swatch", Pixels::Native, |builder, _| {
        builder.with_size(SIZE).build_ui(|ui| {
            ui.label("shot");
        })
    })
    .expect("writes");
    let names: Vec<_> = written
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "swatch-light@1x.png",
            "swatch-light@2x.png",
            "swatch-dark@1x.png",
            "swatch-dark@2x.png"
        ]
    );
    let doubled = image::open(&written[1]).expect("a PNG").to_rgba8();
    assert_eq!(doubled.dimensions(), (240, 160));
    std::fs::remove_dir_all(&dir).expect("cleans up");
}

const WINDOW: egui::Vec2 = vec2(60.0, 40.0);

struct PopOut {
    layout: LayoutState,
    pane: Option<Id>,
}

/// How a harness shows its pop-outs, from its first frame on.
#[derive(Clone, Copy)]
enum Windows {
    /// As native windows.
    Native,
    /// Embedded in the page, kittest's default.
    Embedded,
}

/// A page whose only content is popped out into a window of `WINDOW`,
/// filled with `FILL`. The presentation is set from the first frame, which
/// kittest runs as it builds the harness: a window first drawn embedded is
/// an `egui::Window`, whose title bar can widen its content, and a native
/// window then opens at the size the window was last shown at.
fn popped_out(scale: Scale, windows: Windows) -> Harness<'static, PopOut> {
    screenshot::builder(scale, Theme::Light, Pixels::Native)
        .expect("a renderer for screenshots")
        .with_size(vec2(300.0, 240.0))
        .build_ui_state(
            move |ui, scene: &mut PopOut| {
                ui.ctx()
                    .set_embed_viewports(matches!(windows, Windows::Embedded));
                let page = ui.max_rect();
                let pane = &mut scene.pane;
                scene
                    .layout
                    .build(ui.ctx(), |b| {
                        *pane = Some(b.id_of("pane"));
                        b.pop_out("pane")
                            .classes(tw().bg(FILL))
                            .popped(Popped::Out)
                            .window(PopOutWindow::new("Pane"))
                            .children(|s| s.div(tw().w_px(WINDOW.x).h_px(WINDOW.y), |_| {}));
                    })
                    .layout(page)
                    .draw(&mut (), ui);
            },
            PopOut {
                layout: LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn())),
                pane: None,
            },
        )
}

#[test]
fn screenshot_of_a_pop_out_is_its_native_window_at_both_scales() {
    for scale in Scale::ALL {
        let mut harness = popped_out(scale, Windows::Native);
        eggshell_ui::testing::record(&harness.ctx);
        harness.run();
        let window = crate::support::layout_rect(&harness.ctx, "/\"pane\"").size();
        assert_eq!(window, WINDOW, "the window is its content's size");
        let page = screenshot::render(&mut harness).expect("renders");
        assert!(
            !page.pixels().any(|pixel| pixel.0 == FILL.to_array()),
            "precondition: the window is not drawn on the page ({scale:?})"
        );
        let shots = screenshot::render_windows(&mut harness).expect("renders the windows");
        let pane = harness.state().pane.expect("the pop-out was declared");
        assert_eq!(shots.len(), 1, "{scale:?}");
        let (id, image) = &shots[0];
        assert_eq!(*id, pane);
        let factor = scale.pixels_per_point();
        assert_eq!(
            image.dimensions(),
            (
                (window.x * factor).round() as u32,
                (window.y * factor).round() as u32
            ),
            "{scale:?}"
        );
        let center = window / 2.0;
        assert_eq!(
            pixel(image, center.to_pos2(), scale),
            FILL.to_array(),
            "{scale:?}"
        );
    }
}

#[test]
fn screenshot_of_pop_outs_needs_native_windows() {
    let mut harness = popped_out(Scale::X1, Windows::Embedded);
    harness.run();
    assert!(
        harness.ctx.embed_viewports(),
        "precondition: kittest embeds"
    );
    assert_eq!(
        screenshot::render_windows(&mut harness).map(|shots| shots.len()),
        Err(ScreenshotError::Embedded)
    );
}

/// What [`Shell::screenshot`](eggshell_ui::Shell::screenshot) handed back.
type Shot = std::sync::Arc<std::sync::Mutex<Option<eggshell_ui::window::WindowShot>>>;

/// Whether the layout is given the harness's render state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Given {
    RenderState,
    Nothing,
}

/// A page whose only content, a filled box with text, is popped out into a
/// native window, on a harness whose render state the layout may share, as
/// an eframe app shares eframe's.
fn native_with_text(given: Given) -> Harness<'static, PopOut> {
    let renderer = screenshot::wgpu_render_state(Pixels::Native).expect("a renderer");
    let layout = LayoutState::new(&eggshell_ui::SharedLook::new(crate::support::shadcn()));
    layout.set_render_state((given == Given::RenderState).then(|| renderer.clone()));
    screenshot::builder_with(renderer, Scale::X2, Theme::Light)
        .with_size(vec2(300.0, 240.0))
        .build_ui_state(
            |ui, scene: &mut PopOut| {
                ui.ctx().set_embed_viewports(false);
                let page = ui.max_rect();
                let pane = &mut scene.pane;
                scene
                    .layout
                    .build(ui.ctx(), |b| {
                        *pane = Some(b.id_of("pane"));
                        b.pop_out("pane")
                            .classes(tw().bg(FILL))
                            .popped(Popped::Out)
                            .window(PopOutWindow::new("Pane"))
                            .children(|s| {
                                s.div(tw().w_px(WINDOW.x).h_px(WINDOW.y).p(2.0), |s| {
                                    s.text(tw(), "Pane 42");
                                });
                            });
                    })
                    .layout(page)
                    .draw(&mut (), ui);
            },
            PopOut { layout, pane: None },
        )
}

fn ask(harness: &Harness<'_, PopOut>, window: Id) -> Shot {
    let shot: Shot = Shot::default();
    let into = shot.clone();
    harness
        .state()
        .layout
        .shell(&harness.ctx)
        .screenshot(window, move |taken| {
            *into.lock().expect("not poisoned") = Some(taken)
        });
    shot
}

fn taken(shot: &Shot) -> Option<eggshell_ui::window::WindowShot> {
    shot.lock().expect("not poisoned").take()
}

#[test]
fn screenshot_from_the_shell_is_the_native_window_as_the_backend_paints_it() {
    let mut harness = native_with_text(Given::RenderState);
    harness.run();
    let pane = harness.state().pane.expect("the pop-out was declared");
    let shot = ask(&harness, pane);
    harness.step();
    assert!(
        taken(&shot).is_none(),
        "painted a frame later, once the textures are in"
    );
    let shots = screenshot::render_windows(&mut harness).expect("renders the windows");
    let image = taken(&shot)
        .expect("handed over the next frame")
        .expect("painted");
    assert_eq!(shots.len(), 1, "precondition: one native window");
    let (id, backend) = &shots[0];
    assert_eq!(*id, pane);
    assert_eq!(
        [backend.width() as usize, backend.height() as usize],
        image.size,
        "the window's size at its scale"
    );
    assert!(
        backend.pixels().any(|pixel| pixel.0 != FILL.to_array()),
        "precondition: the window shows more than its fill (the text)"
    );
    assert!(
        image.pixels
            == backend
                .pixels()
                .map(|pixel| {
                    let [r, g, b, a] = pixel.0;
                    Color32::from_rgba_premultiplied(r, g, b, a)
                })
                .collect::<Vec<_>>(),
        "the same pixels as the backend's paint of the window"
    );
}

#[test]
fn screenshot_from_the_shell_needs_a_render_state() {
    let mut harness = native_with_text(Given::Nothing);
    harness.run();
    let pane = harness.state().pane.expect("the pop-out was declared");
    let shot = ask(&harness, pane);
    harness.step();
    assert_eq!(
        taken(&shot).map(|shot| shot.map(|_| ())),
        Some(Err(eggshell_ui::window::WindowShotError::NoRenderState))
    );
}

#[test]
fn screenshot_from_the_shell_of_a_window_not_shown_says_so() {
    let mut harness = native_with_text(Given::RenderState);
    harness.run();
    let shot = ask(&harness, Id::NULL.with("no such window"));
    harness.step();
    assert_eq!(
        taken(&shot).map(|shot| shot.map(|_| ())),
        Some(Err(eggshell_ui::window::WindowShotError::NotShown))
    );
}
