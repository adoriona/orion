use orion_core::{DrawItem, StyleSheet, Ui};

const FONT: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");
const LINE: f32 = 20.0;
const WIDTH: f32 = 80.0;
const LONG: &str = "a long line of text";

struct Drawn {
    width: f32,
    height: f32,
    lefts: Vec<f32>,
    right: f32,
    clip: [f32; 4],
}

fn draw(text: &str, declarations: &str) -> Drawn {
    let mut ui = Ui::new();
    ui.add_font(FONT).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    let table = format!(
        r#"{{"version": 0, "rules": [
          {{"selector": [{{"tag": "root"}}],
            "declarations": [["display", "flex"], ["align-items", "flex-start"]]}},
          {{"selector": [{{"tag": "p"}}],
            "declarations": [["font-size", {{"px": 16}}], ["line-height", {{"px": {LINE}}}],
                             ["width", {{"px": {WIDTH}}}], {declarations}]}}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    let text = serde_json::to_string(text).unwrap();
    ui.apply_ops(&format!(
        r#"[["c",1,"p"],["t",2,{text}],["i",1,2,null],["i",0,1,null]]"#
    ))
    .unwrap();
    ui.update();
    let mut drawn = Drawn {
        width: ui.node_box(1).unwrap()[2],
        height: ui.node_box(1).unwrap()[3],
        lefts: Vec::new(),
        right: 0.0,
        clip: [0.0; 4],
    };
    for item in &ui.display_list().items {
        if let DrawItem::Glyph { rect, clip, .. } = item {
            drawn.lefts.push(rect[0]);
            drawn.right = drawn.right.max(rect[0] + rect[2]);
            drawn.clip = *clip;
        }
    }
    drawn
}

fn white_space(value: &str) -> String {
    format!(r#"["white-space", "{value}"]"#)
}

#[test]
fn each_value_keeps_what_css_says() {
    let lines = |text, value| draw(text, &white_space(value)).height / LINE;
    assert!(lines(LONG, "normal") > 1.0);
    assert_eq!(lines(LONG, "nowrap"), 1.0);
    assert_eq!(lines("a\n\nb", "normal"), 1.0);
    assert_eq!(lines("a\n\nb", "pre-line"), 3.0);
    assert_eq!(lines("a\n\nb", "pre"), 3.0);
    assert!(lines(LONG, "pre-wrap") > 1.0);
    assert_eq!(lines(LONG, "pre"), 1.0);
}

#[test]
fn spaces_join_unless_they_are_kept() {
    let second = |value| draw("a    b", &white_space(value)).lefts[1];
    assert_eq!(second("pre-line"), second("normal"));
    assert!(second("pre-wrap") > second("normal"));
    assert_eq!(second("pre"), second("pre-wrap"));
}

#[test]
fn spaces_at_the_end_take_room_when_they_are_kept() {
    let room = |text, value| {
        let style = format!(r#"{}, ["width", "auto"]"#, white_space(value));
        draw(text, &style).width
    };
    for value in ["pre", "pre-wrap"] {
        assert!(room("a  ", value) > room("a", value), "{value}");
    }
    for value in ["normal", "nowrap", "pre-line"] {
        assert_eq!(room("a  ", value), room("a", value), "{value}");
    }
}

const CUT: &str =
    r#"["white-space", "nowrap"], ["overflow-x", "hidden"], ["overflow-y", "hidden"]"#;

#[test]
fn hidden_text_is_cut_at_its_box() {
    let drawn = draw(LONG, CUT);
    assert!(drawn.right > WIDTH);
    assert_eq!(drawn.clip[2], WIDTH);
}

#[test]
fn an_ellipsis_takes_the_place_of_what_does_not_fit() {
    let ellipsis = format!(r#"{CUT}, ["text-overflow", "ellipsis"]"#);
    let cut = draw(LONG, &ellipsis);
    let whole = draw(LONG, CUT);
    assert!(cut.right <= WIDTH, "{} fits in {WIDTH}", cut.right);
    assert!(cut.lefts.len() < whole.lefts.len());
    assert_eq!(cut.lefts[..3], whole.lefts[..3]);
    assert_eq!(draw("short", &ellipsis).lefts, draw("short", CUT).lefts);
}

#[test]
fn right_to_left_text_is_cut_on_the_left() {
    let rtl = format!(r#"{CUT}, ["text-overflow", "ellipsis"], ["direction", "rtl"]"#);
    let cut = draw(LONG, &rtl);
    assert!(cut.lefts.iter().all(|&left| left >= -1.0));
    assert!(cut.right > WIDTH - 10.0);
}
