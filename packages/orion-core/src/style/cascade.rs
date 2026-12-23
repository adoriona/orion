use taffy::{Dimension, Display, Size};

use super::apply::apply;
use super::computed::ComputedStyle;
use super::property::Property;
use super::selector::matches;
use super::sheet::{Declaration, Rule, StyleSheet};
use super::value::{Length, Value};
use crate::animate::Motion;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::input::InputState;

pub(crate) fn sheets_use_layers(sheets: &[(String, StyleSheet)]) -> bool {
    sheets.iter().any(|(_, sheet)| sheet.layered)
}

pub(crate) fn sheets_use_pointer_state(sheets: &[(String, StyleSheet)]) -> bool {
    sheets.iter().any(|(_, sheet)| sheet.uses_pointer_state())
}

pub(crate) fn pointer_state_reaches_descendants(sheets: &[(String, StyleSheet)]) -> bool {
    sheets
        .iter()
        .any(|(_, sheet)| sheet.pointer_state_reaches_descendants())
}

/// Recomputes flagged nodes; returns true when a change reaches layout.
pub(crate) fn restyle(
    doc: &mut Document,
    sheets: &[(String, StyleSheet)],
    input: &InputState,
    motion: &mut Motion,
    text_scale: f32,
) -> bool {
    let mut layout_changed = false;
    for key in doc.preorder() {
        if !doc.get(key).flags.restyle {
            continue;
        }
        let parent = doc
            .get(key)
            .parent
            .map(|p| doc.get(p).style.clone())
            .unwrap_or_else(|| ComputedStyle::scaled_default(text_scale));
        let style = match &doc.get(key).kind {
            NodeKind::Text(_) => ComputedStyle::inherit(&parent),
            NodeKind::Element(element) => {
                let rules = matching_rules(doc, key, sheets, input);
                let declarations = rules
                    .iter()
                    .flat_map(|rule| &rule.declarations)
                    .chain(&element.inline);
                let mut style = compute(&parent, declarations, key == doc.root(), text_scale);
                style.layout.item_is_replaced =
                    crate::images::is_image(doc, key) || crate::text_input::is_input(doc, key);
                let node = doc.get(key);
                motion.restyle(key, &node.style, &mut style, !node.styled, sheets);
                style
            }
        };
        let hides = |style: &ComputedStyle| style.layout.display == Display::None;
        let parent_key = doc.get(key).parent;
        if let Some(parent) = parent_key.filter(|_| hides(&doc.get(key).style) != hides(&style)) {
            doc.get_mut(parent).flags.children = true;
        }
        let node = doc.get_mut(key);
        let inherited_changed = !node.style.same_inherited(&style);
        let layout_style = !node.style.same_layout(&style) || !node.styled;
        layout_changed |= layout_style;
        node.flags.layout_style |= layout_style;
        node.flags.restyle = false;
        node.styled = true;
        let transformed = node.style.transform.is_none() != style.transform.is_none();
        node.style = style;
        if inherited_changed {
            let children = node.children.clone();
            for child in children {
                doc.get_mut(child).flags.restyle = true;
            }
        }
        doc.transforms_changed |= transformed;
    }
    layout_changed
}

fn matching_rules<'a>(
    doc: &Document,
    key: NodeKey,
    sheets: &'a [(String, StyleSheet)],
    input: &InputState,
) -> Vec<&'a Rule> {
    let mut matched: Vec<(u32, usize, &Rule)> = sheets
        .iter()
        .flat_map(|(_, sheet)| &sheet.rules)
        .enumerate()
        .filter(|(_, rule)| matches(doc, key, &rule.selector, input))
        .map(|(order, rule)| (rule.specificity, order, rule))
        .collect();
    matched.sort_by_key(|&(specificity, order, _)| (specificity, order));
    matched.into_iter().map(|(_, _, rule)| rule).collect()
}

fn compute<'a>(
    parent: &ComputedStyle,
    declarations: impl Iterator<Item = &'a Declaration> + Clone,
    is_root: bool,
    text_scale: f32,
) -> ComputedStyle {
    let mut style = ComputedStyle::inherit(parent);
    for declaration in declarations
        .clone()
        .filter(|d| d.property == Property::FontSize)
    {
        style.font_size =
            font_size(&declaration.value, parent.font_size, text_scale).unwrap_or(style.font_size);
    }
    let em = style.font_size;
    for declaration in declarations {
        apply(&mut style, declaration, em);
    }
    if is_root {
        style.layout.size = Size {
            width: Dimension::percent(1.0),
            height: Dimension::percent(1.0),
        };
    }
    style
}

fn font_size(value: &Value, parent_size: f32, text_scale: f32) -> Option<f32> {
    match value {
        Value::Length(Length::Px(v)) | Value::Number(v) => Some(v * text_scale),
        Value::Length(Length::Em(v) | Length::Percent(v)) => Some(v * parent_size),
        _ => None,
    }
}
