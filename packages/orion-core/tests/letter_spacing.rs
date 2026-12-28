use orion_core::{StyleSheet, Ui};

const FONT: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");

/// How wide `text` is in a `<p>` whose parent sets `letter-spacing`.
fn width(text: &str, spacing: &str) -> f32 {
    let mut ui = Ui::new();
    ui.add_font(FONT).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    let table = format!(
        r#"{{"version": 0, "rules": [
          {{"selector": [{{"tag": "div"}}],
            "declarations": [["display", "flex"], ["letter-spacing", {spacing}],
              ["font-size", {{"px": 10}}]]}},
          {{"selector": [{{"tag": "p"}}], "declarations": [["font-size", {{"px": 20}}]]}}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    ui.apply_ops(&format!(
        r#"[["c",1,"div"],["c",2,"p"],["t",3,"{text}"],["i",2,3,null],["i",1,2,null],["i",0,1,null]]"#
    ))
    .unwrap();
    ui.update();
    ui.node_box(2).unwrap()[2]
}

fn added(text: &str, spacing: &str) -> f32 {
    ((width(text, spacing) - width(text, "0")) * 100.0).round() / 100.0
}

#[test]
fn every_letter_gets_the_space() {
    assert_eq!(added("abc", r#"{"px": 4}"#), 12.0);
    assert_eq!(added("abc", r#"{"px": -1}"#), -3.0);
}

#[test]
fn an_em_is_the_size_where_it_is_set() {
    assert_eq!(added("ab", r#"{"em": 0.5}"#), 10.0);
}

#[test]
fn a_letter_and_its_mark_get_one_space() {
    assert_eq!(added("e\u{0323}\u{0302}", r#"{"px": 4}"#), 4.0);
}

#[test]
fn joined_letters_stay_joined() {
    assert_eq!(
        added("\u{0633}\u{0644}\u{0627}\u{0645}", r#"{"px": 4}"#),
        0.0
    );
}
