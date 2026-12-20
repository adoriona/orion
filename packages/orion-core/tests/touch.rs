use orion_core::{EventKind, StyleSheet, Ui};

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "classes": ["list"] }],
      "declarations": [["display", "flex"], ["flex-direction", "column"], ["width", {"px": 200}],
                       ["height", {"px": 100}], ["overflow-y", "scroll"]] },
    { "selector": [{ "classes": ["list"] }, { "tag": "button", "combinator": "child" }],
      "declarations": [["height", {"px": 40}], ["flex-shrink", 0]] }
  ]
}"#;

const FRAME_MS: f32 = 1000.0 / 60.0;

fn list() -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let mut ops = vec![r#"["c",1,"div"],["a",1,"class","list"],["i",0,1,null]"#.to_owned()];
    for id in 10..30 {
        ops.push(format!(r#"["c",{id},"button"],["i",1,{id},null]"#));
    }
    ui.apply_ops(&format!("[{}]", ops.join(","))).unwrap();
    ui.update();
    ui
}

fn top_of(ui: &Ui, id: u32) -> f32 {
    ui.node_box(id).unwrap()[1]
}

#[test]
fn a_tap_clicks_the_element_under_the_finger() {
    let mut ui = list();
    ui.touch_start(7, 50.0, 20.0);
    let events = ui.touch_end(7, 51.0, 21.0);
    assert!(
        events
            .iter()
            .any(|e| e.kind == EventKind::Click && e.target == 10)
    );
    assert_eq!(ui.element_at(50.0, 20.0), Some(10));
}

#[test]
fn a_drag_scrolls_the_list_and_cancels_the_click() {
    let mut ui = list();
    ui.touch_start(1, 50.0, 90.0);
    ui.touch_move(1, 50.0, 70.0);
    ui.advance(FRAME_MS);
    ui.touch_move(1, 50.0, 30.0);
    let events = ui.touch_end(1, 50.0, 30.0);
    assert!(events.iter().all(|e| e.kind != EventKind::Click));
    assert_eq!(top_of(&ui, 10), -60.0, "content follows the finger");
}

#[test]
fn a_fling_keeps_scrolling_after_release_and_stops() {
    let mut ui = list();
    ui.touch_start(1, 50.0, 90.0);
    for step in 1..=4 {
        ui.touch_move(1, 50.0, 90.0 - step as f32 * 15.0);
        ui.advance(FRAME_MS);
    }
    ui.touch_end(1, 50.0, 30.0);
    let released = top_of(&ui, 10);
    for _ in 0..10 {
        ui.advance(FRAME_MS);
    }
    assert!(
        top_of(&ui, 10) < released - 20.0,
        "kept moving after release"
    );
    for _ in 0..600 {
        ui.advance(FRAME_MS);
    }
    assert!(!ui.animating());
}

#[test]
fn a_second_finger_is_ignored() {
    let mut ui = list();
    ui.touch_start(1, 50.0, 20.0);
    assert!(ui.touch_start(2, 50.0, 60.0).is_empty());
    assert!(ui.touch_end(2, 50.0, 60.0).is_empty());
}

#[test]
fn a_tap_on_a_moving_list_only_stops_it() {
    let mut ui = list();
    ui.touch_start(1, 50.0, 90.0);
    ui.touch_move(1, 50.0, 10.0);
    ui.touch_end(1, 50.0, 10.0);
    ui.advance(FRAME_MS);
    assert!(ui.animating());
    ui.touch_start(2, 50.0, 50.0);
    let events = ui.touch_end(2, 50.0, 50.0);
    assert!(events.iter().all(|e| e.kind != EventKind::Click));
    assert!(!ui.animating());
}
