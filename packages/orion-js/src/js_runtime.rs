use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rquickjs::context::EvalOptions;
use rquickjs::{Context, Ctx, Function, Runtime, Value};

use crate::bridge;
use crate::collector::Collector;
use crate::error::JsError;
use crate::host::HostLink;
use crate::log::{LogLevel, LogSink};
use crate::messages;
use crate::sandbox::Limits;

const MAX_TIMERS_PER_UPDATE: usize = 1000;
const MAX_STACK_BYTES: usize = 1024 * 1024;

pub struct JsRuntime {
    runtime: Runtime,
    context: Context,
    deadline: Rc<Cell<Option<Instant>>>,
    call_time: Cell<Option<Duration>>,
    collector: Collector,
}

fn drain(ctx: &Ctx<'_>) -> Result<(), JsError> {
    ctx.drain_jobs().map_err(|job| match job.into_value(ctx) {
        Ok(value) => JsError::caught(value),
        Err(e) => JsError::from_engine(ctx, e),
    })
}

fn install_log(ctx: &Ctx<'_>, log: LogSink) -> Result<(), JsError> {
    let engine_error = |e| JsError::from_engine(ctx, e);
    let log_fn = Function::new(ctx.clone(), move |level: i32, message: String| {
        log(LogLevel::from_js(level), &message);
    })
    .map_err(engine_error)?;
    ctx.globals().set(bridge::LOG, log_fn).map_err(engine_error)
}

impl JsRuntime {
    pub fn new(log: LogSink) -> Result<Self, JsError> {
        let plain = |e: rquickjs::Error| JsError::plain(e.to_string());
        let runtime = Runtime::new().map_err(plain)?;
        runtime.set_max_stack_size(MAX_STACK_BYTES);
        let deadline = Rc::new(Cell::new(None::<Instant>));
        let expired = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || {
            expired.get().is_some_and(|at| Instant::now() >= at)
        })));
        let context = Context::full(&runtime).map_err(plain)?;
        let js = Self {
            runtime,
            context,
            deadline,
            call_time: Cell::new(None),
            collector: Collector::default(),
        };
        js.context.with(|ctx| install_log(&ctx, log))?;
        js.eval(bridge::PRELUDE_NAME, bridge::PRELUDE)?;
        js.collector.leave_room(&js.runtime);
        Ok(js)
    }

    pub fn set_memory_limit(&self, bytes: usize) {
        self.runtime.set_memory_limit(bytes);
        self.collector.set_memory_limit(&self.runtime, bytes);
    }

    pub fn set_limits(&self, limits: Limits) {
        self.set_memory_limit(limits.memory_bytes);
        self.call_time.set(Some(limits.call_time));
    }

    fn guarded<R>(&self, run: impl FnOnce() -> Result<R, JsError>) -> Result<R, JsError> {
        let budget = self.call_time.get();
        self.deadline.set(budget.map(|time| Instant::now() + time));
        let result = run();
        let expired = self.deadline.get().is_some_and(|at| Instant::now() >= at);
        self.deadline.set(None);
        result.map_err(|error| match budget {
            Some(time) if expired => JsError::limit(messages::time_limit(time.as_millis())),
            _ if error.message == messages::ENGINE_OUT_OF_MEMORY => {
                JsError::limit(messages::OUT_OF_MEMORY)
            }
            _ => error,
        })
    }

    pub fn memory_used(&self) -> i64 {
        self.runtime.memory_usage().memory_used_size
    }

    /// An update in which nothing changed: the time for housekeeping.
    pub(crate) fn idle(&self) {
        self.collector.idle(&self.runtime);
    }

    pub fn eval(&self, name: &str, source: &str) -> Result<(), JsError> {
        self.collector.loaded();
        self.guarded(|| self.eval_unguarded(name, source))
    }

    fn eval_unguarded(&self, name: &str, source: &str) -> Result<(), JsError> {
        self.context.with(|ctx| {
            let mut options = EvalOptions::default();
            options.global = true;
            options.filename = Some(name.to_owned());
            ctx.eval_with_options::<(), _>(source, options)
                .map_err(|e| JsError::from_engine(&ctx, e))?;
            drain(&ctx)
        })
    }

    fn call<R>(
        &self,
        name: &str,
        call: impl FnOnce(Function<'_>) -> rquickjs::Result<R>,
    ) -> Result<Option<R>, JsError> {
        self.guarded(|| self.call_unguarded(name, call))
    }

    fn call_unguarded<R>(
        &self,
        name: &str,
        call: impl FnOnce(Function<'_>) -> rquickjs::Result<R>,
    ) -> Result<Option<R>, JsError> {
        self.context.with(|ctx| {
            let function: Option<Function> = ctx
                .globals()
                .get(name)
                .map_err(|e| JsError::from_engine(&ctx, e))?;
            let Some(function) = function else {
                return Ok(None);
            };
            let out = call(function).map_err(|e| JsError::from_engine(&ctx, e))?;
            drain(&ctx)?;
            Ok(Some(out))
        })
    }

    pub fn tick(&self, now_ms: f64) -> Result<(), JsError> {
        self.call(bridge::SET_NOW, |f| f.call::<_, ()>((now_ms,)))?;
        for _ in 0..MAX_TIMERS_PER_UPDATE {
            if self.call(bridge::RUN_TIMER, |f| f.call::<_, bool>(()))? != Some(true) {
                break;
            }
        }
        self.call(bridge::RUN_FRAME, |f| f.call::<_, ()>(()))?;
        Ok(())
    }

    pub fn take_ops(&self) -> Result<Option<String>, JsError> {
        let ops = self
            .call(bridge::TAKE_OPS, |f| f.call::<_, Option<String>>(()))?
            .flatten();
        if ops.is_some() {
            self.collector.changed();
        }
        Ok(ops)
    }

    pub(crate) fn install_host(&self, host: &HostLink) -> Result<(), JsError> {
        let calls = host.calls.clone();
        self.context.with(|ctx| {
            let engine_error = |e| JsError::from_engine(&ctx, e);
            let command = Function::new(ctx.clone(), move |id: f64, name: String, args: String| {
                calls.borrow_mut().push((id as u64, name, args));
            })
            .map_err(engine_error)?;
            ctx.globals()
                .set(bridge::HOST_COMMAND, command)
                .map_err(engine_error)
        })
    }

    pub(crate) fn deliver(&self, batch: &str) -> Result<bool, JsError> {
        Ok(self
            .call(bridge::HOST_DELIVER, |f| f.call::<_, ()>((batch,)))?
            .is_some())
    }

    /// Whether a listener heard it; bundles made before that answer never say so.
    pub fn dispatch(&self, event: &orion_core::UiEvent) -> Result<bool, JsError> {
        let args = (
            event.target,
            event.kind.name(),
            event.x,
            event.y,
            event.value.clone(),
        );
        let heard = self.call(bridge::DISPATCH, |f| {
            Ok(f.call::<_, Value>(args)?.as_bool().unwrap_or_default())
        })?;
        Ok(heard.unwrap_or_default())
    }
}
