//! Native pop-out windows in shots: the immediate-viewport renderer that
//! runs each window's pass beside the harness's, with the input a driver
//! sent the window, and the harness renderer that paints the windows'
//! passes when a capture asks for them.
//!
//! egui calls the immediate-viewport renderer inside the harness's step, and
//! kittest hands the step's textures to the harness renderer right after it,
//! so a window's pass waits on this thread for the end of its step. The
//! window's textures are applied there first: egui takes the texture changes
//! of a frame at the end of the first pass to finish, which is the window's.

use std::cell::RefCell;

use egui::epaint::ClippedPrimitive;
use egui::{Context, Id, ImmediateViewport, Pos2, RawInput, Rect, TexturesDelta, ViewportInfo};
use egui_kittest::TestRenderer;
use egui_kittest::wgpu::WgpuTestRenderer;
use egui_wgpu::{RenderState, ScreenDescriptor};
use image::RgbaImage;

/// A window's pass, waiting for the end of its step.
struct Pass {
    id: Id,
    textures: TexturesDelta,
    painted: Option<Painted>,
}

/// What a captured window's pass painted, tessellated.
struct Painted {
    primitives: Vec<ClippedPrimitive>,
    screen: ScreenDescriptor,
}

/// The windows' passes of the step of a harness: its context and page pass.
#[derive(Default)]
struct Step {
    of: Option<(Context, u64)>,
    passes: Vec<Pass>,
}

/// What became of the windows of a capture's step.
enum Capture {
    Off,
    Asked,
    Done(Vec<(Id, Result<RgbaImage, String>)>),
}

thread_local! {
    static STEP: RefCell<Step> = RefCell::default();
    static CAPTURE: RefCell<Capture> = const { RefCell::new(Capture::Off) };
}

/// Shows the native windows of every harness on this thread from now on.
pub(super) fn install() {
    Context::set_immediate_viewport_renderer(show);
}

/// Runs `step` asking for the windows it shows to be painted, and returns
/// them, or `None` when no [`Renderer`] took the step.
pub(super) fn capture(step: impl FnOnce()) -> Option<Vec<(Id, Result<RgbaImage, String>)>> {
    CAPTURE.set(Capture::Asked);
    step();
    match CAPTURE.replace(Capture::Off) {
        Capture::Done(shots) => Some(shots),
        Capture::Off | Capture::Asked => None,
    }
}

fn asked() -> bool {
    CAPTURE.with_borrow(|capture| matches!(capture, Capture::Asked))
}

/// Runs the pass of the native window `viewport`, at its builder's inner
/// size and the page's scale.
fn show(ctx: &Context, viewport: ImmediateViewport<'_>) {
    let id = viewport.ids.this;
    let page = (ctx.clone(), ctx.cumulative_pass_nr());
    let size = viewport
        .builder
        .inner_size
        .unwrap_or_else(|| ctx.content_rect().size());
    let (time, predicted_dt) = ctx.input(|input| (input.time, input.predicted_dt));
    let info = ViewportInfo {
        native_pixels_per_point: ctx.native_pixels_per_point(),
        ..ViewportInfo::default()
    };
    let input = RawInput {
        viewport_id: id,
        viewports: std::iter::once((id, info)).collect(),
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        time: Some(time),
        predicted_dt,
        events: super::super::window_input::take(id),
        ..RawInput::default()
    };
    let mut pass_ui = viewport.viewport_ui_cb;
    let mut output = ctx.run_ui(input, |ui| pass_ui(ui));
    let painted = asked().then(|| {
        let pixels_per_point = output.pixels_per_point;
        let pixels = size * pixels_per_point;
        Painted {
            primitives: ctx.tessellate(std::mem::take(&mut output.shapes), pixels_per_point),
            screen: ScreenDescriptor {
                size_in_pixels: [pixels.x.round() as u32, pixels.y.round() as u32],
                pixels_per_point,
            },
        }
    });
    STEP.with_borrow_mut(|step| {
        if step.of.as_ref() != Some(&page) {
            *step = Step {
                of: Some(page),
                passes: Vec::new(),
            };
        }
        step.passes.push(Pass {
            id: id.0,
            textures: std::mem::take(&mut output.textures_delta),
            painted,
        });
    });
}

/// kittest's wgpu renderer, which also takes the textures of the
/// windows' passes of each step, and paints them for a capture.
pub(super) struct Renderer {
    page: WgpuTestRenderer,
    state: RenderState,
}

impl Renderer {
    pub(super) fn new(state: RenderState) -> Self {
        Self {
            page: WgpuTestRenderer::from_render_state(state.clone()),
            state,
        }
    }
}

impl TestRenderer for Renderer {
    fn handle_delta(&mut self, delta: &mut TexturesDelta) {
        let passes = STEP.take().passes;
        let mut shots = Vec::new();
        for mut pass in passes {
            let free = std::mem::take(&mut pass.textures.free);
            self.page.handle_delta(&mut pass.textures);
            if let Some(painted) = pass.painted {
                shots.push((pass.id, paint(&self.state, &painted)));
            }
            let mut freed = TexturesDelta::default();
            freed.free = free;
            self.page.handle_delta(&mut freed);
        }
        CAPTURE.with_borrow_mut(|capture| {
            if matches!(capture, Capture::Asked) {
                *capture = Capture::Done(shots);
            }
        });
        self.page.handle_delta(delta);
    }

    fn render(
        &mut self,
        ctx: &egui::Context,
        output: &egui::FullOutput,
    ) -> Result<RgbaImage, String> {
        self.page.render(ctx, output)
    }
}

/// Paints a window's pass into an image of its size.
fn paint(state: &RenderState, painted: &Painted) -> Result<RgbaImage, String> {
    let ([width, height], pixels) =
        crate::window_shot::paint_rgba(state, &painted.primitives, &painted.screen)?;
    RgbaImage::from_raw(width, height, pixels)
        .ok_or_else(|| "the pixels read back short".to_owned())
}
