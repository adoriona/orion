use taffy::Overflow;

use crate::Ui;
use crate::dom::NodeKey;
use crate::input::{self, UiEvent, chain};

const SLOP_PX: f32 = 8.0;
const FRAME_MS: f32 = 1000.0 / 60.0;
const FLING_DECAY_PER_FRAME: f32 = 0.95;
const FLING_STOP_PX_PER_MS: f32 = 0.02;
const VELOCITY_SMOOTHING: f32 = 0.5;
const CATCH_PX_PER_MS: f32 = 0.3;

#[derive(Debug)]
pub(crate) struct Touch {
    id: u64,
    start: [f32; 2],
    last: [f32; 2],
    scroller: Option<NodeKey>,
    moved: [f32; 2],
    velocity: [f32; 2],
}

#[derive(Debug)]
pub(crate) struct Fling {
    scroller: NodeKey,
    pending: [f32; 2],
    velocity: [f32; 2],
}

#[derive(Debug, Default)]
pub(crate) struct TouchState {
    touch: Option<Touch>,
    fling: Option<Fling>,
}

impl TouchState {
    pub fn forget(&mut self, key: NodeKey) {
        if self.fling.as_ref().is_some_and(|f| f.scroller == key) {
            self.fling = None;
        }
        if let Some(touch) = &mut self.touch
            && touch.scroller == Some(key)
        {
            touch.scroller = None;
        }
    }
}

fn can_scroll(ui: &Ui, key: NodeKey, axis: usize) -> bool {
    let overflow = ui.doc.get(key).style.layout.overflow;
    let mode = if axis == 0 { overflow.x } else { overflow.y };
    mode == Overflow::Scroll && ui.layout.scroll_range(&ui.doc, key)[axis] > 0.0
}

fn scroller_at(ui: &mut Ui, x: f32, y: f32, axis: usize) -> Option<NodeKey> {
    let target = input::hit(ui, x, y);
    chain(&ui.doc, target)
        .into_iter()
        .find(|&k| can_scroll(ui, k, axis))
}

fn scroll(ui: &mut Ui, key: NodeKey, delta: [f32; 2]) -> bool {
    if !ui.doc.contains(key) {
        return false;
    }
    let range = ui.layout.scroll_range(&ui.doc, key);
    let node = ui.doc.get_mut(key);
    let before = node.scroll;
    for axis in 0..2 {
        node.scroll[axis] = (before[axis] + delta[axis]).clamp(0.0, range[axis]);
    }
    let changed = node.scroll != before;
    ui.dirty.paint |= changed;
    changed
}

pub(crate) fn start(ui: &mut Ui, id: u64, x: f32, y: f32) -> Vec<UiEvent> {
    if ui.touch.touch.is_some() {
        return Vec::new();
    }
    let caught = ui
        .touch
        .fling
        .take()
        .is_some_and(|f| f.velocity[0].hypot(f.velocity[1]) >= CATCH_PX_PER_MS);
    ui.touch.touch = Some(Touch {
        id,
        start: [x, y],
        last: [x, y],
        scroller: None,
        moved: [0.0; 2],
        velocity: [0.0; 2],
    });
    let events = input::pointer_down(ui, x, y);
    if caught {
        input::cancel_press(ui);
    }
    events
}

pub(crate) fn update(ui: &mut Ui, id: u64, x: f32, y: f32) -> Vec<UiEvent> {
    let Some(touch) = ui.touch.touch.as_ref().filter(|t| t.id == id) else {
        return Vec::new();
    };
    let (start, last, scroller) = (touch.start, touch.last, touch.scroller);
    let travel = [x - start[0], y - start[1]];
    let scroller = match scroller {
        Some(key) => Some(key),
        None if travel[0].hypot(travel[1]) > SLOP_PX => {
            let axis = usize::from(travel[1].abs() >= travel[0].abs());
            let found = scroller_at(ui, start[0], start[1], axis);
            if found.is_some() {
                input::cancel_press(ui);
            }
            found
        }
        None => None,
    };
    let delta = match scroller {
        Some(_) if touch_scroller(ui).is_none() => travel,
        _ => [x - last[0], y - last[1]],
    };
    if let Some(key) = scroller {
        scroll(ui, key, [-delta[0], -delta[1]]);
    }
    if let Some(touch) = &mut ui.touch.touch {
        touch.last = [x, y];
        touch.scroller = scroller;
        if scroller.is_some() {
            touch.moved[0] += delta[0];
            touch.moved[1] += delta[1];
        }
    }
    Vec::new()
}

fn touch_scroller(ui: &Ui) -> Option<NodeKey> {
    ui.touch.touch.as_ref().and_then(|t| t.scroller)
}

pub(crate) fn end(ui: &mut Ui, id: u64, x: f32, y: f32) -> Vec<UiEvent> {
    if ui.touch.touch.as_ref().is_none_or(|t| t.id != id) {
        return Vec::new();
    }
    let events = update(ui, id, x, y);
    let touch = ui.touch.touch.take().expect("checked above");
    let events = match touch.scroller {
        Some(scroller) => {
            ui.touch.fling = Some(Fling {
                scroller,
                pending: touch.moved,
                velocity: touch.velocity,
            });
            events
        }
        None => input::pointer_up(ui, x, y),
    };
    input::clear_pointer_state(ui);
    events
}

pub(crate) fn cancel(ui: &mut Ui, id: u64) {
    if ui.touch.touch.as_ref().is_some_and(|t| t.id == id) {
        ui.touch.touch = None;
        input::cancel_press(ui);
        input::clear_pointer_state(ui);
    }
}

fn smooth(velocity: [f32; 2], moved: [f32; 2], dt_ms: f32) -> [f32; 2] {
    let frame = [-moved[0] / dt_ms, -moved[1] / dt_ms];
    [0, 1]
        .map(|axis| velocity[axis] * (1.0 - VELOCITY_SMOOTHING) + frame[axis] * VELOCITY_SMOOTHING)
}

pub(crate) fn advance(ui: &mut Ui, dt_ms: f32) {
    if dt_ms <= 0.0 {
        return;
    }
    if let Some(touch) = &mut ui.touch.touch {
        touch.velocity = smooth(touch.velocity, touch.moved, dt_ms);
        touch.moved = [0.0; 2];
    }
    let Some(fling) = &mut ui.touch.fling else {
        return;
    };
    if fling.pending != [0.0; 2] {
        fling.velocity = smooth(fling.velocity, fling.pending, dt_ms);
        fling.pending = [0.0; 2];
    }
    let decay = FLING_DECAY_PER_FRAME.powf(dt_ms / FRAME_MS);
    fling.velocity = fling.velocity.map(|v| v * decay);
    let (key, velocity) = (fling.scroller, fling.velocity);
    let moving = velocity[0].hypot(velocity[1]) >= FLING_STOP_PX_PER_MS;
    if !moving || !scroll(ui, key, velocity.map(|v| v * dt_ms)) {
        ui.touch.fling = None;
    }
}

pub(crate) fn animating(ui: &Ui) -> bool {
    ui.touch.fling.is_some()
}
