use orion_core::{DrawItem, GlyphKey, StyleSheet, Ui};

const LATIN: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");
const ARABIC: &[u8] = include_bytes!("../../fonts/NotoSansArabic-Regular.ttf");
const THAI: &[u8] = include_bytes!("../../fonts/NotoSansThai-Regular.ttf");
/// The letter "ส" of the Thai font and nothing else.
const NO_SPACE: &[u8] = include_bytes!("fonts/no-space.ttf");

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "span" }],
      "declarations": [["font-size", {"px": 20}], ["color", {"color": [1, 1, 1, 1]}]] },
    { "selector": [{ "classes": ["rtl"] }], "declarations": [["direction", "rtl"]] },
    { "selector": [{ "classes": ["narrow"] }], "declarations": [["width", {"px": 70}]] }
  ]
}"#;

fn render(class: &str, text: &str) -> Ui {
    let mut ui = Ui::new();
    for font in [LATIN, ARABIC, THAI] {
        ui.add_font(font).unwrap();
    }
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let text = serde_json::to_string(text).unwrap();
    ui.apply_ops(&format!(
        r#"[["c",1,"span"],["a",1,"class","{class}"],["t",2,{text}],["i",1,2,null],["i",0,1,null]]"#
    ))
    .unwrap();
    assert!(ui.update());
    ui
}

fn glyphs(ui: &Ui) -> Vec<([f32; 4], GlyphKey)> {
    ui.display_list()
        .items
        .iter()
        .filter_map(|item| match item {
            DrawItem::Glyph { rect, key, .. } => Some((*rect, *key)),
            _ => None,
        })
        .collect()
}

fn leftmost(ui: &Ui, font: u16) -> f32 {
    glyphs(ui)
        .iter()
        .filter(|(_, key)| key.font == font)
        .map(|(rect, _)| rect[0])
        .fold(f32::MAX, f32::min)
}

#[test]
fn arabic_letters_take_joined_forms_from_the_fallback_font() {
    let ui = render("rtl", "ببب");
    let keys = glyphs(&ui);
    assert_eq!(keys.len(), 3);
    assert!(keys.iter().all(|(_, key)| key.font == 1));
    let mut ids: Vec<u16> = keys.iter().map(|(_, key)| key.glyph).collect();
    ids.dedup();
    assert_eq!(
        ids.len(),
        3,
        "initial, medial and final forms differ: {ids:?}"
    );
}

#[test]
fn rtl_paragraph_puts_the_latin_run_on_the_left() {
    let rtl = render("rtl", "سلام abc");
    assert!(leftmost(&rtl, 0) < leftmost(&rtl, 1));
    let ltr = render("", "سلام abc");
    assert!(leftmost(&ltr, 0) > leftmost(&ltr, 1));
}

#[test]
fn thai_breaks_lines_without_spaces() {
    let ui = render("narrow", "สวัสดีครับยินดีต้อนรับทุกคน");
    let span = ui.node_box(1).unwrap();
    assert!(span[3] > 50.0, "wrapped into several lines: {span:?}");
    assert!(glyphs(&ui).iter().all(|(_, key)| key.font == 2));
}

#[test]
fn a_space_its_font_lacks_comes_from_another() {
    let mut ui = Ui::new();
    ui.add_font(LATIN).unwrap();
    ui.add_font(NO_SPACE).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.apply_ops(r#"[["c",1,"span"],["t",2,"ส ส"],["i",1,2,null],["i",0,1,null]]"#)
        .unwrap();
    ui.update();
    let keys = glyphs(&ui);
    assert!(keys.iter().all(|(_, key)| key.font == 1 && key.glyph != 0));
    assert_eq!(keys.len(), 2);
}

#[test]
fn a_font_added_later_draws_the_text_that_waited_for_it() {
    let mut ui = Ui::new();
    ui.add_font(LATIN).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.apply_ops(r#"[["c",1,"span"],["t",2,"ส"],["i",1,2,null],["i",0,1,null]]"#)
        .unwrap();
    ui.update();
    assert!(glyphs(&ui).iter().all(|(_, key)| key.glyph == 0));
    ui.add_font(THAI).unwrap();
    assert!(ui.update());
    let keys = glyphs(&ui);
    assert!(keys.iter().all(|(_, key)| key.font == 1 && key.glyph != 0));
    assert!(!keys.is_empty());
}
