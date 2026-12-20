use slotmap::SecondaryMap;
use taffy::prelude::*;

use crate::Viewport;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::text::{Fonts, TextStyle};

#[derive(Clone, Copy)]
pub(crate) struct TextLeaf(pub NodeKey);

pub(crate) struct Layout {
    tree: TaffyTree<TextLeaf>,
    anonymous: SecondaryMap<NodeKey, taffy::NodeId>,
}

// Measured as one run, like a CSS anonymous box, so the element's own alignment places the text.
pub(crate) fn is_text_run(doc: &Document, key: NodeKey) -> bool {
    let node = doc.get(key);
    matches!(node.kind, NodeKind::Element(_))
        && !node.children.is_empty()
        && node
            .children
            .iter()
            .all(|&c| matches!(doc.get(c).kind, NodeKind::Text(_)))
}

pub(crate) fn text_style(style: &crate::style::ComputedStyle) -> TextStyle {
    TextStyle {
        size: style.font_size,
        line_height: style.line_height,
        direction: style.direction,
    }
}

impl Layout {
    pub fn new() -> Self {
        Self {
            tree: TaffyTree::new(),
            anonymous: SecondaryMap::new(),
        }
    }

    pub fn attach(&mut self, doc: &mut Document, key: NodeKey) {
        if doc.get(key).layout.is_none() {
            let id = self.tree.new_leaf(Style::default()).expect("taffy leaf");
            doc.get_mut(key).layout = Some(id);
        }
    }

    pub fn release(&mut self, key: NodeKey, id: Option<taffy::NodeId>) {
        if let Some(id) = id {
            let _ = self.tree.remove(id);
        }
        if let Some(anon) = self.anonymous.remove(key) {
            let _ = self.tree.remove(anon);
        }
    }

    pub fn compute(&mut self, doc: &mut Document, fonts: &mut Fonts, viewport: Viewport) {
        let order = doc.preorder();
        for &key in &order {
            self.attach(doc, key);
        }
        for key in order {
            let flags = doc.get(key).flags;
            if flags.layout_style || flags.children || flags.text {
                self.sync(doc, key);
            }
        }
        let root = doc.get(doc.root()).layout.expect("root attached");
        let available = Size {
            width: AvailableSpace::Definite(viewport.width),
            height: AvailableSpace::Definite(viewport.height),
        };
        let doc_ref = &*doc;
        let _ =
            self.tree
                .compute_layout_with_measure(root, available, |inputs, _id, leaf, style| {
                    taffy::compute_leaf_layout(
                        inputs,
                        style,
                        |_, _| 0.0,
                        |known, available| {
                            let Some(TextLeaf(key)) = leaf.map(|l| *l) else {
                                return Size::ZERO;
                            };
                            let node = doc_ref.get(key);
                            let max_width = known.width.or(match available.width {
                                AvailableSpace::Definite(w) => Some(w),
                                AvailableSpace::MinContent => Some(0.0),
                                AvailableSpace::MaxContent => None,
                            });
                            let text = doc_ref.text_content(key);
                            let layout = fonts.layout(&text, text_style(&node.style), max_width);
                            Size {
                                width: known.width.unwrap_or(layout.width.ceil()),
                                height: known.height.unwrap_or(layout.height()),
                            }
                        },
                    )
                });
    }

    fn sync(&mut self, doc: &mut Document, key: NodeKey) {
        let node = doc.get(key);
        let flags = node.flags;
        let id = node.layout.expect("attached");
        if flags.layout_style {
            let _ = self.tree.set_style(id, node.style.layout.clone());
        }
        let run = is_text_run(doc, key);
        if flags.children {
            let children: Vec<taffy::NodeId> = if run {
                vec![self.anonymous_leaf(key)]
            } else {
                node.children
                    .iter()
                    .filter_map(|&c| doc.get(c).layout)
                    .collect()
            };
            let _ = self.tree.set_children(id, &children);
            let measured = matches!(node.kind, NodeKind::Text(_));
            let _ = self
                .tree
                .set_node_context(id, measured.then_some(TextLeaf(key)));
        }
        if flags.text || flags.layout_style {
            let _ = self.tree.mark_dirty(id);
            if let Some(&anon) = self.anonymous.get(key).filter(|_| run) {
                let _ = self.tree.mark_dirty(anon);
            }
        }
        let flags = &mut doc.get_mut(key).flags;
        flags.layout_style = false;
        flags.children = false;
        flags.text = false;
    }

    fn anonymous_leaf(&mut self, key: NodeKey) -> taffy::NodeId {
        let anon = match self.anonymous.get(key) {
            Some(&anon) => anon,
            None => {
                let anon = self.tree.new_leaf(Style::default()).expect("taffy leaf");
                self.anonymous.insert(key, anon);
                anon
            }
        };
        let _ = self.tree.set_node_context(anon, Some(TextLeaf(key)));
        anon
    }

    pub fn local_box(&self, doc: &Document, key: NodeKey) -> [f32; 4] {
        match doc.get(key).layout.and_then(|id| self.tree.layout(id).ok()) {
            Some(l) => [l.location.x, l.location.y, l.size.width, l.size.height],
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

    pub fn border(&self, doc: &Document, key: NodeKey) -> f32 {
        doc.get(key)
            .layout
            .and_then(|id| self.tree.layout(id).ok())
            .map(|l| {
                l.border
                    .top
                    .max(l.border.left)
                    .max(l.border.right)
                    .max(l.border.bottom)
            })
            .unwrap_or(0.0)
    }
}
