use taffy::Display;

use crate::Ui;
use crate::dom::{Document, NodeId, NodeKey, NodeKind};
use crate::layout::Layout;
use crate::style::sheets_use_pointer_state;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    PointerDown,
    PointerUp,
    Click,
}

impl EventKind {
    pub fn name(self) -> &'static str {
        match self {
            EventKind::PointerDown => "pointerdown",
            EventKind::PointerUp => "pointerup",
            EventKind::Click => "click",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiEvent {
    pub target: NodeId,
    pub kind: EventKind,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Default)]
pub(crate) struct InputState {
    pub hover: Vec<NodeKey>,
    pub active: Vec<NodeKey>,
    pressed: Option<NodeKey>,
}

impl InputState {
    pub fn forget(&mut self, key: NodeKey) {
        self.hover.retain(|&k| k != key);
        self.active.retain(|&k| k != key);
        if self.pressed == Some(key) {
            self.pressed = None;
        }
    }
}

fn hit_test(
    doc: &Document,
    layout: &Layout,
    key: NodeKey,
    origin: [f32; 2],
    x: f32,
    y: f32,
) -> Option<NodeKey> {
    let node = doc.get(key);
    if !matches!(node.kind, NodeKind::Element(_)) || node.style.layout.display == Display::None {
        return None;
    }
    let b = layout.local_box(doc, key);
    let (left, top) = (origin[0] + b[0], origin[1] + b[1]);
    for &child in node.children.iter().rev() {
        if let Some(hit) = hit_test(doc, layout, child, [left, top], x, y) {
            return Some(hit);
        }
    }
    (x >= left && y >= top && x < left + b[2] && y < top + b[3]).then_some(key)
}

fn chain(doc: &Document, key: Option<NodeKey>) -> Vec<NodeKey> {
    let mut out = Vec::new();
    let mut cur = key;
    while let Some(k) = cur {
        out.push(k);
        cur = doc.get(k).parent;
    }
    out
}

fn hit(ui: &mut Ui, x: f32, y: f32) -> Option<NodeKey> {
    ui.ensure_layout();
    hit_test(&ui.doc, &ui.layout, ui.doc.root(), [0.0, 0.0], x, y)
}

fn set_pointer_state(ui: &mut Ui, hover: Vec<NodeKey>, active: Vec<NodeKey>) {
    if (hover != ui.input.hover || active != ui.input.active)
        && sheets_use_pointer_state(&ui.sheets)
    {
        ui.dirty.style = true;
    }
    ui.input.hover = hover;
    ui.input.active = active;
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
    target
        .map(|k| {
            vec![UiEvent {
                target: ui.doc.get(k).js_id,
                kind: EventKind::PointerDown,
                x,
                y,
            }]
        })
        .unwrap_or_default()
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
            });
        }
    }
    let hover = chain(&ui.doc, target);
    set_pointer_state(ui, hover, Vec::new());
    events
}
