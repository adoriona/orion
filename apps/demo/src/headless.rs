use std::time::Instant;

use orion_wgpu::Offscreen;

use crate::auto_click::click_target;
use crate::bundle::Bundle;
use crate::golden::{self, Image};
use crate::gpu::request_device;
use crate::layers::Layers;
use crate::messages;
use crate::options::Options;
use crate::script::Script;
use crate::stats::{Stats, elapsed_ms};

const DEFAULT_FRAMES: u64 = 120;
const FRAME_MS: f64 = 1000.0 / 60.0;

struct Target {
    device: wgpu::Device,
    queue: wgpu::Queue,
    offscreen: Offscreen,
    layers: Layers,
}

pub fn run(options: &Options) {
    let descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    let instance = wgpu::Instance::new(descriptor);
    let (_adapter, device, queue) = request_device(&instance, None);
    let (width, height) = options.size;
    let mut bundle = crate::bundle::load(options, width as f32, height as f32, 1.0);
    let offscreen = Offscreen::new(&device, width, height);
    let layers = Layers::new(&device, orion_wgpu::OFFSCREEN_FORMAT);
    let mut target = Target {
        device,
        queue,
        offscreen,
        layers,
    };
    if let Some(dir) = &options.record {
        std::fs::create_dir_all(dir).expect(messages::NO_RECORD_DIR);
    }
    let frames = options.frames.unwrap_or(DEFAULT_FRAMES);
    let mut stats = Stats::default();
    let script = options
        .script
        .as_deref()
        .map(|text| Script::parse(text, options.step_every));
    for frame in 0..frames {
        if let Some(script) = &script {
            script.run(frame, &mut bundle.runtime);
        }
        run_frame(options, frame, &mut bundle, &mut target, &mut stats);
    }
    if let Some(path) = &options.shot {
        golden::write_png(path, &read_image(&target));
        eprintln!("{}", messages::wrote(path));
    }
    stats.report(frames, &bundle.runtime.ui);
    if let Some(path) = &options.accessibility {
        std::fs::write(path, bundle.runtime.ui.accessibility_json())
            .expect(messages::NO_ACCESSIBILITY);
        eprintln!("{}", messages::wrote(path));
    }
    if let Some(path) = &options.timings {
        stats.write_csv(path);
        eprintln!("{}", messages::wrote(path));
    }
    if let Some((class, text)) = &options.expect {
        check_expectation(&bundle, class, text);
    }
    if let Some(text) = &options.expect_error {
        check_error_expectation(&bundle, text);
    }
    if let Some(path) = &options.golden {
        let image = read_image(&target);
        if options.update_golden {
            golden::update(path, &image);
        } else if !golden::check(path, &image) {
            std::process::exit(1);
        }
    }
}

fn run_frame(
    options: &Options,
    frame: u64,
    bundle: &mut Bundle,
    target: &mut Target,
    stats: &mut Stats,
) {
    let update_start = Instant::now();
    if options.clicks_on(frame) {
        click_target(&mut bundle.runtime, &options.click);
    }
    if let Some(dy) = options.scroll.filter(|_| frame > 0) {
        let (width, height) = options.size;
        let (x, y) = (width as f32 / 2.0, height as f32 / 2.0);
        bundle.runtime.ui.scroll_by(x, y, 0.0, dy);
    }
    let changed = bundle.update(frame as f64 * FRAME_MS);
    stats.update_ms.push(elapsed_ms(update_start));
    let render_start = Instant::now();
    if changed {
        target.layers.prepare(&target.device, &target.queue, bundle);
    }
    target.layers.draw(
        &target.device,
        &target.queue,
        &target.offscreen.view,
        bundle,
    );
    let _ = target.device.poll(wgpu::PollType::wait_indefinitely());
    stats.render_ms.push(elapsed_ms(render_start));
    if let Some(dir) = &options.record {
        golden::write_png(
            &dir.join(format!("frame-{frame:04}.png")),
            &read_image(target),
        );
    }
}

fn check_expectation(bundle: &Bundle, class: &str, text: &str) {
    let ui = &bundle.runtime.ui;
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

fn check_error_expectation(bundle: &Bundle, text: &str) {
    if !bundle.diagnostics.iter().any(|line| line.contains(text)) {
        eprintln!("{}", messages::error_expectation_failed(text));
        std::process::exit(1);
    }
    eprintln!("{}", messages::error_expectation_met(text));
}

fn read_image(target: &Target) -> Image {
    let (width, height) = target.offscreen.size();
    let rgba = target.offscreen.read_rgba(&target.device, &target.queue);
    Image {
        width,
        height,
        rgba,
    }
}
