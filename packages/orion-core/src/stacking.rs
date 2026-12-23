use taffy::{Display, Overflow};

use crate::dom::{Document, Node, NodeKey};
use crate::geometry::{Matrix, contains, intersect};
use crate::layout::Layout;

const FLAT: f32 = 1e-6;

/// Where a box turned, flipped or stretched by `transform` lands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Space {
    pub to_screen: Matrix,
    /// What can be seen of it, on screen.
    pub clip: [f32; 4],
}

/// What the children of a box start from, in pixels of its space (the screen when it has none).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    pub origin: [f32; 2],
    /// Pixels per CSS pixel, with the transforms that only make things bigger or smaller.
    pub scale: f32,
    /// The scale of its glyphs, which stay the same while a transform is on its way.
    pub glyph_scale: f32,
    pub opacity: f32,
    pub clip: [f32; 4],
    pub space: Option<Space>,
}

impl Frame {
    pub fn new(width: f32, height: f32, scale: f32) -> Self {
        Self {
            origin: [0.0, 0.0],
            scale,
            glyph_scale: scale,
            opacity: 1.0,
            clip: [0.0, 0.0, width * scale, height * scale],
            space: None,
        }
    }

    pub fn rect(&self, [x, y, width, height]: [f32; 4]) -> [f32; 4] {
        [
            self.origin[0] + x * self.scale,
            self.origin[1] + y * self.scale,
            width * self.scale,
            height * self.scale,
        ]
    }

    /// A point of the screen in this space; `None` where nothing of it can be seen.
    pub fn locate(&self, point: [f32; 2]) -> Option<[f32; 2]> {
        let Some(space) = self.space else {
            return Some(point);
        };
        let point = contains(space.clip, point).then_some(point)?;
        Some(space.to_screen.inverse()?.map(point))
    }

    /// The frame after the transform of its box; `None` when the box is flat.
    fn transformed(mut self, matrix: Matrix, in_motion: bool) -> Option<Self> {
        let offset = [0, 1].map(|axis| self.origin[axis] + matrix.offset[axis] * self.scale);
        if matrix.is_straight() {
            self.origin = offset;
            return Some(self);
        }
        let zoom = matrix.determinant().abs().sqrt();
        if zoom < FLAT {
            return None;
        }
        self.scale *= zoom;
        if !in_motion {
            self.glyph_scale *= zoom;
        }
        let turned = Matrix {
            linear: matrix.linear.map(|v| v / zoom),
            offset,
        };
        if turned.is_straight() {
            self.origin = offset;
            return Some(self);
        }
        let (to_screen, clip) = match self.space {
            None => (turned, self.clip),
            Some(outer) => (
                outer.to_screen.after(&turned),
                intersect(outer.clip, outer.to_screen.bounds(self.clip)),
            ),
        };
        self.origin = [0.0, 0.0];
        self.clip = to_screen.inverse()?.bounds(clip);
        self.space = Some(Space { to_screen, clip });
        Some(self)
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
    /// False while no style sheet uses `z-index`: the tree order is then the painting order.
    pub layered: bool,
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
    node.parent.is_none()
        || style.z_index.is_some()
        || style.opacity < 1.0
        || !style.transform.is_none()
}

impl Walk<'_> {
    /// The frame of a box and its border box; `None` when it is not rendered.
    pub fn place(&self, key: NodeKey, parent: Frame) -> Option<(Frame, [f32; 4])> {
        let style = &self.doc.get(key).style;
        if style.layout.display == Display::None {
            return None;
        }
        let [x, y, width, height] = self.layout.local_box(self.doc, key);
        let [left, top, ..] = parent.rect([x, y, width, height]);
        let mut frame = Frame {
            origin: [left, top],
            opacity: parent.opacity * style.opacity,
            ..parent
        };
        if let Some(matrix) = style.matrix([width, height]) {
            frame = frame.transformed(matrix, style.in_motion)?;
        }
        Some((frame, frame.rect([0.0, 0.0, width, height])))
    }

    /// The frame of what is inside a box; `None` when nothing of it can show.
    pub fn inside(&self, key: NodeKey, frame: Frame, rect: [f32; 4]) -> Option<Frame> {
        let node = self.doc.get(key);
        let mut clip = frame.clip;
        if clips(node) {
            let borders = self.layout.borders(self.doc, key);
            let [top, right, bottom, left] = borders.map(|width| width * frame.scale);
            let inner = [
                rect[0] + left,
                rect[1] + top,
                rect[2] - left - right,
                rect[3] - top - bottom,
            ];
            clip = intersect(clip, inner);
        }
        (clip[2] > 0.0 && clip[3] > 0.0).then(|| Frame {
            origin: [0, 1].map(|axis| frame.origin[axis] - node.scroll[axis] * frame.scale),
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
