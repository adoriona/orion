use std::path::Path;
use std::rc::Rc;

use orion_core::Ui;
use orion_js::{LogLevel, UiRuntime};
use serde_json::Value as Json;

use crate::messages;
use crate::overlay;
use crate::sample_host::SampleHost;

const MANIFEST: &str = "orion.json";
const DEFAULT_ENTRY: &str = "app.js";

pub struct Bundle {
    pub runtime: UiRuntime,
    pub host: SampleHost,
    pub overlay: Option<Ui>,
    pub diagnostics: Vec<String>,
}

impl Bundle {
    pub fn update(&mut self, now_ms: f64) -> bool {
        self.host
            .step(&mut self.runtime, now_ms)
            .unwrap_or_else(|e| panic!("{e}"));
        let changed = self
            .runtime
            .update(now_ms)
            .unwrap_or_else(|e| panic!("{e}"));
        let overlay_changed = self.overlay.as_mut().is_some_and(Ui::update);
        changed || overlay_changed
    }

    pub fn set_viewport(&mut self, width: f32, height: f32, scale: f32) {
        self.runtime.ui.set_viewport(width, height, scale);
        if let Some(overlay) = self.overlay.as_mut() {
            overlay.set_viewport(width, height, scale);
        }
    }
}

pub fn load(dist: &Path, width: f32, height: f32, scale: f32) -> Bundle {
    let manifest_text = std::fs::read_to_string(dist.join(MANIFEST)).expect(messages::NO_MANIFEST);
    let manifest: Json = serde_json::from_str(&manifest_text).expect(messages::BAD_MANIFEST);
    let contract = manifest["contract"].as_u64().unwrap_or_default();
    assert!(
        contract <= u64::from(orion_core::CSS_CONTRACT),
        "{}",
        messages::newer_contract(contract, orion_core::CSS_CONTRACT)
    );
    let fonts: Vec<Vec<u8>> = manifest["fonts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|font| std::fs::read(dist.join(font.as_str().unwrap_or_default())))
        .collect::<Result<_, _>>()
        .expect(messages::NO_FONT);
    let diagnostics = diagnostic_lines(&manifest);
    let mut ui = Ui::new();
    for bytes in &fonts {
        ui.add_font(bytes).expect(messages::BAD_FONT);
    }
    let log =
        Rc::new(|level: LogLevel, message: &str| eprintln!("{}", messages::js_log(level, message)));
    let mut runtime = UiRuntime::new(ui, log).expect(messages::NO_RUNTIME);
    let host = SampleHost::install(&mut runtime).unwrap_or_else(|e| panic!("{e}"));
    let entry = manifest["entry"].as_str().unwrap_or(DEFAULT_ENTRY);
    let source = std::fs::read_to_string(dist.join(entry)).expect(messages::NO_BUNDLE);
    runtime
        .load(entry, &source)
        .unwrap_or_else(|e| panic!("{e}"));
    let overlay = (!diagnostics.is_empty()).then(|| {
        overlay::report(&diagnostics);
        overlay::build(&fonts, &diagnostics)
    });
    let mut bundle = Bundle {
        runtime,
        host,
        overlay,
        diagnostics,
    };
    bundle.set_viewport(width, height, scale);
    bundle
}

fn diagnostic_lines(manifest: &Json) -> Vec<String> {
    manifest["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .flat_map(str::lines)
        .map(str::to_owned)
        .collect()
}
