#[cfg(target_arch = "wasm32")]
mod web {
    use orion_core::{Action, Key, Ui, UiEvent};
    use orion_wgpu::Renderer;
    use wasm_bindgen::prelude::*;
    use web_sys::HtmlCanvasElement;

    const NO_SURFACE_FORMAT: &str = "no surface format the renderer supports";

    fn js_err(e: impl std::fmt::Display) -> JsValue {
        JsValue::from_str(&e.to_string())
    }

    fn events_json(events: Vec<UiEvent>) -> String {
        let list: Vec<_> = events
            .iter()
            .map(|e| serde_json::json!([e.target, e.kind.name(), e.x, e.y, e.value]))
            .collect();
        serde_json::Value::Array(list).to_string()
    }

    #[wasm_bindgen]
    pub struct OrionPreview {
        ui: Ui,
        surface: wgpu::Surface<'static>,
        device: wgpu::Device,
        queue: wgpu::Queue,
        config: wgpu::SurfaceConfiguration,
        renderer: Renderer,
        backend: String,
        resized: bool,
    }

    #[wasm_bindgen]
    impl OrionPreview {
        pub async fn create(canvas: HtmlCanvasElement) -> Result<OrionPreview, JsValue> {
            console_error_panic_hook::set_once();
            let (width, height) = (canvas.width().max(1), canvas.height().max(1));
            let instance = wgpu::util::new_instance_with_webgpu_detection(
                wgpu::InstanceDescriptor::new_without_display_handle(),
            )
            .await;
            let surface = instance
                .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
                .map_err(js_err)?;
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                    apply_limit_buckets: false,
                })
                .await
                .map_err(js_err)?;
            let backend = format!("{:?}", adapter.get_info().backend);
            let (device, queue) = adapter
                .request_device(&wgpu::DeviceDescriptor {
                    required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                        .using_resolution(adapter.limits()),
                    ..Default::default()
                })
                .await
                .map_err(js_err)?;
            let caps = surface.get_capabilities(&adapter);
            let format = orion_wgpu::preferred_format(&caps.formats)
                .ok_or_else(|| js_err(NO_SURFACE_FORMAT))?;
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width,
                height,
                present_mode: wgpu::PresentMode::Fifo,
                desired_maximum_frame_latency: 2,
                alpha_mode: caps.alpha_modes[0],
                view_formats: vec![],
                color_space: wgpu::SurfaceColorSpace::Auto,
            };
            surface.configure(&device, &config);
            let renderer = Renderer::new(&device, format);
            Ok(OrionPreview {
                ui: Ui::new(),
                surface,
                device,
                queue,
                config,
                renderer,
                backend,
                resized: true,
            })
        }

        pub fn backend(&self) -> String {
            self.backend.clone()
        }

        pub fn add_font(&mut self, bytes: &[u8], family: &str, weight: u16) -> Result<(), JsValue> {
            self.ui.add_font_face(bytes, family, weight).map_err(js_err)
        }

        pub fn resize(&mut self, width: u32, height: u32, scale: f32) {
            let (width, height) = (width.max(1), height.max(1));
            self.ui
                .set_viewport(width as f32 / scale, height as f32 / scale, scale);
            if (width, height) != (self.config.width, self.config.height) {
                self.config.width = width;
                self.config.height = height;
                self.surface.configure(&self.device, &self.config);
            }
            self.resized = true;
        }

        pub fn apply(&mut self, ops: &str) -> Result<(), JsValue> {
            self.ui.apply_ops(ops).map_err(js_err)
        }

        pub fn pointer_move(&mut self, x: f32, y: f32) -> String {
            events_json(self.ui.pointer_move(x, y))
        }

        pub fn pointer_down(&mut self, x: f32, y: f32) -> String {
            events_json(self.ui.pointer_down(x, y))
        }

        pub fn pointer_up(&mut self, x: f32, y: f32) -> String {
            events_json(self.ui.pointer_up(x, y))
        }

        pub fn pointer_over(&self) -> bool {
            self.ui.pointer_over()
        }

        pub fn action(&mut self, name: &str) -> String {
            let events = Action::parse(name)
                .map(|action| self.ui.action(action))
                .unwrap_or_default();
            events_json(events)
        }

        pub fn touch_start(&mut self, id: u32, x: f32, y: f32) -> String {
            events_json(self.ui.touch_start(u64::from(id), x, y))
        }

        pub fn touch_move(&mut self, id: u32, x: f32, y: f32) -> String {
            events_json(self.ui.touch_move(u64::from(id), x, y))
        }

        pub fn touch_end(&mut self, id: u32, x: f32, y: f32) -> String {
            events_json(self.ui.touch_end(u64::from(id), x, y))
        }

        pub fn touch_cancel(&mut self, id: u32) {
            self.ui.touch_cancel(u64::from(id));
        }

        pub fn text_input(&mut self, text: &str) -> String {
            events_json(self.ui.text_input(text))
        }

        /// `name` is a DOM `KeyboardEvent.key` (Backspace, ArrowLeft, Enter...).
        pub fn key(&mut self, name: &str) -> String {
            let events = Key::parse(name).map(|k| self.ui.key(k)).unwrap_or_default();
            events_json(events)
        }

        pub fn text_input_rect(&mut self) -> Vec<f32> {
            self.ui
                .text_input_rect()
                .map(|r| r.to_vec())
                .unwrap_or_default()
        }

        pub fn advance(&mut self, dt_ms: f32) {
            self.ui.advance(dt_ms);
        }

        pub fn set_reduced_motion(&mut self, reduced: bool) {
            self.ui.set_reduced_motion(reduced);
        }

        pub fn set_text_scale(&mut self, scale: f32) {
            self.ui.set_text_scale(scale);
        }

        pub fn accessibility_json(&mut self) -> String {
            self.ui.accessibility_json()
        }

        pub fn set_image(
            &mut self,
            src: &str,
            width: u32,
            height: u32,
            rgba: Option<Vec<u8>>,
        ) -> Result<u32, JsValue> {
            self.ui.set_image(src, width, height, rgba).map_err(js_err)
        }

        pub fn missing_images(&self) -> Vec<String> {
            self.ui.missing_images()
        }

        pub fn take_events(&mut self) -> String {
            events_json(self.ui.take_events())
        }

        pub fn scroll_by(&mut self, x: f32, y: f32, dx: f32, dy: f32) -> bool {
            self.ui.scroll_by(x, y, dx, dy)
        }

        pub fn frame(&mut self) -> bool {
            let changed = self.ui.update();
            if !changed && !self.resized {
                return false;
            }
            self.resized = false;
            self.renderer
                .prepare(&self.device, &self.queue, &mut self.ui);
            let texture = match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(t)
                | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                _ => {
                    self.surface.configure(&self.device, &self.config);
                    self.resized = true;
                    return false;
                }
            };
            let view = texture
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            self.renderer
                .draw(&self.device, &self.queue, &view, wgpu::Color::BLACK);
            self.queue.present(texture);
            true
        }

        pub fn node_count(&self) -> usize {
            self.ui.node_count()
        }

        pub fn text_by_class(&self, class: &str) -> String {
            self.ui
                .elements_by_class(class)
                .into_iter()
                .filter_map(|id| self.ui.text_content(id))
                .collect::<Vec<_>>()
                .join("\n")
        }

        pub fn box_by_class(&self, class: &str) -> Vec<f32> {
            self.ui
                .elements_by_class(class)
                .first()
                .and_then(|&id| self.ui.node_box(id))
                .map(|b| b.to_vec())
                .unwrap_or_default()
        }
    }
}
