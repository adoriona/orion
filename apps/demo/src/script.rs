use orion_core::{Action, Key};
use orion_js::{Error, UiRuntime};

use crate::messages;

const SEPARATOR: char = ',';
const FIELD: char = ':';
const TAP: &str = "tap";
const DRAG: &str = "drag";
const TYPE: &str = "type";
const KEY: &str = "key";
const FINGER: u64 = 1;
const DRAG_MOVES: u32 = 6;

pub enum Step {
    Action(Action),
    Tap(String),
    Drag(String, f32),
    Type(String),
    Key(Key),
}

impl Step {
    fn parse(token: &str) -> Option<Self> {
        let mut fields = token.split(FIELD);
        let head = fields.next()?;
        match (head, fields.next(), fields.next()) {
            (TAP, Some(class), None) => Some(Step::Tap(class.into())),
            (DRAG, Some(class), Some(dy)) => Some(Step::Drag(class.into(), dy.parse().ok()?)),
            (TYPE, Some(text), None) => Some(Step::Type(text.into())),
            (KEY, Some(name), None) => Key::parse(name).map(Step::Key),
            (name, None, None) => Action::parse(name).map(Step::Action),
            _ => None,
        }
    }
}

pub struct Script {
    steps: Vec<Step>,
    every: u64,
}

impl Script {
    pub fn parse(text: &str, every: u64) -> Self {
        let steps = text
            .split(SEPARATOR)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|token| {
                Step::parse(token).unwrap_or_else(|| panic!("{}", messages::bad_step(token)))
            })
            .collect();
        Self { steps, every }
    }

    pub fn run(&self, frame: u64, runtime: &mut UiRuntime) {
        if frame == 0 || !frame.is_multiple_of(self.every) {
            return;
        }
        let Some(step) = self.steps.get((frame / self.every - 1) as usize) else {
            return;
        };
        let result = match step {
            Step::Action(action) => runtime.action(*action).map(drop),
            Step::Tap(class) => tap(runtime, class),
            Step::Drag(class, dy) => drag(runtime, class, *dy),
            Step::Type(text) => runtime.text_input(text),
            Step::Key(key) => runtime.key(*key),
        };
        if let Err(error) = result {
            eprintln!("{error}");
        }
    }
}

fn visible_center(runtime: &mut UiRuntime, class: &str) -> Option<(f32, f32)> {
    let ui = &mut runtime.ui;
    ui.elements_by_class(class).into_iter().find_map(|id| {
        let [x, y, w, h] = ui.node_box(id)?;
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let hit = ui.element_at(cx, cy)?;
        ui.is_inside(id, hit).then_some((cx, cy))
    })
}

fn tap(runtime: &mut UiRuntime, class: &str) -> Result<(), Error> {
    let Some((x, y)) = visible_center(runtime, class) else {
        eprintln!("{}", messages::nothing_to_touch(class));
        return Ok(());
    };
    runtime.touch_start(FINGER, x, y)?;
    runtime.touch_end(FINGER, x, y)
}

fn drag(runtime: &mut UiRuntime, class: &str, dy: f32) -> Result<(), Error> {
    let Some((x, y)) = visible_center(runtime, class) else {
        eprintln!("{}", messages::nothing_to_touch(class));
        return Ok(());
    };
    runtime.touch_start(FINGER, x, y)?;
    for step in 1..=DRAG_MOVES {
        runtime.touch_move(FINGER, x, y + dy * step as f32 / DRAG_MOVES as f32)?;
    }
    runtime.touch_end(FINGER, x, y + dy)
}
