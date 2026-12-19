pub const NEEDS_VALUE: &str = "needs a value";
pub const BAD_FRAMES: &str = "--frames N";
pub const BAD_AUTO_CLICK: &str = "--auto-click N";
pub const BAD_SIZE: &str = "--size WxH";
pub const BAD_EXPECT: &str = "--expect CLASS=TEXT";

pub const NO_MANIFEST: &str = "orion.json in the build folder";
pub const BAD_MANIFEST: &str = "a valid orion.json";
pub const NO_FONT: &str = "a font listed in orion.json";
pub const BAD_FONT: &str = "a font the core can read";
pub const NO_BUNDLE: &str = "the bundle listed in orion.json";
pub const NO_RUNTIME: &str = "a JavaScript runtime";

pub const NO_ADAPTER: &str = "a GPU adapter";
pub const NO_DEVICE: &str = "a GPU device";
pub const NO_SURFACE: &str = "a window surface";
pub const NO_SURFACE_FORMAT: &str = "a surface format the renderer supports";
pub const NO_WINDOW: &str = "a window";
pub const NO_EVENT_LOOP: &str = "an event loop";
pub const NO_RECORD_DIR: &str = "the record folder";
pub const NO_PNG: &str = "a writable PNG file";

pub const WINDOW_TITLE: &str = "Orion demo";
pub const UPDATE_LABEL: &str = "update (JS + styles + layout + paint)";
pub const RENDER_LABEL: &str = "render (prepare + draw + present)";
pub const INTERVAL_LABEL: &str = "frame interval";

pub fn adapter(name: &str, backend: wgpu::Backend) -> String {
    format!("adapter: {name} ({backend:?})")
}

pub fn wrote(path: &std::path::Path) -> String {
    format!("wrote {}", path.display())
}

pub fn expectation_met(class: &str, text: &str) -> String {
    format!("ok: .{class} reads {text:?}")
}

pub fn expectation_failed(class: &str, text: &str, found: Option<&str>) -> String {
    format!("expected .{class} to read {text:?}, found {found:?}")
}

pub fn js_log(level: orion_js::LogLevel, message: &str) -> String {
    format!("[js {level:?}] {message}")
}
