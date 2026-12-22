use orion_core::{DrawItem, StyleSheet, Ui};

const REGULAR: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../fonts/NotoSans-Bold.ttf");
const ARABIC: &[u8] = include_bytes!("../../fonts/NotoSansArabic-Regular.ttf");
const THAI: &[u8] = include_bytes!("../../fonts/NotoSansThai-Regular.ttf");

const REGULAR_FACE: u16 = 0;
const ARABIC_FACE: u16 = 1;
const BOLD_FACE: u16 = 2;
const THAI_FACE: u16 = 3;

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "classes": ["bold"] }], "declarations": [["font-weight", 700]] },
    { "selector": [{ "classes": ["black"] }], "declarations": [["font-weight", 900]] },
    { "selector": [{ "classes": ["light"] }], "declarations": [["font-weight", 300]] },
    { "selector": [{ "classes": ["plain"] }], "declarations": [["font-weight", 400]] },
    { "selector": [{ "classes": ["thai"] }], "declarations": [["font-family", { "list": ["missing", "THAI"] }]] }
  ]
}"#;

fn screen(class: &str, inner: &str, text: &str) -> Ui {
    let mut ui = Ui::new();
    ui.add_font_face(REGULAR, "Body", 400).unwrap();
    ui.add_font_face(ARABIC, "Arabic", 400).unwrap();
    ui.add_font_face(BOLD, "Body", 700).unwrap();
    ui.add_font_face(THAI, "Thai", 400).unwrap();
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let ops = format!(
        r#"[["c",1,"div"],["a",1,"class","{class}"],["i",0,1,null],
            ["c",2,"span"],["a",2,"class","{inner}"],["t",3,"{text}"],["i",2,3,null],["i",1,2,null]]"#
    );
    ui.apply_ops(&ops).unwrap();
    ui.update();
    ui
}

fn faces(ui: &Ui) -> Vec<u16> {
    let mut faces: Vec<u16> = ui
        .display_list()
        .items
        .iter()
        .filter_map(|item| match item {
            DrawItem::Glyph { key, .. } => Some(key.font),
            _ => None,
        })
        .collect();
    faces.sort_unstable();
    faces.dedup();
    faces
}

#[test]
fn a_weight_picks_its_file_and_children_inherit_it() {
    assert_eq!(faces(&screen("", "", "Ab")), [REGULAR_FACE]);
    assert_eq!(faces(&screen("bold", "", "Ab")), [BOLD_FACE]);
    assert_eq!(faces(&screen("bold", "plain", "Ab")), [REGULAR_FACE]);
    assert_eq!(faces(&screen("black", "", "Ab")), [BOLD_FACE]);
    assert_eq!(faces(&screen("light", "", "Ab")), [REGULAR_FACE]);
}

#[test]
fn a_family_without_the_character_falls_back_to_the_others() {
    assert_eq!(faces(&screen("bold", "", "A ب")), [ARABIC_FACE, BOLD_FACE]);
    assert_eq!(faces(&screen("thai", "", "A ก")), [REGULAR_FACE, THAI_FACE]);
    assert_eq!(
        faces(&screen("thai bold", "", "A ก")),
        [BOLD_FACE, THAI_FACE]
    );
}

#[test]
fn a_new_weight_measures_the_text_again() {
    let mut ui = screen("", "", "Weight");
    let line = |ui: &Ui| -> f32 {
        let right = ui.display_list().items.iter().map(|item| match item {
            DrawItem::Glyph { rect, .. } => rect[0] + rect[2],
            _ => 0.0,
        });
        right.fold(0.0, f32::max)
    };
    let regular = line(&ui);
    ui.apply_ops(r#"[["a",2,"class","bold"]]"#).unwrap();
    ui.update();
    assert!(line(&ui) > regular);
}
