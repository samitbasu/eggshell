//! TODO(prose): renders a kittest harness at 1× and 2× in software, for review images.
//!
//! # Pixels
//!
//! A shot is drawn in-process by a renderer picked from the adapters of its
//! backend, even beside a real GPU. [`Pixels`] says which renderers will do:
//!
//! | OS | [`Pixels::Native`], in order | [`Pixels::Exact`] | Install |
//! |---|---|---|---|
//! | Linux | Mesa lavapipe | Mesa lavapipe | `mesa-vulkan-drivers` (Debian, Ubuntu, Fedora) |
//! | macOS | Mesa lavapipe, then Metal | Mesa lavapipe | `brew install mesa vulkan-loader`, then point Vulkan at it (below); Metal needs nothing |
//! | Windows | WARP | none | nothing: WARP comes with Direct3D 12 |
//!
//! The renderer sets the pixels:
//!
//! - **lavapipe** (software Vulkan) draws the same bytes on Linux and macOS,
//!   across Mesa and LLVM versions. The golden images are lavapipe's, and
//!   are checked on Linux only.
//! - **WARP** (Direct3D 12's software rasterizer) and **Metal** draw the
//!   same bytes as each other. They differ from lavapipe by at most 1 in
//!   one channel, in a few pixels of anti-aliased text.
//!
//! Homebrew's lavapipe is not where the Vulkan loader looks by default: set
//! `VK_ICD_FILENAMES` to
//! `$(brew --prefix)/share/vulkan/icd.d/lvp_icd.<arch>.json` and
//! `DYLD_FALLBACK_LIBRARY_PATH` to `$(brew --prefix)/lib` for the test
//! process. A shell that macOS protects, such as `/bin/bash`, drops `DYLD_*`
//! variables from what it runs; linking `libvulkan.dylib` into
//! `/usr/local/lib` instead works from any shell.
//!
//! When no renderer will do, the error ([`ScreenshotError::NoRenderer`])
//! names each one tried and how to install it.
//!
//! Two looks side by side, at real size, in both themes:
//!
//! ```no_run
//! use eggshell_ui::testing::screenshot::{self, Pixels, Scale};
//! use eggshell_ui::{LayoutState, tw};
//! use egui::Color32;
//!
//! let dir = std::path::Path::new("target/shots");
//! for (scene, fill) in [("before", Color32::from_rgb(40, 90, 200)), ("after", Color32::from_rgb(200, 90, 40))] {
//!     let written = screenshot::write_shots(dir, scene, Pixels::Native, |builder, _theme| {
//!         builder
//!             .with_size(egui::vec2(120.0, 80.0))
//!             .build_ui_state(
//!                 move |ui, layout: &mut LayoutState| {
//!                     layout
//!                         .build(ui.ctx(), |b| { b.div(tw().w_px(40.0).h_px(40.0).bg(fill), |_| {}); })
//!                         .layout(ui.max_rect())
//!                         .draw(&mut (), ui);
//!                 },
//!                 LayoutState::new(&eggshell_ui::SharedLook::new(eggshell_ui::theme::Shadcn::new(eggshell_ui::theme::ShadcnStyle::Vega))),
//!             )
//!     })?;
//!     assert_eq!(written.len(), Scale::ALL.len() * 2);
//! }
//! # Ok::<(), eggshell_ui::testing::screenshot::ScreenshotError>(())
//! ```

mod windows;

use std::path::{Path, PathBuf};

use egui::{Id, Theme};
use egui_kittest::wgpu::WgpuTestRenderer;
use egui_kittest::{Harness, HarnessBuilder};
use egui_wgpu::wgpu;
use image::RgbaImage;

/// TODO(prose): the pixels per point of a shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scale {
    /// TODO(prose): one pixel per point.
    X1,
    /// TODO(prose): two pixels per point, as on a high-density display.
    X2,
}

impl Scale {
    /// TODO(prose): every scale, in the order [`write_shots`] renders them.
    pub const ALL: [Scale; 2] = [Scale::X1, Scale::X2];

    /// TODO(prose): the pixels per point egui renders this scale at.
    pub fn pixels_per_point(self) -> f32 {
        match self {
            Scale::X1 => 1.0,
            Scale::X2 => 2.0,
        }
    }

    fn factor(self) -> u8 {
        match self {
            Scale::X1 => 1,
            Scale::X2 => 2,
        }
    }
}

/// TODO(prose): which renderers a shot may be drawn by, and so its pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// Exhaustive: native or exact.
pub enum Pixels {
    /// TODO(prose): the first renderer this OS has: lavapipe on Linux;
    /// lavapipe, then Metal, on macOS; WARP on Windows.
    Native,
    /// TODO(prose): lavapipe's, the golden images' pixels, or an error.
    Exact,
}

impl Pixels {
    fn routes(self) -> &'static [Route] {
        match self {
            Pixels::Native => Route::NATIVE,
            Pixels::Exact => &[Route::Lavapipe],
        }
    }
}

/// A renderer that draws shots in software, or on a device every Mac has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Route {
    Lavapipe,
    Warp,
    Metal,
}

impl Route {
    const NATIVE: &'static [Route] = if cfg!(target_os = "macos") {
        &[Route::Lavapipe, Route::Metal]
    } else if cfg!(target_os = "windows") {
        &[Route::Warp]
    } else {
        &[Route::Lavapipe]
    };

    fn of(info: &wgpu::AdapterInfo) -> Option<Route> {
        let software = info.device_type == wgpu::DeviceType::Cpu;
        match info.backend {
            wgpu::Backend::Vulkan
                if software && (info.driver == "llvmpipe" || info.name.starts_with("llvmpipe")) =>
            {
                Some(Route::Lavapipe)
            }
            wgpu::Backend::Dx12 if software => Some(Route::Warp),
            wgpu::Backend::Metal => Some(Route::Metal),
            _ => None,
        }
    }

    fn backend(self) -> wgpu::Backends {
        match self {
            Route::Lavapipe => wgpu::Backends::VULKAN,
            Route::Warp => wgpu::Backends::DX12,
            Route::Metal => wgpu::Backends::METAL,
        }
    }

    fn install(self) -> &'static str {
        match self {
            Route::Lavapipe if cfg!(target_os = "macos") => {
                "`brew install mesa vulkan-loader`, then set VK_ICD_FILENAMES to \
                 $(brew --prefix)/share/vulkan/icd.d/lvp_icd.<arch>.json and \
                 DYLD_FALLBACK_LIBRARY_PATH to $(brew --prefix)/lib for the test process"
            }
            Route::Lavapipe if cfg!(target_os = "windows") => {
                "not packaged for Windows; Pixels::Native draws on WARP there"
            }
            Route::Lavapipe => {
                "install Mesa's Vulkan drivers (mesa-vulkan-drivers on Debian, Ubuntu and Fedora)"
            }
            Route::Warp if cfg!(target_os = "windows") => {
                "part of Windows 10 and later through Direct3D 12, which found no WARP adapter"
            }
            Route::Warp => "Windows only",
            Route::Metal if cfg!(target_os = "macos") => {
                "part of macOS, which found no Metal device"
            }
            Route::Metal => "macOS only",
        }
    }
}

/// TODO(prose): whether `info` is the adapter of Mesa lavapipe, the renderer the goldens are drawn by.
pub fn is_lavapipe(info: &wgpu::AdapterInfo) -> bool {
    Route::of(info) == Some(Route::Lavapipe)
}

impl std::fmt::Display for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Route::Lavapipe => "Mesa lavapipe (software Vulkan)",
            Route::Warp => "WARP (software Direct3D 12)",
            Route::Metal => "Metal",
        })
    }
}

/// TODO(prose): why a shot could not be rendered or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScreenshotError {
    /// TODO(prose): none of the renderers the [`Pixels`] allow is on this machine.
    NoRenderer {
        /// TODO(prose): each renderer tried, in order, and how to install it.
        tried: Vec<String>,
        /// TODO(prose): the adapters their backends found, none of them a renderer that will do.
        found: Vec<String>,
    },
    /// TODO(prose): the renderer failed.
    Render(String),
    /// TODO(prose): [`render_windows`] was given a harness that embeds its
    /// windows on the page (egui's `embed_viewports`, on in kittest).
    Embedded,
    /// TODO(prose): [`render_windows`] was given a harness not on [`builder`]'s
    /// renderer.
    NotFromBuilder,
    /// TODO(prose): the image or its directory could not be written.
    Write {
        /// TODO(prose): the file or directory.
        path: PathBuf,
        /// TODO(prose): the system's reason.
        why: String,
    },
}

impl std::fmt::Display for ScreenshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoRenderer { tried, found } => {
                let found = if found.is_empty() {
                    "no adapter".to_owned()
                } else {
                    found.join(", ")
                };
                write!(f, "no renderer for screenshots found {found}; tried:")?;
                for each in tried {
                    write!(f, "\n  {each}")?;
                }
                Ok(())
            }
            Self::Render(why) => write!(f, "rendering the screenshot failed: {why}"),
            Self::Embedded => write!(
                f,
                "the harness embeds its pop-outs on the page: call `ctx.set_embed_viewports(false)` first"
            ),
            Self::NotFromBuilder => write!(
                f,
                "the harness was not built from `screenshot::builder`, whose renderer paints pop-outs"
            ),
            Self::Write { path, why } => write!(f, "writing {} failed: {why}", path.display()),
        }
    }
}

impl std::error::Error for ScreenshotError {}

/// TODO(prose): a kittest renderer that draws `pixels`.
pub fn renderer(pixels: Pixels) -> Result<WgpuTestRenderer, ScreenshotError> {
    render_state(pixels.routes()).map(WgpuTestRenderer::from_render_state)
}

struct Picked {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
}

/// Only the routes' backends are loaded: enumerating every adapter loads
/// the GPU's driver too, which can crash when runs overlap (#367).
fn pick(routes: &[Route]) -> Result<Picked, ScreenshotError> {
    let backends = routes
        .iter()
        .fold(wgpu::Backends::empty(), |backends, route| {
            backends | route.backend()
        });
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    descriptor.backends = backends;
    let instance = wgpu::Instance::new(descriptor);
    let adapters = pollster::block_on(instance.enumerate_adapters(backends));
    let picked = routes.iter().find_map(|&route| {
        adapters
            .iter()
            .find(|adapter| Route::of(&adapter.get_info()) == Some(route))
    });
    match picked {
        Some(adapter) => Ok(Picked {
            instance,
            adapter: adapter.clone(),
        }),
        None => Err(ScreenshotError::NoRenderer {
            tried: routes
                .iter()
                .map(|route| format!("{route}: {}", route.install()))
                .collect(),
            found: adapters.iter().map(describe).collect(),
        }),
    }
}

fn render_state(routes: &[Route]) -> Result<egui_wgpu::RenderState, ScreenshotError> {
    let Picked { instance, adapter } = pick(routes)?;
    let render = |error: &dyn std::fmt::Display| ScreenshotError::Render(error.to_string());
    let descriptor =
        (egui_wgpu::WgpuSetupCreateNew::without_display_handle().device_descriptor)(&adapter);
    let (device, queue) =
        pollster::block_on(adapter.request_device(&descriptor)).map_err(|error| render(&error))?;
    let config = egui_wgpu::WgpuConfiguration {
        wgpu_setup: egui_wgpu::WgpuSetup::Existing(egui_wgpu::WgpuSetupExisting {
            instance: instance.clone(),
            adapter,
            device,
            queue,
        }),
        ..Default::default()
    };
    pollster::block_on(egui_wgpu::RenderState::create(
        &config,
        &instance,
        None,
        egui_wgpu::RendererOptions::PREDICTABLE,
    ))
    .map_err(|error| render(&error))
}

fn describe(adapter: &wgpu::Adapter) -> String {
    let info = adapter.get_info();
    format!(
        "{} ({:?}, {}, {:?})",
        info.name, info.backend, info.driver, info.device_type
    )
}

/// TODO(prose): a harness builder at `scale` in `theme` that draws `pixels`.
///
/// Its renderer also paints the harness's pop-outs for [`render_windows`]:
/// building it shows the native windows of every harness on this thread
/// through egui's immediate-viewport renderer.
pub fn builder<State>(
    scale: Scale,
    theme: Theme,
    pixels: Pixels,
) -> Result<HarnessBuilder<State>, ScreenshotError> {
    builder_on(pixels.routes(), scale, theme)
}

fn builder_on<State>(
    routes: &[Route],
    scale: Scale,
    theme: Theme,
) -> Result<HarnessBuilder<State>, ScreenshotError> {
    Ok(builder_with(render_state(routes)?, scale, theme))
}

/// A wgpu render state that draws `pixels`, for [`builder_with`].
pub fn wgpu_render_state(pixels: Pixels) -> Result<egui_wgpu::RenderState, ScreenshotError> {
    render_state(pixels.routes())
}

/// [`builder`] on `state`, which the application under test can also paint
/// with, as an eframe app paints on eframe's: what
/// [`LayoutState::set_render_state`](crate::LayoutState::set_render_state)
/// takes for [`Shell::screenshot`](crate::Shell::screenshot).
pub fn builder_with<State>(
    state: egui_wgpu::RenderState,
    scale: Scale,
    theme: Theme,
) -> HarnessBuilder<State> {
    windows::install();
    Harness::builder()
        .renderer(windows::Renderer::new(state))
        .with_pixels_per_point(scale.pixels_per_point())
        .with_theme(theme)
}

/// TODO(prose): the harness's last frame as an image.
pub fn render<State>(harness: &mut Harness<'_, State>) -> Result<RgbaImage, ScreenshotError> {
    harness.render().map_err(ScreenshotError::Render)
}

/// TODO(prose): each native pop-out window of `harness`, by its pop-out's id,
/// as the next step draws it, at its size and the harness's scale.
///
/// The harness comes from [`builder`] and shows its pop-outs as native
/// windows: `harness.ctx.set_embed_viewports(false)`. This runs one step.
pub fn render_windows<State>(
    harness: &mut Harness<'_, State>,
) -> Result<Vec<(Id, RgbaImage)>, ScreenshotError> {
    if harness.ctx.embed_viewports() {
        return Err(ScreenshotError::Embedded);
    }
    windows::capture(|| harness.step())
        .ok_or(ScreenshotError::NotFromBuilder)?
        .into_iter()
        .map(|(id, shot)| {
            shot.map(|image| (id, image))
                .map_err(ScreenshotError::Render)
        })
        .collect()
}

/// TODO(prose): the file name of a shot, `<scene>-<theme>@<scale>x.png`.
pub fn file_name(scene: &str, theme: Theme, scale: Scale) -> String {
    let theme = match theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
    };
    format!("{scene}-{theme}@{}x.png", scale.factor())
}

/// TODO(prose): renders `scene` in light and dark at 1× and 2× into `dir`, and returns the files written.
///
/// `build` makes the harness from a [`builder`] at the shot's scale and
/// theme that draws `pixels`, and leaves it in the state to show.
pub fn write_shots<'a, State>(
    dir: &Path,
    scene: &str,
    pixels: Pixels,
    mut build: impl FnMut(HarnessBuilder<State>, Theme) -> Harness<'a, State>,
) -> Result<Vec<PathBuf>, ScreenshotError> {
    std::fs::create_dir_all(dir).map_err(|error| ScreenshotError::Write {
        path: dir.to_owned(),
        why: error.to_string(),
    })?;
    let mut written = Vec::new();
    for theme in [Theme::Light, Theme::Dark] {
        for scale in Scale::ALL {
            let mut harness = build(builder(scale, theme, pixels)?, theme);
            let path = dir.join(file_name(scene, theme, scale));
            render(&mut harness)?
                .save(&path)
                .map_err(|error| ScreenshotError::Write {
                    path: path.clone(),
                    why: error.to_string(),
                })?;
            written.push(path);
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILL: egui::Color32 = egui::Color32::from_rgb(200, 30, 60);
    const SIZE: egui::Vec2 = egui::vec2(20.0, 10.0);

    /// Each renderer of this OS is installed where the screenshots are
    /// checked: `cargo xtask screenshots` asks for lavapipe on macOS too.
    #[test]
    fn screenshot_draws_on_each_route_of_this_os() {
        for &route in Route::NATIVE {
            let mut harness = builder_on(&[route], Scale::X2, Theme::Light)
                .expect("a renderer for screenshots")
                .with_size(SIZE)
                .build_ui(|ui| {
                    let page = egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE);
                    ui.painter().rect_filled(page, 0.0, FILL);
                });
            harness.run();
            let image = render(&mut harness).expect("renders");
            assert_eq!(image.dimensions(), (40, 20), "{route}");
            assert_eq!(image.get_pixel(20, 10).0, FILL.to_array(), "{route}");
        }
    }

    #[test]
    fn screenshot_native_pixels_prefer_the_first_route_of_this_os() {
        let picked = pick(Pixels::Native.routes()).expect("a renderer for screenshots");
        assert_eq!(
            Route::of(&picked.adapter.get_info()),
            Some(Route::NATIVE[0])
        );
    }

    /// Metal is not built on Linux or Windows, nor Direct3D on macOS.
    const ABSENT: Route = if cfg!(target_os = "macos") {
        Route::Warp
    } else {
        Route::Metal
    };

    #[test]
    fn screenshot_without_a_renderer_names_what_was_tried() {
        let Err(error) = builder_on::<()>(&[ABSENT], Scale::X1, Theme::Light) else {
            panic!("{ABSENT} is not built on this OS");
        };
        let tried = format!("{ABSENT}: {}", ABSENT.install());
        assert!(
            tried.ends_with(" only"),
            "it says where {ABSENT} is: {tried}"
        );
        assert_eq!(
            error.to_string(),
            format!("no renderer for screenshots found no adapter; tried:\n  {tried}")
        );
        assert_eq!(
            error,
            ScreenshotError::NoRenderer {
                tried: vec![tried],
                found: Vec::new(),
            }
        );
    }
}
