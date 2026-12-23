use taffy::Display;

use crate::Ui;
use crate::dom::{Document, Element, NodeKey, NodeKind};
use crate::input::{EventKind, UiEvent, chain, mark_state_change};
use crate::stacking::clips;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Next,
    Previous,
    Activate,
    Cancel,
}

const ACTIONS: &[(&str, Action)] = &[
    ("up", Action::Up),
    ("down", Action::Down),
    ("left", Action::Left),
    ("right", Action::Right),
    ("next", Action::Next),
    ("previous", Action::Previous),
    ("activate", Action::Activate),
    ("cancel", Action::Cancel),
];

impl Action {
    pub const ALL: [Action; 8] = [
        Action::Up,
        Action::Down,
        Action::Left,
        Action::Right,
        Action::Next,
        Action::Previous,
        Action::Activate,
        Action::Cancel,
    ];

    pub fn name(self) -> &'static str {
        ACTIONS
            .iter()
            .find(|(_, action)| *action == self)
            .map(|(name, _)| *name)
            .unwrap_or_default()
    }

    pub fn parse(name: &str) -> Option<Self> {
        ACTIONS
            .iter()
            .find(|(key, _)| *key == name)
            .map(|&(_, action)| action)
    }
}

const FOCUSABLE_TAGS: &[&str] = &["button", "input", "select", "textarea", "a"];
const ATTR_TABINDEX: &str = "tabindex";
const ATTR_DISABLED: &str = "disabled";
const ATTR_AUTOFOCUS: &str = "autofocus";
const ORTHOGONAL_WEIGHT: f32 = 2.0;
const ALIGNMENT_WEIGHT: f32 = 0.1;
const AHEAD_EPSILON: f32 = 0.5;

pub(crate) fn attribute<'a>(element: &'a Element, name: &str) -> Option<&'a str> {
    element
        .attributes
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

fn element(doc: &Document, key: NodeKey) -> Option<&Element> {
    match &doc.get(key).kind {
        NodeKind::Element(element) => Some(element),
        NodeKind::Text(_) => None,
    }
}

pub(crate) fn is_disabled(doc: &Document, key: NodeKey) -> bool {
    element(doc, key).is_some_and(|e| attribute(e, ATTR_DISABLED).is_some())
}

fn rendered(doc: &Document, key: NodeKey) -> bool {
    let mut cur = Some(key);
    while let Some(k) = cur {
        let node = doc.get(k);
        if node.style.layout.display == Display::None {
            return false;
        }
        cur = node.parent;
    }
    true
}

pub(crate) fn focusable(doc: &Document, key: NodeKey) -> bool {
    let Some(element) = element(doc, key) else {
        return false;
    };
    let tab_order = match attribute(element, ATTR_TABINDEX).map(str::trim) {
        Some(index) => index.parse::<i32>().is_ok_and(|n| n >= 0),
        None => FOCUSABLE_TAGS.contains(&element.tag.as_str()),
    };
    tab_order && !is_disabled(doc, key) && rendered(doc, key)
}

fn focusables(doc: &Document) -> Vec<NodeKey> {
    doc.preorder()
        .into_iter()
        .filter(|&k| focusable(doc, k))
        .collect()
}

pub(crate) fn current(ui: &Ui) -> Option<NodeKey> {
    ui.input
        .focus
        .filter(|&k| ui.doc.contains(k) && focusable(&ui.doc, k))
}

fn initial(doc: &Document) -> Option<NodeKey> {
    let all = focusables(doc);
    all.iter()
        .copied()
        .find(|&k| element(doc, k).is_some_and(|e| attribute(e, ATTR_AUTOFOCUS).is_some()))
        .or_else(|| all.first().copied())
}

pub(crate) fn action(ui: &mut Ui, action: Action) -> Vec<UiEvent> {
    ui.ensure_layout();
    let focused = current(ui);
    if action == Action::Cancel {
        let target = focused.unwrap_or(ui.doc.root());
        return vec![event_at(ui, target, EventKind::Cancel)];
    }
    let Some(from) = focused else {
        return initial(&ui.doc)
            .map(|k| set_focus(ui, Some(k), true))
            .unwrap_or_default();
    };
    let target = match action {
        Action::Activate => return vec![event_at(ui, from, EventKind::Click)],
        Action::Next | Action::Previous => step(&ui.doc, from, action == Action::Next),
        _ => spatial(ui, from, action),
    };
    match target {
        Some(k) => set_focus(ui, Some(k), true),
        None => set_focus(ui, Some(from), true),
    }
}

fn step(doc: &Document, from: NodeKey, forward: bool) -> Option<NodeKey> {
    let all = focusables(doc);
    let index = all.iter().position(|&k| k == from)?;
    let len = all.len();
    let next = if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    };
    Some(all[next])
}

struct Span {
    start: f32,
    end: f32,
    cross_start: f32,
    cross_end: f32,
}

fn project(b: [f32; 4], action: Action) -> Span {
    let (x0, y0, x1, y1) = (b[0], b[1], b[0] + b[2], b[1] + b[3]);
    let (start, end, cross_start, cross_end) = match action {
        Action::Down => (y0, y1, x0, x1),
        Action::Up => (-y1, -y0, x0, x1),
        Action::Right => (x0, x1, y0, y1),
        _ => (-x1, -x0, y0, y1),
    };
    Span {
        start,
        end,
        cross_start,
        cross_end,
    }
}

fn score(from: &Span, to: &Span) -> Option<(bool, f32)> {
    let center = |s: &Span| (s.start + s.end) * 0.5;
    let cross_center = |s: &Span| (s.cross_start + s.cross_end) * 0.5;
    if center(to) <= center(from) + AHEAD_EPSILON || to.end <= from.end {
        return None;
    }
    let gap = (to.start - from.end).max(0.0);
    let overlap = to.cross_end.min(from.cross_end) - to.cross_start.max(from.cross_start);
    let alignment = (cross_center(to) - cross_center(from)).abs();
    let value = gap + ORTHOGONAL_WEIGHT * (-overlap).max(0.0) + ALIGNMENT_WEIGHT * alignment;
    Some((overlap <= 0.0, value))
}

fn spatial(ui: &Ui, from: NodeKey, action: Action) -> Option<NodeKey> {
    let origin = project(ui.layout.absolute_box(&ui.doc, from), action);
    focusables(&ui.doc)
        .into_iter()
        .filter(|&k| k != from)
        .filter_map(|k| {
            let span = project(ui.layout.absolute_box(&ui.doc, k), action);
            score(&origin, &span).map(|s| (s, k))
        })
        .min_by(|a, b| a.0.0.cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)))
        .map(|(_, k)| k)
}

pub(crate) fn event_at(ui: &Ui, key: NodeKey, kind: EventKind) -> UiEvent {
    let b = ui.layout.absolute_box(&ui.doc, key);
    UiEvent {
        target: ui.doc.get(key).js_id,
        kind,
        x: b[0] + b[2] * 0.5,
        y: b[1] + b[3] * 0.5,
        value: None,
    }
}

pub(crate) fn set_focus(ui: &mut Ui, next: Option<NodeKey>, visible: bool) -> Vec<UiEvent> {
    let previous = current(ui);
    let mut events = Vec::new();
    if previous != next || ui.input.focus_visible != visible {
        let mut changed = chain(&ui.doc, previous);
        changed.extend(chain(&ui.doc, next));
        ui.input.focus = next;
        ui.input.focus_visible = visible && next.is_some();
        mark_state_change(ui, changed);
    }
    if previous != next {
        events.extend(previous.and_then(|k| crate::text_input::blurred(ui, k)));
        events.extend(previous.map(|k| event_at(ui, k, EventKind::Blur)));
        events.extend(next.map(|k| event_at(ui, k, EventKind::Focus)));
    }
    if let (true, Some(key)) = (visible, next) {
        ui.ensure_layout();
        scroll_into_view(ui, key);
    }
    events
}

pub(crate) fn pointer_focus(ui: &mut Ui, target: Option<NodeKey>) -> Vec<UiEvent> {
    let focus = chain(&ui.doc, target)
        .into_iter()
        .find(|&k| focusable(&ui.doc, k));
    set_focus(ui, focus, false)
}

pub(crate) fn focus_by_id(ui: &mut Ui, key: Option<NodeKey>) {
    let visible = ui.input.focus_visible;
    let events = set_focus(ui, key.filter(|&k| focusable(&ui.doc, k)), visible);
    ui.pending.extend(events);
}

fn scroll_into_view(ui: &mut Ui, key: NodeKey) {
    let mut ancestor = ui.doc.get(key).parent;
    while let Some(p) = ancestor {
        if clips(ui.doc.get(p)) {
            let target = ui.layout.absolute_box(&ui.doc, key);
            let view = ui.layout.absolute_box(&ui.doc, p);
            let range = ui.layout.scroll_range(&ui.doc, p);
            let node = ui.doc.get_mut(p);
            let before = node.scroll;
            for axis in 0..2 {
                let (lo, hi) = (target[axis], target[axis] + target[axis + 2]);
                let (view_lo, view_hi) = (view[axis], view[axis] + view[axis + 2]);
                let delta = if lo < view_lo {
                    lo - view_lo
                } else if hi > view_hi {
                    (hi - view_hi).min(lo - view_lo)
                } else {
                    0.0
                };
                node.scroll[axis] = (before[axis] + delta).clamp(0.0, range[axis]);
            }
            if node.scroll != before {
                ui.dirty.paint = true;
            }
        }
        ancestor = ui.doc.get(p).parent;
    }
}
