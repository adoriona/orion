use orion_core::{DrawItem, ROOT_ID, StyleSheet, Ui};

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "classes": ["box"] }],
      "declarations": [["width", {"px": 100}], ["height", {"px": 40}],
                       ["background-color", {"color": [0, 0, 1, 1]}], ["opacity", 0.2],
                       ["transition-property", {"list": ["opacity", "transform"]}],
                       ["transition-duration", {"list": [{"ms": 100}]}],
                       ["transition-timing-function", {"list": [{"bezier": [0, 0, 1, 1]}]}]] },
    { "selector": [{ "classes": ["on"] }],
      "declarations": [["opacity", 1], ["transform", {"translate": [{"px": 10}, {"pct": 50}]}]] },
    { "selector": [{ "classes": ["late"] }],
      "declarations": [["transition-delay", {"list": [{"ms": 40}]}]] }
  ]
}"#;

const FRAME_MS: f32 = 1000.0 / 60.0;
const BOX: u32 = 1;

fn ui_with(class: &str) -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let ops = format!(r#"[["c",1,"div"],["a",1,"class","{class}"],["i",0,1,null]]"#);
    ui.apply_ops(&ops).unwrap();
    ui.update();
    ui
}

fn set_class(ui: &mut Ui, class: &str) {
    ui.apply_ops(&format!(r#"[["a",1,"class","{class}"]]"#))
        .unwrap();
    ui.update();
}

fn step(ui: &mut Ui, ms: f32) {
    ui.advance(ms);
    ui.update();
}

fn box_alpha(ui: &Ui) -> f32 {
    ui.display_list()
        .items
        .iter()
        .find_map(|item| match item {
            DrawItem::Rect { color, .. } => Some(color[3]),
            _ => None,
        })
        .unwrap()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn opacity_eases_to_the_new_value() {
    let mut ui = ui_with("box");
    set_class(&mut ui, "box on");
    assert!(close(box_alpha(&ui), 0.2), "starts from the old value");
    assert!(ui.animating());
    step(&mut ui, 50.0);
    assert!(close(box_alpha(&ui), 0.6), "{}", box_alpha(&ui));
    step(&mut ui, 60.0);
    assert!(close(box_alpha(&ui), 1.0));
    assert!(!ui.animating());
}

#[test]
fn a_new_target_starts_from_the_value_on_screen() {
    let mut ui = ui_with("box");
    set_class(&mut ui, "box on");
    step(&mut ui, 50.0);
    set_class(&mut ui, "box");
    assert!(close(box_alpha(&ui), 0.6));
    step(&mut ui, 50.0);
    assert!(close(box_alpha(&ui), 0.4), "{}", box_alpha(&ui));
}

#[test]
fn an_unrelated_restyle_keeps_the_transition_running() {
    let mut ui = ui_with("box");
    set_class(&mut ui, "box on");
    step(&mut ui, 50.0);
    set_class(&mut ui, "on box");
    assert!(close(box_alpha(&ui), 0.6));
    step(&mut ui, 25.0);
    assert!(close(box_alpha(&ui), 0.8), "{}", box_alpha(&ui));
}

#[test]
fn the_first_style_never_transitions() {
    let ui = ui_with("box on");
    assert!(close(box_alpha(&ui), 1.0));
    assert!(!ui.animating());
}

#[test]
fn a_delay_holds_the_old_value() {
    let mut ui = ui_with("box late");
    set_class(&mut ui, "box late on");
    step(&mut ui, 30.0);
    assert!(close(box_alpha(&ui), 0.2));
    step(&mut ui, 60.0);
    assert!(close(box_alpha(&ui), 0.6), "{}", box_alpha(&ui));
}

#[test]
fn reduced_motion_jumps_to_the_end() {
    let mut ui = ui_with("box");
    set_class(&mut ui, "box on");
    ui.set_reduced_motion(true);
    ui.update();
    assert!(close(box_alpha(&ui), 1.0));
    assert!(!ui.animating());
    set_class(&mut ui, "box");
    assert!(close(box_alpha(&ui), 0.2));
    assert!(!ui.animating());
}

#[test]
fn translate_moves_paint_hits_and_boxes() {
    let mut ui = ui_with("box");
    set_class(&mut ui, "box on");
    let start = ui.node_box(BOX).unwrap();
    assert_eq!([start[0], start[1]], [0.0, 0.0]);
    while ui.animating() {
        step(&mut ui, FRAME_MS);
    }
    let end = ui.node_box(BOX).unwrap();
    assert_eq!([end[0], end[1]], [10.0, 20.0], "50% of the box height");
    assert_eq!(ui.element_at(5.0, 5.0), Some(ROOT_ID));
    assert_eq!(ui.element_at(105.0, 55.0), Some(BOX));
    let rect = ui
        .display_list()
        .items
        .iter()
        .find_map(|item| match item {
            DrawItem::Rect { rect, .. } => Some(*rect),
            _ => None,
        })
        .unwrap();
    assert_eq!([rect[0], rect[1]], [10.0, 20.0]);
}
