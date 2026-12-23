//! What a change restyles, against the same document with everything restyled again.
use orion_core::{Action, StyleSheet, Ui};

const SHEET: &str = "app.css";
const CLASSES: &[&str] = &["row", "name", "on", "list", "wide", "page"];
const ROOT: u32 = 0;
const ELEMENTS: u32 = 24;
const STEPS: u32 = 400;

fn rule(selector: &str, color: u32) -> String {
    let shade = f64::from(color) / 16.0;
    format!(
        r#"{{"selector":[{selector}],"declarations":[["background-color",{{"color":[{shade},{shade},1,1]}}]]}}"#
    )
}

fn sheet() -> StyleSheet {
    let size = r#"{"selector":[{"tag":"button"}],"declarations":[["width",{"px":60}],["min-height",{"px":4}]]}"#;
    let selectors = [
        r#"{"tag":"button"}"#,
        r#"{"classes":["name"]}"#,
        r#"{"classes":["row","wide"]}"#,
        r#"{"classes":["on"]},{"classes":["name"]}"#,
        r#"{"classes":["page"]},{"tag":"button","combinator":"child"}"#,
        r#"{"id":"first"}"#,
        r#"{"id":"first"},{"classes":["row"]}"#,
        r#"{"classes":["row"],"pseudo":["focus"]}"#,
        r#"{"classes":["row"],"pseudo":["focus"]},{"classes":["wide"]}"#,
        r#"{"classes":["list"],"pseudo":["focus-within"]},{"classes":["on"]}"#,
        r#"{"classes":["list"],"pseudo":["hover"]},{"classes":["name"]}"#,
        r#"{"classes":["wide"],"pseudo":["hover"]}"#,
        r#"{"pseudo":["disabled"]}"#,
        r#"{"classes":["page"],"pseudo":["disabled"]},{"tag":"button"}"#,
        r#"{"classes":["name"],"pseudo":["last-child"]}"#,
    ];
    let rules: Vec<String> = selectors
        .iter()
        .zip(1..)
        .map(|(selector, color)| rule(selector, color))
        .collect();
    let json = format!(r#"{{"version":0,"rules":[{size},{}]}}"#, rules.join(","));
    StyleSheet::from_json(&json).unwrap()
}

/// The same numbers on every run.
struct Numbers(u32);

impl Numbers {
    fn below(&mut self, end: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % end
    }

    fn classes(&mut self) -> String {
        let picked = CLASSES.iter().filter(|_| self.below(3) == 0);
        picked.copied().collect::<Vec<_>>().join(" ")
    }
}

fn tree(numbers: &mut Numbers) -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 400.0, 1.0);
    ui.set_style_sheet(SHEET, sheet());
    let mut ops = Vec::new();
    for id in 1..=ELEMENTS {
        let parent = if id < 4 { ROOT } else { numbers.below(id) };
        ops.push(format!(r#"["c",{id},"button"]"#));
        ops.push(format!(r#"["a",{id},"class","{}"]"#, numbers.classes()));
        ops.push(format!(r#"["i",{parent},{id},null]"#));
    }
    ui.apply_ops(&format!("[{}]", ops.join(","))).unwrap();
    ui.update();
    ui
}

fn change(ui: &mut Ui, numbers: &mut Numbers) {
    let id = 1 + numbers.below(ELEMENTS);
    let op = match numbers.below(6) {
        0 => {
            ui.action(Action::ALL[numbers.below(6) as usize]);
            return;
        }
        1 => {
            let place = |n: &mut Numbers| n.below(100) as f32;
            ui.pointer_move(place(numbers), place(numbers));
            return;
        }
        2 => format!(r#"["a",{id},"id","first"]"#),
        3 => format!(r#"["x",{id},"id"]"#),
        4 if numbers.below(2) == 0 => format!(r#"["a",{id},"disabled",""]"#),
        4 => format!(r#"["x",{id},"disabled"]"#),
        _ => format!(r#"["a",{id},"class","{}"]"#, numbers.classes()),
    };
    ui.apply_ops(&format!("[{op}]")).unwrap();
}

#[test]
fn a_change_restyles_all_that_it_can_reach() {
    for seed in 0..8 {
        let mut numbers = Numbers(seed);
        let mut ui = tree(&mut numbers);
        for step in 0..STEPS {
            change(&mut ui, &mut numbers);
            ui.update();
            let shown = format!("{:?}", ui.display_list().items);
            ui.set_style_sheet(SHEET, sheet());
            ui.update();
            let whole = format!("{:?}", ui.display_list().items);
            assert_eq!(shown, whole, "seed {seed}, step {step}");
        }
    }
}
