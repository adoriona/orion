use orion_core::{Action, StyleSheet, Ui};

const LIST: u32 = 1;
const OUTSIDE: u32 = 20;

/// Buttons 10 to 14 in rows of three, and one more under them.
fn ui(wrap: Option<&str>) -> Ui {
    let sheet = r#"{ "version": 0, "rules": [
      { "selector": [{ "classes": ["list"] }], "declarations": [
        ["display", "flex"], ["flex-wrap", "wrap"], ["width", {"px": 300}]] },
      { "selector": [{ "tag": "button" }], "declarations": [
        ["width", {"px": 100}], ["height", {"px": 50}]] }
    ] }"#;
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(sheet).unwrap());
    let mut ops = vec![format!(
        r#"["c",{LIST},"div"],["a",1,"class","list"],["i",0,1,null]"#
    )];
    for id in 10..15 {
        ops.push(format!(r#"["c",{id},"button"],["i",1,{id},null]"#));
    }
    ops.push(format!(
        r#"["c",{OUTSIDE},"button"],["i",0,{OUTSIDE},null]"#
    ));
    if let Some(wrap) = wrap {
        ops.push(format!(r#"["a",{LIST},"data-focus-wrap","{wrap}"]"#));
    }
    ui.apply_ops(&format!("[{}]", ops.join(","))).unwrap();
    ui.update();
    ui
}

fn path(wrap: Option<&str>, from: u32, action: Action) -> u32 {
    let mut ui = ui(wrap);
    ui.action(Action::Next);
    while ui.focused() != Some(from) {
        ui.action(Action::Next);
    }
    ui.action(action);
    ui.focused().unwrap()
}

#[test]
fn without_it_the_arrows_stop_or_leave() {
    assert_eq!(path(None, 10, Action::Left), 10);
    assert_eq!(path(None, 10, Action::Up), 10);
    assert_eq!(path(None, 13, Action::Down), OUTSIDE);
}

#[test]
fn a_row_goes_round_in_its_own_line() {
    for wrap in ["horizontal", "both", ""] {
        assert_eq!(path(Some(wrap), 12, Action::Right), 10, "{wrap}");
        assert_eq!(path(Some(wrap), 10, Action::Left), 12, "{wrap}");
        assert_eq!(path(Some(wrap), 14, Action::Right), 13, "the short row");
        assert_eq!(path(Some(wrap), 10, Action::Right), 11, "{wrap}");
    }
}

#[test]
fn a_column_goes_round_without_leaving_the_list() {
    assert_eq!(path(Some("vertical"), 13, Action::Down), 10);
    assert_eq!(path(Some("vertical"), 11, Action::Up), 14);
    assert_eq!(path(Some("vertical"), 10, Action::Left), 10);
    assert_eq!(path(Some("horizontal"), 13, Action::Down), OUTSIDE);
}

#[test]
fn next_still_goes_through_the_whole_screen() {
    assert_eq!(path(Some("both"), 14, Action::Next), OUTSIDE);
}

#[test]
fn a_list_of_one_keeps_the_focus() {
    let mut ui = ui(Some("both"));
    ui.apply_ops(r#"[["r",1,11],["r",1,12],["r",1,13],["r",1,14]]"#)
        .unwrap();
    ui.action(Action::Next);
    ui.action(Action::Right);
    assert_eq!(ui.focused(), Some(10));
}
