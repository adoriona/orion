use orion_core::{StyleSheet, Ui};

const SIDE: f32 = 40.0;

/// A 200 px wide grid whose cells take their classes from `cells`.
fn grid(container: &str, rules: &str, cells: &[&str]) -> Vec<[f32; 4]> {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    let table = format!(
        r#"{{"version": 0, "rules": [
          {{"selector": [{{"tag": "root"}}],
            "declarations": [["display", "flex"], ["align-items", "flex-start"]]}},
          {{"selector": [{{"classes": ["grid"]}}],
            "declarations": [["display", "grid"], ["width", {{"px": 200}}], {container}]}},
          {{"selector": [{{"classes": ["cell"]}}],
            "declarations": [["min-width", {{"px": 10}}], ["height", {{"px": {SIDE}}}]]}}
          {rules}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    let mut ops = vec![r#"["c",1,"div"],["a",1,"class","grid"],["i",0,1,null]"#.to_owned()];
    for (id, class) in (10..).zip(cells) {
        ops.push(format!(
            r#"["c",{id},"div"],["a",{id},"class","cell {class}"],["i",1,{id},null]"#
        ));
    }
    ui.apply_ops(&format!("[{}]", ops.join(","))).unwrap();
    ui.update();
    (10..)
        .take(cells.len())
        .map(|id| ui.node_box(id).unwrap())
        .collect()
}

fn rule(class: &str, declarations: &str) -> String {
    format!(r#", {{"selector": [{{"classes": ["{class}"]}}], "declarations": [{declarations}]}}"#)
}

fn lefts(boxes: &[[f32; 4]]) -> Vec<f32> {
    boxes.iter().map(|b| b[0]).collect()
}

#[test]
fn tracks_share_the_free_space() {
    let boxes = grid(
        r#"["grid-template-columns", {"list": [{"px": 50}, {"fr": 1}, {"fr": 2}]}]"#,
        "",
        &["", "", "", ""],
    );
    assert_eq!(lefts(&boxes), [0.0, 50.0, 100.0, 0.0]);
    assert_eq!(boxes[2][2], 100.0);
    assert_eq!(boxes[3][1], SIDE);
}

#[test]
fn repeat_fills_the_row_with_as_many_tracks_as_fit() {
    let tracks = r#"{"list": [{"call": ["minmax", {"px": 60}, {"fr": 1}]}]}"#;
    let boxes = grid(
        &format!(
            r#"["grid-template-columns", {{"list": [{{"call": ["repeat", "auto-fill", {tracks}]}}]}}],
               ["column-gap", {{"px": 10}}]"#
        ),
        "",
        &["", "", "", ""],
    );
    assert_eq!(lefts(&boxes), [0.0, 70.0, 140.0, 0.0]);
    assert_eq!(boxes[0][2], 60.0);
}

#[test]
fn a_cell_spans_and_a_later_one_takes_a_line() {
    let boxes = grid(
        r#"["grid-template-columns", {"list": [{"call": ["repeat", 4, {"list": [{"fr": 1}]}]}]}],
           ["grid-auto-rows", {"list": [{"px": 60}]}]"#,
        &(rule("wide", r#"["grid-column-end", {"call": ["span", 2]}]"#)
            + &rule(
                "last",
                r#"["grid-column-start", -2], ["grid-row-start", 2]"#,
            )),
        &["wide", "", "last"],
    );
    assert_eq!(boxes[0][2], 100.0);
    assert_eq!(boxes[1][0], 100.0);
    assert_eq!(boxes[2][..2], [150.0, 60.0]);
}

#[test]
fn cells_flow_by_columns_and_align_in_their_area() {
    let boxes = grid(
        r#"["grid-template-rows", {"list": [{"px": 50}, {"px": 50}]}],
           ["grid-auto-columns", {"list": [{"px": 80}]}],
           ["grid-auto-flow", "column"], ["justify-items", "center"]"#,
        &(rule("cell", r#"["width", {"px": 20}]"#) + &rule("end", r#"["justify-self", "end"]"#)),
        &["", "", "end"],
    );
    assert_eq!(lefts(&boxes), [30.0, 30.0, 140.0]);
    assert_eq!(boxes[1][1], 50.0);
}
