use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use orion_core::{DrawItem, Ui};
use orion_js::{LogLevel, LogSink, UiRuntime};

const APP: &str = r#"
let pending = JSON.stringify([
  ["c", 4, "img"], ["a", 4, "src", globalThis.inlined], ["i", 0, 4, null],
  ["c", 1, "img"], ["a", 1, "src", "icons/dot.png"], ["i", 0, 1, null],
  ["c", 2, "img"], ["a", 2, "src", "../outside.png"], ["i", 0, 2, null],
  ["c", 3, "img"], ["a", 3, "src", "host:portrait"], ["i", 0, 3, null],
]);
globalThis.__orionTakeOps = () => { const ops = pending; pending = null; return ops; };
"#;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    bytes
        .chunks(3)
        .flat_map(|chunk| {
            let n =
                chunk.iter().fold(0u32, |n, &b| (n << 8) | u32::from(b)) << (8 * (3 - chunk.len()));
            (0..4).map(move |i| match i <= chunk.len() {
                true => char::from(BASE64[(n >> (18 - 6 * i)) as usize & 63]),
                false => '=',
            })
        })
        .collect()
}

fn bundle_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("orion-images");
    std::fs::create_dir_all(dir.join("icons")).unwrap();
    let file = std::fs::File::create(dir.join("icons/dot.png")).unwrap();
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), 3, 2);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[255, 0, 0].repeat(6)).unwrap();
    dir
}

#[test]
fn bundle_pictures_load_and_paths_stay_inside_the_bundle() {
    let warnings = Rc::new(RefCell::new(Vec::new()));
    let sink = warnings.clone();
    let log: LogSink = Rc::new(move |level, message: &str| {
        if level == LogLevel::Warn {
            sink.borrow_mut().push(message.to_owned());
        }
    });
    let mut ui = Ui::new();
    ui.set_viewport(200.0, 200.0, 1.0);
    let mut runtime = UiRuntime::new(ui, log).unwrap();
    let dir = bundle_dir();
    let inlined = base64(&std::fs::read(dir.join("icons/dot.png")).unwrap());
    let prefix = format!("globalThis.inlined = \"data:image/png;base64,{inlined}\";");
    runtime.set_image_folder(&dir);
    runtime.load("app.js", &format!("{prefix}{APP}")).unwrap();
    runtime.update(16.0).unwrap();

    assert_eq!(runtime.ui.node_box(1).unwrap()[2..], [3.0, 2.0]);
    let uploads = runtime.ui.take_image_uploads();
    assert_eq!(uploads.len(), 2, "the file and the inlined copy");
    assert_eq!(runtime.ui.node_box(4).unwrap()[2..], [3.0, 2.0]);
    assert_eq!(uploads[0].data[..4], [255, 0, 0, 255]);
    assert_eq!(
        runtime.ui.missing_images(),
        vec!["../outside.png".to_owned(), "host:portrait".to_owned()]
    );
    let warnings = warnings.borrow();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("leaves the bundle folder"));
    let drawn = runtime
        .ui
        .display_list()
        .items
        .iter()
        .filter(|item| matches!(item, DrawItem::Image { .. }))
        .count();
    assert_eq!(drawn, 2);
}

const HIDDEN: &str = r#"
let pending = JSON.stringify([
  ["c", 1, "div"], ["y", 1, "display", "none"], ["i", 0, 1, null],
  ["c", 2, "img"], ["a", 2, "src", "icons/dot.png"], ["i", 1, 2, null],
]);
globalThis.__orionTakeOps = () => { const ops = pending; pending = null; return ops; };
"#;
const MOST_UPDATES: usize = 500;

#[test]
fn a_hidden_picture_is_read_before_it_shows() {
    let mut ui = Ui::new();
    ui.set_viewport(200.0, 200.0, 1.0);
    let mut runtime = UiRuntime::new(ui, Rc::new(|_, _| ())).unwrap();
    runtime.set_image_folder(&bundle_dir());
    runtime.load("app.js", HIDDEN).unwrap();

    let read = (0..MOST_UPDATES).any(|at| {
        runtime.update(at as f64).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        runtime.ui.missing_images().is_empty()
    });
    assert!(read, "nothing asked for it to be drawn, and it is there");
    assert_eq!(runtime.ui.take_image_uploads().len(), 1);
}
