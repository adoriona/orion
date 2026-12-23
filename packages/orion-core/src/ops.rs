use serde_json::Value as Json;

use crate::Ui;
use crate::dom::{Element, NodeKind};
use crate::error::Error;
use crate::messages;
use crate::style::{Declaration, StyleSheet, classes_reach_descendants, id_reaches_descendants};

type OpResult = Result<(), Error>;
type Handler = fn(&mut Ui, &[Json]) -> OpResult;

const HANDLERS: &[(&str, Handler)] = &[
    ("c", create_element),
    ("t", create_text),
    ("i", insert_before),
    ("r", remove_child),
    ("a", set_attribute),
    ("x", remove_attribute),
    ("s", set_text),
    ("y", set_style),
    ("S", set_style_sheet),
    ("f", set_focus),
];

/// The restyle finds out if a new class or style reaches the layout; the ops that change the tree
/// or its contents ask for it themselves.
pub(crate) fn apply(ui: &mut Ui, json: &str) -> OpResult {
    let batch: Vec<Json> =
        serde_json::from_str(json).map_err(|e| Error::new(messages::bad_ops(e)))?;
    for op in &batch {
        let op = op
            .as_array()
            .ok_or_else(|| Error::new(messages::OP_NOT_ARRAY))?;
        let name = string(op, 0)?;
        let handler = HANDLERS
            .iter()
            .find(|(key, _)| *key == name)
            .map(|&(_, handler)| handler)
            .ok_or_else(|| Error::new(messages::unknown_op(name)))?;
        handler(ui, op)?;
        ui.dirty.style = true;
    }
    Ok(())
}

fn op_name(op: &[Json]) -> Option<&str> {
    op.first().and_then(Json::as_str)
}

fn id(op: &[Json], index: usize) -> Result<u32, Error> {
    op.get(index)
        .and_then(Json::as_u64)
        .map(|v| v as u32)
        .ok_or_else(|| Error::new(messages::op_argument_not_id(op_name(op), index)))
}

fn string(op: &[Json], index: usize) -> Result<&str, Error> {
    op.get(index)
        .and_then(Json::as_str)
        .ok_or_else(|| Error::new(messages::op_argument_not_string(op_name(op), index)))
}

fn create_element(ui: &mut Ui, op: &[Json]) -> OpResult {
    let element = Element {
        tag: string(op, 2)?.to_owned(),
        ..Default::default()
    };
    let key = ui.doc.create(id(op, 1)?, NodeKind::Element(element))?;
    ui.layout.attach(&mut ui.doc, key);
    Ok(())
}

fn create_text(ui: &mut Ui, op: &[Json]) -> OpResult {
    let key = ui
        .doc
        .create(id(op, 1)?, NodeKind::Text(string(op, 2)?.to_owned()))?;
    ui.layout.attach(&mut ui.doc, key);
    Ok(())
}

fn insert_before(ui: &mut Ui, op: &[Json]) -> OpResult {
    let parent = ui.doc.require(id(op, 1)?)?;
    let child = ui.doc.require(id(op, 2)?)?;
    let before = match op.get(3) {
        Some(Json::Null) | None => None,
        Some(_) => Some(ui.doc.require(id(op, 3)?)?),
    };
    ui.dirty.layout = true;
    ui.doc.insert_before(parent, child, before)
}

fn remove_child(ui: &mut Ui, op: &[Json]) -> OpResult {
    let parent = ui.doc.require(id(op, 1)?)?;
    let child = ui.doc.require(id(op, 2)?)?;
    ui.dirty.layout = true;
    for (key, node) in ui.doc.remove_child(parent, child)? {
        ui.input.forget(key);
        ui.touch.forget(key);
        ui.layout.release(key, node.layout);
    }
    Ok(())
}

fn set_attribute(ui: &mut Ui, op: &[Json]) -> OpResult {
    let value = string(op, 3)?.to_owned();
    write_attribute(ui, op, Some(value))
}

fn remove_attribute(ui: &mut Ui, op: &[Json]) -> OpResult {
    write_attribute(ui, op, None)
}

fn write_attribute(ui: &mut Ui, op: &[Json], value: Option<String>) -> OpResult {
    let key = ui.doc.require(id(op, 1)?)?;
    let name = string(op, 2)?;
    let NodeKind::Element(element) = &mut ui.doc.get_mut(key).kind else {
        return Err(Error::new(messages::ATTRIBUTE_ON_TEXT));
    };
    let inside = match name {
        "class" => {
            let classes = value.unwrap_or_default();
            let classes = classes.split_whitespace().map(str::to_owned).collect();
            let old = std::mem::replace(&mut element.classes, classes);
            classes_reach_descendants(&old, &element.classes, &ui.sheets)
        }
        "id" => {
            let old = std::mem::replace(&mut element.id, value);
            id_reaches_descendants(old.as_deref(), element.id.as_deref(), &ui.sheets)
        }
        _ => {
            element.attributes.retain(|(k, _)| k != name);
            if let Some(value) = value {
                element.attributes.push((name.to_owned(), value));
            }
            name == crate::focus::DISABLED
        }
    };
    if name == crate::images::SRC {
        ui.doc.get_mut(key).flags.layout_style = true;
        ui.dirty.layout = true;
    }
    if [crate::text_input::VALUE, crate::text_input::PLACEHOLDER].contains(&name) {
        ui.doc.get_mut(key).flags.text = true;
        ui.dirty.layout = true;
    }
    if inside {
        ui.doc.mark_subtree(key);
    } else {
        ui.doc.mark_restyle(key);
    }
    Ok(())
}

fn set_style(ui: &mut Ui, op: &[Json]) -> OpResult {
    let key = ui.doc.require(id(op, 1)?)?;
    let name = string(op, 2)?;
    let NodeKind::Element(element) = &mut ui.doc.get_mut(key).kind else {
        return Err(Error::new(messages::STYLE_ON_TEXT));
    };
    Declaration::write(&mut element.inline, name, op.get(3).unwrap_or(&Json::Null))?;
    ui.doc.mark_restyle(key);
    Ok(())
}

fn set_text(ui: &mut Ui, op: &[Json]) -> OpResult {
    let key = ui.doc.require(id(op, 1)?)?;
    let text = string(op, 2)?.to_owned();
    match &mut ui.doc.get_mut(key).kind {
        NodeKind::Text(current) => *current = text,
        NodeKind::Element(_) => return Err(Error::new(messages::SET_TEXT_ON_ELEMENT)),
    }
    ui.doc.mark_text(key);
    ui.dirty.layout = true;
    Ok(())
}

fn set_style_sheet(ui: &mut Ui, op: &[Json]) -> OpResult {
    let sheet = StyleSheet::from_value(op.get(2).unwrap_or(&Json::Null))?;
    ui.set_style_sheet(string(op, 1)?, sheet);
    Ok(())
}

fn set_focus(ui: &mut Ui, op: &[Json]) -> OpResult {
    let key = match op.get(1) {
        Some(Json::Null) | None => None,
        Some(_) => Some(ui.doc.require(id(op, 1)?)?),
    };
    ui.dirty = crate::Dirty::all();
    ui.ensure_layout();
    crate::focus::focus_by_id(ui, key);
    Ok(())
}
