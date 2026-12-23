use super::{Layout, is_hidden};
use crate::dom::{Document, NodeKey};
use crate::geometry::Matrix;

impl Layout {
    pub fn local_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        if is_hidden(doc, key) {
            return [0.0; 4];
        }
        match doc.get(key).layout.and_then(|id| self.tree.layout(id).ok()) {
            Some(l) => [l.location.x, l.location.y, l.size.width, l.size.height],
            None => [0.0; 4],
        }
    }

    pub fn content_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        match doc.get(key).layout.and_then(|id| self.tree.layout(id).ok()) {
            Some(l) => {
                let left = l.padding.left + l.border.left;
                let top = l.padding.top + l.border.top;
                let right = l.padding.right + l.border.right;
                let bottom = l.padding.bottom + l.border.bottom;
                [
                    left,
                    top,
                    (l.size.width - left - right).max(0.0),
                    (l.size.height - top - bottom).max(0.0),
                ]
            }
            None => [0.0; 4],
        }
    }

    pub fn text_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        match self
            .anonymous
            .get(key)
            .and_then(|&id| self.tree.layout(id).ok())
        {
            Some(l) => [l.location.x, l.location.y, l.size.width, l.size.height],
            None => {
                let b = self.local_box(doc, key);
                [0.0, 0.0, b[2], b[3]]
            }
        }
    }

    /// From the coordinates of a box, whose corner is the origin, to those of the root.
    pub fn to_root(&self, doc: &Document, key: NodeKey) -> Matrix {
        let mut all = Matrix::IDENTITY;
        let mut scroll = [0.0, 0.0];
        let mut current = Some(key);
        while let Some(key) = current {
            let node = doc.get(key);
            let [x, y, width, height] = self.local_box(doc, key);
            all.offset = [0, 1].map(|axis| all.offset[axis] - scroll[axis]);
            if let Some(matrix) = node.style.matrix([width, height]) {
                all = matrix.after(&all);
            }
            all.offset = [all.offset[0] + x, all.offset[1] + y];
            scroll = node.parent.map_or(scroll, |parent| doc.get(parent).scroll);
            current = node.parent;
        }
        all
    }

    /// The upright box around it on screen, with its transform and those of its ancestors.
    pub fn absolute_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        let mut ancestors = std::iter::successors(doc.get(key).parent, |&p| doc.get(p).parent);
        if ancestors.any(|p| is_hidden(doc, p)) {
            return [0.0; 4];
        }
        let [_, _, width, height] = self.local_box(doc, key);
        let to_root = self.to_root(doc, key);
        if to_root.is_straight() {
            return [to_root.offset[0], to_root.offset[1], width, height];
        }
        to_root.bounds([0.0, 0.0, width, height])
    }

    pub fn scroll_range(&self, doc: &Document, key: NodeKey) -> [f32; 2] {
        doc.get(key)
            .layout
            .and_then(|id| self.tree.layout(id).ok())
            .map(|l| [l.scroll_width(), l.scroll_height()])
            .unwrap_or([0.0, 0.0])
    }

    /// Border widths, in CSS order: top, right, bottom, left.
    pub fn borders(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        doc.get(key)
            .layout
            .and_then(|id| self.tree.layout(id).ok())
            .map(|l| [l.border.top, l.border.right, l.border.bottom, l.border.left])
            .unwrap_or_default()
    }
}
