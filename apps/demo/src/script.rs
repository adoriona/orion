use orion_core::Action;
use orion_js::UiRuntime;

use crate::messages;

const SEPARATOR: char = ',';

pub enum Step {
    Action(Action),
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
                Action::parse(token)
                    .map(Step::Action)
                    .unwrap_or_else(|| panic!("{}", messages::bad_step(token)))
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
            Step::Action(action) => runtime.action(*action),
        };
        if let Err(error) = result {
            eprintln!("{error}");
        }
    }
}
