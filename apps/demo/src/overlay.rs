use orion_core::{ROOT_ID, Ui};
use serde_json::{Value as Json, json};

use crate::messages;

const STYLE: &str = include_str!("overlay.style.json");
const STYLE_KEY: &str = "orion-errors";
const PANEL_CLASS: &str = "orion-errors";
const TITLE_CLASS: &str = "orion-errors-title";
const PANEL_ID: u32 = 1;

pub fn report(diagnostics: &[String]) {
    eprintln!("{}", messages::CSS_LINT_FAILED);
    for line in diagnostics {
        eprintln!("{line}");
    }
}

pub fn build(fonts: &[std::rc::Rc<[u8]>], diagnostics: &[String]) -> Ui {
    let mut ui = Ui::new();
    for bytes in fonts {
        ui.add_font(bytes).expect(messages::BAD_FONT);
    }
    let style: Json = serde_json::from_str(STYLE).expect(messages::BAD_OVERLAY);
    let mut ops = vec![
        json!(["S", STYLE_KEY, style]),
        json!(["c", PANEL_ID, "div"]),
        json!(["a", PANEL_ID, "class", PANEL_CLASS]),
        json!(["i", ROOT_ID, PANEL_ID, null]),
    ];
    let title = std::iter::once((Some(TITLE_CLASS), messages::CSS_LINT_FAILED));
    let lines = diagnostics.iter().map(|line| (None, line.as_str()));
    for (index, (class, text)) in title.chain(lines).enumerate() {
        let element = PANEL_ID + 1 + 2 * index as u32;
        let leaf = element + 1;
        ops.push(json!(["c", element, "div"]));
        if let Some(class) = class {
            ops.push(json!(["a", element, "class", class]));
        }
        ops.push(json!(["t", leaf, text]));
        ops.push(json!(["i", element, leaf, null]));
        ops.push(json!(["i", PANEL_ID, element, null]));
    }
    ui.apply_ops(&Json::Array(ops).to_string())
        .expect(messages::BAD_OVERLAY);
    ui
}
