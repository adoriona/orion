use std::path::Path;

pub const NEEDS_VALUE: &str = "needs a value";
pub const BAD_FRAMES: &str = "--frames N";
pub const BAD_AUTO_CLICK: &str = "--auto-click N";
pub const BAD_SIZE: &str = "--size WxH";
pub const BAD_EXPECT: &str = "--expect CLASS=TEXT";
pub const BAD_SCROLL: &str = "--scroll PX";
pub const BAD_STEP_EVERY: &str = "--step-every FRAMES";
pub const BAD_TEXT_SCALE: &str = "--text-scale FACTOR (for example 1.5)";

pub fn bad_step(token: &str) -> String {
    format!(
        "--script: unknown step {token:?} (up, down, left, right, next, previous, activate, cancel, tap:CLASS, drag:CLASS:DY, type:TEXT, key:NAME)"
    )
}

pub fn nothing_to_touch(class: &str) -> String {
    format!("--script: no visible .{class} to touch")
}

pub const BAD_FONT: &str = "a font the core can read";

pub const NO_ADAPTER: &str = "a GPU adapter";
pub const NO_DEVICE: &str = "a GPU device";
pub const NO_SURFACE: &str = "a window surface";
pub const NO_SURFACE_FORMAT: &str = "a surface format the renderer supports";
pub const NO_WINDOW: &str = "a window";
pub const NO_EVENT_LOOP: &str = "an event loop";
pub const NO_RECORD_DIR: &str = "the record folder";
pub const NO_PNG: &str = "a writable PNG file";
pub const NO_TIMINGS: &str = "a writable timings file";
pub const NO_ACCESSIBILITY: &str = "a writable accessibility file";
pub const TIMINGS_HEADER: &str = "frame,update_ms,render_ms\n";

pub const WINDOW_TITLE: &str = "Orion demo";
pub const UPDATE_LABEL: &str = "update (JS + styles + layout + paint)";
pub const RENDER_LABEL: &str = "render (prepare + draw + present)";
pub const INTERVAL_LABEL: &str = "frame interval";

pub fn adapter(name: &str, backend: wgpu::Backend) -> String {
    format!("adapter: {name} ({backend:?})")
}

pub fn wrote(path: &Path) -> String {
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

pub fn no_handler(name: &str) -> String {
    format!("the sample host has no handler for {name}")
}

pub fn bad_arg(name: &str) -> String {
    format!("argument {name} is missing or has the wrong type")
}

pub fn no_slot(slot: i64) -> String {
    format!("no item in slot {slot}")
}

pub fn cannot_use(name: &str) -> String {
    format!("{name} can't be used here")
}

pub fn used(name: &str, restored: i64) -> String {
    format!("Used {name} (+{restored})")
}

pub fn no_toggle(key: &str, toggles: &[&str]) -> String {
    format!("{key} is not a toggle; use one of {}", toggles.join(", "))
}

pub fn no_language(value: &str) -> String {
    format!("{value} is not an available language")
}

pub const CSS_LINT_FAILED: &str = "Orion CSS lint failed:";
pub const BAD_OVERLAY: &str = "a valid CSS error overlay";

pub fn error_expectation_met(text: &str) -> String {
    format!("ok: CSS errors mention {text:?}")
}

pub fn error_expectation_failed(text: &str) -> String {
    format!("expected a CSS error mentioning {text:?}")
}

pub fn no_golden(path: &Path) -> String {
    format!(
        "no golden image at {}; run `packages/tooling/dev.sh golden` to create it",
        path.display()
    )
}

pub fn golden_size(path: &Path, width: u32, height: u32) -> String {
    format!(
        "{} is {width}x{height}, a different size than this run",
        path.display()
    )
}

pub fn golden_met(path: &Path, pixels: usize) -> String {
    format!("ok: matches {} ({pixels} pixels differ)", path.display())
}

pub fn golden_failed(path: &Path, pixels: usize, diff: &Path) -> String {
    format!(
        "{pixels} pixels differ from {}; see {}",
        path.display(),
        diff.display()
    )
}
