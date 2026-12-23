use orion_core::{DrawItem, EventKind, Key, StyleSheet, Ui, UiEvent};

const LATIN: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "root" }],
      "declarations": [["display", "flex"], ["flex-direction", "column"], ["align-items", "flex-start"]] },
    { "selector": [{ "tag": "input" }],
      "declarations": [["font-size", {"px": 20}], ["padding-left", {"px": 4}],
                       ["color", {"color": [1, 1, 1, 1]}]] },
    { "selector": [{ "classes": ["narrow"] }], "declarations": [["width", {"px": 60}]] }
  ]
}"#;

const NAME: u32 = 1;
const OTHER: u32 = 2;

fn ui(value: &str) -> Ui {
    let mut ui = Ui::new();
    ui.add_font(LATIN).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    ui.apply_ops(&format!(
        r#"[["c",1,"input"],["a",1,"value","{value}"],["a",1,"placeholder","Your name"],
            ["i",0,1,null],["c",2,"button"],["i",0,2,null],["f",1]]"#
    ))
    .unwrap();
    ui.update();
    ui.take_events();
    ui
}

fn kinds(events: &[UiEvent]) -> Vec<(EventKind, Option<&str>)> {
    events
        .iter()
        .map(|e| (e.kind, e.value.as_deref()))
        .collect()
}

fn caret(ui: &Ui) -> Option<[f32; 4]> {
    ui.display_list().items.iter().find_map(|item| match item {
        DrawItem::Rect { rect, .. } if rect[2] == 1.0 => Some(*rect),
        _ => None,
    })
}

fn glyph_count(ui: &Ui) -> usize {
    let glyph = |item: &&DrawItem| matches!(item, DrawItem::Glyph { .. });
    ui.display_list().items.iter().filter(glyph).count()
}

#[test]
fn typing_inserts_at_the_caret_and_reports_the_value() {
    let mut ui = ui("Ana");
    assert_eq!(
        kinds(&ui.text_input("s")),
        [(EventKind::Input, Some("Anas"))]
    );
    ui.key(Key::Left);
    ui.key(Key::Left);
    assert_eq!(
        kinds(&ui.text_input("ñ")),
        [(EventKind::Input, Some("Anñas"))]
    );
    assert_eq!(
        kinds(&ui.key(Key::Backspace)),
        [(EventKind::Input, Some("Anas"))]
    );
    ui.key(Key::Home);
    assert_eq!(
        kinds(&ui.key(Key::Delete)),
        [(EventKind::Input, Some("nas"))]
    );
    assert!(
        ui.key(Key::Backspace).is_empty(),
        "nothing before the caret"
    );
    assert!(
        ui.text_input("\n\t").is_empty(),
        "control characters are dropped"
    );
}

#[test]
fn enter_and_blur_report_change_only_after_an_edit() {
    let mut ui = ui("Ana");
    assert!(ui.key(Key::Enter).is_empty());
    ui.text_input("!");
    assert_eq!(
        kinds(&ui.key(Key::Enter)),
        [(EventKind::Change, Some("Ana!"))]
    );
    ui.text_input("?");
    ui.apply_ops(&format!(r#"[["f",{OTHER}]]"#)).unwrap();
    let events = ui.take_events();
    let blurred = kinds(&events);
    assert_eq!(blurred[0], (EventKind::Change, Some("Ana!?")));
    assert_eq!(blurred[1].0, EventKind::Blur);
    assert!(ui.text_input("x").is_empty(), "no field is focused");
    assert_eq!(ui.text_input_rect(), None);
}

#[test]
fn the_field_draws_its_value_or_placeholder_and_a_caret() {
    let mut ui = ui("");
    let rect = ui.text_input_rect().unwrap();
    assert_eq!(rect[2], 200.0 + 4.0, "10 em wide plus padding");
    assert_eq!(glyph_count(&ui), "Your name".replace(' ', "").len());
    let start = caret(&ui).unwrap();
    assert_eq!(start[0], 4.0, "caret at the content edge");
    ui.text_input("Jo");
    ui.update();
    assert_eq!(glyph_count(&ui), 2);
    let typed = caret(&ui).unwrap();
    assert!(typed[0] > start[0]);
    ui.text_input(" ");
    ui.update();
    assert!(caret(&ui).unwrap()[0] > typed[0], "a space moves it too");
    ui.apply_ops(&format!(r#"[["a",{NAME},"value","Reset"]]"#))
        .unwrap();
    ui.update();
    assert_eq!(glyph_count(&ui), 5, "the app can rewrite the value");
}

#[test]
fn a_long_value_slides_left_to_keep_the_caret_in_view() {
    let mut ui = ui("A long name that does not fit");
    ui.apply_ops(&format!(r#"[["a",{NAME},"class","narrow"]]"#))
        .unwrap();
    ui.update();
    let end = caret(&ui).unwrap();
    assert!(end[0] <= 4.0 + 60.0, "{end:?}");
    ui.key(Key::Home);
    ui.update();
    assert_eq!(caret(&ui).unwrap()[0], 4.0);
}

#[test]
fn a_press_puts_the_caret_under_the_pointer() {
    let mut ui = ui("Wide text");
    ui.apply_ops(r#"[["f",null]]"#).unwrap();
    ui.update();
    ui.pointer_down(6.0, 10.0);
    ui.pointer_up(6.0, 10.0);
    ui.update();
    assert_eq!(caret(&ui).unwrap()[0], 4.0, "before the first letter");
    assert_eq!(
        kinds(&ui.text_input(">")),
        [(EventKind::Input, Some(">Wide text"))]
    );
}

#[test]
fn keys_have_dom_names() {
    for key in Key::EVERY {
        assert_eq!(Key::parse(key.name()), Some(key));
    }
    assert_eq!(Key::Left.name(), "ArrowLeft");
}
