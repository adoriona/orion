use std::rc::Rc;

use orion_core::Ui;
use orion_js::{Bundle as BundleFiles, LogLevel, UiRuntime};

use crate::messages;
use crate::options::Options;
use crate::overlay;
use crate::sample_host::SampleHost;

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

pub fn load(options: &Options, width: f32, height: f32, scale: f32) -> Bundle {
    let files = BundleFiles::read(&options.dist).unwrap_or_else(|e| panic!("{e}"));
    let log =
        Rc::new(|level: LogLevel, message: &str| eprintln!("{}", messages::js_log(level, message)));
    let mut runtime = files.runtime(log).unwrap_or_else(|e| panic!("{e}"));
    runtime.ui.set_text_scale(options.text_scale);
    let host = SampleHost::install(&mut runtime).unwrap_or_else(|e| panic!("{e}"));
    runtime
        .load(&files.entry, &files.source)
        .unwrap_or_else(|e| panic!("{e}"));
    let diagnostics = files.diagnostics.clone();
    let overlay = (!diagnostics.is_empty()).then(|| {
        overlay::report(&diagnostics);
        let ui = files.ui().unwrap_or_else(|e| panic!("{e}"));
        overlay::build(ui, &diagnostics)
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
