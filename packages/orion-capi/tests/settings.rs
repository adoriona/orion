use std::ffi::{CStr, CString};
use std::ptr;

use orion_capi::*;

mod common;
use common::*;

#[test]
fn typed_text_reaches_the_focused_field() {
    let dir = CString::new(SETTINGS_DIST).unwrap();
    let schema = CString::new(DEMO_SCHEMA).unwrap();
    let runtime = create(&OrionConfig {
        host_schema_json: schema.as_ptr(),
        ..config(&dir)
    })
    .expect("settings bundle loads (run `dev.sh build` first)");
    frame(&runtime, 0.0);
    let mut rect = [0.0f32; 4];
    assert!(!unsafe { orion_text_input_rect(runtime.0, rect.as_mut_ptr()) });
    let class = CString::new("field").unwrap();
    assert!(unsafe { orion_box_by_class(runtime.0, class.as_ptr(), rect.as_mut_ptr()) });
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    unsafe {
        orion_pointer_move(runtime.0, x, y, ptr::null_mut());
        orion_pointer_down(runtime.0, x, y, ptr::null_mut());
        orion_pointer_up(runtime.0, x, y, ptr::null_mut());
    }
    let mut field = [0.0f32; 4];
    assert!(unsafe { orion_text_input_rect(runtime.0, field.as_mut_ptr()) });
    assert_eq!(field, rect, "the soft keyboard goes under the field");
    let typed = CString::new("Kai").unwrap();
    unsafe {
        assert_eq!(orion_text_input(runtime.0, typed.as_ptr()), OrionStatus::Ok);
        assert_eq!(orion_key(runtime.0, ORION_KEY_BACKSPACE), OrionStatus::Ok);
        assert_eq!(orion_key(runtime.0, 99), OrionStatus::InvalidArgument);
    }
    frame(&runtime, 16.0);
    assert_eq!(text(&runtime, "hello").as_deref(), Some("Playing as Ka"));
}

#[test]
fn the_accessibility_tree_names_every_control() {
    let dir = CString::new(SETTINGS_DIST).unwrap();
    let schema = CString::new(DEMO_SCHEMA).unwrap();
    let runtime = create(&OrionConfig {
        host_schema_json: schema.as_ptr(),
        ..config(&dir)
    })
    .expect("settings bundle loads (run `dev.sh build` first)");
    frame(&runtime, 0.0);
    let json = unsafe { CStr::from_ptr(orion_accessibility_json(runtime.0)) };
    let tree: serde_json::Value = serde_json::from_str(json.to_str().unwrap()).unwrap();
    let controls: Vec<(String, String)> = tree
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| node["focusable"] == true || node["role"] == "meter")
        .map(|node| {
            let field = |key: &str| node[key].as_str().unwrap_or_default().to_owned();
            (field("role"), field("name"))
        })
        .collect();
    let expected = [
        ("textbox", "Name"),
        ("button", "Volume down"),
        ("meter", "Volume"),
        ("button", "Volume up"),
        ("switch", "Music"),
        ("switch", "Subtitles"),
        ("button", "Previous language"),
        ("button", "Next language"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(r, n)| (r.to_string(), n.to_string()))
        .collect();
    assert_eq!(controls, expected);
    let music = tree
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["name"] == "Music" && n["role"] == "switch");
    assert_eq!(
        music.unwrap()["states"][0],
        serde_json::json!(["checked", "false"])
    );
    unsafe { assert_eq!(orion_set_text_scale(runtime.0, 1.5), OrionStatus::Ok) };
}
