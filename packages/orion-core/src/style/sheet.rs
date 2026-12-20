use serde_json::Value as Json;

use super::property::Property;
use super::selector::{Compound, Pseudo};
use super::value::Value;
use crate::error::Error;
use crate::messages;

pub const TABLE_VERSION: u64 = 0;

#[derive(Debug, Clone, Default)]
pub struct StyleSheet {
    pub(super) rules: Vec<Rule>,
}

#[derive(Debug, Clone)]
pub(super) struct Rule {
    pub selector: Vec<Compound>,
    pub specificity: u32,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone)]
pub(super) struct Declaration {
    pub property: Property,
    pub value: Value,
}

fn array<'a>(json: &'a Json, key: &str, missing: &str) -> Result<&'a Vec<Json>, Error> {
    json.get(key)
        .and_then(Json::as_array)
        .ok_or_else(|| Error::new(missing))
}

impl StyleSheet {
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let json: Json =
            serde_json::from_str(text).map_err(|e| Error::new(messages::bad_style_table(e)))?;
        Self::from_value(&json)
    }

    pub fn from_value(json: &Json) -> Result<Self, Error> {
        let version = json.get("version").and_then(Json::as_u64);
        if version != Some(TABLE_VERSION) {
            return Err(Error::new(messages::style_version(version, TABLE_VERSION)));
        }
        let rules = array(json, "rules", messages::STYLE_MISSING_RULES)?
            .iter()
            .map(Rule::from_json)
            .collect::<Result<_, _>>()?;
        Ok(Self { rules })
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    pub(super) fn uses_pointer_state(&self) -> bool {
        self.rules.iter().any(|r| has_pointer_state(&r.selector))
    }

    pub(super) fn pointer_state_reaches_descendants(&self) -> bool {
        self.rules
            .iter()
            .filter_map(|r| r.selector.split_last())
            .any(|(_, ancestors)| has_pointer_state(ancestors))
    }
}

fn has_pointer_state(compounds: &[Compound]) -> bool {
    compounds
        .iter()
        .flat_map(|c| &c.pseudo)
        .any(|p| matches!(p, Pseudo::Hover | Pseudo::Active))
}

impl Rule {
    fn from_json(json: &Json) -> Result<Self, Error> {
        let selector: Vec<Compound> = array(json, "selector", messages::STYLE_MISSING_SELECTOR)?
            .iter()
            .map(Compound::from_json)
            .collect::<Result<_, _>>()?;
        if selector.is_empty() {
            return Err(Error::new(messages::STYLE_EMPTY_SELECTOR));
        }
        let specificity = selector.iter().map(Compound::specificity).sum();
        let declarations = array(json, "declarations", messages::STYLE_MISSING_DECLARATIONS)?
            .iter()
            .map(Declaration::from_json)
            .collect::<Result<_, _>>()?;
        Ok(Rule {
            selector,
            specificity,
            declarations,
        })
    }
}

impl Declaration {
    fn from_json(json: &Json) -> Result<Self, Error> {
        let pair = json
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| Error::new(messages::STYLE_DECLARATION_SHAPE))?;
        let name = pair[0].as_str().unwrap_or_default();
        let property = Property::from_name(name)
            .ok_or_else(|| Error::new(messages::unsupported_property(name)))?;
        let value = Value::from_json(&pair[1], name)?;
        Ok(Declaration { property, value })
    }
}
