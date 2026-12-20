use gilrs::{Axis, Button, EventType, Gilrs};
use orion_core::Action;
use winit::keyboard::{Key, NamedKey};

const KEYS: &[(NamedKey, Action)] = &[
    (NamedKey::ArrowUp, Action::Up),
    (NamedKey::ArrowDown, Action::Down),
    (NamedKey::ArrowLeft, Action::Left),
    (NamedKey::ArrowRight, Action::Right),
    (NamedKey::Enter, Action::Activate),
    (NamedKey::Space, Action::Activate),
    (NamedKey::Escape, Action::Cancel),
];

const BUTTONS: &[(Button, Action)] = &[
    (Button::DPadUp, Action::Up),
    (Button::DPadDown, Action::Down),
    (Button::DPadLeft, Action::Left),
    (Button::DPadRight, Action::Right),
    (Button::South, Action::Activate),
    (Button::East, Action::Cancel),
    (Button::RightTrigger, Action::Next),
    (Button::LeftTrigger, Action::Previous),
];

const STICK: &[(Axis, Action, Action)] = &[
    (Axis::LeftStickX, Action::Left, Action::Right),
    (Axis::LeftStickY, Action::Down, Action::Up),
];

const STICK_THRESHOLD: f32 = 0.6;

pub fn repeats(action: Action) -> bool {
    !matches!(action, Action::Activate | Action::Cancel)
}

pub fn key_action(key: &Key, shift: bool) -> Option<Action> {
    let Key::Named(named) = key else {
        return None;
    };
    if *named == NamedKey::Tab {
        return Some(if shift {
            Action::Previous
        } else {
            Action::Next
        });
    }
    KEYS.iter().find(|(k, _)| k == named).map(|e| e.1)
}

pub struct Gamepads {
    gilrs: Option<Gilrs>,
    stick: [i8; 2],
}

impl Gamepads {
    pub fn new() -> Self {
        Self {
            gilrs: Gilrs::new().ok(),
            stick: [0; 2],
        }
    }

    pub fn poll(&mut self) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(gilrs) = &mut self.gilrs else {
            return actions;
        };
        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::ButtonPressed(button, _) => {
                    actions.extend(BUTTONS.iter().find(|(b, _)| *b == button).map(|e| e.1));
                }
                EventType::AxisChanged(axis, value, _) => {
                    let Some(index) = STICK.iter().position(|(a, _, _)| *a == axis) else {
                        continue;
                    };
                    let side = if value <= -STICK_THRESHOLD {
                        -1
                    } else if value >= STICK_THRESHOLD {
                        1
                    } else {
                        0
                    };
                    if side != 0 && side != self.stick[index] {
                        let (_, negative, positive) = STICK[index];
                        actions.push(if side < 0 { negative } else { positive });
                    }
                    self.stick[index] = side;
                }
                _ => {}
            }
        }
        actions
    }
}
