use taffy::Display;

use super::{Layout, is_text_run};
use crate::dom::{Document, NodeKey, NodeKind};
use crate::stacking::clips;

/// Rounding never leaves out a box at the very edge.
const SLACK: f32 = 1.0;
const FAR: f32 = 1e9;
/// A transform can take a box anywhere, and moves it without a layout pass.
const ANYWHERE: Reach = Reach {
    from: [-FAR; 2],
    to: [FAR; 2],
};

/// Two corners of the area a box and all that hangs out of it can paint, in its parent's space.
#[derive(Debug, Clone, Copy)]
struct Reach {
    from: [f32; 2],
    to: [f32; 2],
}

impl Reach {
    fn of([x, y, width, height]: [f32; 4]) -> Self {
        Self {
            from: [x, y],
            to: [x + width, y + height],
        }
    }

    fn and(self, other: Self) -> Self {
        Self {
            from: [0, 1].map(|axis| self.from[axis].min(other.from[axis])),
            to: [0, 1].map(|axis| self.to[axis].max(other.to[axis])),
        }
    }

    fn moved(self, by: [f32; 2]) -> Self {
        Self {
            from: [0, 1].map(|axis| self.from[axis] + by[axis]),
            to: [0, 1].map(|axis| self.to[axis] + by[axis]),
        }
    }

    fn loose(self) -> [f32; 4] {
        let [width, height] = [0, 1].map(|axis| self.to[axis] - self.from[axis] + 2.0 * SLACK);
        [self.from[0] - SLACK, self.from[1] - SLACK, width, height]
    }
}

impl Layout {
    /// Works out how far each box reaches, so that painting and hit testing can leave out the ones
    /// that are not on screen without a look inside.
    pub fn measure_reach(&mut self, doc: &Document) {
        self.reach.clear();
        self.reach_of(doc, doc.root());
    }

    fn reach_of(&mut self, doc: &Document, key: NodeKey) -> Option<Reach> {
        let node = doc.get(key);
        if node.style.layout.display == Display::None {
            return None;
        }
        let [x, y, width, height] = self.local_box(doc, key);
        let mut reach = Reach::of([0.0, 0.0, width, height]);
        if matches!(node.kind, NodeKind::Text(_)) || is_text_run(doc, key) {
            reach = reach.and(Reach::of(self.text_box(doc, key)));
        } else {
            let open = !clips(node);
            for &child in &node.children {
                let inside = self.reach_of(doc, child);
                reach = inside.filter(|_| open).map_or(reach, |r| reach.and(r));
            }
        }
        let reach = match node.style.transform.is_none() {
            true => reach.moved([x, y]),
            false => ANYWHERE,
        };
        self.reach.insert(key, reach.loose());
        Some(reach)
    }

    /// The area it may paint in its parent, as x, y, width and height; `None` when not known.
    pub fn reach(&self, key: NodeKey) -> Option<[f32; 4]> {
        self.reach.get(key).copied()
    }
}
