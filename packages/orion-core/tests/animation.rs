use orion_core::{DrawItem, StyleSheet, Ui};

const KEYFRAMES: &str = r#""keyframes": [
  { "name": "fade", "frames": [
    { "offset": 0, "declarations": [["opacity", 0]] },
    { "offset": 1, "declarations": [["opacity", 1]] } ] },
  { "name": "dip", "frames": [
    { "offset": 0.5, "declarations": [["opacity", 0]] } ] },
  { "name": "slide", "frames": [
    { "offset": 1, "declarations": [["transform", {"translate": [{"px": 100}, {"px": 0}]}]] } ] },
  { "name": "redden", "frames": [
    { "offset": 0, "declarations": [["color", {"color": [1, 0, 0, 1]}]] },
    { "offset": 1, "declarations": [["color", {"color": [1, 0, 0, 1]}]] } ] }
]"#;
const BOX: u32 = 1;
const FONT: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");

fn animation(name: &str, rest: &str) -> String {
    format!(
        r#", ["animation-name", {{"list": ["{name}"]}}],
           ["animation-duration", {{"list": [{{"ms": 100}}]}}],
           ["animation-timing-function", {{"list": [{{"bezier": [0, 0, 1, 1]}}]}}] {rest}"#
    )
}

fn ui_with(rest: &str) -> Ui {
    let sheet = format!(
        r#"{{ "version": 0, {KEYFRAMES}, "rules": [
          {{ "selector": [{{ "classes": ["box"] }}], "declarations": [
            ["width", {{"px": 100}}], ["height", {{"px": 40}}], ["opacity", 0.8],
            ["background-color", {{"color": [0, 0, 1, 1]}}]] }},
          {{ "selector": [{{ "classes": ["on"] }}], "declarations": [["left", {{"px": 0}}] {rest}] }},
          {{ "selector": [{{ "classes": ["dim"] }}], "declarations": [["opacity", 0.4]] }}
        ] }}"#
    );
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(&sheet).unwrap());
    ui.apply_ops(r#"[["c",1,"div"],["a",1,"class","box on"],["i",0,1,null]]"#)
        .unwrap();
    ui.update();
    ui
}

fn set_class(ui: &mut Ui, class: &str) {
    let ops = format!(r#"[["a",1,"class","{class}"]]"#);
    ui.apply_ops(&ops).unwrap();
    ui.update();
}

fn step(ui: &mut Ui, ms: f32) {
    ui.advance(ms);
    ui.update();
}

/// 0 when nothing of the box is drawn.
fn alpha(ui: &Ui) -> f32 {
    let mut items = ui.display_list().items.iter();
    let found = items.find_map(|item| match item {
        DrawItem::Rect { color, .. } => Some(color[3]),
        _ => None,
    });
    found.unwrap_or_default()
}

/// The opacity at the start and after each of the steps, in milliseconds.
fn run(rest: &str, steps: &[f32]) -> Vec<f32> {
    let mut ui = ui_with(rest);
    let mut found = vec![alpha(&ui)];
    for ms in steps {
        step(&mut ui, *ms);
        found.push(alpha(&ui));
    }
    found
}

fn assert_close(found: &[f32], wanted: &[f32]) {
    let near = |(a, b): (&f32, &f32)| (a - b).abs() < 0.001;
    let same = found.len() == wanted.len() && found.iter().zip(wanted).all(near);
    assert!(same, "{found:?} is not {wanted:?}");
}

#[test]
fn it_starts_with_the_element_and_ends_in_its_own_style() {
    let found = run(&animation("fade", ""), &[25.0, 50.0, 30.0]);
    assert_close(&found, &[0.0, 0.25, 0.75, 0.8]);
}

#[test]
fn a_missing_edge_is_the_style_of_the_element() {
    let found = run(&animation("dip", ""), &[25.0, 25.0, 25.0]);
    assert_close(&found, &[0.8, 0.4, 0.0, 0.4]);
}

#[test]
fn a_delay_shows_the_first_frame_only_when_it_fills() {
    let delay = r#", ["animation-delay", {"list": [{"ms": 50}]}]"#;
    let found = run(&animation("fade", delay), &[25.0, 50.0]);
    assert_close(&found, &[0.8, 0.8, 0.25]);
    let filled = format!(r#"{delay}, ["animation-fill-mode", {{"list": ["both"]}}]"#);
    let found = run(&animation("fade", &filled), &[25.0, 50.0, 500.0]);
    assert_close(&found, &[0.0, 0.0, 0.25, 1.0]);
}

#[test]
fn a_negative_delay_starts_halfway() {
    let rest = r#", ["animation-delay", {"list": [{"ms": -50}]}]"#;
    assert_close(&run(&animation("fade", rest), &[25.0]), &[0.5, 0.75]);
}

#[test]
fn it_repeats_and_goes_back() {
    let rest = r#", ["animation-iteration-count", {"list": [2.5]}],
        ["animation-direction", {"list": ["alternate"]}],
        ["animation-fill-mode", {"list": ["forwards"]}]"#;
    let found = run(&animation("fade", rest), &[75.0, 50.0, 100.0, 100.0]);
    assert_close(&found, &[0.0, 0.75, 0.75, 0.25, 0.5]);
    let reverse = r#", ["animation-direction", {"list": ["reverse"]}]"#;
    assert_close(&run(&animation("fade", reverse), &[25.0]), &[1.0, 0.75]);
}

#[test]
fn an_endless_one_keeps_asking_for_frames() {
    let rest = r#", ["animation-iteration-count", {"list": ["infinite"]}]"#;
    let mut ui = ui_with(&animation("fade", rest));
    for _ in 0..101 {
        step(&mut ui, 125.0);
    }
    assert!(ui.animating());
    assert_close(&[alpha(&ui)], &[0.25]);
    set_class(&mut ui, "box");
    assert!(!ui.animating());
    assert_close(&[alpha(&ui)], &[0.8]);
}

#[test]
fn a_paused_one_waits_where_it_is() {
    let rest = r#", ["animation-delay", {"list": [{"ms": -50}]}],
        ["animation-play-state", {"list": ["paused"]}]"#;
    let mut ui = ui_with(&animation("fade", rest));
    step(&mut ui, 25.0);
    assert!(!ui.animating());
    assert_close(&[alpha(&ui)], &[0.5]);
}

#[test]
fn an_unrelated_restyle_does_not_start_it_again() {
    let mut ui = ui_with(&animation("dip", ""));
    step(&mut ui, 25.0);
    set_class(&mut ui, "on dim box");
    assert_close(&[alpha(&ui)], &[0.2]);
    set_class(&mut ui, "box");
    set_class(&mut ui, "box on");
    assert_close(&[alpha(&ui)], &[0.8]);
}

#[test]
fn it_moves_what_can_be_pressed() {
    let mut ui = ui_with(&animation("slide", ""));
    step(&mut ui, 50.0);
    assert_eq!(ui.node_box(BOX).unwrap()[0], 50.0);
    assert_eq!(ui.element_at(145.0, 10.0), Some(BOX));
}

#[test]
fn reduced_motion_ends_a_short_one_and_skips_an_endless_one() {
    let forwards = r#", ["animation-fill-mode", {"list": ["forwards"]}]"#;
    let endless = r#", ["animation-iteration-count", {"list": ["infinite"]}]"#;
    for (rest, wanted) in [(forwards, 1.0), (endless, 0.8)] {
        let mut ui = ui_with(&animation("fade", rest));
        ui.set_reduced_motion(true);
        ui.update();
        assert!(!ui.animating());
        assert_close(&[alpha(&ui)], &[wanted]);
    }
}

#[test]
fn text_inside_takes_the_animated_colour() {
    let mut ui = ui_with(&animation("redden", ""));
    ui.add_font(FONT).unwrap();
    ui.apply_ops(r#"[["t",2,"x"],["i",1,2,null]]"#).unwrap();
    step(&mut ui, 10.0);
    let mut items = ui.display_list().items.iter();
    let glyph = items.find_map(|item| match item {
        DrawItem::Glyph { color, .. } => Some(*color),
        _ => None,
    });
    assert_close(&glyph.unwrap()[..3], &[1.0, 0.0, 0.0]);
}
