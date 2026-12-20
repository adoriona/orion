use serde::Serialize;

use crate::Ui;
use crate::dom::{Document, Element, NodeId, NodeKey, NodeKind};
use crate::focus::{self, attribute};
use crate::text_input;

const ROLE: &str = "role";
const LABEL: &str = "aria-label";
const LABELLED_BY: &str = "aria-labelledby";
const HIDDEN: &str = "aria-hidden";
const TITLE: &str = "title";
const ALT: &str = "alt";
const VALUE_TEXT: &str = "aria-valuetext";
const VALUE_NOW: &str = "aria-valuenow";
const VALUE_MIN: &str = "aria-valuemin";
const VALUE_MAX: &str = "aria-valuemax";
const LEVEL: &str = "aria-level";
const TRUE: &str = "true";
const TEXT_ROLE: &str = "text";
const GENERIC_ROLE: &str = "generic";
const HEADING_ROLE: &str = "heading";
const HEADING_TAG_PREFIX: char = 'h';

/// Roles an element has without a `role` attribute, like a browser's implicit ARIA roles.
const IMPLICIT_ROLES: &[(&str, &str)] = &[
    ("button", "button"),
    ("input", "textbox"),
    ("textarea", "textbox"),
    ("img", "img"),
    ("a", "link"),
    ("ul", "list"),
    ("ol", "list"),
    ("li", "listitem"),
    ("h1", HEADING_ROLE),
    ("h2", HEADING_ROLE),
    ("h3", HEADING_ROLE),
    ("h4", HEADING_ROLE),
    ("h5", HEADING_ROLE),
    ("h6", HEADING_ROLE),
    ("dialog", "dialog"),
    ("progress", "progressbar"),
    ("select", "combobox"),
];

/// Roles named after their text; their children are not listed again.
const NAMED_BY_CONTENT: &[&str] = &[
    "button",
    "link",
    HEADING_ROLE,
    "checkbox",
    "switch",
    "radio",
    "tab",
    "menuitem",
    "option",
    "tooltip",
];
/// Roles whose children a screen reader never visits.
const LEAF_ROLES: &[&str] = &[
    "button",
    "checkbox",
    "switch",
    "radio",
    "img",
    "progressbar",
    "slider",
    "textbox",
    "tab",
    "menuitem",
    "option",
];

/// ARIA states copied as they are written (`"true"`, `"false"` or `"mixed"`).
const STATES: &[(&str, &str)] = &[
    ("checked", "aria-checked"),
    ("pressed", "aria-pressed"),
    ("selected", "aria-selected"),
    ("expanded", "aria-expanded"),
];

/// One element a screen reader announces. `bounds` are logical pixels like `Ui::node_box`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AccessNode {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub role: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<[f32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    pub bounds: [f32; 4],
    pub focusable: bool,
    pub focused: bool,
    pub disabled: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<(String, String)>,
}

fn element(doc: &Document, key: NodeKey) -> Option<&Element> {
    match &doc.get(key).kind {
        NodeKind::Element(e) => Some(e),
        NodeKind::Text(_) => None,
    }
}

fn role(element: &Element) -> Option<&str> {
    attribute(element, ROLE)
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .or_else(|| {
            IMPLICIT_ROLES
                .iter()
                .find(|(tag, _)| *tag == element.tag)
                .map(|(_, role)| *role)
        })
}

fn own_text(doc: &Document, key: NodeKey) -> String {
    let parts = doc
        .get(key)
        .children
        .iter()
        .filter_map(|&c| match &doc.get(c).kind {
            NodeKind::Text(text) => Some(text.trim()),
            NodeKind::Element(_) => None,
        });
    parts
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn labelled_by(doc: &Document, ids: &str) -> Option<String> {
    let texts: Vec<String> = ids
        .split_whitespace()
        .filter_map(|id| {
            doc.preorder()
                .into_iter()
                .find(|&k| element(doc, k).is_some_and(|e| e.id.as_deref() == Some(id)))
        })
        .map(|k| doc.text_content(k).trim().to_owned())
        .collect();
    (!texts.is_empty()).then(|| texts.join(" "))
}

fn name(doc: &Document, key: NodeKey, element: &Element, role: &str) -> String {
    let written = |name| attribute(element, name).map(str::to_owned);
    written(LABEL)
        .or_else(|| attribute(element, LABELLED_BY).and_then(|ids| labelled_by(doc, ids)))
        .or_else(|| written(ALT))
        .or_else(|| match role {
            TEXT_ROLE => Some(own_text(doc, key)),
            _ if NAMED_BY_CONTENT.contains(&role) => Some(doc.text_content(key).trim().to_owned()),
            _ => None,
        })
        .or_else(|| written(TITLE))
        .or_else(|| written(text_input::PLACEHOLDER))
        .unwrap_or_default()
}

fn value(doc: &Document, key: NodeKey, element: &Element) -> Option<String> {
    let written = |name| attribute(element, name).map(str::to_owned);
    match text_input::is_input(doc, key) {
        true => Some(text_input::value(doc, key).to_owned()),
        false => written(VALUE_TEXT).or_else(|| written(VALUE_NOW)),
    }
}

fn number(element: &Element, name: &str) -> Option<f32> {
    attribute(element, name)?.trim().parse().ok()
}

fn level(element: &Element, role: &str) -> Option<u32> {
    let written = attribute(element, LEVEL).and_then(|l| l.trim().parse().ok());
    let from_tag = || element.tag.strip_prefix(HEADING_TAG_PREFIX)?.parse().ok();
    (role == HEADING_ROLE)
        .then(|| written.or_else(from_tag))
        .flatten()
}

fn hidden(doc: &Document, key: NodeKey) -> bool {
    let style = &doc.get(key).style;
    style.layout.display == taffy::Display::None
        || element(doc, key).is_some_and(|e| attribute(e, HIDDEN) == Some(TRUE))
}

struct Walk<'a> {
    ui: &'a Ui,
    focused: Option<NodeKey>,
    out: Vec<AccessNode>,
}

impl Walk<'_> {
    fn visit(&mut self, key: NodeKey, parent: Option<NodeId>) {
        let doc = &self.ui.doc;
        if hidden(doc, key) {
            return;
        }
        let Some(element) = element(doc, key) else {
            return;
        };
        let focusable = focus::focusable(doc, key);
        let has_text = !own_text(doc, key).is_empty();
        let role = role(element)
            .or(has_text.then_some(TEXT_ROLE))
            .or(focusable.then_some(GENERIC_ROLE));
        let listed = role.filter(|_| key != doc.root());
        let mut next_parent = parent;
        if let Some(role) = listed {
            let id = doc.get(key).js_id;
            let range = number(element, VALUE_MIN).zip(number(element, VALUE_MAX));
            let states = STATES
                .iter()
                .filter_map(|(state, attr)| attribute(element, attr).map(|v| (*state, v)))
                .map(|(state, v)| (state.to_owned(), v.trim().to_owned()))
                .collect();
            self.out.push(AccessNode {
                id,
                parent,
                role: role.to_owned(),
                name: name(doc, key, element, role),
                value: value(doc, key, element),
                range: range.map(|(min, max)| [min, max]),
                level: level(element, role),
                bounds: self.ui.layout.absolute_box(doc, key),
                focusable,
                focused: self.focused == Some(key),
                disabled: focus::is_disabled(doc, key),
                states,
            });
            if LEAF_ROLES.contains(&role) || role == TEXT_ROLE && !has_children(doc, key) {
                return;
            }
            next_parent = Some(id);
        }
        for child in doc.get(key).children.clone() {
            self.visit(child, next_parent);
        }
    }
}

fn has_children(doc: &Document, key: NodeKey) -> bool {
    doc.get(key)
        .children
        .iter()
        .any(|&c| element(doc, c).is_some())
}

/// Text size multiplier range a player can pick (browsers allow about the same).
const TEXT_SCALE_RANGE: (f32, f32) = (0.5, 3.0);

impl Ui {
    /// Multiplies every font size (pixel sizes and the default), like a system text size setting.
    pub fn set_text_scale(&mut self, scale: f32) {
        let scale = scale.clamp(TEXT_SCALE_RANGE.0, TEXT_SCALE_RANGE.1);
        if scale != self.text_scale {
            self.text_scale = scale;
            self.doc.mark_all();
            self.dirty = crate::Dirty::all();
        }
    }

    /// What a screen reader sees: named elements in document order, each with its nearest
    /// listed ancestor as `parent`.
    pub fn accessibility_tree(&mut self) -> Vec<AccessNode> {
        self.ensure_layout();
        let mut walk = Walk {
            ui: self,
            focused: focus::current(self),
            out: Vec::new(),
        };
        walk.visit(self.doc.root(), None);
        walk.out
    }

    pub fn accessibility_json(&mut self) -> String {
        serde_json::to_string(&self.accessibility_tree()).unwrap_or_default()
    }
}
