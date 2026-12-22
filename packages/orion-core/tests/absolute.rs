use orion_core::{StyleSheet, Ui};
use std::fmt::Write;

const STYLES: &str = r#"{
  "version": 0,
  "rules": [
    { "selector": [{ "tag": "div" }],
      "declarations": [["display", "flex"], ["padding-left", {"px": 3}], ["padding-top", {"px": 2}]] },
    { "selector": [{ "classes": ["frame"] }], "declarations": [["position", "relative"], ["min-width", {"px": 40}]] },
    { "selector": [{ "classes": ["pin"] }],
      "declarations": [["position", "absolute"], ["right", {"px": 5}], ["top", {"px": 7}],
                       ["width", {"px": 11}], ["height", {"px": 13}]] },
    { "selector": [{ "classes": ["block"] }], "declarations": [["display", "block"], ["height", {"px": 9}]] },
    { "selector": [{ "classes": ["gone"] }], "declarations": [["display", "none"]] },
    { "selector": [{ "tag": "div", "pseudo": ["last-child"] }], "declarations": [["padding-top", {"px": 6}]] }
  ]
}"#;
const CLASSES: [&str; 6] = ["frame", "pin", "block", "gone", "frame pin", ""];
const RUNS: u64 = 100;
const STEPS: usize = 80;

fn ui(ops: &str) -> Ui {
    let mut ui = Ui::new();
    ui.set_viewport(400.0, 300.0, 1.0);
    ui.set_style_sheet("app.css", StyleSheet::from_json(STYLES).unwrap());
    ui.apply_ops(ops).unwrap();
    ui.update();
    ui
}

#[test]
fn a_box_can_lose_its_last_absolute_child() {
    let mut ui = ui(r#"[["c",1,"div"],["a",1,"class","frame"],["i",0,1,null],
                        ["c",2,"div"],["a",2,"class","pin"],["i",1,2,null]]"#);
    ui.apply_ops(r#"[["r",1,2]]"#).unwrap();
    assert!(ui.update());
    assert_eq!(ui.node_count(), 2);
}

#[test]
fn a_hidden_box_can_lose_its_last_absolute_child() {
    let mut ui = ui(
        r#"[["c",1,"div"],["i",0,1,null],["c",2,"div"],["a",2,"class","frame"],["i",1,2,null],
                        ["c",3,"div"],["a",3,"class","pin"],["i",2,3,null]]"#,
    );
    ui.apply_ops(r#"[["a",1,"class","gone"]]"#).unwrap();
    ui.update();
    ui.apply_ops(r#"[["r",2,3]]"#).unwrap();
    assert!(ui.update());
    assert_eq!(ui.node_box(2).unwrap()[2..], [0.0, 0.0]);
}

#[test]
fn an_absolute_child_moves_to_another_box() {
    let mut ui = ui(r#"[["c",1,"div"],["a",1,"class","frame"],["i",0,1,null],
                        ["c",2,"div"],["a",2,"class","frame"],["i",0,2,null],
                        ["c",3,"div"],["a",3,"class","pin"],["i",1,3,null]]"#);
    ui.apply_ops(r#"[["i",2,3,null]]"#).unwrap();
    ui.update();
    let frame = ui.node_box(2).unwrap();
    let pin = ui.node_box(3).unwrap();
    assert_eq!(pin[0] + pin[2], frame[0] + frame[2] - 5.0);
}

#[test]
fn a_box_forgets_an_absolute_child_that_moves_out_and_hides() {
    let mut ui = ui(r#"[["c",1,"div"],["a",1,"class","frame"],["i",0,1,null],
                        ["c",2,"div"],["a",2,"class","pin"],["i",1,2,null],
                        ["c",3,"div"],["a",3,"class","pin"],["i",2,3,null]]"#);
    ui.apply_ops(r#"[["r",2,3],["i",0,2,null],["a",2,"class","gone"]]"#)
        .unwrap();
    assert!(ui.update());
}

#[test]
fn a_box_without_a_position_holds_its_absolute_children() {
    let ui = ui(r#"[["c",1,"div"],["a",1,"class","frame"],["i",0,1,null],
                    ["c",2,"section"],["i",1,2,null],
                    ["c",3,"div"],["a",3,"class","pin"],["i",2,3,null]]"#);
    let (section, pin) = (ui.node_box(2).unwrap(), ui.node_box(3).unwrap());
    assert_eq!(pin[0] + pin[2], section[0] + section[2] - 5.0);
}

struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % end as u64) as usize
    }
}

#[derive(Default)]
struct Model {
    nodes: Vec<(u32, u32, &'static str)>,
    last: u32,
}

impl Model {
    fn inside(&self, mut node: u32, ancestor: u32) -> bool {
        while node != 0 && node != ancestor {
            node = self.nodes.iter().find(|n| n.0 == node).unwrap().1;
        }
        node == ancestor
    }

    fn remove(&mut self, node: u32) {
        let gone: Vec<u32> = self.nodes.iter().map(|n| n.0).collect();
        let gone: Vec<u32> = gone.into_iter().filter(|&n| self.inside(n, node)).collect();
        self.nodes.retain(|n| !gone.contains(&n.0));
    }

    /// One random change, as an op; the moved or added node is always the last child.
    fn step(&mut self, random: &mut Random) -> String {
        let class = CLASSES[random.below(CLASSES.len())];
        let parent = match random.below(self.nodes.len() + 1) {
            0 => 0,
            n => self.nodes[n - 1].0,
        };
        let kind = random.below(5);
        if kind < 2 || self.nodes.is_empty() {
            self.last += 1;
            let id = self.last;
            self.nodes.push((id, parent, class));
            return format!(
                r#"["c",{id},"div"],["a",{id},"class","{class}"],["i",{parent},{id},null]"#
            );
        }
        let at = random.below(self.nodes.len());
        let (id, old, _) = self.nodes[at];
        match kind {
            2 => {
                self.remove(id);
                format!(r#"["r",{old},{id}]"#)
            }
            3 if !self.inside(parent, id) => {
                let node = self.nodes.remove(at);
                self.nodes.push((id, parent, node.2));
                format!(r#"["i",{parent},{id},null]"#)
            }
            _ => {
                self.nodes[at].2 = class;
                format!(r#"["a",{id},"class","{class}"]"#)
            }
        }
    }

    fn fresh(&self) -> Ui {
        let mut ops = String::new();
        for (id, _, class) in &self.nodes {
            write!(ops, r#"["c",{id},"div"],["a",{id},"class","{class}"],"#).unwrap();
        }
        for (id, parent, _) in &self.nodes {
            write!(ops, r#"["i",{parent},{id},null],"#).unwrap();
        }
        ui(&format!("[{}]", ops.trim_end_matches(',')))
    }
}

#[test]
fn random_changes_lay_out_like_a_fresh_tree() {
    for seed in 1..=RUNS {
        let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut model = Model::default();
        let mut live = ui("[]");
        for step in 0..STEPS {
            let ops = model.step(&mut random);
            live.apply_ops(&format!("[{ops}]")).unwrap();
            if random.below(3) == 0 {
                continue;
            }
            live.update();
            let fresh = model.fresh();
            for &(id, ..) in &model.nodes {
                assert_eq!(
                    live.node_box(id),
                    fresh.node_box(id),
                    "seed {seed}, step {step}, node {id} after {ops}"
                );
            }
        }
    }
}
