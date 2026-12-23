use orion_core::{DrawItem, StyleSheet, Ui};

const INNER: u32 = 2;
const SEEN: [f32; 2] = [30.0, 30.0];
const INLINE_HOME: &str = r#"[["y",1,"transform",{"translate": [{"px": -500}, {"px": 0}]}]]"#;
const INLINE_AWAY: &str = r#"[["y",1,"transform",null]]"#;

/// A blue box in a box that is off screen, both of 40 px.
fn ui(outer: &str, inner: &str) -> Ui {
    let sheet = format!(
        r#"{{ "version": 0, "rules": [
      {{ "selector": [{{ "tag": "div" }}], "declarations": [
        ["position", "absolute"], ["width", {{"px": 40}}], ["height", {{"px": 40}}]] }},
      {{ "selector": [{{ "classes": ["outer"] }}], "declarations": [
        ["left", {{"px": 510}}], ["top", {{"px": 10}}] {outer}] }},
      {{ "selector": [{{ "classes": ["inner"] }}], "declarations": [
        ["background-color", {{"color": [0, 0, 1, 1]}}] {inner}] }}
    ] }}"#
    );
    let mut ui = Ui::new();
    ui.set_viewport(200.0, 200.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(&sheet).unwrap());
    ui.apply_ops(
        r#"[["c",1,"div"],["a",1,"class","outer"],["i",0,1,null],
            ["c",2,"div"],["a",2,"class","inner"],["i",1,2,null]]"#,
    )
    .unwrap();
    ui.update();
    ui
}

fn seen(ui: &mut Ui) -> (usize, Option<u32>) {
    let items = ui.display_list().items.iter();
    let boxes = items.filter(|item| matches!(item, DrawItem::Rect { .. }));
    (boxes.count(), ui.element_at(SEEN[0], SEEN[1]))
}

#[test]
fn a_box_hanging_out_of_one_off_screen_is_painted_and_pressed() {
    let hanging = r#", ["left", {"px": -500}]"#;
    assert_eq!(seen(&mut ui("", hanging)), (1, Some(INNER)));
    assert_eq!(seen(&mut ui("", "")), (0, Some(0)));
}

#[test]
fn a_box_that_clips_keeps_its_children_off_screen() {
    let clips = r#", ["overflow-x", "hidden"], ["overflow-y", "hidden"]"#;
    let hanging = r#", ["left", {"px": -500}]"#;
    assert_eq!(seen(&mut ui(clips, hanging)), (0, Some(0)));
}

#[test]
fn a_transform_brings_a_box_in_without_a_layout_pass() {
    let mut ui = ui("", "");
    let passes = ui.layout_passes();
    for (ops, expected) in [(INLINE_HOME, (1, Some(INNER))), (INLINE_AWAY, (0, Some(0)))] {
        ui.apply_ops(ops).unwrap();
        ui.update();
        assert_eq!(seen(&mut ui), expected);
    }
    assert_eq!(ui.layout_passes(), passes);
}

#[test]
fn a_box_deep_in_a_transformed_one_is_found_too() {
    let mut ui = ui(
        "",
        r#", ["transform", {"translate": [{"px": -500}, {"px": 0}]}]"#,
    );
    assert_eq!(seen(&mut ui), (1, Some(INNER)));
}
