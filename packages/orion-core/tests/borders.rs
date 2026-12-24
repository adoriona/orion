use orion_core::{DrawItem, StyleSheet, Ui};

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const ALL_SIDES: u8 = 0b1111;

struct Border {
    widths: [f32; 4],
    color: [f32; 4],
    sides: u8,
    fill: f32,
}

fn borders(declarations: &str) -> Vec<Border> {
    let mut ui = Ui::new();
    ui.set_viewport(100.0, 100.0, 2.0);
    let table = format!(
        r#"{{"version": 0, "rules": [{{"selector": [{{"tag": "div"}}],
          "declarations": [["height", {{"px": 40}}], {declarations}]}}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    ui.apply_ops(r#"[["c",1,"div"],["i",0,1,null]]"#).unwrap();
    ui.update();
    let items = ui.display_list().items.iter();
    items
        .filter_map(|item| match item {
            DrawItem::Rect {
                border_widths,
                border_color,
                sides,
                color,
                ..
            } => Some(Border {
                widths: *border_widths,
                color: *border_color,
                sides: *sides,
                fill: color[3],
            }),
            _ => None,
        })
        .filter(|border| border.fill > 0.0 || border.color[3] > 0.0)
        .collect()
}

#[test]
fn one_side_keeps_its_own_width() {
    let drawn =
        borders(r#"["border-bottom-width", {"px": 3}], ["border-color", {"color": [1, 0, 0, 1]}]"#);
    assert_eq!(drawn.len(), 1);
    assert_eq!(drawn[0].widths, [0.0, 0.0, 6.0, 0.0]);
    assert_eq!((drawn[0].color, drawn[0].sides), (RED, ALL_SIDES));
}

#[test]
fn each_colour_draws_its_own_sides_over_the_background() {
    let drawn = borders(
        r#"["background-color", {"color": [0, 1, 0, 1]}],
           ["border-top-width", {"px": 1}], ["border-right-width", {"px": 1}],
           ["border-bottom-width", {"px": 1}], ["border-left-width", {"px": 1}],
           ["border-color", {"color": [1, 0, 0, 1]}],
           ["border-bottom-color", {"color": [0, 0, 1, 1]}],
           ["border-right-color", {"color": [0, 0, 0, 0]}]"#,
    );
    let sides: Vec<_> = drawn.iter().map(|b| (b.fill, b.color, b.sides)).collect();
    assert_eq!(
        sides,
        [
            (1.0, [0.0; 4], ALL_SIDES),
            (0.0, RED, 0b1001),
            (0.0, BLUE, 0b0100)
        ]
    );
}

#[test]
fn a_box_without_width_or_height_draws_nothing() {
    let filled = r#"["background-color", {"color": [1, 0, 0, 1]}]"#;
    assert_eq!(borders(filled).len(), 1);
    for empty in ["width", "height"] {
        assert!(borders(&format!(r#"["{empty}", {{"px": 0}}], {filled}"#)).is_empty());
    }
}
