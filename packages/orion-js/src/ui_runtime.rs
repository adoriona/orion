use orion_core::{Ui, UiEvent};
use serde_json::Value as Json;

use crate::error::Error;
use crate::host::{Command, HostLink, HostSchema};
use crate::js_runtime::JsRuntime;
use crate::log::LogSink;
use crate::messages;

pub struct UiRuntime {
    pub ui: Ui,
    pub js: JsRuntime,
    host: Option<HostLink>,
}

impl UiRuntime {
    pub fn new(ui: Ui, log: LogSink) -> Result<Self, Error> {
        Ok(Self {
            ui,
            js: JsRuntime::new(log)?,
            host: None,
        })
    }

    pub fn set_host(&mut self, schema: HostSchema) -> Result<(), Error> {
        let mut host = HostLink::new(schema);
        if let Some(previous) = self.host.take() {
            host.calls = previous.calls;
        }
        self.js.install_host(&host)?;
        self.host = Some(host);
        Ok(())
    }

    pub fn load(&mut self, name: &str, source: &str) -> Result<(), Error> {
        self.js.eval(name, source)?;
        if let Some(host) = &mut self.host {
            host.resend_all();
        }
        self.flush()
    }

    pub fn set_state(&mut self, key: &str, value: Json) -> Result<(), Error> {
        self.host_link()?.set(key, value).map_err(Error::Host)
    }

    pub fn emit(&mut self, name: &str, payload: Json) -> Result<(), Error> {
        self.host_link()?.emit(name, payload).map_err(Error::Host)
    }

    pub fn take_commands(&mut self) -> Vec<Command> {
        self.host
            .as_mut()
            .map(HostLink::take_commands)
            .unwrap_or_default()
    }

    pub fn reply(&mut self, id: u64, result: Result<Json, String>) -> Result<(), Error> {
        self.host_link()?.reply(id, result).map_err(Error::Host)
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
        self.deliver()?;
        self.js.tick(now_ms)?;
        self.flush()?;
        Ok(self.ui.update())
    }

    fn host_link(&mut self) -> Result<&mut HostLink, Error> {
        self.host
            .as_mut()
            .ok_or_else(|| Error::Host(messages::NO_HOST.into()))
    }

    fn deliver(&mut self) -> Result<(), Error> {
        let Some(host) = &mut self.host else {
            return Ok(());
        };
        let Some(batch) = host.take_batch() else {
            return Ok(());
        };
        if !self.js.deliver(&batch)? {
            host.resend_all();
        }
        Ok(())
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
