mod boxes;
mod measure;
mod reach;

use std::rc::Rc;

use slotmap::SecondaryMap;
use taffy::prelude::*;
use taffy::tree::OofPositioningArea;

use crate::Viewport;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::images::{self, Images};
use crate::text::{Fonts, TextStyle};
use crate::text_input;

use measure::{Measure, TextSizes};

#[derive(Clone, Copy)]
pub(crate) enum Leaf {
    Text(NodeKey),
    Image(NodeKey),
    Input(NodeKey),
}

pub(crate) struct Layout {
    tree: TaffyTree<Leaf>,
    anonymous: SecondaryMap<NodeKey, taffy::NodeId>,
    sizes: TextSizes,
    reach: SecondaryMap<NodeKey, [f32; 4]>,
}

// Taffy keeps the absolute children it placed for a box until that box reports a positioning area
// again; a box that lost all its children has to report one too, or the old list stays.
const EMPTY_AREA: OofPositioningArea = OofPositioningArea {
    size: Size::ZERO,
    offset: taffy::Point::ZERO,
};

pub(crate) fn is_hidden(doc: &Document, key: NodeKey) -> bool {
    doc.get(key).style.layout.display == Display::None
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
        families: Rc::clone(&style.font_families),
        weight: style.font_weight,
        size: style.font_size,
        line_height: style.line_height.factor(style.font_size),
        letter_spacing: style.letter_spacing,
        direction: style.direction,
        white_space: style.white_space,
    }
}

impl Layout {
    pub fn new() -> Self {
        Self {
            tree: TaffyTree::new(),
            anonymous: SecondaryMap::new(),
            sizes: TextSizes::default(),
            reach: SecondaryMap::new(),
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
        self.sizes.forget(key);
        if let Some(anon) = self.anonymous.remove(key) {
            let _ = self.tree.remove(anon);
        }
    }

    pub fn compute(
        &mut self,
        doc: &mut Document,
        fonts: &mut Fonts,
        images: &Images,
        viewport: Viewport,
    ) {
        let order = doc.preorder();
        for &key in &order {
            self.attach(doc, key);
        }
        for key in order {
            let flags = doc.get(key).flags;
            if flags.layout_style || flags.children || flags.text {
                self.sync(doc, fonts, key);
            }
        }
        if is_hidden(doc, doc.root()) {
            return;
        }
        let root = doc.get(doc.root()).layout.expect("root attached");
        let available = Size {
            width: AvailableSpace::Definite(viewport.width),
            height: AvailableSpace::Definite(viewport.height),
        };
        let mut measure = Measure {
            doc,
            fonts,
            images,
            sizes: &mut self.sizes,
        };
        let _ =
            self.tree
                .compute_layout_with_measure(root, available, |inputs, _id, leaf, style| {
                    let mut output = taffy::compute_leaf_layout(
                        inputs,
                        style,
                        |_, _| 0.0,
                        |known, available| match leaf {
                            Some(leaf) => measure.size(*leaf, known, available),
                            None => Size::ZERO,
                        },
                    );
                    output.oof_positioning_area = Some(EMPTY_AREA);
                    output
                });
    }

    fn sync(&mut self, doc: &mut Document, fonts: &mut Fonts, key: NodeKey) {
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
                    .filter(|&&c| !is_hidden(doc, c))
                    .filter_map(|&c| doc.get(c).layout)
                    .collect()
            };
            let _ = self.tree.set_children(id, &children);
            let leaf = match node.kind {
                NodeKind::Text(_) => Some(Leaf::Text(key)),
                NodeKind::Element(_) if images::is_image(doc, key) => Some(Leaf::Image(key)),
                NodeKind::Element(_) if text_input::is_input(doc, key) => Some(Leaf::Input(key)),
                NodeKind::Element(_) => None,
            };
            let _ = self.tree.set_node_context(id, leaf);
        }
        let restyled = flags.layout_style || flags.children;
        if restyled || (flags.text && self.sizes.changed(doc, fonts, key)) {
            self.sizes.forget(key);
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
        let _ = self.tree.set_node_context(anon, Some(Leaf::Text(key)));
        anon
    }
}
