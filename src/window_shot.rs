//! Screenshots of native pop-out windows, which eframe 0.37 does not take:
//! it drops a [`ViewportCommand::Screenshot`](egui::ViewportCommand::Screenshot)
//! sent to an immediate viewport. eggshell copies what the window's pass
//! painted, and paints it again off screen on the application's wgpu
//! [`RenderState`], whose renderer holds the textures of every viewport.

use std::sync::Arc;
use std::time::Duration;

use egui::epaint::ClippedPrimitive;
use egui::{ColorImage, Context, Id};
use egui_wgpu::{RenderState, ScreenDescriptor, wgpu};

/// How long a capture waits for the GPU.
const WAIT: Duration = Duration::from_secs(10);

/// Why a window's screenshot was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WindowShotError {
    /// The layout has no wgpu render state to paint with: give it one with
    /// [`LayoutState::set_render_state`](crate::LayoutState::set_render_state).
    NoRenderState,
    /// The window was not shown as a native window in the frame after the
    /// request: no pop-out with that id is popped out, or the backend embeds
    /// windows on the page (egui's `embed_viewports`), where a screenshot of
    /// the page shows them.
    NotShown,
    /// The GPU failed to paint or read back the window.
    Render(String),
}

impl std::fmt::Display for WindowShotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoRenderState => write!(
                f,
                "the layout has no wgpu render state: call `LayoutState::set_render_state` first"
            ),
            Self::NotShown => write!(f, "the window was not shown as a native window"),
            Self::Render(why) => write!(f, "painting the window failed: {why}"),
        }
    }
}

impl std::error::Error for WindowShotError {}

/// What a window screenshot's callback is given.
pub type WindowShot = Result<Arc<ColorImage>, WindowShotError>;

type Callback = Box<dyn FnOnce(WindowShot) + Send>;

/// What was painted, tessellated, waiting for the window's textures to reach
/// the renderer.
struct Taken {
    primitives: Vec<ClippedPrimitive>,
    screen: ScreenDescriptor,
    callback: Callback,
}

/// A layout's screenshots of its windows, and what it paints them with.
#[derive(Default)]
pub(crate) struct Shots {
    render_state: Option<RenderState>,
    /// Each request, with the round of windows it waits for.
    asked: Vec<(Id, u64, Callback)>,
    taken: Vec<Taken>,
    /// How many frames have shown their windows.
    round: u64,
}

impl Shots {
    pub(crate) fn set_render_state(&mut self, state: Option<RenderState>) {
        self.render_state = state;
    }

    pub(crate) fn ask(&mut self, window: Id, callback: Callback) {
        self.asked.push((window, self.round + 1, callback));
    }
}

/// Paints the windows taken in the last frame, whose textures the backend
/// has applied since, and hands each to its callback. Run at the start of a
/// frame's windows.
pub(crate) fn deliver(kept: &crate::kept::Handle) {
    let (taken, state) = kept.with(|kept| {
        kept.shots.round += 1;
        (
            std::mem::take(&mut kept.shots.taken),
            kept.shots.render_state.clone(),
        )
    });
    for taken in taken {
        let shot = match &state {
            Some(state) => paint(state, &taken.primitives, &taken.screen)
                .map(Arc::new)
                .map_err(WindowShotError::Render),
            None => Err(WindowShotError::NoRenderState),
        };
        (taken.callback)(shot);
    }
}

/// Takes what the pass of the native window `window` painted, if a
/// screenshot of it was asked for. Run at the end of the window's pass.
pub(crate) fn take(ctx: &Context, kept: &crate::kept::Handle, window: Id, page: egui::ViewportId) {
    let callbacks: Vec<Callback> = kept.with(|kept| {
        let (mine, others) = std::mem::take(&mut kept.shots.asked)
            .into_iter()
            .partition(|(id, _, _)| *id == window);
        kept.shots.asked = others;
        mine.into_iter().map(|(_, _, callback)| callback).collect()
    });
    if callbacks.is_empty() {
        return;
    }
    if kept.with(|kept| kept.shots.render_state.is_none()) {
        for callback in callbacks {
            callback(Err(WindowShotError::NoRenderState));
        }
        return;
    }
    // What egui's end of the pass would hand the backend, but for what it
    // paints itself after the pass (its debug painting) and the layers the
    // pass raised, which move at its end.
    let (order, to_global) = ctx.memory(|memory| {
        (
            memory.layer_ids().collect::<Vec<_>>(),
            memory.to_global.clone(),
        )
    });
    let shapes = ctx.graphics(|graphics| graphics.clone().drain(&order, &to_global));
    let pixels_per_point = ctx.pixels_per_point();
    let pixels = ctx.viewport_rect().size() * pixels_per_point;
    let size_in_pixels = [pixels.x.round() as u32, pixels.y.round() as u32];
    let primitives = ctx.tessellate(shapes, pixels_per_point);
    kept.with(|kept| {
        for callback in callbacks {
            kept.shots.taken.push(Taken {
                primitives: primitives.clone(),
                screen: ScreenDescriptor {
                    size_in_pixels,
                    pixels_per_point,
                },
                callback,
            });
        }
    });
    ctx.request_repaint_of(page);
}

/// Answers the screenshots asked before this frame's windows of windows it
/// did not show natively. Run after the frame's windows.
pub(crate) fn not_shown(kept: &crate::kept::Handle) {
    let missed: Vec<Callback> = kept.with(|kept| {
        let round = kept.shots.round;
        let (missed, waiting) = std::mem::take(&mut kept.shots.asked)
            .into_iter()
            .partition(|(_, due, _)| *due <= round);
        kept.shots.asked = waiting;
        missed
            .into_iter()
            .map(|(_, _, callback)| callback)
            .collect()
    });
    for callback in missed {
        callback(Err(WindowShotError::NotShown));
    }
}

/// Paints `primitives` into an image of `screen`'s size, cleared to
/// transparent as eframe clears a pop-out's, and reads it back as
/// premultiplied RGBA rows.
pub(crate) fn paint_rgba(
    state: &RenderState,
    primitives: &[ClippedPrimitive],
    screen: &ScreenDescriptor,
) -> Result<([u32; 2], Vec<u8>), String> {
    let [width, height] = screen.size_in_pixels;
    let largest = state.device.limits().max_texture_dimension_2d;
    if width == 0 || height == 0 || width > largest || height > largest {
        return Err(format!(
            "a window of {width} x {height} pixels can't be painted (at most {largest})"
        ));
    }
    let bgra = match state.target_format {
        wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => true,
        other => return Err(format!("can't read back pixels of the format {other:?}")),
    };
    let (device, queue) = (&state.device, &state.queue);
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("eggshell pop-out"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: state.target_format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let mut renderer = state.renderer.write();
    let buffers = renderer.update_buffers(device, queue, &mut encoder, primitives, screen);
    {
        let mut pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("eggshell pop-out"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                ..Default::default()
            })
            .forget_lifetime();
        renderer.render(&mut pass, primitives, screen);
    }
    drop(renderer);
    let row = 4 * width;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("eggshell pop-out pixels"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &read,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        extent,
    );
    let submitted = queue.submit(buffers.into_iter().chain(std::iter::once(encoder.finish())));
    let (sender, receiver) = std::sync::mpsc::channel();
    read.slice(..)
        .map_async(wgpu::MapMode::Read, move |mapped| drop(sender.send(mapped)));
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(submitted),
            timeout: Some(WAIT),
        })
        .map_err(|error| error.to_string())?;
    receiver
        .recv()
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    let mapped = read
        .slice(..)
        .get_mapped_range()
        .map_err(|error| error.to_string())?;
    let pixels = mapped
        .chunks_exact(padded as usize)
        .flat_map(|line| line.as_chunks::<4>().0.iter().take(width as usize))
        .flat_map(|&[first, g, third, a]| {
            if bgra {
                [third, g, first, a]
            } else {
                [first, g, third, a]
            }
        })
        .collect();
    Ok(([width, height], pixels))
}

fn paint(
    state: &RenderState,
    primitives: &[ClippedPrimitive],
    screen: &ScreenDescriptor,
) -> Result<ColorImage, String> {
    let ([width, height], pixels) = paint_rgba(state, primitives, screen)?;
    Ok(ColorImage::from_rgba_premultiplied(
        [width as usize, height as usize],
        &pixels,
    ))
}

impl crate::Shell {
    /// Takes a screenshot of the native window of the pop-out `window` (the
    /// id of its key, as [`Builder::id_of`](crate::Builder::id_of) gives it)
    /// as its next pass paints it, and hands it to `callback` a frame later.
    ///
    /// eframe 0.37 takes no screenshot of a pop-out's window, which eggshell
    /// shows as an immediate viewport, so eggshell paints the window again
    /// off screen on the layout's wgpu render state
    /// ([`LayoutState::set_render_state`](crate::LayoutState::set_render_state)).
    /// The limits that follow from that:
    ///
    /// - wgpu only: eframe's glow renderer shares no state to paint with.
    /// - The shot is the window's pass as eggshell drew it: what egui paints
    ///   itself after the pass (its debug painting) is not in it, and a layer
    ///   raised in that pass is in the order it had before.
    /// - The pixels are the window's content at its own scale, cleared to
    ///   transparent, without the platform's title bar and frame.
    ///
    /// The callback runs during a later frame, on the UI thread. It gets
    /// [`WindowShotError::NotShown`] when the window is not shown natively
    /// in the frame after the request.
    pub fn screenshot(&self, window: Id, callback: impl FnOnce(WindowShot) + Send + 'static) {
        self.kept
            .with(|kept| kept.shots.ask(window, Box::new(callback)));
        self.ctx.request_repaint();
    }
}
