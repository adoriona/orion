use super::{Layout, is_hidden};
use crate::dom::{Document, NodeKey};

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

    fn shifted_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        let b = self.local_box(doc, key);
        let shift = doc.get(key).style.shift([b[2], b[3]]);
        [b[0] + shift[0], b[1] + shift[1], b[2], b[3]]
    }

    pub fn absolute_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        let mut b = self.shifted_box(doc, key);
        let mut parent = doc.get(key).parent;
        while let Some(p) = parent {
            if is_hidden(doc, p) {
                b = [0.0; 4];
            }
            let pb = self.shifted_box(doc, p);
            let scroll = doc.get(p).scroll;
            b[0] += pb[0] - scroll[0];
            b[1] += pb[1] - scroll[1];
            parent = doc.get(p).parent;
        }
        b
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

    pub fn border(&self, doc: &Document, key: NodeKey) -> f32 {
        self.borders(doc, key).into_iter().fold(0.0, f32::max)
    }
}
