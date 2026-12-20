use std::cell::RefCell;
use std::rc::Rc;

use orion_core::Ui;
use orion_js::{HostSchema, UiRuntime};
use serde_json::json;

const SCHEMA: &str = r#"{
  "version": 0,
  "modules": {
    "player": {
      "state": { "hp": "number", "title": "string?" },
      "events": { "hit": { "amount": "number" } },
      "commands": { "heal": { "args": { "amount": "number" }, "result": "number" } }
    },
    "bag": { "state": { "items": [{ "name": "string", "count": "number" }] } }
  }
}"#;

const UI: &str = r#"
globalThis.seen = [];
globalThis.__orionHostDeliver = (batch) => seen.push(batch);
"#;

type Logs = Rc<RefCell<Vec<String>>>;

fn runtime() -> (UiRuntime, Logs) {
    let logs = Logs::default();
    let sink = logs.clone();
    let log = Rc::new(move |_, message: &str| sink.borrow_mut().push(message.to_owned()));
    let mut runtime = UiRuntime::new(Ui::new(), log).unwrap();
    runtime
        .set_host(HostSchema::from_json(SCHEMA).unwrap())
        .unwrap();
    runtime.load("ui.js", UI).unwrap();
    (runtime, logs)
}

fn deliveries(runtime: &UiRuntime, logs: &Logs) -> serde_json::Value {
    runtime
        .js
        .eval(
            "probe.js",
            "console.log(JSON.stringify(seen.map((b) => JSON.parse(b))))",
        )
        .unwrap();
    serde_json::from_str(logs.borrow().last().unwrap()).unwrap()
}

#[test]
fn schema_rejects_unknown_types_and_versions() {
    assert!(
        HostSchema::from_json(r#"{"version":0,"modules":{"m":{"state":{"k":"int"}}}}"#).is_err()
    );
    assert!(HostSchema::from_json(r#"{"version":9,"modules":{}}"#).is_err());
}

#[test]
fn state_is_validated_and_only_changes_are_delivered() {
    let (mut runtime, logs) = runtime();
    assert!(runtime.set_state("player.hp", json!("full")).is_err());
    assert!(runtime.set_state("player.mana", json!(1)).is_err());
    assert!(
        runtime
            .set_state(
                "bag.items",
                json!([{ "name": "rope", "count": 1, "extra": 2 }])
            )
            .is_err()
    );
    runtime.set_state("player.hp", json!(10)).unwrap();
    runtime.set_state("player.title", json!(null)).unwrap();
    runtime.update(0.0).unwrap();
    runtime.set_state("player.hp", json!(10)).unwrap();
    runtime.update(16.0).unwrap();
    runtime.set_state("player.hp", json!(7)).unwrap();
    runtime.update(32.0).unwrap();
    assert_eq!(
        deliveries(&runtime, &logs),
        json!([
            { "s": { "player.hp": 10, "player.title": null }, "e": [], "r": [] },
            { "s": { "player.hp": 7 }, "e": [], "r": [] }
        ])
    );
}

#[test]
fn commands_are_validated_and_replies_reach_the_ui() {
    let (mut runtime, logs) = runtime();
    runtime
        .js
        .eval(
            "calls.js",
            r#"
            __orionHostCommand(1, "player.heal", JSON.stringify({ amount: 5 }));
            __orionHostCommand(2, "player.fly", "{}");
            __orionHostCommand(3, "player.heal", JSON.stringify({ amount: "lots" }));
            "#,
        )
        .unwrap();
    let commands = runtime.take_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].args, json!({ "amount": 5 }));
    assert!(runtime.reply(1, Ok(json!("healed"))).is_err());
    runtime.reply(1, Ok(json!(15))).unwrap();
    assert!(runtime.reply(1, Ok(json!(15))).is_err());
    runtime.emit("player.hit", json!({ "amount": 3 })).unwrap();
    runtime.update(0.0).unwrap();
    let batch = &deliveries(&runtime, &logs)[0];
    assert_eq!(batch["e"], json!([["player.hit", { "amount": 3 }]]));
    let replies = batch["r"].as_array().unwrap();
    assert_eq!(replies.len(), 3);
    assert!(replies.contains(&json!([1, true, 15])));
    assert!(replies.iter().any(|r| r[0] == 2 && r[1] == false));
    assert!(replies.iter().any(|r| r[0] == 3 && r[1] == false));
}
