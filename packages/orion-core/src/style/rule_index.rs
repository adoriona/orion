use std::collections::HashMap;

use super::selector::Compound;
use super::sheet::Rule;
use crate::dom::Element;

/// Rules by the name the element itself must have, so it is only compared with those that could
/// match it.
#[derive(Debug, Clone, Default)]
pub(super) struct RuleIndex {
    ids: HashMap<String, Vec<usize>>,
    classes: HashMap<String, Vec<usize>>,
    tags: HashMap<String, Vec<usize>>,
    any: Vec<usize>,
}

impl RuleIndex {
    pub fn new(rules: &[Rule]) -> Self {
        let mut index = Self::default();
        for (at, rule) in rules.iter().enumerate() {
            index.bucket(rule.selector.last()).push(at);
        }
        index
    }

    fn bucket(&mut self, subject: Option<&Compound>) -> &mut Vec<usize> {
        let Some(subject) = subject else {
            return &mut self.any;
        };
        if let Some(id) = &subject.id {
            self.ids.entry(id.clone()).or_default()
        } else if let Some(class) = subject.classes.first() {
            self.classes.entry(class.clone()).or_default()
        } else if let Some(tag) = &subject.tag {
            self.tags.entry(tag.clone()).or_default()
        } else {
            &mut self.any
        }
    }

    pub fn candidates<'a>(&'a self, element: &'a Element) -> impl Iterator<Item = usize> + 'a {
        let ids = element.id.iter().filter_map(|id| self.ids.get(id));
        let classes = element.classes.iter().filter_map(|c| self.classes.get(c));
        ids.chain(classes)
            .chain(self.tags.get(&element.tag))
            .chain([&self.any])
            .flatten()
            .copied()
    }
}
