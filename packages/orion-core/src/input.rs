use taffy::Overflow;

use crate::Ui;
use crate::dom::{Document, NodeId, NodeKey, NodeKind};
use crate::focus;
use crate::geometry::contains;
use crate::stacking::{Frame, Walk};
use crate::style::{pointer_state_reaches_descendants, sheets_use_pointer_state};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    PointerDown,
    PointerUp,
    Click,
    Focus,
    Blur,
    Cancel,
    Input,
    Change,
}

impl EventKind {
    pub fn name(self) -> &'static str {
        match self {
            EventKind::PointerDown => "pointerdown",
            EventKind::PointerUp => "pointerup",
            EventKind::Click => "click",
            EventKind::Focus => "focus",
            EventKind::Blur => "blur",
            EventKind::Cancel => "cancel",
            EventKind::Input => "input",
            EventKind::Change => "change",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiEvent {
    pub target: NodeId,
    pub kind: EventKind,
    pub x: f32,
    pub y: f32,
    /// The field's value for `input` and `change` events.
    pub value: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct InputState {
    pub hover: Vec<NodeKey>,
    pub active: Vec<NodeKey>,
    pub focus: Option<NodeKey>,
    pub focus_visible: bool,
    pressed: Option<NodeKey>,
}

impl InputState {
    pub fn forget(&mut self, key: NodeKey) {
        self.hover.retain(|&k| k != key);
        self.active.retain(|&k| k != key);
        if self.pressed == Some(key) {
            self.pressed = None;
        }
        if self.focus == Some(key) {
            self.focus = None;
        }
    }
}

/// The box on top at a point: the painting order, backwards.
fn hit_test(walk: Walk, key: NodeKey, parent: Frame, point: [f32; 2]) -> Option<NodeKey> {
    let node = walk.doc.get(key);
    if !matches!(node.kind, NodeKind::Element(_)) || !shows(&parent, point) {
        return None;
    }
    let (frame, rect) = walk.place(key, parent)?;
    if let Some(inner) = walk.inside(key, frame, rect) {
        let layers = walk.layers(key, inner);
        let in_order = node.children.iter().filter(|&&c| walk.in_tree_order(c));
        let mut found = (layers.front.iter().rev().map(|l| (l.key, l.parent)))
            .chain(in_order.rev().map(|&child| (child, inner)))
            .chain(layers.behind.iter().rev().map(|l| (l.key, l.parent)));
        if let Some(hit) = found.find_map(|(key, frame)| hit_test(walk, key, frame, point)) {
            return Some(hit);
        }
    }
    if !node.style.takes_pointer {
        return None;
    }
    let inside = frame.locate(point).is_some_and(|p| contains(rect, p));
    inside.then_some(key)
}

fn shows(frame: &Frame, point: [f32; 2]) -> bool {
    let point = frame.locate(point);
    point.is_some_and(|point| contains(frame.clip, point))
}

pub(crate) fn scroll_by(ui: &mut Ui, x: f32, y: f32, dx: f32, dy: f32) -> bool {
    let target = hit(ui, x, y);
    for key in chain(&ui.doc, target) {
        let overflow = ui.doc.get(key).style.layout.overflow;
        if overflow.x != Overflow::Scroll && overflow.y != Overflow::Scroll {
            continue;
        }
        let range = ui.layout.scroll_range(&ui.doc, key);
        let node = ui.doc.get_mut(key);
        let before = node.scroll;
        node.scroll[0] = (before[0] + dx).clamp(0.0, range[0]);
        node.scroll[1] = (before[1] + dy).clamp(0.0, range[1]);
        if node.scroll != before {
            ui.dirty.paint = true;
            return true;
        }
    }
    false
}

pub(crate) fn chain(doc: &Document, key: Option<NodeKey>) -> Vec<NodeKey> {
    let mut out = Vec::new();
    let mut cur = key;
    while let Some(k) = cur {
        out.push(k);
        cur = doc.get(k).parent;
    }
    out
}

pub(crate) fn hit(ui: &mut Ui, x: f32, y: f32) -> Option<NodeKey> {
    ui.ensure_layout();
    let frame = Frame::new(ui.viewport.width, ui.viewport.height, 1.0);
    hit_test(ui.walk(), ui.doc.root(), frame, [x, y])
}

pub(crate) fn mark_state_change(ui: &mut Ui, changed: Vec<NodeKey>) {
    if !sheets_use_pointer_state(&ui.sheets) {
        return;
    }
    let subtree = pointer_state_reaches_descendants(&ui.sheets);
    for key in changed {
        if !ui.doc.contains(key) {
            continue;
        }
        if subtree {
            ui.doc.mark_subtree(key);
        } else {
            ui.doc.mark_restyle(key);
        }
    }
    ui.dirty.style = true;
}

fn set_pointer_state(ui: &mut Ui, hover: Vec<NodeKey>, active: Vec<NodeKey>) {
    if hover != ui.input.hover || active != ui.input.active {
        let changed: Vec<NodeKey> = [(&hover, &ui.input.hover), (&active, &ui.input.active)]
            .into_iter()
            .flat_map(|(new, old)| {
                let entered = new.iter().filter(|k| !old.contains(k));
                let left = old.iter().filter(|k| !new.contains(k));
                entered.chain(left).copied().collect::<Vec<_>>()
            })
            .collect();
        mark_state_change(ui, changed);
    }
    ui.input.hover = hover;
    ui.input.active = active;
}

pub(crate) fn cancel_press(ui: &mut Ui) {
    ui.input.pressed = None;
    let hover = ui.input.hover.clone();
    set_pointer_state(ui, hover, Vec::new());
}

pub(crate) fn clear_pointer_state(ui: &mut Ui) {
    set_pointer_state(ui, Vec::new(), Vec::new());
}

pub(crate) fn pointer_move(ui: &mut Ui, x: f32, y: f32) -> Vec<UiEvent> {
    let target = hit(ui, x, y);
    let hover = chain(&ui.doc, target);
    let active = ui.input.active.clone();
    set_pointer_state(ui, hover, active);
    Vec::new()
}

pub(crate) fn pointer_down(ui: &mut Ui, x: f32, y: f32) -> Vec<UiEvent> {
    let target = hit(ui, x, y);
    ui.input.pressed = target;
    let hover = chain(&ui.doc, target);
    set_pointer_state(ui, hover.clone(), hover);
    let mut events: Vec<UiEvent> = target
        .map(|k| UiEvent {
            target: ui.doc.get(k).js_id,
            kind: EventKind::PointerDown,
            x,
            y,
            value: None,
        })
        .into_iter()
        .collect();
    events.extend(focus::pointer_focus(ui, target));
    if let Some(field) = focus::current(ui).filter(|&k| crate::text_input::is_input(&ui.doc, k)) {
        crate::text_input::place_caret(ui, field, [x, y]);
    }
    events
}

pub(crate) fn pointer_up(ui: &mut Ui, x: f32, y: f32) -> Vec<UiEvent> {
    let target = hit(ui, x, y);
    let mut events = Vec::new();
    if let Some(k) = target {
        events.push(UiEvent {
            target: ui.doc.get(k).js_id,
            kind: EventKind::PointerUp,
            x,
            y,
            value: None,
        });
    }
    if let (Some(pressed), Some(_)) = (ui.input.pressed.take(), target) {
        let up_chain = chain(&ui.doc, target);
        if let Some(common) = chain(&ui.doc, Some(pressed))
            .into_iter()
            .find(|k| up_chain.contains(k))
        {
            events.push(UiEvent {
                target: ui.doc.get(common).js_id,
                kind: EventKind::Click,
                x,
                y,
                value: None,
            });
        }
    }
    let hover = chain(&ui.doc, target);
    set_pointer_state(ui, hover, Vec::new());
    events
}
