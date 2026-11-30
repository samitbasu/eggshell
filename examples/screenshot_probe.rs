//! Throwaway probe (#337): which wgpu adapters this OS offers for screenshots.
//!
//! For each backend built on this OS, with the fallback adapter forced and not,
//! it prints the adapters found and the one wgpu hands out, then renders one
//! small scene on it at 1x and 2x into `shots/`. A route that fails is
//! reported and skipped. Run with `cargo run --example screenshot_probe
//! --features probe`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use eggshell_ui::theme::{Palette, Shadcn, ShadcnStyle};
use eggshell_ui::{LayoutState, SharedStyle, tw};
use egui::{Color32, Theme, vec2};
use egui_kittest::Harness;
use egui_kittest::wgpu::WgpuTestRenderer;
use egui_wgpu::wgpu;

const BACKENDS: &[(&str, wgpu::Backends)] = &[
    ("vulkan", wgpu::Backends::VULKAN),
    ("dx12", wgpu::Backends::DX12),
    ("metal", wgpu::Backends::METAL),
    ("gl", wgpu::Backends::GL),
];

fn main() {
    let dir = Path::new("shots");
    std::fs::create_dir_all(dir).expect("shots/ can be made");
    println!("os: {} {}", std::env::consts::OS, std::env::consts::ARCH);
    let mut rendered = 0;
    for &(name, backends) in BACKENDS {
        for fallback in [false, true] {
            let route = format!("{name}-{}", if fallback { "fallback" } else { "default" });
            println!("\n== {route}");
            match catch_unwind(|| probe(dir, &route, backends, fallback)) {
                Ok(Ok(count)) => rendered += count,
                Ok(Err(why)) => println!("   FAILED: {why}"),
                Err(_) => println!("   PANICKED (see stderr)"),
            }
        }
    }
    println!("\nrendered {rendered} PNGs into {}", dir.display());
}

fn instance(backends: wgpu::Backends) -> wgpu::Instance {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = backends;
    wgpu::Instance::new(descriptor)
}

fn adapter(instance: &wgpu::Instance, fallback: bool) -> Result<wgpu::Adapter, String> {
    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        force_fallback_adapter: fallback,
        ..Default::default()
    }))
    .map_err(|error| format!("request_adapter: {error}"))
}

fn probe(
    dir: &Path,
    route: &str,
    backends: wgpu::Backends,
    fallback: bool,
) -> Result<usize, String> {
    let instance = instance(backends);
    let found: Vec<_> = pollster::block_on(instance.enumerate_adapters(backends))
        .iter()
        .map(wgpu::Adapter::get_info)
        .collect();
    println!("   enumerated {} adapter(s)", found.len());
    for each in &found {
        println!("     - {each:?}");
    }
    let chosen = adapter(&instance, fallback)?;
    let info = chosen.get_info();
    println!("   chosen: {info:?}");
    let slug: String = info
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let mut written = 0;
    for scale in [1.0_f32, 2.0] {
        let path = dir.join(format!(
            "{}-{route}-{slug}@{}x.png",
            std::env::consts::OS,
            scale as u32
        ));
        let shot = catch_unwind(AssertUnwindSafe(|| render(&instance, &chosen, scale)))
            .map_err(|_| "render panicked (see stderr)".to_owned())
            .and_then(|result| result);
        match shot {
            Ok(image) => {
                image
                    .save(&path)
                    .map_err(|error| format!("saving {}: {error}", path.display()))?;
                println!(
                    "   wrote {} ({}x{})",
                    path.display(),
                    image.width(),
                    image.height()
                );
                written += 1;
            }
            Err(why) => println!("   {scale}x FAILED: {why}"),
        }
    }
    Ok(written)
}

fn render(
    instance: &wgpu::Instance,
    adapter: &wgpu::Adapter,
    scale: f32,
) -> Result<image::RgbaImage, String> {
    let descriptor =
        (egui_wgpu::WgpuSetupCreateNew::without_display_handle().device_descriptor)(adapter);
    let (device, queue) = pollster::block_on(adapter.request_device(&descriptor))
        .map_err(|error| format!("request_device: {error}"))?;
    let setup = egui_wgpu::WgpuSetup::Existing(egui_wgpu::WgpuSetupExisting {
        instance: instance.clone(),
        adapter: adapter.clone(),
        device,
        queue,
    });
    let config = egui_wgpu::WgpuConfiguration {
        wgpu_setup: setup,
        ..Default::default()
    };
    let state = pollster::block_on(egui_wgpu::RenderState::create(
        &config,
        instance,
        None,
        egui_wgpu::RendererOptions::PREDICTABLE,
    ))
    .map_err(|error| format!("RenderState::create: {error}"))?;
    let style = SharedStyle::new(Shadcn::themed(ShadcnStyle::default(), Palette::new()));
    let mut harness = Harness::builder()
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_size(vec2(200.0, 80.0))
        .with_pixels_per_point(scale)
        .with_theme(Theme::Light)
        .build_ui_state(
            |ui, layout: &mut LayoutState| {
                let page = ui.max_rect();
                ui.painter().rect_filled(page, 0.0, ui.visuals().panel_fill);
                layout
                    .build(ui.ctx(), |b| {
                        b.div(tw().flex().flex_col().gap(2.0).p(4.0), |b| {
                            b.div(
                                tw().w_px(60.0)
                                    .h_px(16.0)
                                    .rounded_px(6.0)
                                    .bg(Color32::from_rgb(200, 30, 60)),
                                |_| {},
                            );
                            b.text(tw(), "Probe: Aa Gg 0123 ~!");
                        });
                    })
                    .layout(page)
                    .draw(&mut (), ui);
            },
            LayoutState::new(&style),
        );
    harness.run();
    harness.render()
}
