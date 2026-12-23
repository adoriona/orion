use orion_core::{DrawItem, NodeId, StyleSheet, Ui};

const RED: f32 = 1.0;
const CENTRE: [f32; 2] = [20.0, 20.0];

/// Boxes of 40 px, all in the same place; the red of each one says which it is.
fn stack(rules: &[(&str, &str)], ops: &str) -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(100.0, 100.0, 1.0);
    let mut table = vec![
        r#"{"selector": [{"tag": "div"}], "declarations": [["position", "absolute"],
             ["left", {"px": 0}], ["top", {"px": 0}], ["width", {"px": 40}], ["height", {"px": 40}]]}"#
            .to_owned(),
    ];
    for (class, declarations) in rules {
        table.push(format!(
            r#"{{"selector": [{{"classes": ["{class}"]}}], "declarations": [{declarations}]}}"#
        ));
    }
    let table = format!(r#"{{"version": 0, "rules": [{}]}}"#, table.join(","));
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    ui.apply_ops(ops).unwrap();
    ui.update();
    ui
}

fn shade(red: f32) -> String {
    format!(r#"["background-color", {{"color": [{red}, 0, 0, 1]}}]"#)
}

fn painted(ui: &Ui) -> Vec<f32> {
    let items = ui.display_list().items.iter();
    items
        .filter_map(|item| match item {
            DrawItem::Rect { color, .. } if color[3] > 0.0 => Some(color[0]),
            _ => None,
        })
        .collect()
}

fn top(ui: &mut Ui) -> Option<NodeId> {
    ui.element_at(CENTRE[0], CENTRE[1])
}

const THREE: &str = r#"[
    ["c",1,"div"],["a",1,"class","a"],["i",0,1,null],
    ["c",2,"div"],["a",2,"class","b"],["i",0,2,null],
    ["c",3,"div"],["a",3,"class","c"],["i",0,3,null]]"#;

#[test]
fn boxes_pile_up_by_level_then_by_tree_order() {
    let a = shade(RED) + r#", ["z-index", 2]"#;
    let c = shade(0.25) + r#", ["z-index", -1]"#;
    let mut ui = stack(&[("a", &a), ("b", &shade(0.5)), ("c", &c)], THREE);
    assert_eq!(painted(&ui), [0.25, 0.5, RED]);
    assert_eq!(top(&mut ui), Some(1));
}

#[test]
fn a_deep_box_rises_over_the_brother_of_its_parent() {
    let ops = r#"[
        ["c",1,"div"],["a",1,"class","a"],["i",0,1,null],
        ["c",2,"div"],["a",2,"class","b"],["i",1,2,null],
        ["c",3,"div"],["a",3,"class","c"],["i",0,3,null]]"#;
    let b = shade(0.5) + r#", ["z-index", 1]"#;
    let mut free = stack(&[("a", &shade(RED)), ("b", &b), ("c", &shade(0.25))], ops);
    assert_eq!(painted(&free), [RED, 0.25, 0.5]);
    assert_eq!(top(&mut free), Some(2));

    let held = shade(RED) + r#", ["z-index", 0]"#;
    let mut held = stack(&[("a", &held), ("b", &b), ("c", &shade(0.25))], ops);
    assert_eq!(painted(&held), [RED, 0.5, 0.25]);
    assert_eq!(top(&mut held), Some(3));
}

#[test]
fn opacity_holds_the_layers_of_what_is_inside() {
    let ops = r#"[
        ["c",1,"div"],["a",1,"class","a"],["i",0,1,null],
        ["c",2,"div"],["a",2,"class","b"],["i",1,2,null],
        ["c",3,"div"],["a",3,"class","c"],["i",0,3,null]]"#;
    let a = shade(RED) + r#", ["opacity", 0.5]"#;
    let b = shade(0.5) + r#", ["z-index", 1]"#;
    let ui = stack(&[("a", &a), ("b", &b), ("c", &shade(0.25))], ops);
    assert_eq!(painted(&ui), [RED, 0.5, 0.25]);
}

#[test]
fn a_raised_box_is_still_cut_by_what_scrolls_it() {
    let ops = r#"[
        ["c",1,"div"],["a",1,"class","a"],["i",0,1,null],
        ["c",2,"div"],["a",2,"class","b"],["i",1,2,null]]"#;
    let a = shade(RED) + r#", ["overflow-x", "hidden"], ["overflow-y", "hidden"]"#;
    let b = shade(0.5) + r#", ["z-index", 1], ["left", {"px": 30}]"#;
    let mut ui = stack(&[("a", &a), ("b", &b)], ops);
    let Some(DrawItem::Rect { clip, .. }) = ui.display_list().items.last() else {
        panic!("the raised box is painted");
    };
    assert_eq!(*clip, [0.0, 0.0, 40.0, 40.0]);
    assert_eq!(ui.element_at(35.0, 20.0), Some(2));
    assert_ne!(ui.element_at(50.0, 20.0), Some(2));
}
