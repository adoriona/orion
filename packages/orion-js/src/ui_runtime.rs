use orion_core::{Action, EventKind, Key, Ui, UiEvent};
use serde_json::Value as Json;

use crate::bridge;
use crate::error::Error;
use crate::host::{Command, HostLink, HostSchema};
use crate::images::ImageLoader;
use crate::js_runtime::JsRuntime;
use crate::log::LogSink;
use crate::messages;
use crate::sandbox::{Limits, Permissions};

pub struct UiRuntime {
    pub ui: Ui,
    pub js: JsRuntime,
    host: Option<HostLink>,
    permissions: Option<Permissions>,
    stopped: Option<String>,
    last_update_ms: Option<f64>,
    images: ImageLoader,
    log: LogSink,
}

impl UiRuntime {
    pub fn new(ui: Ui, log: LogSink) -> Result<Self, Error> {
        Ok(Self {
            ui,
            js: JsRuntime::new(log.clone())?,
            host: None,
            permissions: None,
            stopped: None,
            last_update_ms: None,
            images: ImageLoader::default(),
            log,
        })
    }

    /// `<img src>` paths are read from this folder (PNG only, never outside it).
    pub fn set_image_folder(&mut self, folder: &std::path::Path) {
        self.images.set_root(folder);
    }

    pub fn set_host(&mut self, schema: HostSchema) -> Result<(), Error> {
        let mut host = HostLink::new(schema);
        if let Some(previous) = self.host.take() {
            host.calls = previous.calls;
        }
        host.permissions = self.permissions;
        self.js.install_host(&host)?;
        self.host = Some(host);
        Ok(())
    }

    /// Runs the UI as untrusted code: memory and per-call time limits. Hitting one stops the
    /// runtime for good; every later call returns `Error::Limit`.
    pub fn set_limits(&mut self, limits: Limits) {
        self.js.set_limits(limits);
    }

    /// Restricts what the UI may do; without this call it is trusted and may do everything. A
    /// restricted UI also loses `eval` and the `Function` constructors.
    pub fn set_permissions(&mut self, granted: Permissions) {
        self.permissions = Some(granted);
        if let Some(host) = &mut self.host {
            host.permissions = Some(granted);
            host.resend_all();
        }
    }

    pub fn permissions(&self) -> Option<Permissions> {
        self.permissions
    }

    pub fn stopped(&self) -> Option<&str> {
        self.stopped.as_deref()
    }

    pub fn load(&mut self, name: &str, source: &str) -> Result<(), Error> {
        self.guard(|rt| {
            if rt.permissions.is_some() {
                rt.js.eval(bridge::LOCKDOWN_NAME, bridge::LOCKDOWN)?;
            }
            rt.js.eval(name, source)?;
            if let Some(host) = &mut rt.host {
                host.resend_all();
            }
            rt.apply_ops()
        })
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

    /// Where the pointer is before it first moves: no event tells of it.
    pub fn pointer_rest(&mut self, x: f32, y: f32) {
        self.ui.pointer_rest(x, y);
    }

    /// This and the next two return whether the pointer is over something of the UI.
    pub fn pointer_move(&mut self, x: f32, y: f32) -> Result<bool, Error> {
        self.guard(|rt| {
            let events = rt.ui.pointer_move(x, y);
            let over = rt.ui.pointer_over();
            rt.dispatch_all(&events)?;
            Ok(over)
        })
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) -> Result<bool, Error> {
        self.guard(|rt| {
            let events = rt.ui.pointer_down(x, y);
            let over = rt.ui.pointer_over();
            rt.dispatch_all(&events)?;
            Ok(over)
        })
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> Result<bool, Error> {
        self.guard(|rt| {
            let events = rt.ui.pointer_up(x, y);
            let over = rt.ui.pointer_over();
            rt.dispatch_all(&events)?;
            Ok(over)
        })
    }

    /// Returns whether the finger is on something of the UI.
    pub fn touch_start(&mut self, id: u64, x: f32, y: f32) -> Result<bool, Error> {
        self.guard(|rt| {
            let over = rt.ui.takes_pointer_at(x, y);
            let events = rt.ui.touch_start(id, x, y);
            rt.dispatch_all(&events)?;
            Ok(over)
        })
    }

    pub fn touch_move(&mut self, id: u64, x: f32, y: f32) -> Result<(), Error> {
        self.guard(|rt| {
            let events = rt.ui.touch_move(id, x, y);
            rt.dispatch_all(&events).map(drop)
        })
    }

    pub fn touch_end(&mut self, id: u64, x: f32, y: f32) -> Result<(), Error> {
        self.guard(|rt| {
            let events = rt.ui.touch_end(id, x, y);
            rt.dispatch_all(&events).map(drop)
        })
    }

    pub fn touch_cancel(&mut self, id: u64) {
        self.ui.touch_cancel(id);
    }

    /// Returns whether the UI took the step: the focus moved, or a listener heard it.
    pub fn action(&mut self, action: Action) -> Result<bool, Error> {
        self.guard(|rt| {
            let events = rt.ui.action(action);
            let heard = rt.dispatch_all(&events)?;
            Ok(heard || events.iter().any(|event| event.kind == EventKind::Focus))
        })
    }

    pub fn text_input(&mut self, text: &str) -> Result<(), Error> {
        self.guard(|rt| {
            let events = rt.ui.text_input(text);
            rt.dispatch_all(&events).map(drop)
        })
    }

    pub fn key(&mut self, key: Key) -> Result<(), Error> {
        self.guard(|rt| {
            let events = rt.ui.key(key);
            rt.dispatch_all(&events).map(drop)
        })
    }

    pub fn update(&mut self, now_ms: f64) -> Result<bool, Error> {
        self.guard(|rt| {
            let delivered = rt.deliver()?;
            rt.js.tick(now_ms)?;
            rt.apply_ops()?;
            let events = rt.ui.take_events();
            rt.dispatch_all(&events)?;
            let dt = rt
                .last_update_ms
                .map_or(0.0, |last| (now_ms - last).max(0.0));
            rt.last_update_ms = Some(now_ms);
            rt.ui.advance(dt as f32);
            rt.images.deliver(&mut rt.ui, &rt.log);
            let changed = rt.ui.update();
            if !delivered && !changed && events.is_empty() {
                rt.js.idle();
            }
            Ok(changed)
        })
    }

    fn guard<R>(&mut self, run: impl FnOnce(&mut Self) -> Result<R, Error>) -> Result<R, Error> {
        if let Some(reason) = &self.stopped {
            return Err(Error::Limit(reason.clone()));
        }
        let result = run(self);
        if let Err(Error::Limit(reason)) = &result {
            self.stopped = Some(reason.clone());
        }
        result
    }

    fn host_link(&mut self) -> Result<&mut HostLink, Error> {
        self.host
            .as_mut()
            .ok_or_else(|| Error::Host(messages::NO_HOST.into()))
    }

    /// Whether there was something for the script.
    fn deliver(&mut self) -> Result<bool, Error> {
        let Some(host) = &mut self.host else {
            return Ok(false);
        };
        let Some(batch) = host.take_batch() else {
            return Ok(false);
        };
        if !self.js.deliver(&batch)? {
            host.resend_all();
        }
        Ok(true)
    }

    fn apply_ops(&mut self) -> Result<(), Error> {
        let Some(ops) = self.js.take_ops()? else {
            return Ok(());
        };
        self.ui.apply_ops(&ops)?;
        self.images.ask_for_missing(&self.ui);
        Ok(())
    }

    /// Whether a listener heard any of them.
    fn dispatch_all(&mut self, events: &[UiEvent]) -> Result<bool, Error> {
        let mut heard = false;
        for event in events {
            heard |= self.js.dispatch(event)?;
        }
        Ok(heard)
    }
}
