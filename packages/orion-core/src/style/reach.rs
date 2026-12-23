use std::collections::HashSet;

use super::selector::{Compound, Pseudo};
use super::sheet::{Rule, StyleSheet};
use crate::dom::{Document, NodeKey, NodeKind};

/// Which elements a change in one of them can restyle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Reach {
    pub itself: bool,
    pub descendants: bool,
}

/// What the rules of a sheet ask of an element's state and of the ancestors of the one they style.
#[derive(Debug, Clone, Default)]
pub(super) struct Asked {
    /// The parts of selectors with a state, and whether each one is about an ancestor.
    states: Vec<(Compound, bool)>,
    ancestor_ids: HashSet<String>,
    ancestor_classes: HashSet<String>,
}

impl Asked {
    pub fn new(rules: &[Rule]) -> Self {
        let mut asked = Self::default();
        for (subject, ancestors) in rules.iter().filter_map(|r| r.selector.split_last()) {
            asked.note_state(subject, false);
            for ancestor in ancestors {
                asked.note_state(ancestor, true);
                asked.ancestor_ids.extend(ancestor.id.clone());
                asked
                    .ancestor_classes
                    .extend(ancestor.classes.iter().cloned());
            }
        }
        asked
    }

    fn note_state(&mut self, compound: &Compound, of_ancestor: bool) {
        if compound.pseudo.iter().any(|p| Pseudo::is_state(*p)) {
            self.states.push((compound.clone(), of_ancestor));
        }
    }
}

/// How far a new state of the element (hovered, pressed, focused) goes.
pub(crate) fn reach_of_state(
    doc: &Document,
    key: NodeKey,
    sheets: &[(String, StyleSheet)],
) -> Reach {
    let NodeKind::Element(element) = &doc.get(key).kind else {
        return Reach::default();
    };
    let mut reach = Reach::default();
    let states = sheets.iter().flat_map(|(_, sheet)| &sheet.asked.states);
    for (_, of_ancestor) in states.filter(|(compound, _)| compound.names(element)) {
        reach.itself |= !of_ancestor;
        reach.descendants |= of_ancestor;
    }
    reach
}

/// Whether going from `old` to `new` classes can restyle what is inside the element.
pub(crate) fn classes_reach_descendants(
    old: &[String],
    new: &[String],
    sheets: &[(String, StyleSheet)],
) -> bool {
    let left = old.iter().filter(|c| !new.contains(c));
    let entered = new.iter().filter(|c| !old.contains(c));
    left.chain(entered).any(|class| {
        sheets
            .iter()
            .any(|(_, sheet)| sheet.asked.ancestor_classes.contains(class))
    })
}

pub(crate) fn id_reaches_descendants(
    old: Option<&str>,
    new: Option<&str>,
    sheets: &[(String, StyleSheet)],
) -> bool {
    old != new
        && [old, new].into_iter().flatten().any(|id| {
            sheets
                .iter()
                .any(|(_, sheet)| sheet.asked.ancestor_ids.contains(id))
        })
}
