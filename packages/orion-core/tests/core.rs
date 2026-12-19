use orion_core::{DrawItem, EventKind, StyleSheet, Ui};

const FONT: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "root" }],
      "declarations": [["display", "flex"], ["align-items", "center"], ["justify-content", "center"]] },
    { "selector": [{ "classes": ["panel"] }],
      "declarations": [["display", "flex"], ["flex-direction", "column"], ["row-gap", {"px": 10}],
                       ["padding-top", {"px": 20}], ["padding-right", {"px": 20}],
                       ["padding-bottom", {"px": 20}], ["padding-left", {"px": 20}],
                       ["background-color", {"color": [0.1, 0.1, 0.2, 1]}], ["border-radius", {"px": 8}]] },
    { "selector": [{ "classes": ["panel"] }, { "tag": "button", "combinator": "child" }],
      "declarations": [["width", {"px": 120}], ["height", {"px": 40}],
                       ["background-color", {"color": [0.2, 0.4, 0.9, 1]}]] },
    { "selector": [{ "tag": "button", "pseudo": ["hover"] }],
      "declarations": [["background-color", {"color": [1, 0, 0, 1]}]] },
    { "selector": [{ "tag": "span" }],
      "declarations": [["color", {"color": [1, 1, 1, 1]}], ["font-size", {"px": 20}]] }
  ]
}"#;

fn counter_ui() -> Ui {
    let mut ui = Ui::new();
    ui.add_font(FONT).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    ui.apply_ops(
        r#"[["c",1,"div"],["a",1,"class","panel"],
            ["c",2,"span"],["t",3,"Count: "],["t",4,"0"],["i",2,3,null],["i",2,4,null],
            ["c",5,"button"],["t",6,"+1"],["i",5,6,null],
            ["i",1,2,null],["i",1,5,null],["i",0,1,null]]"#,
    )
    .unwrap();
    assert!(ui.update());
    ui
}

#[test]
fn lays_out_a_centered_flex_column() {
    let ui = counter_ui();
    let panel = ui.node_box(1).unwrap();
    let button = ui.node_box(5).unwrap();
    assert_eq!(button[2..], [120.0, 40.0]);
    assert!(
        (panel[0] + panel[2] / 2.0 - 200.0).abs() <= 1.0,
        "panel centered horizontally: {panel:?}"
    );
    assert!(
        (panel[1] + panel[3] / 2.0 - 150.0).abs() <= 1.0,
        "panel centered vertically: {panel:?}"
    );
    let span = ui.node_box(2).unwrap();
    assert!(span[3] > 20.0 && span[3] < 30.0, "one text line: {span:?}");
    assert_eq!(ui.text_content(2).as_deref(), Some("Count: 0"));
}

#[test]
fn paints_backgrounds_then_glyphs() {
    let mut ui = counter_ui();
    let list = ui.display_list();
    let rects = list
        .items
        .iter()
        .filter(|i| matches!(i, DrawItem::Rect { .. }))
        .count();
    let glyphs = list
        .items
        .iter()
        .filter(|i| matches!(i, DrawItem::Glyph { .. }))
        .count();
    assert_eq!(rects, 2);
    assert_eq!(glyphs, "Count:0+1".len());
    assert!(!ui.take_glyph_uploads().is_empty());
    assert!(!ui.update(), "nothing changed, no work");
}

#[test]
fn click_targets_the_common_ancestor_and_hover_restyles() {
    let mut ui = counter_ui();
    let b = ui.node_box(5).unwrap();
    let (x, y) = (b[0] + 10.0, b[1] + 10.0);
    ui.pointer_move(x, y);
    assert!(ui.update(), "hover rule changes the button color");
    let hovered = ui
        .display_list()
        .items
        .iter()
        .any(|i| matches!(i, DrawItem::Rect { color, .. } if color[0] == 1.0));
    assert!(hovered);
    let down = ui.pointer_down(x, y);
    assert_eq!(down[0].kind, EventKind::PointerDown);
    let up = ui.pointer_up(x, y);
    let click = up.iter().find(|e| e.kind == EventKind::Click).unwrap();
    assert_eq!(click.target, 5);
}

#[test]
fn text_updates_and_removal_free_nodes() {
    let mut ui = counter_ui();
    ui.apply_ops(r#"[["s",4,"12345"]]"#).unwrap();
    ui.update();
    assert_eq!(ui.text_content(2).as_deref(), Some("Count: 12345"));
    let before = ui.node_count();
    ui.apply_ops(r#"[["r",1,5]]"#).unwrap();
    assert_eq!(ui.node_count(), before - 2);
    assert!(ui.apply_ops(r#"[["s",6,"gone"]]"#).is_err());
}

#[test]
fn replacing_a_style_sheet_keeps_the_tree() {
    let mut ui = counter_ui();
    let nodes = ui.node_count();
    let recolored = STYLES.replace("[0.1, 0.1, 0.2, 1]", "[0, 1, 0, 1]");
    ui.apply_ops(&format!(r#"[["S","app.css",{recolored}]]"#))
        .unwrap();
    ui.update();
    assert_eq!(ui.node_count(), nodes);
    let green = ui
        .display_list()
        .items
        .iter()
        .any(|i| matches!(i, DrawItem::Rect { color, .. } if *color == [0.0, 1.0, 0.0, 1.0]));
    assert!(green);
}

#[test]
fn rejects_bad_tables_and_ops() {
    assert!(StyleSheet::from_json(r#"{"version": 9, "rules": []}"#).is_err());
    assert!(
        StyleSheet::from_json(
            r#"{"version": 0, "rules": [{"selector": [{}], "declarations": [["float", "left"]]}]}"#
        )
        .is_err()
    );
    let mut ui = Ui::new();
    assert!(ui.apply_ops(r#"[["i",0,99,null]]"#).is_err());
    assert!(
        ui.apply_ops(r#"[["c",0,"div"]]"#).is_err(),
        "root id is taken"
    );
}
