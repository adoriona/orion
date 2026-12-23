use orion_core::{StyleSheet, Ui};

const FONT: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");

/// How tall a line is in a box twice as large as the parent that sets `line_height`.
fn inherited(line_height: &str) -> f32 {
    let mut ui = Ui::new();
    ui.add_font(FONT).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    let table = format!(
        r#"{{"version": 0, "rules": [
          {{"selector": [{{"tag": "div"}}],
            "declarations": [["line-height", {line_height}], ["font-size", {{"px": 10}}]]}},
          {{"selector": [{{"tag": "p"}}], "declarations": [["font-size", {{"px": 20}}]]}}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    ui.apply_ops(
        r#"[["c",1,"div"],["c",2,"p"],["t",3,"a"],["i",2,3,null],["i",1,2,null],["i",0,1,null]]"#,
    )
    .unwrap();
    ui.update();
    ui.node_box(2).unwrap()[3]
}

#[test]
fn a_number_follows_the_font_and_a_length_stays() {
    assert_eq!(inherited("1.5"), 30.0);
    assert_eq!(inherited(r#"{"px": 12}"#), 12.0);
    assert_eq!(inherited(r#"{"em": 1.5}"#), 15.0);
}
