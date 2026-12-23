use serde_json::Value as Json;

use super::keyframes::Keyframes;
use super::property::Property;
use super::selector::Compound;
use super::value::Value;
use crate::error::Error;
use crate::messages;

pub const TABLE_VERSION: u64 = 0;

#[derive(Debug, Clone, Default)]
pub struct StyleSheet {
    pub(super) rules: Vec<Rule>,
    /// Some rule sets a `z-index`.
    pub(super) layered: bool,
    pub(super) keyframes: Vec<Keyframes>,
}

#[derive(Debug, Clone)]
pub(super) struct Rule {
    pub selector: Vec<Compound>,
    pub specificity: u32,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone)]
pub(crate) struct Declaration {
    pub(super) property: Property,
    pub(super) value: Value,
}

pub(super) fn array<'a>(json: &'a Json, key: &str, missing: &str) -> Result<&'a Vec<Json>, Error> {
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
            .collect::<Result<Vec<Rule>, _>>()?;
        let mut declarations = rules.iter().flat_map(|rule| &rule.declarations);
        let layered = declarations.any(|d| d.property == Property::ZIndex);
        Ok(Self {
            rules,
            layered,
            keyframes: Keyframes::all_from_json(json)?,
        })
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// The pictures its `url()` values name.
    pub(crate) fn pictures(&self) -> impl Iterator<Item = &str> {
        let declarations = self.rules.iter().flat_map(|rule| &rule.declarations);
        declarations.filter_map(|declaration| match &declaration.value {
            Value::Url(url) => Some(&**url),
            _ => None,
        })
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
        .any(|p| p.is_state())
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
        Ok(Rule {
            selector,
            specificity,
            declarations: declarations(json)?,
        })
    }
}

pub(super) fn declarations(json: &Json) -> Result<Vec<Declaration>, Error> {
    let list = array(json, "declarations", messages::STYLE_MISSING_DECLARATIONS)?;
    list.iter().map(Declaration::from_json).collect()
}

fn property(name: &str) -> Result<Property, Error> {
    Property::from_name(name).ok_or_else(|| Error::new(messages::unsupported_property(name)))
}

impl Declaration {
    fn from_json(json: &Json) -> Result<Self, Error> {
        let pair = json
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| Error::new(messages::STYLE_DECLARATION_SHAPE))?;
        Self::parse(pair[0].as_str().unwrap_or_default(), &pair[1])
    }

    fn parse(name: &str, value: &Json) -> Result<Self, Error> {
        Ok(Self {
            property: property(name)?,
            value: Value::from_json(value, name)?,
        })
    }

    /// Puts one value in an element's own style, or takes it out when it is null.
    pub fn write(list: &mut Vec<Self>, name: &str, value: &Json) -> Result<(), Error> {
        let property = property(name)?;
        let declaration = match value {
            Json::Null => None,
            value => Some(Self::parse(name, value)?),
        };
        list.retain(|d| d.property != property);
        list.extend(declaration);
        Ok(())
    }
}
