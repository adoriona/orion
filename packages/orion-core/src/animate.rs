mod playback;
mod transition;

use slotmap::SecondaryMap;
use taffy::Display;

use crate::Ui;
use crate::dom::{Document, NodeKey};
use crate::style::{Animatable, ComputedStyle, StyleSheet};
use playback::Playing;
use transition::Transition;

/// What moves on its own: the transitions and the animations of each element.
#[derive(Debug, Default)]
pub(crate) struct Motion {
    transitions: SecondaryMap<NodeKey, Vec<Transition>>,
    playing: SecondaryMap<NodeKey, Playing>,
    reduced: bool,
}

fn rendered(style: &ComputedStyle) -> bool {
    style.layout.display != Display::None
}

fn moves(transitions: &[Transition]) -> bool {
    transitions
        .iter()
        .any(|transition| transition.property == Animatable::Transform)
}

impl Motion {
    /// Called by restyle with the style on screen and the freshly computed one; running
    /// transitions keep their value when the target did not move, new targets start one.
    pub fn restyle(
        &mut self,
        key: NodeKey,
        shown: &ComputedStyle,
        next: &mut ComputedStyle,
        first: bool,
        sheets: &[(String, StyleSheet)],
    ) {
        let mut list = self.transitions.remove(key).unwrap_or_default();
        let before = self.playing.remove(key);
        let allowed = !first && !self.reduced && rendered(shown) && rendered(next);
        for property in Animatable::EVERY {
            let running = list.iter().position(|r| r.property == property);
            let timing = next.transition.timing(property).filter(|_| allowed);
            if running.is_none() && timing.is_none() {
                continue;
            }
            let target = property.read(next);
            let base = before.as_ref().and_then(|playing| playing.base(property));
            let current = base.cloned().unwrap_or_else(|| property.read(shown));
            if let Some(i) = running {
                if list[i].to == target {
                    property.write(next, current);
                    continue;
                }
                list.swap_remove(i);
            }
            if let Some(timing) = timing
                && current != target
            {
                property.write(next, current.clone());
                list.push(Transition::new(property, current, target, timing));
            }
        }
        next.in_motion = moves(&list);
        if !list.is_empty() {
            self.transitions.insert(key, list);
        }
        if next.animation.is_some() && rendered(next) {
            self.play(key, before, next, sheets);
        }
    }

    fn play(
        &mut self,
        key: NodeKey,
        before: Option<Playing>,
        next: &mut ComputedStyle,
        sheets: &[(String, StyleSheet)],
    ) {
        if let Some(playing) = Playing::follow(before, next, sheets) {
            playing.show(next, self.reduced);
            next.in_motion |= playing.moves(self.reduced);
            self.playing.insert(key, playing);
        }
    }

    pub fn active(&self) -> bool {
        let running = |playing: &Playing| playing.running(self.reduced);
        !self.transitions.is_empty() || self.playing.values().any(running)
    }

    /// The elements that change with time.
    fn moving(&self) -> Vec<NodeKey> {
        let playing = self.playing.iter();
        let playing = playing.filter(|(_, playing)| playing.running(self.reduced));
        let mut keys: Vec<NodeKey> = self.transitions.keys().collect();
        keys.extend(playing.map(|(key, _)| key));
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Moves an element on; true when a property its children inherit changed.
    fn advance(&mut self, key: NodeKey, style: &mut ComputedStyle, dt_ms: f32) -> bool {
        let mut playing = self.playing.get_mut(key);
        let mut inherited = false;
        let mut in_motion = false;
        if let Some(list) = self.transitions.get_mut(key) {
            for transition in list.iter_mut() {
                transition.advance(dt_ms);
                let (property, value) = (transition.property, transition.value());
                inherited |= property.inherited();
                let under = playing.as_mut();
                if !under.is_some_and(|playing| playing.set_base(property, value.clone())) {
                    property.write(style, value);
                }
            }
            list.retain(|transition| !transition.done());
            in_motion = moves(list);
            if list.is_empty() {
                self.transitions.remove(key);
            }
        }
        if let Some(playing) = playing {
            playing.advance(dt_ms);
            playing.show(style, self.reduced);
            inherited |= playing.touches(Animatable::inherited);
            in_motion |= playing.moves(self.reduced);
        }
        style.in_motion = in_motion;
        inherited
    }
}

fn mark_children(doc: &mut Document, key: NodeKey) {
    let children = doc.get(key).children.clone();
    for child in children {
        doc.get_mut(child).flags.restyle = true;
    }
}

fn move_all(ui: &mut Ui, keys: Vec<NodeKey>, dt_ms: f32) {
    let Ui {
        motion, doc, dirty, ..
    } = ui;
    for key in keys {
        if !doc.contains(key) {
            motion.transitions.remove(key);
            motion.playing.remove(key);
            continue;
        }
        let style = &mut doc.get_mut(key).style;
        let straight = style.transform.is_none();
        let inherited = motion.advance(key, style, dt_ms);
        doc.transforms_changed |= straight != style.transform.is_none();
        if inherited {
            mark_children(doc, key);
            dirty.style = true;
        }
        dirty.paint = true;
    }
}

pub(crate) fn advance(ui: &mut Ui, dt_ms: f32) {
    if dt_ms >= 0.0 {
        let keys = ui.motion.moving();
        move_all(ui, keys, dt_ms);
    }
}

/// Transitions jump to their end; animations show it too, or nothing when they never end.
pub(crate) fn set_reduced(ui: &mut Ui, reduced: bool) {
    if ui.motion.reduced == reduced {
        return;
    }
    ui.motion.reduced = reduced;
    let keys = ui.motion.playing.keys().collect();
    move_all(ui, keys, 0.0);
    if reduced {
        let keys = ui.motion.transitions.keys().collect();
        move_all(ui, keys, f32::MAX);
    }
}
