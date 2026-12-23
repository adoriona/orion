use crate::dom::NodeKind;
use crate::{NodeId, ROOT_ID, Ui};

/// What a host or a test asks about the document.
impl Ui {
    pub fn is_inside(&self, ancestor: NodeId, node: NodeId) -> bool {
        match (self.doc.key(ancestor), self.doc.key(node)) {
            (Some(a), Some(n)) => self.doc.is_ancestor(a, n),
            _ => false,
        }
    }

    pub fn node_count(&self) -> usize {
        self.doc.len()
    }

    /// How many times the layout ran. A change of only opacity, transform or colours adds none.
    pub fn layout_passes(&self) -> u64 {
        self.layout_passes
    }

    /// Whether the mouse was over something of the UI in the last pointer call: any element that
    /// is not the root and takes pointer events.
    pub fn pointer_over(&self) -> bool {
        self.input.hover.len() > 1
    }

    /// The same for any point, such as where a finger lands.
    pub fn takes_pointer_at(&mut self, x: f32, y: f32) -> bool {
        self.element_at(x, y).is_some_and(|id| id != ROOT_ID)
    }

    pub fn node_box(&self, id: NodeId) -> Option<[f32; 4]> {
        let key = self.doc.key(id)?;
        Some(self.layout.absolute_box(&self.doc, key))
    }

    pub fn elements_by_class(&self, class: &str) -> Vec<NodeId> {
        self.doc
            .preorder()
            .into_iter()
            .filter(
                |&k| matches!(&self.doc.get(k).kind, NodeKind::Element(e) if e.classes.iter().any(|c| c == class)),
            )
            .map(|k| self.doc.get(k).js_id)
            .collect()
    }

    pub fn text_content(&self, id: NodeId) -> Option<String> {
        let key = self.doc.key(id)?;
        Some(self.doc.text_content(key))
    }
}
