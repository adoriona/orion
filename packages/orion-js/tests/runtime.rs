use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use orion_core::Ui;
use orion_js::{Error, JsRuntime, LogLevel, LogSink, UiRuntime};

type Logs = Rc<RefCell<Vec<(LogLevel, String)>>>;

fn capture() -> (LogSink, Logs) {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let sink = lines.clone();
    (
        Rc::new(move |level, msg: &str| sink.borrow_mut().push((level, msg.to_owned()))),
        lines,
    )
}

#[test]
fn timers_frames_and_microtasks_follow_the_host_clock() {
    let (log, lines) = capture();
    let js = JsRuntime::new(log).unwrap();
    js.eval(
        "test.js",
        r#"
        setTimeout(() => console.log("timeout 20"), 20);
        setTimeout(() => { console.log("timeout 0"); Promise.resolve().then(() => console.log("microtask")); }, 0);
        requestAnimationFrame((t) => console.log("frame " + t));
        "#,
    )
    .unwrap();
    js.tick(16.0).unwrap();
    js.tick(32.0).unwrap();
    let got: Vec<String> = lines.borrow().iter().map(|(_, m)| m.clone()).collect();
    assert_eq!(got, ["timeout 0", "microtask", "frame 16", "timeout 20"]);
}

#[test]
fn exceptions_carry_message_and_stack() {
    let (log, _) = capture();
    let js = JsRuntime::new(log).unwrap();
    let err = js
        .eval(
            "boom.js",
            "function f() { throw new TypeError('bad thing'); }\nf();",
        )
        .unwrap_err();
    assert!(err.message.contains("bad thing"), "{err}");
    assert!(err.stack.unwrap_or_default().contains("boom.js"));
}

#[test]
fn memory_limit_stops_a_runaway_script() {
    let (log, _) = capture();
    let js = JsRuntime::new(log).unwrap();
    js.set_memory_limit(8 * 1024 * 1024);
    let err = js
        .eval(
            "hog.js",
            "const a = []; for (;;) a.push(new Array(1e5).fill(1));",
        )
        .unwrap_err();
    assert!(err.message.to_lowercase().contains("memory"), "{err}");
}

fn counter_bundle() -> Option<(String, Vec<u8>)> {
    let dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../apps/counter/dist");
    let app = std::fs::read_to_string(dist.join("app.js")).ok()?;
    let font = std::fs::read(dist.join("fonts/NotoSans-Regular.ttf")).ok()?;
    Some((app, font))
}

#[test]
fn react_counter_renders_and_counts_clicks() -> Result<(), Error> {
    let Some((app, font)) = counter_bundle() else {
        eprintln!("skipped: run `pnpm build:counter` first");
        return Ok(());
    };
    let (log, lines) = capture();
    let mut ui = Ui::new();
    ui.add_font(&font)?;
    ui.set_viewport(800.0, 600.0, 1.0);
    let mut rt = UiRuntime::new(ui, log)?;
    rt.load("app.js", &app)?;
    let mut now = 0.0;
    for _ in 0..3 {
        now += 16.0;
        rt.update(now)?;
    }
    let count = rt.ui.elements_by_class("count")[0];
    assert_eq!(rt.ui.text_content(count).as_deref(), Some("0"));
    let plus = rt.ui.elements_by_class("primary")[0];
    let b = rt.ui.node_box(plus).unwrap();
    for _ in 0..3 {
        rt.pointer_down(b[0] + b[2] / 2.0, b[1] + b[3] / 2.0)?;
        rt.pointer_up(b[0] + b[2] / 2.0, b[1] + b[3] / 2.0)?;
        now += 16.0;
        rt.update(now)?;
    }
    assert_eq!(rt.ui.text_content(count).as_deref(), Some("3"));
    let frames = rt.ui.elements_by_class("frames")[0];
    let shown: u32 = rt
        .ui
        .text_content(frames)
        .unwrap()
        .trim_start_matches("frame ")
        .parse()
        .unwrap();
    assert!(shown >= 4, "frame counter advances every frame: {shown}");
    let errors: Vec<_> = lines
        .borrow()
        .iter()
        .filter(|(l, _)| *l >= LogLevel::Warn)
        .cloned()
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    Ok(())
}

#[test]
fn objects_in_cycles_are_collected_while_nothing_changes() {
    let (log, _) = capture();
    let mut rt = UiRuntime::new(Ui::new(), log).unwrap();
    let page = r##"
        let turn = 0;
        globalThis.__orionTakeOps = () => {
            if (!globalThis.busy) return null;
            for (let i = 0; i < 500; i++) {
                const pair = { filler: new Array(20).fill(turn) };
                pair.self = pair;
            }
            return JSON.stringify([turn++ ? ["s", 2, "turn " + turn] : ["t", 2, "first"]]);
        };
    "##;
    rt.load("page.js", page).unwrap();
    rt.update(0.0).unwrap();
    let before = rt.js.memory_used();
    rt.js.eval("busy.js", "globalThis.busy = true").unwrap();
    for frame in 1..=10 {
        rt.update(f64::from(frame) * 16.0).unwrap();
    }
    let piled = rt.js.memory_used();
    assert!(piled > before + 1024 * 1024, "{before} -> {piled}");
    rt.js.eval("rest.js", "globalThis.busy = false").unwrap();
    rt.update(500.0).unwrap();
    rt.update(516.0).unwrap();
    let rested = rt.js.memory_used();
    assert!(rested < before + 64 * 1024, "{before} -> {rested}");
}
