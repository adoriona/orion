use std::sync::Arc;
use std::time::Instant;

use orion_core::Action;
use winit::application::ApplicationHandler;
use winit::event::{
    ElementState, KeyEvent, MouseButton, MouseScrollDelta, Touch, TouchPhase, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::auto_click::click_target;
use crate::bundle::Bundle;
use crate::controls::{FieldInput, Gamepads, field_input, key_action, repeats};
use crate::gpu::{request_device, surface_config};
use crate::layers::Layers;
use crate::messages;
use crate::options::Options;
use crate::stats::{FrameClock, elapsed_ms};

const REPORT_EVERY_FRAMES: u64 = 300;
const WHEEL_LINE_PX: f32 = 40.0;

struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    layers: Layers,
}

struct App {
    options: Options,
    gpu: Option<Gpu>,
    bundle: Option<Bundle>,
    start: Instant,
    clock: FrameClock,
    cursor: (f32, f32),
    shift: bool,
    gamepads: Gamepads,
}

pub fn run(options: Options) {
    let event_loop = EventLoop::new().expect(messages::NO_EVENT_LOOP);
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        options,
        gpu: None,
        bundle: None,
        start: Instant::now(),
        clock: FrameClock::default(),
        cursor: (0.0, 0.0),
        shift: false,
        gamepads: Gamepads::new(),
    };
    event_loop.run_app(&mut app).expect(messages::NO_EVENT_LOOP);
}

impl Gpu {
    fn new(event_loop: &ActiveEventLoop, (width, height): (u32, u32)) -> Self {
        let attributes = Window::default_attributes()
            .with_title(messages::WINDOW_TITLE)
            .with_inner_size(winit::dpi::LogicalSize::new(width, height));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect(messages::NO_WINDOW),
        );
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .expect(messages::NO_SURFACE);
        let (adapter, device, queue) = request_device(&instance, Some(&surface));
        let caps = surface.get_capabilities(&adapter);
        let format =
            orion_wgpu::preferred_format(&caps.formats).expect(messages::NO_SURFACE_FORMAT);
        let config = surface_config(&caps, format, window.inner_size());
        surface.configure(&device, &config);
        let layers = Layers::new(&device, format);
        Gpu {
            window,
            surface,
            device,
            queue,
            config,
            layers,
        }
    }

    fn scale(&self) -> f32 {
        self.window.scale_factor() as f32
    }

    fn resize(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        self.config.width = size.width.max(1);
        self.config.height = size.height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    fn present(&mut self, bundle: &mut Bundle, changed: bool) -> bool {
        if changed {
            self.layers.prepare(&self.device, &self.queue, bundle);
        }
        let texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
        };
        let view = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.layers.draw(&self.device, &self.queue, &view, bundle);
        self.window.pre_present_notify();
        self.queue.present(texture);
        true
    }
}

impl App {
    fn scale(&self) -> f32 {
        self.gpu.as_ref().map_or(1.0, Gpu::scale)
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(gpu), Some(bundle)) = (self.gpu.as_mut(), self.bundle.as_mut()) else {
            return;
        };
        if self.options.clicks_on(self.clock.frame) {
            click_target(&mut bundle.runtime, &self.options.click);
        }
        for action in self.gamepads.poll() {
            report(bundle.runtime.action(action));
        }
        let update_start = Instant::now();
        let changed = bundle.update(elapsed_ms(self.start));
        self.clock.stats.update_ms.push(elapsed_ms(update_start));
        let render_start = Instant::now();
        if gpu.present(bundle, changed) {
            self.clock.stats.render_ms.push(elapsed_ms(render_start));
            self.clock.count_frame();
        }
        if self.options.frames.is_some_and(|n| self.clock.frame >= n) {
            self.clock
                .stats
                .report(self.clock.frame, &bundle.runtime.ui);
            event_loop.exit();
            return;
        }
        if self.clock.frame.is_multiple_of(REPORT_EVERY_FRAMES) {
            self.clock
                .stats
                .report(self.clock.frame, &bundle.runtime.ui);
        }
        gpu.window.request_redraw();
    }

    fn resize(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        let scale = self.scale();
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.resize(size);
        }
        if let Some(bundle) = self.bundle.as_mut() {
            bundle.set_viewport(size.width as f32 / scale, size.height as f32 / scale, scale);
        }
    }

    fn move_pointer(&mut self, x: f64, y: f64) {
        let scale = self.scale();
        self.cursor = (x as f32 / scale, y as f32 / scale);
        if let Some(bundle) = self.bundle.as_mut() {
            let _ = bundle.runtime.pointer_move(self.cursor.0, self.cursor.1);
        }
    }

    fn wheel(&mut self, delta: MouseScrollDelta) {
        let scale = self.scale();
        let (dx, dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (-x * WHEEL_LINE_PX, -y * WHEEL_LINE_PX),
            MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
        };
        if let Some(bundle) = self.bundle.as_mut() {
            let (x, y) = self.cursor;
            bundle.runtime.ui.scroll_by(x, y, dx, dy);
        }
    }

    fn key(&mut self, event: &KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        if let Some(bundle) = self.bundle.as_mut()
            && bundle.runtime.ui.text_input_rect().is_some()
            && let Some(input) = field_input(event)
        {
            report(match input {
                FieldInput::Edit(key) => bundle.runtime.key(key),
                FieldInput::Text(text) => bundle.runtime.text_input(&text),
            });
            return;
        }
        let action: Option<Action> =
            key_action(&event.logical_key, self.shift).filter(|&a| !event.repeat || repeats(a));
        if let (Some(action), Some(bundle)) = (action, self.bundle.as_mut()) {
            report(bundle.runtime.action(action));
        }
    }

    fn touch(&mut self, touch: Touch) {
        let scale = self.scale();
        let Some(bundle) = self.bundle.as_mut() else {
            return;
        };
        let runtime = &mut bundle.runtime;
        let (x, y) = (
            touch.location.x as f32 / scale,
            touch.location.y as f32 / scale,
        );
        let result = match touch.phase {
            TouchPhase::Started => runtime.touch_start(touch.id, x, y),
            TouchPhase::Moved => runtime.touch_move(touch.id, x, y),
            TouchPhase::Ended => runtime.touch_end(touch.id, x, y),
            TouchPhase::Cancelled => {
                runtime.touch_cancel(touch.id);
                Ok(())
            }
        };
        report(result);
    }

    fn press_pointer(&mut self, state: ElementState) {
        let Some(bundle) = self.bundle.as_mut() else {
            return;
        };
        let runtime = &mut bundle.runtime;
        let (x, y) = self.cursor;
        let result = match state {
            ElementState::Pressed => runtime.pointer_down(x, y),
            ElementState::Released => runtime.pointer_up(x, y),
        };
        report(result);
    }
}

fn report(result: Result<(), orion_js::Error>) {
    if let Err(e) = result {
        eprintln!("{e}");
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let gpu = Gpu::new(event_loop, self.options.size);
        let (size, scale) = (gpu.window.inner_size(), gpu.scale());
        let (width, height) = (size.width as f32 / scale, size.height as f32 / scale);
        self.bundle = Some(crate::bundle::load(
            &self.options.dist,
            width,
            height,
            scale,
        ));
        self.start = Instant::now();
        gpu.window.request_redraw();
        self.gpu = Some(gpu);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                if let Some(bundle) = &self.bundle {
                    self.clock
                        .stats
                        .report(self.clock.frame, &bundle.runtime.ui);
                }
                event_loop.exit();
            }
            WindowEvent::Resized(size) => self.resize(size),
            WindowEvent::CursorMoved { position, .. } => self.move_pointer(position.x, position.y),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => self.press_pointer(state),
            WindowEvent::MouseWheel { delta, .. } => self.wheel(delta),
            WindowEvent::ModifiersChanged(modifiers) => self.shift = modifiers.state().shift_key(),
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::Touch(touch) => self.touch(touch),
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            _ => {}
        }
    }
}
