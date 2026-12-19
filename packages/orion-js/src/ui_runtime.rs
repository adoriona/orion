use orion_core::{Ui, UiEvent};

use crate::error::Error;
use crate::js_runtime::JsRuntime;
use crate::log::LogSink;

pub struct UiRuntime {
    pub ui: Ui,
    pub js: JsRuntime,
}

impl UiRuntime {
    pub fn new(ui: Ui, log: LogSink) -> Result<Self, Error> {
        Ok(Self {
            ui,
            js: JsRuntime::new(log)?,
        })
    }

    pub fn load(&mut self, name: &str, source: &str) -> Result<(), Error> {
        self.js.eval(name, source)?;
        self.flush()
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) -> Result<(), Error> {
        let events = self.ui.pointer_move(x, y);
        self.dispatch_all(&events)
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) -> Result<(), Error> {
        let events = self.ui.pointer_down(x, y);
        self.dispatch_all(&events)
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> Result<(), Error> {
        let events = self.ui.pointer_up(x, y);
        self.dispatch_all(&events)
    }

    pub fn update(&mut self, now_ms: f64) -> Result<bool, Error> {
        self.js.tick(now_ms)?;
        self.flush()?;
        Ok(self.ui.update())
    }

    fn flush(&mut self) -> Result<(), Error> {
        if let Some(ops) = self.js.take_ops()? {
            self.ui.apply_ops(&ops)?;
        }
        Ok(())
    }

    fn dispatch_all(&mut self, events: &[UiEvent]) -> Result<(), Error> {
        for event in events {
            self.js.dispatch(event)?;
        }
        Ok(())
    }
}
