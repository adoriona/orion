use serde_json::Value as Json;

use crate::dom::{Document, NodeKey, NodeKind};
use crate::error::Error;
use crate::input::InputState;
use crate::messages;

const ID_WEIGHT: u32 = 10_000;
const CLASS_WEIGHT: u32 = 100;
const TAG_WEIGHT: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Combinator {
    Descendant,
    Child,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pseudo {
    Hover,
    Active,
    FirstChild,
    LastChild,
}

const PSEUDO_CLASSES: &[(&str, Pseudo)] = &[
    ("hover", Pseudo::Hover),
    ("active", Pseudo::Active),
    ("first-child", Pseudo::FirstChild),
    ("last-child", Pseudo::LastChild),
];

#[derive(Debug, Clone)]
pub(super) struct Compound {
    tag: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
    pub pseudo: Vec<Pseudo>,
    combinator: Combinator,
}

impl Compound {
    pub fn from_json(json: &Json) -> Result<Self, Error> {
        let string = |key: &str| json.get(key).and_then(Json::as_str).map(str::to_owned);
        let list = |key: &str| {
            json.get(key)
                .and_then(Json::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let classes = list("classes")
            .iter()
            .filter_map(Json::as_str)
            .map(str::to_owned)
            .collect();
        let pseudo = list("pseudo")
            .iter()
            .map(parse_pseudo)
            .collect::<Result<_, _>>()?;
        let combinator = match json.get("combinator").and_then(Json::as_str) {
            Some("child") => Combinator::Child,
            _ => Combinator::Descendant,
        };
        Ok(Compound {
            tag: string("tag"),
            id: string("id"),
            classes,
            pseudo,
            combinator,
        })
    }

    pub fn specificity(&self) -> u32 {
        self.id.is_some() as u32 * ID_WEIGHT
            + (self.classes.len() + self.pseudo.len()) as u32 * CLASS_WEIGHT
            + self.tag.is_some() as u32 * TAG_WEIGHT
    }

    fn matches(&self, doc: &Document, key: NodeKey, input: &InputState) -> bool {
        let node = doc.get(key);
        let NodeKind::Element(element) = &node.kind else {
            return false;
        };
        self.tag.as_ref().is_none_or(|tag| *tag == element.tag)
            && (self.id.is_none() || self.id == element.id)
            && self.classes.iter().all(|c| element.classes.contains(c))
            && self
                .pseudo
                .iter()
                .all(|&p| pseudo_matches(p, doc, key, input))
    }
}

fn parse_pseudo(json: &Json) -> Result<Pseudo, Error> {
    let name = json.as_str();
    PSEUDO_CLASSES
        .iter()
        .find(|(key, _)| Some(*key) == name)
        .map(|&(_, pseudo)| pseudo)
        .ok_or_else(|| Error::new(messages::unsupported_pseudo(name)))
}

fn pseudo_matches(pseudo: Pseudo, doc: &Document, key: NodeKey, input: &InputState) -> bool {
    let siblings = || doc.get(key).parent.map(|p| &doc.get(p).children);
    match pseudo {
        Pseudo::Hover => input.hover.contains(&key),
        Pseudo::Active => input.active.contains(&key),
        Pseudo::FirstChild => siblings().and_then(|s| s.first()) == Some(&key),
        Pseudo::LastChild => siblings().and_then(|s| s.last()) == Some(&key),
    }
}

pub(super) fn matches(
    doc: &Document,
    key: NodeKey,
    selector: &[Compound],
    input: &InputState,
) -> bool {
    let Some((last, rest)) = selector.split_last() else {
        return true;
    };
    if !last.matches(doc, key, input) {
        return false;
    }
    if rest.is_empty() {
        return true;
    }
    let mut ancestor = doc.get(key).parent;
    if last.combinator == Combinator::Child {
        return ancestor.is_some_and(|parent| matches(doc, parent, rest, input));
    }
    while let Some(candidate) = ancestor {
        if matches(doc, candidate, rest, input) {
            return true;
        }
        ancestor = doc.get(candidate).parent;
    }
    false
}
