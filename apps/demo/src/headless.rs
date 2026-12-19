use std::path::Path;
use std::time::Instant;

use orion_js::UiRuntime;
use orion_wgpu::{Offscreen, Renderer};

use crate::auto_click::click_target;
use crate::gpu::{CLEAR, request_device};
use crate::messages;
use crate::options::Options;
use crate::stats::{Stats, elapsed_ms};

const DEFAULT_FRAMES: u64 = 120;
const FRAME_MS: f64 = 1000.0 / 60.0;

struct Target {
    device: wgpu::Device,
    queue: wgpu::Queue,
    offscreen: Offscreen,
    renderer: Renderer,
}

pub fn run(options: &Options) {
    let descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    let instance = wgpu::Instance::new(descriptor);
    let (_adapter, device, queue) = request_device(&instance, None);
    let (width, height) = options.size;
    let mut runtime = crate::bundle::load(&options.dist, width as f32, height as f32, 1.0);
    let offscreen = Offscreen::new(&device, width, height);
    let renderer = Renderer::new(&device, orion_wgpu::OFFSCREEN_FORMAT);
    let mut target = Target {
        device,
        queue,
        offscreen,
        renderer,
    };
    if let Some(dir) = &options.record {
        std::fs::create_dir_all(dir).expect(messages::NO_RECORD_DIR);
    }
    let frames = options.frames.unwrap_or(DEFAULT_FRAMES);
    let mut stats = Stats::default();
    for frame in 0..frames {
        run_frame(options, frame, &mut runtime, &mut target, &mut stats);
    }
    if let Some(path) = &options.shot {
        save_png(path, &target);
        eprintln!("{}", messages::wrote(path));
    }
    stats.report(frames, &runtime.ui);
    if let Some((class, text)) = &options.expect {
        check_expectation(&runtime, class, text);
    }
}

fn run_frame(
    options: &Options,
    frame: u64,
    runtime: &mut UiRuntime,
    target: &mut Target,
    stats: &mut Stats,
) {
    if options.clicks_on(frame) {
        click_target(runtime);
    }
    let update_start = Instant::now();
    let changed = runtime
        .update(frame as f64 * FRAME_MS)
        .unwrap_or_else(|e| panic!("{e}"));
    stats.update_ms.push(elapsed_ms(update_start));
    let render_start = Instant::now();
    if changed {
        target
            .renderer
            .prepare(&target.device, &target.queue, &mut runtime.ui);
    }
    target
        .renderer
        .draw(&target.device, &target.queue, &target.offscreen.view, CLEAR);
    let _ = target.device.poll(wgpu::PollType::wait_indefinitely());
    stats.render_ms.push(elapsed_ms(render_start));
    if let Some(dir) = &options.record {
        save_png(&dir.join(format!("frame-{frame:04}.png")), target);
    }
}

fn check_expectation(runtime: &UiRuntime, class: &str, text: &str) {
    let ui = &runtime.ui;
    let found = ui
        .elements_by_class(class)
        .first()
        .and_then(|&id| ui.text_content(id));
    if found.as_deref() != Some(text) {
        eprintln!(
            "{}",
            messages::expectation_failed(class, text, found.as_deref())
        );
        std::process::exit(1);
    }
    eprintln!("{}", messages::expectation_met(class, text));
}

fn save_png(path: &Path, target: &Target) {
    let (width, height) = target.offscreen.size();
    let rgba = target.offscreen.read_rgba(&target.device, &target.queue);
    let file = std::fs::File::create(path).expect(messages::NO_PNG);
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(&rgba))
        .expect(messages::NO_PNG);
}
