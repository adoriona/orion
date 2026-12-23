use orion_core::{DrawItem, StyleSheet, Ui};

const SHEET: &str = "images/sheet.png";
const FRAME: &str = "images/frame.png";
const WHITE: [f32; 4] = [1.0; 4];

struct Drawn {
    rect: [f32; 4],
    source: [f32; 4],
    color: [f32; 4],
}

fn ui(rules: &str, scale: f32, ops: &str) -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(200.0, 200.0, scale);
    let table = format!(
        r#"{{"version": 0, "rules": [
            {{"selector": [{{"tag": "root"}}],
              "declarations": [["display", "flex"], ["align-items", "flex-start"]]}},
            {rules}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    ui.apply_ops(ops).unwrap();
    for (src, side) in [(SHEET, 64), (FRAME, 12)] {
        ui.set_image(src, side, side, Some(vec![255; (side * side * 4) as usize]))
            .unwrap();
    }
    ui.update();
    ui
}

fn rule(class: &str, declarations: &str) -> String {
    format!(r#"{{"selector": [{{"classes": ["{class}"]}}], "declarations": [{declarations}]}}"#)
}

fn picture(declarations: &str) -> Ui {
    let ops =
        format!(r#"[["c",1,"img"],["a",1,"src","{SHEET}"],["a",1,"class","icon"],["i",0,1,null]]"#);
    ui(&rule("icon", declarations), 1.0, &ops)
}

fn framed(declarations: &str, scale: f32) -> Ui {
    let declarations = format!(
        r#"["width", {{"px": 40}}], ["height", {{"px": 30}}],
           ["border-image-source", {{"url": "{FRAME}"}}], {declarations}"#
    );
    let ops = r#"[["c",1,"div"],["a",1,"class","panel"],["i",0,1,null]]"#;
    ui(&rule("panel", &declarations), scale, ops)
}

fn drawn(ui: &Ui) -> Vec<Drawn> {
    let items = ui.display_list().items.iter();
    items
        .filter_map(|item| match item {
            DrawItem::Image {
                rect,
                source,
                color,
                ..
            } => Some(Drawn {
                rect: *rect,
                source: *source,
                color: *color,
            }),
            _ => None,
        })
        .collect()
}

#[test]
fn a_view_box_shows_one_piece_and_gives_the_size() {
    let ui = picture(r#"["object-view-box", {"view_box": [[16,0],[0,50],[8,0],[0,25]]}]"#);
    assert_eq!(ui.node_box(1).unwrap()[2..], [8.0, 16.0]);
    let icon = &drawn(&ui)[0];
    assert_eq!(icon.source, [16.0, 32.0, 8.0, 16.0]);
    assert_eq!(icon.color, WHITE);
}

#[test]
fn a_view_box_past_the_edge_leaves_that_part_empty() {
    let ui = picture(r#"["object-view-box", {"view_box": [[-8,0],[48,0],[16,0],[32,0]]}]"#);
    let icon = &drawn(&ui)[0];
    assert_eq!(icon.source, [0.0, 48.0, 8.0, 16.0]);
    assert_eq!(icon.rect, [8.0, 0.0, 8.0, 16.0]);
}

#[test]
fn a_moved_view_box_draws_another_piece_in_the_same_box() {
    let mut ui = picture(r#"["object-view-box", {"view_box": [[0,0],[0,0],[16,0],[16,0]]}]"#);
    ui.apply_ops(r#"[["y",1,"object-view-box",{"view_box": [[32,0],[0,0],[16,0],[16,0]]}]]"#)
        .unwrap();
    ui.update();
    let icon = &drawn(&ui)[0];
    assert_eq!(icon.source, [32.0, 0.0, 16.0, 16.0]);
    assert_eq!(icon.rect, [0.0, 0.0, 16.0, 16.0]);
}

#[test]
fn a_tint_multiplies_the_opacity() {
    let ui = picture(r#"["-orion-tint", {"color": [1, 0.5, 0, 0.5]}], ["opacity", 0.5]"#);
    assert_eq!(drawn(&ui)[0].color, [1.0, 0.5, 0.0, 0.25]);
}

#[test]
fn pictures_inherit_how_they_are_drawn() {
    let nested = |rendering: &str| {
        let ops = format!(
            r#"[["c",2,"div"],["a",2,"class","box"],["c",1,"img"],["a",1,"src","{SHEET}"],["i",2,1,null],["i",0,2,null]]"#
        );
        let ui = ui(
            &rule("box", &format!(r#"["image-rendering", "{rendering}"]"#)),
            1.0,
            &ops,
        );
        ui.display_list().items.iter().any(|item| {
            matches!(
                item,
                DrawItem::Image {
                    pixelated: true,
                    ..
                }
            )
        })
    };
    assert!(nested("pixelated"));
    assert!(!nested("auto"));
}

#[test]
fn a_frame_is_drawn_in_nine_pieces() {
    let slices = r#"["border-image-slice", {"list": [4, 4, 4, 4, "fill"]}],
                    ["border-image-width", {"list": ["auto", {"px": 6}, "auto", "auto"]}]"#;
    let pieces = drawn(&framed(slices, 2.0));
    assert_eq!(pieces.len(), 9);
    assert_eq!(pieces[0].rect, [0.0, 0.0, 8.0, 8.0]);
    assert_eq!(pieces[0].source, [0.0, 0.0, 4.0, 4.0]);
    assert_eq!(pieces[2].rect, [68.0, 0.0, 12.0, 8.0]);
    assert_eq!(pieces[4].rect, [8.0, 8.0, 60.0, 44.0]);
    assert_eq!(pieces[4].source, [4.0, 4.0, 4.0, 4.0]);
}

#[test]
fn without_fill_the_middle_stays_empty_and_the_border_gives_the_width() {
    let borders = r#"["border-image-slice", {"list": [{"pct": 25}, 3, 3, 3]}],
        ["border-top-width", {"px": 2}], ["border-right-width", {"px": 2}],
        ["border-bottom-width", {"px": 2}], ["border-left-width", {"px": 5}],
        ["border-color", {"color": [1, 0, 0]}]"#;
    let ui = framed(borders, 1.0);
    let pieces = drawn(&ui);
    assert_eq!(pieces.len(), 8);
    assert_eq!(pieces[0].rect, [0.0, 0.0, 5.0, 2.0]);
    let rects = ui.display_list().items.len() - pieces.len();
    assert_eq!(rects, 0, "the picture takes the place of the border");
}

#[test]
fn a_frame_wider_than_its_box_shrinks() {
    let slices = r#"["border-image-slice", {"list": [4, 4, 4, 4]}],
                    ["border-image-width", {"list": [{"px": 30}, {"px": 30}, {"px": 30}, {"px": 30}]}]"#;
    let pieces = drawn(&framed(slices, 1.0));
    assert_eq!(pieces[0].rect, [0.0, 0.0, 15.0, 15.0]);
}

#[test]
fn the_pictures_of_a_sheet_are_asked_for() {
    let mut ui = Ui::new();
    let table = format!(
        r#"{{"version": 0, "rules": [{}]}}"#,
        rule(
            "panel",
            &format!(r#"["border-image-source", {{"url": "{FRAME}"}}]"#)
        )
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    assert_eq!(ui.missing_images(), [FRAME]);
    ui.set_image(FRAME, 1, 1, None).unwrap();
    assert!(ui.missing_images().is_empty());
}
