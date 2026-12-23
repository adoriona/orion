use orion_core::{EventKind, StyleSheet, Ui};

const PAGE: u32 = 1;
const PANEL: u32 = 2;
const BADGE: u32 = 3;

/// A page over the whole screen that lets the pointer through, a panel in it that does not, and
/// a badge over the corner of the panel.
fn ui() -> Ui {
    let sheet = r#"{ "version": 0, "rules": [
      { "selector": [{ "classes": ["page"] }], "declarations": [
        ["width", {"pct": 100}], ["height", {"pct": 100}], ["pointer-events", "none"]] },
      { "selector": [{ "classes": ["panel"] }], "declarations": [
        ["width", {"px": 100}], ["height", {"px": 100}], ["pointer-events", "auto"]] },
      { "selector": [{ "classes": ["badge"] }], "declarations": [
        ["position", "absolute"], ["left", {"px": 80}], ["top", {"px": 80}],
        ["width", {"px": 40}], ["height", {"px": 40}], ["pointer-events", "none"]] },
      { "selector": [{ "classes": ["away"] }], "declarations": [
        ["position", "absolute"], ["left", {"px": 250}], ["top", {"px": 250}]] }
    ] }"#;
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(sheet).unwrap());
    ui.apply_ops(
        r#"[["c",1,"div"],["a",1,"class","page"],["i",0,1,null],
            ["c",2,"button"],["a",2,"class","panel"],["i",1,2,null],
            ["c",3,"div"],["a",3,"class","badge"],["i",2,3,null]]"#,
    )
    .unwrap();
    ui.update();
    ui
}

#[test]
fn the_pointer_goes_through_to_what_is_below() {
    let mut ui = ui();
    assert_eq!(ui.element_at(90.0, 90.0), Some(PANEL), "under the badge");
    assert_eq!(ui.element_at(110.0, 110.0), Some(0), "the badge, outside");
    assert_eq!(ui.element_at(300.0, 300.0), Some(0), "the page");
}

#[test]
fn a_press_through_the_badge_clicks_the_panel() {
    let mut ui = ui();
    ui.pointer_down(90.0, 90.0);
    let events = ui.pointer_up(90.0, 90.0);
    let click = events.iter().find(|event| event.kind == EventKind::Click);
    assert_eq!(click.map(|event| event.target), Some(PANEL));
}

#[test]
fn the_host_knows_when_the_pointer_is_over_the_ui() {
    let mut ui = ui();
    assert!(!ui.pointer_over());
    ui.pointer_move(90.0, 90.0);
    assert!(ui.pointer_over());
    ui.pointer_move(300.0, 300.0);
    assert!(!ui.pointer_over());
    assert!(ui.takes_pointer_at(10.0, 10.0));
    assert!(!ui.takes_pointer_at(300.0, 300.0));
}

#[test]
fn a_child_takes_it_from_its_parent_until_it_says_otherwise() {
    let mut ui = ui();
    ui.apply_ops(&format!(
        r#"[["a",{BADGE},"class",""],["a",{PAGE},"class","page panel"]]"#
    ))
    .unwrap();
    ui.update();
    ui.pointer_move(50.0, 50.0);
    assert!(ui.pointer_over());
    ui.apply_ops(&format!(
        r#"[["a",{PANEL},"class",""],["a",{PAGE},"class","page"]]"#
    ))
    .unwrap();
    ui.update();
    ui.pointer_move(1.0, 1.0);
    assert!(!ui.pointer_over(), "none is inherited");
}

fn crossed(ui: &mut Ui, x: f32, y: f32) -> Vec<(EventKind, u32)> {
    let events = ui.pointer_move(x, y);
    events.iter().map(|e| (e.kind, e.target)).collect()
}

#[test]
fn each_element_hears_the_pointer_enter_and_leave_once() {
    let mut ui = ui();
    crossed(&mut ui, 300.0, 300.0);
    let panel_and_page = [
        (EventKind::PointerEnter, PAGE),
        (EventKind::PointerEnter, PANEL),
    ];
    assert_eq!(crossed(&mut ui, 50.0, 50.0), panel_and_page);
    assert_eq!(crossed(&mut ui, 60.0, 60.0), []);
    let back = [
        (EventKind::PointerLeave, PANEL),
        (EventKind::PointerLeave, PAGE),
    ];
    assert_eq!(crossed(&mut ui, 300.0, 300.0), back);
}

#[test]
fn a_pointer_that_has_not_moved_hovers_and_tells_nobody() {
    let mut ui = ui();
    ui.pointer_rest(50.0, 50.0);
    assert!(ui.pointer_over());
    assert_eq!(crossed(&mut ui, 51.0, 50.0), []);
    let back = [
        (EventKind::PointerLeave, PANEL),
        (EventKind::PointerLeave, PAGE),
    ];
    assert_eq!(crossed(&mut ui, 300.0, 300.0), back);
}

#[test]
fn a_pointer_at_rest_is_over_what_moves_below_it() {
    let mut ui = ui();
    ui.pointer_move(300.0, 300.0);
    assert!(!ui.pointer_over());
    ui.apply_ops(&format!(r#"[["a",{PANEL},"class","panel away"]]"#))
        .unwrap();
    ui.update();
    assert!(ui.pointer_over());
    let entered = [
        (EventKind::PointerEnter, PAGE),
        (EventKind::PointerEnter, PANEL),
    ];
    assert_eq!(crossed(&mut ui, 301.0, 300.0), entered, "with the pointer");
}
