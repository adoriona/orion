use taffy::{Display, Overflow};

use crate::dom::{Document, Node, NodeKey};
use crate::layout::Layout;

/// What the children of a box start from. Pixels are the walk's: physical to paint, logical to
/// find what is under a point.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    pub origin: [f32; 2],
    pub opacity: f32,
    pub clip: [f32; 4],
}

impl Frame {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            origin: [0.0, 0.0],
            opacity: 1.0,
            clip: [0.0, 0.0, width, height],
        }
    }
}

/// A box taken out of the tree order by its `z-index`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Layer {
    pub key: NodeKey,
    pub parent: Frame,
    level: i32,
}

/// The layers of one stacking context, each list in the order it is painted.
#[derive(Debug, Default)]
pub(crate) struct Layers {
    pub behind: Vec<Layer>,
    pub front: Vec<Layer>,
}

/// Where each box is and in which order they pile up; painting and hit testing share it.
#[derive(Clone, Copy)]
pub(crate) struct Walk<'a> {
    pub doc: &'a Document,
    pub layout: &'a Layout,
    pub scale: f32,
    /// False while no style sheet uses `z-index`: the tree order is then the painting order.
    pub layered: bool,
}

pub(crate) fn intersect(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = (a[0] + a[2]).min(b[0] + b[2]);
    let y1 = (a[1] + a[3]).min(b[1] + b[3]);
    [x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)]
}

pub(crate) fn contains(rect: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x >= rect[0] && y >= rect[1] && x < rect[0] + rect[2] && y < rect[1] + rect[3]
}

pub(crate) fn clips(node: &Node) -> bool {
    let overflow = node.style.layout.overflow;
    overflow.x != Overflow::Visible || overflow.y != Overflow::Visible
}

fn is_layer(node: &Node) -> bool {
    node.style.z_index.is_some_and(|level| level != 0)
}

fn starts_context(node: &Node) -> bool {
    let style = &node.style;
    node.parent.is_none() || style.z_index.is_some() || style.opacity < 1.0 || style.moves()
}

impl Walk<'_> {
    /// The frame of a box and its border box in scaled pixels; `None` when it is not rendered.
    pub fn place(&self, key: NodeKey, parent: Frame) -> Option<(Frame, [f32; 4])> {
        let style = &self.doc.get(key).style;
        if style.layout.display == Display::None {
            return None;
        }
        let local = self.layout.local_box(self.doc, key);
        let shift = style.shift([local[2], local[3]]);
        let origin = [0, 1].map(|axis| parent.origin[axis] + local[axis] + shift[axis]);
        let frame = Frame {
            origin,
            opacity: parent.opacity * style.opacity,
            clip: parent.clip,
        };
        let scale = self.scale;
        let rect = [origin[0], origin[1], local[2], local[3]].map(|v| v * scale);
        Some((frame, rect))
    }

    /// The frame of what is inside a box; `None` when nothing of it can show.
    pub fn inside(&self, key: NodeKey, frame: Frame, rect: [f32; 4]) -> Option<Frame> {
        let node = self.doc.get(key);
        let mut clip = frame.clip;
        if clips(node) {
            let [top, right, bottom, left] = self
                .layout
                .borders(self.doc, key)
                .map(|width| width * self.scale);
            let inner = [
                rect[0] + left,
                rect[1] + top,
                rect[2] - left - right,
                rect[3] - top - bottom,
            ];
            clip = intersect(clip, inner);
        }
        (clip[2] > 0.0 && clip[3] > 0.0).then(|| Frame {
            origin: [0, 1].map(|axis| frame.origin[axis] - node.scroll[axis]),
            clip,
            ..frame
        })
    }

    /// False for the children that wait for their layer.
    pub fn in_tree_order(&self, key: NodeKey) -> bool {
        !self.layered || !is_layer(self.doc.get(key))
    }

    /// The boxes with a `z-index` whose stacking context is `key`.
    pub fn layers(&self, key: NodeKey, inner: Frame) -> Layers {
        let mut layers = Layers::default();
        if self.layered && starts_context(self.doc.get(key)) {
            self.collect(key, inner, &mut layers);
            layers.behind.sort_by_key(|layer| layer.level);
            layers.front.sort_by_key(|layer| layer.level);
        }
        layers
    }

    fn collect(&self, key: NodeKey, inner: Frame, layers: &mut Layers) {
        for &child in &self.doc.get(key).children {
            let node = self.doc.get(child);
            if let Some(level) = node.style.z_index.filter(|&level| level != 0) {
                let list = match level < 0 {
                    true => &mut layers.behind,
                    false => &mut layers.front,
                };
                list.push(Layer {
                    key: child,
                    parent: inner,
                    level,
                });
            } else if !starts_context(node)
                && let Some((frame, rect)) = self.place(child, inner)
                && let Some(frame) = self.inside(child, frame, rect)
            {
                self.collect(child, frame, layers);
            }
        }
    }
}
