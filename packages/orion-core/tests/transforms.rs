use orion_core::{DisplayList, DrawItem, ROOT_ID, StyleSheet, Turn, Ui};

const BOX: u32 = 1;
const CHILD: u32 = 2;
const SIZE: &str = r#"["width", {"px": 100}], ["height", {"px": 40}],
    ["background-color", {"color": [0, 0, 1, 1]}]"#;

/// A 100 x 40 box at 50, 60 with a 20 x 20 child in its corner.
fn ui_with(transform: &str, rest: &str, child: &str) -> Ui {
    let sheet = format!(
        r#"{{ "version": 0, "rules": [
          {{ "selector": [{{ "classes": ["box"] }}], "declarations": [{SIZE},
            ["position", "absolute"], ["left", {{"px": 50}}], ["top", {{"px": 60}}],
            ["transform", {transform}] {rest}] }},
          {{ "selector": [{{ "classes": ["child"] }}], "declarations": [
            ["width", {{"px": 20}}], ["height", {{"px": 20}}],
            ["background-color", {{"color": [1, 0, 0, 1]}}] {child}] }}
        ] }}"#
    );
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(&sheet).unwrap());
    ui.apply_ops(
        r#"[["c",1,"div"],["a",1,"class","box"],["i",0,1,null],
            ["c",2,"div"],["a",2,"class","child"],["i",1,2,null]]"#,
    )
    .unwrap();
    ui.update();
    ui
}

fn rects(list: &DisplayList) -> Vec<([f32; 4], Option<&Turn>)> {
    let placed = list.placed().filter_map(|(item, turn)| match item {
        DrawItem::Rect { rect, .. } => Some((*rect, turn)),
        _ => None,
    });
    placed.collect()
}

fn assert_close(found: &[f32], wanted: &[f32]) {
    let near = |(a, b): (&f32, &f32)| (a - b).abs() < 0.01;
    let same = found.len() == wanted.len() && found.iter().zip(wanted).all(near);
    assert!(same, "{found:?} is not {wanted:?}");
}

#[test]
fn a_scale_grows_the_box_and_what_is_in_it_around_the_centre() {
    let mut ui = ui_with(r#"{"list": [{"call": ["scale", 2, 0.5]}]}"#, "", "");
    assert_close(&ui.node_box(BOX).unwrap(), &[0.0, 70.0, 200.0, 20.0]);
    assert_close(&ui.node_box(CHILD).unwrap(), &[0.0, 70.0, 40.0, 10.0]);
    assert_eq!(ui.element_at(20.0, 75.0), Some(CHILD));
    assert_eq!(ui.element_at(190.0, 85.0), Some(BOX));
    assert_eq!(ui.element_at(100.0, 65.0), Some(ROOT_ID));
}

#[test]
fn an_even_scale_is_drawn_without_a_turn() {
    let ui = ui_with(
        r#"{"list": [{"call": ["scale", 2, 2]}]}"#,
        r#", ["transform-origin", {"list": [{"pct": 0}, {"pct": 0}]}]"#,
        "",
    );
    let list = ui.display_list();
    assert!(list.turns.is_empty());
    let found: Vec<[f32; 4]> = rects(list).into_iter().map(|(rect, _)| rect).collect();
    assert_close(&found[0], &[50.0, 60.0, 200.0, 80.0]);
    assert_close(&found[1], &[50.0, 60.0, 40.0, 40.0]);
}

#[test]
fn a_rotation_turns_the_subtree_and_its_hits() {
    let mut ui = ui_with(r#"{"list": [{"call": ["rotate", 90]}]}"#, "", "");
    assert_close(&ui.node_box(BOX).unwrap(), &[80.0, 30.0, 40.0, 100.0]);
    assert_close(&ui.node_box(CHILD).unwrap(), &[100.0, 30.0, 20.0, 20.0]);
    assert_eq!(ui.element_at(110.0, 40.0), Some(CHILD));
    assert_eq!(ui.element_at(90.0, 120.0), Some(BOX));
    assert_eq!(
        ui.element_at(55.0, 80.0),
        Some(ROOT_ID),
        "where it was before"
    );
    let list = ui.display_list();
    assert_eq!(list.turns.len(), 1);
    for (rect, turn) in rects(list) {
        let turn = turn.expect("both are in the turn");
        let corner = turn.matrix.map([rect[0], rect[1]]);
        assert_close(&corner, &[120.0, 30.0]);
    }
}

#[test]
fn functions_apply_from_right_to_left() {
    let moved = r#"{"translate": [{"px": 100}, {"px": 0}]}"#;
    let turned = r#"{"call": ["rotate", 90]}"#;
    let first_turned = ui_with(&format!(r#"{{"list": [{moved}, {turned}]}}"#), "", "");
    assert_close(
        &first_turned.node_box(BOX).unwrap(),
        &[180.0, 30.0, 40.0, 100.0],
    );
    let first_moved = ui_with(&format!(r#"{{"list": [{turned}, {moved}]}}"#), "", "");
    assert_close(
        &first_moved.node_box(BOX).unwrap(),
        &[80.0, 130.0, 40.0, 100.0],
    );
}

#[test]
fn turns_nest_and_what_follows_is_straight_again() {
    let turned = r#"{"list": [{"call": ["rotate", 45]}]}"#;
    let mut ui = ui_with(turned, "", &format!(r#", ["transform", {turned}]"#));
    ui.apply_ops(
        r#"[["c",3,"div"],["a",3,"class","child"],["i",0,3,null],["y",3,"transform",null],
            ["y",3,"transform",{"translate":[{"px":0},{"px":0}]}]]"#,
    )
    .unwrap();
    ui.update();
    let found = rects(ui.display_list());
    assert_eq!(found.len(), 3);
    assert!(found[2].1.is_none(), "the sibling is outside");
    let child = found[1].1.unwrap().matrix.linear;
    assert_close(&child, &[0.0, 1.0, -1.0, 0.0]);
}

#[test]
fn a_box_scaled_to_nothing_is_neither_drawn_nor_hit() {
    let mut ui = ui_with(r#"{"list": [{"call": ["scale", 0, 1]}]}"#, "", "");
    assert!(ui.display_list().items.is_empty());
    assert_eq!(ui.element_at(100.0, 80.0), Some(ROOT_ID));
}

#[test]
fn a_transition_goes_through_each_function() {
    let transition = r#", ["transition-property", {"list": ["transform"]}],
        ["transition-duration", {"list": [{"ms": 100}]}],
        ["transition-timing-function", {"list": [{"bezier": [0, 0, 1, 1]}]}]"#;
    let mut ui = ui_with(r#"{"list": [{"call": ["rotate", 0]}]}"#, transition, "");
    let half_turn = r#"[["y",1,"transform",{"list":[{"call":["rotate",180]}]}]]"#;
    ui.apply_ops(half_turn).unwrap();
    ui.update();
    ui.advance(50.0);
    ui.update();
    assert_close(&ui.node_box(BOX).unwrap(), &[80.0, 30.0, 40.0, 100.0]);
    ui.advance(60.0);
    ui.update();
    assert!(!ui.animating());
    assert_close(&ui.node_box(BOX).unwrap(), &[50.0, 60.0, 100.0, 40.0]);
}

#[test]
fn a_turned_box_that_clips_cuts_its_children_and_their_hits() {
    let overflow = r#", ["overflow-x", "hidden"], ["overflow-y", "hidden"]"#;
    let far = r#", ["position", "absolute"], ["left", {"px": 90}]"#;
    let mut ui = ui_with(r#"{"list": [{"call": ["rotate", 90]}]}"#, overflow, far);
    assert_eq!(ui.element_at(110.0, 125.0), Some(CHILD));
    assert_eq!(
        ui.element_at(110.0, 135.0),
        Some(ROOT_ID),
        "beyond the edge"
    );
}
