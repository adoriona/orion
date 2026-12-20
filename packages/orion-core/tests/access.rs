use orion_core::{AccessNode, StyleSheet, Ui};

const LATIN: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "root" }],
      "declarations": [["display", "flex"], ["flex-direction", "column"], ["align-items", "flex-start"]] },
    { "selector": [{ "classes": ["title"] }], "declarations": [["font-size", {"px": 20}]] },
    { "selector": [{ "classes": ["gone"] }], "declarations": [["display", "none"]] }
  ]
}"#;

const OPS: &str = r#"[
  ["c",1,"h2"],["t",2,"Settings"],["i",1,2,null],["a",1,"class","title"],["i",0,1,null],
  ["c",3,"div"],["a",3,"id","volume-label"],["t",4,"Volume"],["i",3,4,null],["i",0,3,null],
  ["c",5,"div"],["a",5,"role","slider"],["a",5,"tabindex","0"],["a",5,"aria-labelledby","volume-label"],
  ["a",5,"aria-valuenow","70"],["a",5,"aria-valuemin","0"],["a",5,"aria-valuemax","100"],["i",0,5,null],
  ["c",6,"button"],["a",6,"role","switch"],["a",6,"aria-checked","true"],
  ["c",7,"span"],["t",8,"Music"],["i",7,8,null],["i",6,7,null],["i",0,6,null],
  ["c",9,"input"],["a",9,"placeholder","Your name"],["a",9,"value","Ana"],["i",0,9,null],
  ["c",10,"img"],["a",10,"alt","Coin"],["i",0,10,null],
  ["c",11,"button"],["a",11,"class","gone"],["t",12,"Hidden"],["i",11,12,null],["i",0,11,null],
  ["c",13,"div"],["a",13,"aria-hidden","true"],["t",14,"Decor"],["i",13,14,null],["i",0,13,null],
  ["c",15,"div"],["i",0,15,null],
  ["f",6]
]"#;

fn ui() -> Ui {
    let mut ui = Ui::new();
    ui.add_font(LATIN).unwrap();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    ui.apply_ops(OPS).unwrap();
    ui.update();
    ui
}

fn node(tree: &[AccessNode], id: u32) -> &AccessNode {
    tree.iter().find(|n| n.id == id).unwrap()
}

#[test]
fn roles_names_and_values_come_from_tags_and_aria() {
    let tree = ui().accessibility_tree();
    let summary: Vec<(u32, &str, &str)> = tree
        .iter()
        .map(|n| (n.id, n.role.as_str(), n.name.as_str()))
        .collect();
    assert_eq!(
        summary,
        [
            (1, "heading", "Settings"),
            (3, "text", "Volume"),
            (5, "slider", "Volume"),
            (6, "switch", "Music"),
            (9, "textbox", "Your name"),
            (10, "img", "Coin"),
        ],
        "hidden, aria-hidden, empty and inner text nodes are left out"
    );
    let tree = ui().accessibility_tree();
    assert_eq!(node(&tree, 1).level, Some(2));
    assert_eq!(node(&tree, 5).value.as_deref(), Some("70"));
    assert_eq!(node(&tree, 5).range, Some([0.0, 100.0]));
    assert_eq!(node(&tree, 9).value.as_deref(), Some("Ana"));
}

#[test]
fn states_follow_focus_and_aria() {
    let mut ui = ui();
    let tree = ui.accessibility_tree();
    let switch = node(&tree, 6);
    assert!(switch.focused && switch.focusable && !switch.disabled);
    assert_eq!(switch.states, [("checked".to_owned(), "true".to_owned())]);
    assert!(!node(&tree, 3).focusable);
    ui.apply_ops(r#"[["a",6,"disabled",""],["a",6,"aria-checked","false"]]"#)
        .unwrap();
    let tree = ui.accessibility_tree();
    assert!(node(&tree, 6).disabled);
    assert_eq!(node(&tree, 6).states[0].1, "false");
}

#[test]
fn bounds_match_layout_and_json_is_flat() {
    let mut ui = ui();
    let tree = ui.accessibility_tree();
    assert_eq!(Some(node(&tree, 9).bounds), ui.node_box(9));
    let json: serde_json::Value = serde_json::from_str(&ui.accessibility_json()).unwrap();
    assert_eq!(json[0]["role"], "heading");
    assert_eq!(json[0]["parent"], serde_json::Value::Null);
    assert!(json[1].get("value").is_none(), "empty fields are left out");
}

#[test]
fn text_scale_grows_pixel_and_default_font_sizes() {
    let mut ui = ui();
    let title = ui.node_box(1).unwrap()[3];
    let field = ui.node_box(9).unwrap();
    ui.set_text_scale(2.0);
    ui.update();
    assert!((ui.node_box(1).unwrap()[3] - 2.0 * title).abs() < 1.0);
    let scaled = ui.node_box(9).unwrap();
    assert!(scaled[2] > 1.9 * field[2], "em widths follow the font size");
    ui.set_text_scale(10.0);
    ui.update();
    assert!(ui.node_box(1).unwrap()[3] < 4.0 * title, "clamped to 3x");
}
