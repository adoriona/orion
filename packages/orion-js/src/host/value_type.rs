use std::collections::BTreeMap;

use serde_json::Value as Json;

use crate::messages;

const NULLABLE_SUFFIX: char = '?';

#[derive(Debug, Clone, PartialEq)]
pub enum ValueType {
    Number,
    String,
    Boolean,
    Nullable(Box<ValueType>),
    List(Box<ValueType>),
    Object(BTreeMap<String, ValueType>),
}

const PRIMITIVES: &[(&str, ValueType)] = &[
    ("number", ValueType::Number),
    ("string", ValueType::String),
    ("boolean", ValueType::Boolean),
];

impl ValueType {
    pub fn parse(json: &Json) -> Result<Self, String> {
        match json {
            Json::String(name) => Self::parse_name(name),
            Json::Array(items) => match items.as_slice() {
                [item] => Ok(Self::List(Box::new(Self::parse(item)?))),
                _ => Err(messages::LIST_TYPE_SHAPE.into()),
            },
            Json::Object(fields) => fields
                .iter()
                .map(|(key, field)| Ok((key.clone(), Self::parse(field)?)))
                .collect::<Result<_, String>>()
                .map(Self::Object),
            other => Err(messages::bad_type(other)),
        }
    }

    fn parse_name(name: &str) -> Result<Self, String> {
        if let Some(inner) = name.strip_suffix(NULLABLE_SUFFIX) {
            return Ok(Self::Nullable(Box::new(Self::parse_name(inner)?)));
        }
        PRIMITIVES
            .iter()
            .find(|(primitive, _)| *primitive == name)
            .map(|(_, value_type)| value_type.clone())
            .ok_or_else(|| messages::unknown_type(name))
    }

    pub fn check(&self, value: &Json, path: &str) -> Result<(), String> {
        let fits = match (self, value) {
            (Self::Nullable(_), Json::Null) => true,
            (Self::Nullable(inner), _) => return inner.check(value, path),
            (Self::Number, Json::Number(_)) => true,
            (Self::String, Json::String(_)) => true,
            (Self::Boolean, Json::Bool(_)) => true,
            (Self::List(item), Json::Array(items)) => return check_items(item, items, path),
            (Self::Object(fields), Json::Object(object)) => {
                return check_fields(fields, object, path);
            }
            _ => false,
        };
        if fits {
            Ok(())
        } else {
            Err(messages::wrong_value(path, value))
        }
    }
}

fn check_items(item: &ValueType, items: &[Json], path: &str) -> Result<(), String> {
    items
        .iter()
        .enumerate()
        .try_for_each(|(index, value)| item.check(value, &format!("{path}[{index}]")))
}

fn check_fields(
    fields: &BTreeMap<String, ValueType>,
    object: &serde_json::Map<String, Json>,
    path: &str,
) -> Result<(), String> {
    if let Some(extra) = object.keys().find(|key| !fields.contains_key(*key)) {
        return Err(messages::unknown_field(path, extra));
    }
    fields.iter().try_for_each(|(key, field)| {
        let value = object.get(key).unwrap_or(&Json::Null);
        field.check(value, &format!("{path}.{key}"))
    })
}
