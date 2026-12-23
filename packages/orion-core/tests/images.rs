use orion_core::{DrawItem, StyleSheet, Ui};

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "root" }],
      "declarations": [["display", "flex"], ["align-items", "flex-start"]] },
    { "selector": [{ "classes": ["wide"] }],
      "declarations": [["width", {"px": 40}], ["padding-left", {"px": 5}]] }
  ]
}"#;

const ICON: &str = "images/icon.png";
const PORTRAIT: &str = "host:portrait";
const ICON_ID: u32 = 1;
const WIDE_ID: u32 = 2;

fn ui() -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let ops = format!(
        r#"[["c",1,"img"],["a",1,"src","{ICON}"],["i",0,1,null],
            ["c",2,"img"],["a",2,"src","{ICON}"],["a",2,"class","wide"],["i",0,2,null],
            ["c",3,"img"],["a",3,"src","{PORTRAIT}"],["i",0,3,null]]"#
    );
    ui.apply_ops(&ops).unwrap();
    ui.update();
    ui
}

fn pixels(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    rgba.repeat((width * height) as usize)
}

fn images(ui: &Ui) -> Vec<([f32; 4], u32)> {
    ui.display_list()
        .items
        .iter()
        .filter_map(|item| match item {
            DrawItem::Image { rect, image, .. } => Some((*rect, *image)),
            _ => None,
        })
        .collect()
}

#[test]
fn images_without_pictures_are_listed_and_take_no_space() {
    let ui = ui();
    assert_eq!(
        ui.missing_images(),
        vec![PORTRAIT.to_owned(), ICON.to_owned()]
    );
    assert_eq!(ui.node_box(ICON_ID).unwrap()[2], 0.0);
    assert!(images(&ui).is_empty());
}

#[test]
fn a_picture_gives_the_intrinsic_size_and_keeps_the_ratio() {
    let mut ui = ui();
    ui.set_image(ICON, 8, 4, Some(pixels(8, 4, [255, 0, 0, 255])))
        .unwrap();
    ui.update();
    assert_eq!(ui.node_box(ICON_ID).unwrap()[2..], [8.0, 4.0]);
    assert_eq!(
        ui.node_box(WIDE_ID).unwrap()[2..],
        [40.0, 18.0],
        "rounded to whole pixels"
    );
    assert_eq!(ui.missing_images(), vec![PORTRAIT.to_owned()]);
    let drawn = images(&ui);
    assert_eq!(drawn.len(), 2);
    assert_eq!(drawn[1].0, [13.0, 0.0, 35.0, 18.0], "inside the padding");
}

#[test]
fn uploads_are_premultiplied_once() {
    let mut ui = ui();
    let id = ui
        .set_image(ICON, 1, 1, Some(vec![255, 128, 0, 128]))
        .unwrap();
    let uploads = ui.take_image_uploads();
    assert_eq!(uploads.len(), 1);
    assert_eq!(uploads[0].id, id);
    assert_eq!(uploads[0].data, vec![128, 64, 0, 128]);
    assert!(ui.take_image_uploads().is_empty());
}

#[test]
fn host_textures_have_a_size_and_no_pixels() {
    let mut ui = ui();
    let id = ui.set_image(PORTRAIT, 64, 32, None).unwrap();
    ui.update();
    assert!(ui.take_image_uploads().is_empty());
    assert!(
        images(&ui)
            .iter()
            .any(|&(rect, image)| image == id && rect[2] == 64.0)
    );
}

#[test]
fn the_pixel_count_must_match_the_size() {
    let mut ui = ui();
    let error = ui.set_image(ICON, 2, 2, Some(vec![0; 3])).unwrap_err();
    assert!(error.to_string().contains("width x height x 4"), "{error}");
}

#[test]
fn only_displayed_elements_wait_for_their_pictures() {
    let mut ui = ui();
    ui.apply_ops(
        r#"[["c",4,"div"],["y",4,"display","none"],["i",0,4,null],
            ["c",5,"img"],["a",5,"src","images/later.png"],["i",4,5,null]]"#,
    )
    .unwrap();
    let in_view = |ui: &mut Ui| {
        let mut names: Vec<String> = ui.missing_images_in_view().into_iter().collect();
        names.sort();
        names
    };
    assert_eq!(in_view(&mut ui), [PORTRAIT, ICON]);
    assert_eq!(ui.missing_images().len(), 3);

    ui.apply_ops(r#"[["y",4,"display","flex"]]"#).unwrap();
    assert_eq!(in_view(&mut ui), [PORTRAIT, ICON, "images/later.png"]);
}
