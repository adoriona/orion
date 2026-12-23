use orion_core::{Action, DrawItem, EventKind, StyleSheet, Ui};

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "root" }],
      "declarations": [["display", "flex"], ["flex-direction", "column"]] },
    { "selector": [{ "classes": ["grid"] }],
      "declarations": [["display", "flex"], ["flex-wrap", "wrap"], ["width", {"px": 300}]] },
    { "selector": [{ "tag": "button" }],
      "declarations": [["width", {"px": 100}], ["height", {"px": 50}],
                       ["background-color", {"color": [0, 0, 1, 1]}]] },
    { "selector": [{ "tag": "button", "pseudo": ["focus-visible"] }],
      "declarations": [["background-color", {"color": [1, 1, 0, 1]}]] },
    { "selector": [{ "classes": ["list"] }],
      "declarations": [["display", "flex"], ["flex-direction", "column"], ["height", {"px": 100}],
                       ["overflow-y", "scroll"]] },
    { "selector": [{ "classes": ["list"] }, { "tag": "div", "combinator": "child" }],
      "declarations": [["height", {"px": 40}], ["flex-shrink", 0]] }
  ]
}"#;

const YELLOW: [f32; 4] = [1.0, 1.0, 0.0, 1.0];

fn grid() -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let mut ops = vec![r#"["c",1,"div"],["a",1,"class","grid"],["i",0,1,null]"#.to_owned()];
    for id in 10..16 {
        ops.push(format!(r#"["c",{id},"button"],["i",1,{id},null]"#));
    }
    ops.push(r#"["a",14,"disabled",""]"#.to_owned());
    ui.apply_ops(&format!("[{}]", ops.join(","))).unwrap();
    ui.update();
    ui
}

fn yellow(ui: &Ui) -> bool {
    ui.display_list()
        .items
        .iter()
        .any(|i| matches!(i, DrawItem::Rect { color, .. } if *color == YELLOW))
}

fn press(ui: &mut Ui, actions: &[Action]) -> Option<u32> {
    for &action in actions {
        ui.action(action);
    }
    ui.focused()
}

#[test]
fn first_action_focuses_the_first_focusable() {
    let mut ui = grid();
    let events = ui.action(Action::Down);
    assert_eq!(ui.focused(), Some(10));
    assert_eq!(events[0].kind, EventKind::Focus);
}

#[test]
fn arrows_move_through_a_grid_and_skip_disabled() {
    let mut ui = grid();
    assert_eq!(press(&mut ui, &[Action::Down, Action::Right]), Some(11));
    assert_eq!(
        press(&mut ui, &[Action::Down]),
        Some(13),
        "14 is disabled, tie goes first"
    );
    assert_eq!(
        press(&mut ui, &[Action::Right]),
        Some(15),
        "jumps over disabled 14"
    );
    assert_eq!(press(&mut ui, &[Action::Up]), Some(12));
    assert_eq!(
        press(&mut ui, &[Action::Up]),
        Some(12),
        "no target keeps focus"
    );
}

#[test]
fn next_and_previous_follow_document_order_and_wrap() {
    let mut ui = grid();
    assert_eq!(press(&mut ui, &[Action::Next, Action::Previous]), Some(15));
    assert_eq!(press(&mut ui, &[Action::Next]), Some(10));
}

#[test]
fn activate_clicks_the_focused_element_and_cancel_bubbles_from_it() {
    let mut ui = grid();
    ui.action(Action::Down);
    let click = ui.action(Action::Activate);
    assert_eq!((click[0].kind, click[0].target), (EventKind::Click, 10));
    let cancel = ui.action(Action::Cancel);
    assert_eq!((cancel[0].kind, cancel[0].target), (EventKind::Cancel, 10));
}

#[test]
fn focus_visible_restyles_only_after_navigation() {
    let mut ui = grid();
    ui.pointer_down(10.0, 10.0);
    ui.pointer_up(10.0, 10.0);
    ui.update();
    assert_eq!(ui.focused(), Some(10));
    assert!(!yellow(&ui), "pointer focus is not focus-visible");
    ui.action(Action::Right);
    ui.update();
    assert!(yellow(&ui));
}

fn list_of_ten() -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let mut ops = vec![r#"["c",1,"div"],["a",1,"class","list"],["i",0,1,null]"#.to_owned()];
    for id in 10..20 {
        ops.push(format!(
            r#"["c",{id},"div"],["a",{id},"tabindex","0"],["i",1,{id},null]"#
        ));
    }
    ui.apply_ops(&format!("[{}]", ops.join(","))).unwrap();
    ui.update();
    ui
}

fn top_of(ui: &Ui, id: u32) -> f32 {
    ui.node_box(id).unwrap()[1]
}

#[test]
fn focus_brings_a_row_out_of_view_to_the_middle_of_the_list() {
    let mut ui = list_of_ten();
    press(&mut ui, &[Action::Down; 2]);
    assert_eq!((ui.focused(), top_of(&ui, 11)), (Some(11), 40.0));
    press(&mut ui, &[Action::Down]);
    assert_eq!((ui.focused(), top_of(&ui, 12)), (Some(12), 30.0));
}

#[test]
fn focus_stops_the_list_at_its_end() {
    let mut ui = list_of_ten();
    press(&mut ui, &[Action::Down; 10]);
    assert_eq!((ui.focused(), top_of(&ui, 19)), (Some(19), 60.0));
}

#[test]
fn focus_op_moves_focus_and_queues_events() {
    let mut ui = grid();
    ui.apply_ops(r#"[["f",12]]"#).unwrap();
    assert_eq!(ui.focused(), Some(12));
    assert_eq!(ui.take_events()[0].kind, EventKind::Focus);
    ui.apply_ops(r#"[["f",null]]"#).unwrap();
    assert_eq!(ui.focused(), None);
}

#[test]
fn an_element_out_of_the_tab_order_still_loses_the_look_of_the_focus() {
    let mut ui = grid();
    press(&mut ui, &[Action::Right]);
    ui.update();
    assert!(yellow(&ui));
    ui.take_events();
    ui.apply_ops(r#"[["a",10,"tabindex","-1"],["f",null]]"#)
        .unwrap();
    ui.update();
    assert!(!yellow(&ui));
    assert_eq!(ui.take_events()[0].kind, EventKind::Blur);
}
