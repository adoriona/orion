use std::ffi::{CStr, CString, c_char};
use std::ptr;

use orion_capi::*;

const COUNTER_DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/counter/dist");
const SHOP_DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/shop/dist");
const SHOP_SCHEMA: &str = include_str!("../../../apps/shop/host.schema.json");
const SETTINGS_DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/settings/dist");
const DEMO_SCHEMA: &str = include_str!("../../../apps/demo/host.schema.json");
const HANG_AFTER_LOAD: &str = "setTimeout(() => { for (;;) {} }, 0);";
const TIME_LIMIT_MS: u32 = 20;
const ERROR_LEN: usize = 256;

struct Runtime(*mut OrionRuntime);

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe { orion_runtime_free(self.0) };
    }
}

fn config(dir: &CStr) -> OrionConfig {
    OrionConfig {
        abi_version: ORION_ABI_VERSION,
        bundle_dir: dir.as_ptr(),
        host_schema_json: ptr::null(),
        width: 640.0,
        height: 360.0,
        scale: 1.0,
        log: None,
        log_user: ptr::null_mut(),
        community: false,
        memory_limit: 0,
        time_limit_ms: 0,
    }
}

fn create(config: &OrionConfig) -> Result<Runtime, String> {
    let mut error = [0 as c_char; ERROR_LEN];
    let runtime = unsafe { orion_runtime_new(config, error.as_mut_ptr(), ERROR_LEN) };
    if runtime.is_null() {
        let message = unsafe { CStr::from_ptr(error.as_ptr()) };
        return Err(message.to_string_lossy().into_owned());
    }
    Ok(Runtime(runtime))
}

fn counter() -> Runtime {
    let dir = CString::new(COUNTER_DIST).unwrap();
    create(&config(&dir)).expect("counter bundle loads (run `dev.sh build` first)")
}

fn frame(runtime: &Runtime, now_ms: f64) -> bool {
    let mut changed = false;
    let status = unsafe { orion_update(runtime.0, now_ms, &mut changed) };
    assert_eq!(status, OrionStatus::Ok);
    changed
}

fn text(runtime: &Runtime, class: &str) -> Option<String> {
    let class = CString::new(class).unwrap();
    let text = unsafe { orion_text_by_class(runtime.0, class.as_ptr()) };
    (!text.is_null()).then(|| {
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    })
}

fn last_error(runtime: &Runtime) -> String {
    unsafe { CStr::from_ptr(orion_last_error(runtime.0)) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn first_frame_paints_rects_and_glyphs() {
    let runtime = counter();
    assert!(frame(&runtime, 0.0));
    let (mut count, mut width, mut height) = (0, 0, 0);
    let items = unsafe { orion_display_list(runtime.0, &mut count, &mut width, &mut height) };
    let items = unsafe { std::slice::from_raw_parts(items, count) };
    assert_eq!((width, height), (640, 360));
    assert!(items.iter().any(|i| i.kind == OrionDrawKind::Rect));
    assert!(items.iter().any(|i| i.kind == OrionDrawKind::Glyph));

    let mut uploads = 0;
    let first = unsafe { orion_take_glyph_uploads(runtime.0, &mut uploads) };
    let first = unsafe { std::slice::from_raw_parts(first, uploads) };
    assert!(!first.is_empty());
    assert!(first.iter().all(|u| !u.alpha.is_null() && u.width > 0));
    unsafe { orion_take_glyph_uploads(runtime.0, &mut uploads) };
    assert_eq!(uploads, 0, "glyphs are uploaded once");
}

#[test]
fn clicking_a_button_runs_the_handler() {
    let runtime = counter();
    frame(&runtime, 0.0);
    assert_eq!(text(&runtime, "count").as_deref(), Some("0"));
    let class = CString::new("primary").unwrap();
    let mut rect = [0.0f32; 4];
    assert!(unsafe { orion_box_by_class(runtime.0, class.as_ptr(), rect.as_mut_ptr()) });
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    unsafe {
        assert_eq!(orion_pointer_move(runtime.0, x, y), OrionStatus::Ok);
        assert_eq!(orion_pointer_down(runtime.0, x, y), OrionStatus::Ok);
        assert_eq!(orion_pointer_up(runtime.0, x, y), OrionStatus::Ok);
    }
    frame(&runtime, 16.0);
    assert_eq!(text(&runtime, "count").as_deref(), Some("1"));
}

#[test]
fn gamepad_actions_focus_and_press_buttons() {
    let runtime = counter();
    frame(&runtime, 0.0);
    for action in [ORION_ACTION_DOWN, ORION_ACTION_RIGHT, ORION_ACTION_ACTIVATE] {
        assert_eq!(unsafe { orion_action(runtime.0, action) }, OrionStatus::Ok);
    }
    frame(&runtime, 16.0);
    assert_eq!(text(&runtime, "count").as_deref(), Some("1"));
    assert_eq!(
        unsafe { orion_action(runtime.0, 99) },
        OrionStatus::InvalidArgument
    );
}

#[test]
fn a_tap_presses_the_button_under_the_finger() {
    let runtime = counter();
    frame(&runtime, 0.0);
    let class = CString::new("primary").unwrap();
    let mut rect = [0.0f32; 4];
    assert!(unsafe { orion_box_by_class(runtime.0, class.as_ptr(), rect.as_mut_ptr()) });
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    unsafe {
        assert_eq!(orion_touch_start(runtime.0, 3, x, y), OrionStatus::Ok);
        assert_eq!(orion_touch_end(runtime.0, 3, x, y), OrionStatus::Ok);
    }
    frame(&runtime, 16.0);
    assert_eq!(text(&runtime, "count").as_deref(), Some("1"));
    let settled = (2..30).any(|n| {
        frame(&runtime, n as f64 * 16.0);
        !unsafe { orion_animating(runtime.0) }
    });
    assert!(settled, "the press transitions end and no fling is left");
}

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
        orion_pointer_move(runtime.0, x, y);
        orion_pointer_down(runtime.0, x, y);
        orion_pointer_up(runtime.0, x, y);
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
fn wrong_abi_version_is_refused_with_a_message() {
    let dir = CString::new(COUNTER_DIST).unwrap();
    let mut config = config(&dir);
    config.abi_version = ORION_ABI_VERSION + 1;
    let error = create(&config).err().unwrap();
    assert!(error.contains("abi_version"), "{error}");
}

#[test]
fn missing_bundle_is_refused_with_a_message() {
    let dir = CString::new("/nonexistent/orion/bundle").unwrap();
    let error = create(&config(&dir)).err().unwrap();
    assert!(!error.is_empty());
}

#[test]
fn bad_calls_report_an_error_instead_of_crashing() {
    let runtime = counter();
    let key = CString::new("player").unwrap();
    let bad_json = CString::new("{not json").unwrap();
    let status = unsafe { orion_set_state(runtime.0, key.as_ptr(), bad_json.as_ptr()) };
    assert_eq!(status, OrionStatus::Error);
    assert!(last_error(&runtime).contains("JSON"));
    let status = unsafe { orion_set_state(runtime.0, ptr::null(), bad_json.as_ptr()) };
    assert_eq!(status, OrionStatus::Error);
    let status = unsafe { orion_update(ptr::null_mut(), 0.0, ptr::null_mut()) };
    assert_eq!(status, OrionStatus::InvalidArgument);
}

#[test]
fn version_is_nul_terminated() {
    let version = unsafe { CStr::from_ptr(orion_version()) };
    assert_eq!(version.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn permission_bits_match_the_runtime() {
    use orion_js::Permission;
    assert_eq!(Permission::StateRead.bit(), ORION_PERMISSION_STATE_READ);
    assert_eq!(Permission::CommandUi.bit(), ORION_PERMISSION_COMMAND_UI);
    assert_eq!(
        Permission::CommandGameplay.bit(),
        ORION_PERMISSION_COMMAND_GAMEPLAY
    );
}

fn shop(schema: &str, community: bool) -> Result<Runtime, String> {
    let dir = CString::new(SHOP_DIST).unwrap();
    let schema = CString::new(schema).unwrap();
    let mut config = config(&dir);
    config.host_schema_json = schema.as_ptr();
    config.community = community;
    create(&config)
}

#[test]
fn community_ui_gets_silent_permissions_until_the_player_accepts() {
    let runtime = shop(SHOP_SCHEMA, true).unwrap();
    let requested = unsafe { orion_requested_permissions(runtime.0) };
    assert_eq!(
        requested,
        ORION_PERMISSION_STATE_READ | ORION_PERMISSION_COMMAND_GAMEPLAY
    );
    assert_eq!(
        unsafe { orion_granted_permissions(runtime.0) },
        ORION_PERMISSION_STATE_READ
    );
    let everything = u32::MAX;
    assert_eq!(
        unsafe { orion_grant_permissions(runtime.0, everything) },
        OrionStatus::Ok
    );
    assert_eq!(unsafe { orion_granted_permissions(runtime.0) }, requested);
    let trusted = shop(SHOP_SCHEMA, false).unwrap();
    assert_eq!(unsafe { orion_granted_permissions(trusted.0) }, everything);
}

#[test]
fn a_host_api_the_ui_does_not_support_is_refused() {
    let newer = SHOP_SCHEMA.replace("\"api\": \"1.0.0\"", "\"api\": \"2.0.0\"");
    let error = shop(&newer, true).err().unwrap();
    assert!(error.contains("^1.0.0"), "{error}");
}

#[test]
fn a_hanging_community_ui_reports_limit_exceeded() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("hang");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("orion.json"), "{}").unwrap();
    std::fs::write(dir.join("app.js"), HANG_AFTER_LOAD).unwrap();
    let dir = CString::new(dir.to_str().unwrap()).unwrap();
    let mut config = config(&dir);
    config.community = true;
    config.time_limit_ms = TIME_LIMIT_MS;
    let runtime = create(&config).unwrap();
    let status = unsafe { orion_update(runtime.0, 0.0, ptr::null_mut()) };
    assert_eq!(status, OrionStatus::LimitExceeded);
    assert!(last_error(&runtime).contains("limit"));
    let again = unsafe { orion_update(runtime.0, 16.0, ptr::null_mut()) };
    assert_eq!(again, OrionStatus::LimitExceeded);
}
