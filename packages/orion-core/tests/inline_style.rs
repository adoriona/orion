use orion_core::{DrawItem, StyleSheet, Ui};
use serde_json::Value;

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "classes": ["track"] }],
      "declarations": [["width", {"px": 200}], ["height", {"px": 20}]] },
    { "selector": [{ "classes": ["fill"] }],
      "declarations": [["width", {"px": 50}], ["height", {"px": 20}], ["opacity", 0.5],
                       ["background-color", {"color": [1, 0, 0, 1]}]] },
    { "selector": [{ "classes": ["slow"] }],
      "declarations": [["transition-property", {"list": ["all"]}],
                       ["transition-duration", {"list": [{"ms": 100}]}],
                       ["transition-timing-function", {"list": [{"bezier": [0, 0, 1, 1]}]}]] },
    { "selector": [{ "classes": ["wide"] }], "declarations": [["width", {"px": 80}]] },
    { "selector": [{ "classes": ["seen"] }], "declarations": [["opacity", 1]] }
  ]
}"#;
const FILL: u32 = 2;

fn screen() -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    apply(
        &mut ui,
        r#"["c",1,"div"],["a",1,"class","track"],["c",2,"div"],["a",2,"class","fill"],
           ["i",0,1,null],["i",1,2,null]"#,
    );
    ui
}

fn apply(ui: &mut Ui, ops: &str) {
    ui.apply_ops(&format!("[{ops}]")).unwrap();
    ui.update();
}

fn fill(ui: &Ui) -> ([f32; 4], f32) {
    let rect = ui.display_list().items.iter().find_map(|item| match item {
        DrawItem::Rect { color, .. } => Some(color[3]),
        _ => None,
    });
    (ui.node_box(FILL).unwrap(), rect.unwrap())
}

#[test]
fn an_own_value_wins_over_the_rules_until_it_is_taken_out() {
    let mut ui = screen();
    apply(&mut ui, r#"["y",2,"width",{"pct":25}],["y",2,"opacity",1]"#);
    assert_eq!(fill(&ui), ([0.0, 0.0, 50.0, 20.0], 1.0));
    apply(
        &mut ui,
        r#"["y",2,"width",{"pct":75}],["a",2,"class","fill wide"]"#,
    );
    assert_eq!(fill(&ui), ([0.0, 0.0, 150.0, 20.0], 1.0));
    apply(&mut ui, r#"["y",2,"width",null],["y",2,"opacity",null]"#);
    assert_eq!(fill(&ui), ([0.0, 0.0, 80.0, 20.0], 0.5));
}

#[test]
fn only_what_reaches_the_layout_runs_it() {
    let mut ui = screen();
    let start = ui.layout_passes();
    apply(
        &mut ui,
        r#"["y",2,"transform",{"translate":[{"px":10},{"pct":50}]}],["y",2,"opacity",0.25]"#,
    );
    assert_eq!(fill(&ui), ([10.0, 10.0, 50.0, 20.0], 0.25));
    apply(
        &mut ui,
        r#"["y",2,"opacity",null],["a",2,"class","fill seen"]"#,
    );
    assert_eq!(fill(&ui).1, 1.0);
    assert_eq!(ui.layout_passes(), start);
    apply(&mut ui, r#"["y",2,"left",{"px":4}]"#);
    assert_eq!(ui.layout_passes(), start + 1);
    assert_eq!(fill(&ui).0[0], 14.0);
}

#[test]
fn own_values_use_the_transitions_of_the_rules() {
    let mut ui = screen();
    apply(&mut ui, r#"["a",2,"class","fill slow"]"#);
    apply(
        &mut ui,
        r#"["y",2,"transform",{"translate":[{"px":40},{"px":0}]}]"#,
    );
    ui.advance(50.0);
    ui.update();
    assert!((fill(&ui).0[0] - 20.0).abs() < 1e-3);
}

/// The browser preview reads the same table: each box is inside the one before it.
const FONT_SIZES: &str = include_str!("inline_font_sizes.json");

#[test]
fn an_own_font_size_reaches_the_boxes_inside() {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    let sheet = r#"{ "version": 0, "rules": [
        { "selector": [{ "tag": "div" }], "declarations": [["width", {"em": 1}], ["height", {"em": 1}]] }]}"#;
    ui.set_style_sheet("app.css", StyleSheet::from_json(sheet).unwrap());
    let levels: Vec<Value> = serde_json::from_str(FONT_SIZES).unwrap();
    for (id, level) in (1..).zip(&levels) {
        let parent = id - 1;
        let value = &level["value"];
        apply(
            &mut ui,
            &format!(r#"["c",{id},"div"],["y",{id},"font-size",{value}],["i",{parent},{id},null]"#),
        );
    }
    let width = |ui: &Ui, id: u32| f64::from(ui.node_box(id).unwrap()[2]);
    for (id, level) in (1..).zip(&levels) {
        assert_eq!(width(&ui, id), level["size"].as_f64().unwrap(), "{level}");
    }
    apply(&mut ui, r#"["y",1,"font-size",{"px":48}]"#);
    assert_eq!([2, 3, 4].map(|id| width(&ui, id)), [72.0, 36.0, 32.0]);
}

#[test]
fn an_own_layer_needs_no_rule_with_one() {
    let mut ui = screen();
    apply(
        &mut ui,
        r#"["c",3,"div"],["a",3,"class","fill"],["y",3,"position","absolute"],["i",1,3,2]"#,
    );
    let top = |ui: &mut Ui| ui.element_at(10.0, 10.0);
    assert_eq!(top(&mut ui), Some(FILL));
    apply(&mut ui, r#"["y",3,"z-index",1]"#);
    assert_eq!(top(&mut ui), Some(3));
    apply(&mut ui, r#"["y",2,"z-index",2]"#);
    assert_eq!(top(&mut ui), Some(FILL));
    apply(&mut ui, r#"["y",2,"z-index","auto"]"#);
    assert_eq!(top(&mut ui), Some(3));
}

#[test]
fn bad_styles_say_what_is_wrong() {
    let mut ui = screen();
    let mut error = |ops: &str| ui.apply_ops(ops).unwrap_err().to_string();
    assert!(error(r#"[["y",2,"float","left"]]"#).contains("unsupported property"));
    assert!(error(r#"[["y",2,"width",true]]"#).contains("bad value for width"));
    assert!(error(r#"[["y",9,"width",null]]"#).contains("unknown node 9"));
    assert!(error(r#"[["t",3,"hi"],["y",3,"width",null]]"#).contains("only exists on elements"));
}
