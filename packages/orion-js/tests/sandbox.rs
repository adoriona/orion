use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use orion_core::Ui;
use orion_js::{ApiVersion, Bundle, Error, HostSchema, Limits, Permission, Permissions, UiRuntime};
use serde_json::json;

const SCHEMA: &str = r#"{
  "version": 0,
  "api": "1.4.2",
  "modules": {
    "menu": { "commands": { "open": { "args": {}, "result": "boolean", "level": "ui" } } },
    "shop": {
      "state": { "coins": "number" },
      "commands": { "buy": { "args": {}, "result": "number" } }
    }
  }
}"#;

const UI: &str = r#"
globalThis.seen = [];
globalThis.__orionHostDeliver = (batch) => seen.push(JSON.parse(batch));
"#;

const SHORT: Duration = Duration::from_millis(20);
const LONG: Duration = Duration::from_secs(5);
const MIB: usize = 1024 * 1024;

type Logs = Rc<RefCell<Vec<String>>>;

fn runtime() -> (UiRuntime, Logs) {
    let logs = Logs::default();
    let sink = logs.clone();
    let log = Rc::new(move |_, message: &str| sink.borrow_mut().push(message.to_owned()));
    let mut runtime = UiRuntime::new(Ui::new(), log).unwrap();
    runtime
        .set_host(HostSchema::from_json(SCHEMA).unwrap())
        .unwrap();
    (runtime, logs)
}

fn seen(runtime: &UiRuntime, logs: &Logs) -> serde_json::Value {
    runtime
        .js
        .eval("probe.js", "console.log(JSON.stringify(seen))")
        .unwrap();
    serde_json::from_str(logs.borrow().last().unwrap()).unwrap()
}

#[test]
fn a_hanging_ui_is_stopped_and_stays_stopped() {
    let (mut runtime, _) = runtime();
    runtime.set_limits(Limits {
        memory_bytes: 64 * MIB,
        call_time: SHORT,
    });
    let error = runtime.load("hang.js", "for (;;) {}").unwrap_err();
    assert!(matches!(error, Error::Limit(_)), "{error}");
    assert!(runtime.stopped().is_some());
    assert!(matches!(runtime.update(0.0), Err(Error::Limit(_))));
}

#[test]
fn a_ui_that_eats_memory_is_stopped() {
    let (mut runtime, _) = runtime();
    runtime.set_limits(Limits {
        memory_bytes: 8 * MIB,
        call_time: LONG,
    });
    let grow = "const keep = []; for (;;) keep.push(new Array(100000).fill(1));";
    let error = runtime.load("grow.js", grow).unwrap_err();
    assert!(matches!(error, Error::Limit(_)), "{error}");
}

#[test]
fn a_trusted_ui_has_no_time_limit() {
    let (mut runtime, _) = runtime();
    runtime
        .load(
            "busy.js",
            "let n = 0; for (let i = 0; i < 3e6; i++) n += i;",
        )
        .unwrap();
}

#[test]
fn gameplay_commands_need_the_gameplay_permission() {
    let (mut runtime, logs) = runtime();
    runtime.set_permissions(Permissions::SILENT);
    runtime.load("ui.js", UI).unwrap();
    runtime
        .js
        .eval(
            "calls.js",
            r#"__orionHostCommand(1, "shop.buy", "{}"); __orionHostCommand(2, "menu.open", "{}");"#,
        )
        .unwrap();
    let commands = runtime.take_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].name, "menu.open");
    runtime.update(0.0).unwrap();
    let replies = &seen(&runtime, &logs)[0]["r"];
    assert_eq!(
        replies,
        &json!([[1, false, "shop.buy needs the command:gameplay permission"]])
    );

    runtime.set_permissions(Permissions::SILENT.with(Permission::CommandGameplay));
    runtime
        .js
        .eval("again.js", r#"__orionHostCommand(3, "shop.buy", "{}");"#)
        .unwrap();
    assert_eq!(runtime.take_commands()[0].name, "shop.buy");
}

#[test]
fn without_state_read_the_ui_gets_no_state() {
    let (mut runtime, logs) = runtime();
    runtime.set_permissions(Permissions::default());
    runtime.load("ui.js", UI).unwrap();
    runtime.set_state("shop.coins", json!(10)).unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(seen(&runtime, &logs), json!([]));
    runtime.set_permissions(Permissions::SILENT);
    runtime.update(16.0).unwrap();
    assert_eq!(seen(&runtime, &logs)[0]["s"], json!({ "shop.coins": 10 }));
}

#[test]
fn host_api_ranges_follow_semver() {
    let v = |text| ApiVersion::parse(text).unwrap();
    assert!(v("1.4.2").satisfies("^1.2.0").unwrap());
    assert!(!v("1.1.9").satisfies("^1.2.0").unwrap());
    assert!(!v("2.0.0").satisfies("^1.2.0").unwrap());
    assert!(v("0.2.5").satisfies("^0.2.0").unwrap());
    assert!(!v("0.3.0").satisfies("^0.2.0").unwrap());
    assert!(v("1.4.2").satisfies("1.4.2").unwrap());
    assert!(ApiVersion::parse("1.4").is_err());
}

fn bundle(name: &str, manifest: serde_json::Value) -> Result<Bundle, Error> {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("orion.json"), manifest.to_string()).unwrap();
    std::fs::write(dir.join("app.js"), "").unwrap();
    Bundle::read(&dir)
}

#[test]
fn bundles_declare_permissions_and_the_host_api_they_need() {
    let schema = HostSchema::from_json(SCHEMA).unwrap();
    let fits = bundle(
        "fits",
        json!({ "permissions": ["state:read", "command:gameplay"], "host": "^1.2.0" }),
    )
    .unwrap();
    assert!(fits.permissions.contains(Permission::CommandGameplay));
    assert!(!fits.permissions.contains(Permission::CommandUi));
    fits.check_host(&schema).unwrap();
    let newer = bundle("newer", json!({ "host": "^2.0.0" })).unwrap();
    assert!(matches!(newer.check_host(&schema), Err(Error::Bundle(_))));
    assert!(bundle("bad", json!({ "permissions": ["network"] })).is_err());
}

#[test]
fn a_restricted_ui_cannot_run_code_from_strings() {
    let (mut runtime, logs) = runtime();
    runtime.set_permissions(Permissions::SILENT);
    let probe = r#"
        const attempts = [
            () => eval("1"),
            () => Function("return 1")(),
            () => (function () {}).constructor("return 1")(),
            () => (async function () {}).constructor("return 1"),
        ];
        const blocked = attempts.map((run) => { try { run(); return false; } catch { return true; } });
        console.log(JSON.stringify({ blocked, still: (() => {}) instanceof Function }));
    "#;
    runtime.load("probe.js", probe).unwrap();
    let report: serde_json::Value = serde_json::from_str(logs.borrow().last().unwrap()).unwrap();
    assert_eq!(
        report,
        json!({ "blocked": [true, true, true, true], "still": true })
    );
}
