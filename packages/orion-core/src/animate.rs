use slotmap::SecondaryMap;
use taffy::Display;

use crate::Ui;
use crate::dom::{Document, NodeKey};
use crate::style::{AnimValue, Animatable, ComputedStyle, Easing, Timing};

#[derive(Debug, Clone)]
struct Running {
    property: Animatable,
    from: AnimValue,
    to: AnimValue,
    elapsed: f32,
    duration: f32,
    easing: Easing,
}

impl Running {
    fn new(property: Animatable, from: AnimValue, to: AnimValue, timing: Timing) -> Self {
        Self {
            property,
            from,
            to,
            elapsed: -timing.delay,
            duration: timing.duration,
            easing: timing.easing,
        }
    }

    fn done(&self) -> bool {
        self.elapsed >= self.duration
    }

    fn value(&self) -> AnimValue {
        if self.done() {
            return self.to;
        }
        if self.elapsed <= 0.0 {
            return self.from;
        }
        self.from
            .mix(self.to, self.easing.at(self.elapsed / self.duration))
    }
}

#[derive(Debug, Default)]
pub(crate) struct Motion {
    running: SecondaryMap<NodeKey, Vec<Running>>,
    reduced: bool,
}

fn rendered(style: &ComputedStyle) -> bool {
    style.layout.display != Display::None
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
    ) {
        let mut list = self.running.remove(key).unwrap_or_default();
        let allowed = !first && !self.reduced && rendered(shown) && rendered(next);
        for property in Animatable::EVERY {
            let target = property.read(next);
            let current = property.read(shown);
            let index = list.iter().position(|r| r.property == property);
            if let Some(i) = index {
                if list[i].to == target {
                    property.write(next, current);
                    continue;
                }
                list.swap_remove(i);
            }
            let timing = next.transition.timing(property).filter(|_| allowed);
            if let Some(timing) = timing
                && current != target
            {
                list.push(Running::new(property, current, target, timing));
                property.write(next, current);
            }
        }
        if !list.is_empty() {
            self.running.insert(key, list);
        }
    }

    pub fn active(&self) -> bool {
        !self.running.is_empty()
    }
}

fn mark_children(doc: &mut Document, key: NodeKey) {
    let children = doc.get(key).children.clone();
    for child in children {
        doc.get_mut(child).flags.restyle = true;
    }
}

pub(crate) fn advance(ui: &mut Ui, dt_ms: f32) {
    let Ui {
        motion, doc, dirty, ..
    } = ui;
    if motion.running.is_empty() || dt_ms < 0.0 {
        return;
    }
    let keys: Vec<NodeKey> = motion.running.keys().collect();
    for key in keys {
        let mut list = motion.running.remove(key).unwrap_or_default();
        if !doc.contains(key) {
            continue;
        }
        let style = &mut doc.get_mut(key).style;
        let mut inherited = false;
        list.retain_mut(|running| {
            running.elapsed += dt_ms;
            running.property.write(style, running.value());
            inherited |= running.property.inherited();
            !running.done()
        });
        if inherited {
            mark_children(doc, key);
            dirty.style = true;
        }
        dirty.paint = true;
        if !list.is_empty() {
            motion.running.insert(key, list);
        }
    }
}

pub(crate) fn set_reduced(ui: &mut Ui, reduced: bool) {
    ui.motion.reduced = reduced;
    if reduced {
        advance(ui, f32::INFINITY);
    }
}
