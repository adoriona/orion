use std::fmt::Write;

use orion_core::{StyleSheet, Ui};

const FONT: &[u8] = include_bytes!("../../fonts/NotoSans-Regular.ttf");
const RUNS: u64 = 6;
const STEPS: usize = 30;
const LABELS: u32 = 8;
const TEXTS: [&str; 9] = [
    "",
    "10:41",
    "10:42",
    "19:07",
    "W",
    "level 3",
    "a label of several words",
    "the same label, now a good deal longer than the box that holds it",
    "one\u{a0}line",
];

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "div" }],
      "declarations": [["display", "flex"], ["flex-wrap", "wrap"], ["row-gap", {"px": 4}], ["column-gap", {"px": 4}], ["width", {"px": 260}]] },
    { "selector": [{ "tag": "span" }], "declarations": [["font-size", {"px": 14}]] },
    { "selector": [{ "classes": ["column"] }], "declarations": [["flex-direction", "column"]] },
    { "selector": [{ "classes": ["narrow"] }], "declarations": [["max-width", {"px": 60}]] },
    { "selector": [{ "classes": ["grow"] }], "declarations": [["flex-grow", 1]] },
    { "selector": [{ "classes": ["small"] }], "declarations": [["font-size", {"px": 9}]] }
  ]
}"#;

struct Random(u64);

impl Random {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % count as u64) as usize
    }
}

/// `LABELS` texts, each in its own `<span>`: span `n` is node `n * 2`, its text the next one.
fn screen(kind: &str, labels: &[(&str, &str)]) -> Ui {
    let mut ui = Ui::new();
    ui.add_font(FONT).unwrap();
    ui.set_viewport(300.0, 400.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    let mut ops = format!(r#"["c",1,"div"],["a",1,"class","{kind}"],["i",0,1,null]"#);
    for (at, (class, text)) in labels.iter().enumerate() {
        let (span, label) = (at * 2 + 2, at * 2 + 3);
        write!(
            ops,
            r#",["c",{span},"span"],["a",{span},"class","{class}"],["t",{label},"{text}"],["i",{span},{label},null],["i",1,{span},null]"#
        )
        .unwrap();
    }
    ui.apply_ops(&format!("[{ops}]")).unwrap();
    ui.update();
    ui
}

#[test]
fn a_new_text_lays_out_like_a_fresh_screen() {
    for seed in 1..=RUNS {
        let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let kind = ["", "column"][random.below(2)];
        let mut labels: Vec<(&str, &str)> = (0..LABELS)
            .map(|_| {
                let class = ["", "narrow", "grow", "small"][random.below(4)];
                (class, TEXTS[random.below(TEXTS.len())])
            })
            .collect();
        let mut live = screen(kind, &labels);
        for step in 0..STEPS {
            let at = random.below(labels.len());
            labels[at].1 = TEXTS[random.below(TEXTS.len())];
            let label = at * 2 + 3;
            live.apply_ops(&format!(r#"[["s",{label},"{}"]]"#, labels[at].1))
                .unwrap();
            live.update();
            let fresh = screen(kind, &labels);
            for node in 1..=LABELS * 2 + 1 {
                assert_eq!(
                    live.node_box(node),
                    fresh.node_box(node),
                    "seed {seed}, step {step}, node {node}, {labels:?}"
                );
            }
            assert_eq!(live.display_list().items, fresh.display_list().items);
        }
    }
}
