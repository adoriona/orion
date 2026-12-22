use std::ffi::{CStr, CString, c_char, c_void};
use std::path::Path;
use std::rc::Rc;

use orion_core::{GlyphUpload, ImageUpload};
use std::time::Duration;

use orion_js::{Bundle, HostSchema, Limits, LogLevel, Permissions, UiRuntime};
use serde_json::Value as Json;

use crate::messages;
use crate::types::{
    ORION_ABI_VERSION, OrionCommand, OrionConfig, OrionDrawItem, OrionGlyphUpload,
    OrionImageUpload, OrionLogFn, OrionLogLevel, OrionStatus,
};

pub struct OrionRuntime {
    pub(crate) runtime: UiRuntime,
    error: CString,
    crashed: bool,
    command_names: Vec<(u64, CString, CString)>,
    commands: Vec<OrionCommand>,
    items: Vec<OrionDrawItem>,
    frame_size: [u32; 2],
    uploads: Vec<GlyphUpload>,
    upload_views: Vec<OrionGlyphUpload>,
    images: Vec<ImageUpload>,
    image_views: Vec<OrionImageUpload>,
    text: CString,
    pub(crate) requested: Permissions,
}

pub(crate) unsafe fn text<'a>(ptr: *const c_char) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(messages::NULL_STRING.into());
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| messages::NOT_UTF8.into())
}

pub(crate) unsafe fn json(ptr: *const c_char) -> Result<Json, String> {
    serde_json::from_str(unsafe { text(ptr) }?).map_err(messages::bad_json)
}

fn c_string(text: impl Into<Vec<u8>>) -> CString {
    CString::new(text).unwrap_or_else(|e| {
        let end = e.nul_position();
        CString::new(&e.into_vec()[..end]).unwrap_or_default()
    })
}

fn level(level: LogLevel) -> OrionLogLevel {
    match level {
        LogLevel::Debug => OrionLogLevel::Debug,
        LogLevel::Info => OrionLogLevel::Info,
        LogLevel::Warn => OrionLogLevel::Warn,
        LogLevel::Error => OrionLogLevel::Error,
    }
}

fn log_sink(log: OrionLogFn, user: *mut c_void) -> orion_js::LogSink {
    Rc::new(move |lvl: LogLevel, message: &str| {
        if let Some(log) = log {
            let message = c_string(message);
            unsafe { log(user, level(lvl), message.as_ptr()) };
        }
    })
}

fn limits(config: &OrionConfig) -> Limits {
    let default = Limits::COMMUNITY;
    Limits {
        memory_bytes: match config.memory_limit {
            0 => default.memory_bytes,
            bytes => bytes,
        },
        call_time: match config.time_limit_ms {
            0 => default.call_time,
            ms => Duration::from_millis(ms.into()),
        },
    }
}

impl OrionRuntime {
    pub(crate) unsafe fn create(config: &OrionConfig) -> Result<Self, String> {
        if config.abi_version != ORION_ABI_VERSION {
            return Err(messages::abi_mismatch(config.abi_version));
        }
        let dir = unsafe { text(config.bundle_dir) }?;
        let bundle = Bundle::read(Path::new(dir)).map_err(|e| e.to_string())?;
        let mut runtime = bundle
            .runtime(log_sink(config.log, config.log_user))
            .map_err(|e| e.to_string())?;
        if config.community {
            runtime.set_limits(limits(config));
            runtime.set_permissions(Permissions::SILENT.intersect(bundle.permissions));
        }
        if !config.host_schema_json.is_null() {
            let schema = HostSchema::from_json(unsafe { text(config.host_schema_json) }?)?;
            bundle.check_host(&schema).map_err(|e| e.to_string())?;
            runtime.set_host(schema).map_err(|e| e.to_string())?;
        }
        runtime
            .load(&bundle.entry, &bundle.source)
            .map_err(|e| e.to_string())?;
        runtime
            .ui
            .set_viewport(config.width, config.height, config.scale);
        Ok(Self {
            runtime,
            error: CString::default(),
            crashed: false,
            command_names: Vec::new(),
            commands: Vec::new(),
            items: Vec::new(),
            frame_size: [0, 0],
            uploads: Vec::new(),
            upload_views: Vec::new(),
            images: Vec::new(),
            image_views: Vec::new(),
            text: CString::default(),
            requested: bundle.permissions,
        })
    }

    pub(crate) fn run(&mut self, f: impl FnOnce(&mut Self) -> Result<(), String>) -> OrionStatus {
        match f(self) {
            Ok(()) => OrionStatus::Ok,
            Err(e) => {
                self.error = c_string(e);
                if self.runtime.stopped().is_some() {
                    OrionStatus::LimitExceeded
                } else {
                    OrionStatus::Error
                }
            }
        }
    }

    pub(crate) fn crashed(&self) -> bool {
        self.crashed
    }

    pub(crate) fn crash(&mut self, message: String) {
        self.error = c_string(message);
        self.crashed = true;
    }

    pub(crate) fn error(&self) -> *const c_char {
        self.error.as_ptr()
    }

    pub(crate) fn take_commands(&mut self) -> &[OrionCommand] {
        self.command_names = self
            .runtime
            .take_commands()
            .into_iter()
            .map(|c| (c.id, c_string(c.name), c_string(c.args.to_string())))
            .collect();
        self.commands = self
            .command_names
            .iter()
            .map(|(id, name, args)| OrionCommand {
                id: *id,
                name: name.as_ptr(),
                args_json: args.as_ptr(),
            })
            .collect();
        &self.commands
    }

    pub(crate) fn refresh_display_list(&mut self) {
        let list = self.runtime.ui.display_list();
        self.items = list.items.iter().map(OrionDrawItem::from).collect();
        self.frame_size = [list.width, list.height];
    }

    pub(crate) fn display_list(&self) -> (&[OrionDrawItem], u32, u32) {
        (&self.items, self.frame_size[0], self.frame_size[1])
    }

    pub(crate) fn take_glyph_uploads(&mut self) -> &[OrionGlyphUpload] {
        self.uploads = self.runtime.ui.take_glyph_uploads();
        self.upload_views = self.uploads.iter().map(OrionGlyphUpload::from).collect();
        &self.upload_views
    }

    pub(crate) fn take_image_uploads(&mut self) -> &[OrionImageUpload] {
        self.images = self.runtime.ui.take_image_uploads();
        self.image_views = self.images.iter().map(OrionImageUpload::from).collect();
        &self.image_views
    }

    pub(crate) fn text_by_class(&mut self, class: &str) -> *const c_char {
        let ui = &self.runtime.ui;
        let Some(text) = ui
            .elements_by_class(class)
            .first()
            .and_then(|&id| ui.text_content(id))
        else {
            return std::ptr::null();
        };
        self.hold_text(text)
    }

    /// Keeps `text` alive until the next call that returns text.
    pub(crate) fn hold_text(&mut self, text: String) -> *const c_char {
        self.text = c_string(text);
        self.text.as_ptr()
    }
}
