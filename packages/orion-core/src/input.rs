use taffy::{Display, Overflow};

use crate::Ui;
use crate::dom::{Document, NodeId, NodeKey, NodeKind};
use crate::focus;
use crate::layout::Layout;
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
    let shift = node.style.shift([b[2], b[3]]);
    let (left, top) = (origin[0] + b[0] + shift[0], origin[1] + b[1] + shift[1]);
    let inside = x >= left && y >= top && x < left + b[2] && y < top + b[3];
    if inside || !scrolls(node) {
        let child_origin = [left - node.scroll[0], top - node.scroll[1]];
        for &child in node.children.iter().rev() {
            if let Some(hit) = hit_test(doc, layout, child, child_origin, x, y) {
                return Some(hit);
            }
        }
    }
    inside.then_some(key)
}

pub(crate) fn scrolls(node: &crate::dom::Node) -> bool {
    let overflow = node.style.layout.overflow;
    overflow.x != Overflow::Visible || overflow.y != Overflow::Visible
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
    hit_test(&ui.doc, &ui.layout, ui.doc.root(), [0.0, 0.0], x, y)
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
        crate::text_input::place_caret(ui, field, x);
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
