use std::path::Path;
use std::rc::Rc;

use orion_core::Ui;
use orion_js::{LogLevel, UiRuntime};

use crate::messages;

const MANIFEST: &str = "orion.json";
const DEFAULT_ENTRY: &str = "app.js";

pub fn load(dist: &Path, width: f32, height: f32, scale: f32) -> UiRuntime {
    let manifest_text = std::fs::read_to_string(dist.join(MANIFEST)).expect(messages::NO_MANIFEST);
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest_text).expect(messages::BAD_MANIFEST);
    let mut ui = Ui::new();
    for font in manifest["fonts"].as_array().into_iter().flatten() {
        let path = dist.join(font.as_str().unwrap_or_default());
        let bytes = std::fs::read(path).expect(messages::NO_FONT);
        ui.add_font(&bytes).expect(messages::BAD_FONT);
    }
    ui.set_viewport(width, height, scale);
    let log =
        Rc::new(|level: LogLevel, message: &str| eprintln!("{}", messages::js_log(level, message)));
    let mut runtime = UiRuntime::new(ui, log).expect(messages::NO_RUNTIME);
    let entry = manifest["entry"].as_str().unwrap_or(DEFAULT_ENTRY);
    let source = std::fs::read_to_string(dist.join(entry)).expect(messages::NO_BUNDLE);
    runtime
        .load(entry, &source)
        .unwrap_or_else(|e| panic!("{e}"));
    runtime
}
