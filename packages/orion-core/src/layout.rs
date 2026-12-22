use slotmap::SecondaryMap;
use taffy::prelude::*;
use taffy::tree::OofPositioningArea;

use crate::Viewport;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::images::{self, Images};
use crate::text::{Fonts, TextStyle};
use crate::text_input::{self, input_size};

#[derive(Clone, Copy)]
pub(crate) enum Leaf {
    Text(NodeKey),
    Image(NodeKey),
    Input(NodeKey),
}

pub(crate) struct Layout {
    tree: TaffyTree<Leaf>,
    anonymous: SecondaryMap<NodeKey, taffy::NodeId>,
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
        size: style.font_size,
        line_height: style.line_height,
        direction: style.direction,
        pre: false,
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
                self.sync(doc, key);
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
        let doc_ref = &*doc;
        let _ =
            self.tree
                .compute_layout_with_measure(root, available, |inputs, _id, leaf, style| {
                    let mut output = taffy::compute_leaf_layout(
                        inputs,
                        style,
                        |_, _| 0.0,
                        |known, available| {
                            let key = match leaf.map(|l| *l) {
                                Some(Leaf::Text(key)) => key,
                                Some(Leaf::Image(key)) => {
                                    return image_size(doc_ref, images, key, known, available);
                                }
                                Some(Leaf::Input(key)) => {
                                    return input_size(doc_ref, fonts, key, known, available);
                                }
                                None => return Size::ZERO,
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
                    );
                    output.oof_positioning_area = Some(EMPTY_AREA);
                    output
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
        let _ = self.tree.set_node_context(anon, Some(Leaf::Text(key)));
        anon
    }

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

// `known` is the border box; when it is set, `available` holds the matching content size.
fn image_size(
    doc: &Document,
    images: &Images,
    key: NodeKey,
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
) -> Size<f32> {
    let [width, height] = images::src(doc, key)
        .and_then(|src| images.size(src))
        .unwrap_or([0.0, 0.0]);
    let ratio = if width > 0.0 { height / width } else { 0.0 };
    let content = |known: Option<f32>, available: AvailableSpace| {
        known.and(available.into_option()).or(known)
    };
    match (
        content(known.width, available.width),
        content(known.height, available.height),
    ) {
        (Some(w), Some(h)) => Size {
            width: w,
            height: h,
        },
        (Some(w), None) => Size {
            width: w,
            height: w * ratio,
        },
        (None, Some(h)) if ratio > 0.0 => Size {
            width: h / ratio,
            height: h,
        },
        _ => Size { width, height },
    }
}
