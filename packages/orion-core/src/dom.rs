use std::collections::HashMap;

use slotmap::{SlotMap, new_key_type};

use crate::error::Error;
use crate::messages;
use crate::style::{ComputedStyle, Declaration};

pub type NodeId = u32;

new_key_type! {
    pub(crate) struct NodeKey;
}

pub(crate) enum NodeKind {
    Element(Element),
    Text(String),
}

#[derive(Default)]
pub(crate) struct Element {
    pub tag: String,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attributes: Vec<(String, String)>,
    pub inline: Vec<Declaration>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NodeFlags {
    pub restyle: bool,
    pub layout_style: bool,
    pub children: bool,
    pub text: bool,
}

impl NodeFlags {
    const ALL: Self = Self {
        restyle: true,
        layout_style: true,
        children: true,
        text: true,
    };
}

pub(crate) struct Node {
    pub js_id: NodeId,
    pub kind: NodeKind,
    pub parent: Option<NodeKey>,
    pub children: Vec<NodeKey>,
    pub style: ComputedStyle,
    pub layout: Option<taffy::NodeId>,
    pub scroll: [f32; 2],
    pub flags: NodeFlags,
    pub styled: bool,
}

pub(crate) struct Document {
    nodes: SlotMap<NodeKey, Node>,
    ids: HashMap<NodeId, NodeKey>,
    root: NodeKey,
    /// A box got its first transform or lost it since the last look at how far boxes reach.
    pub transforms_changed: bool,
    /// Some box had a `z-index`. Until then the tree order is the painting order.
    pub layered: bool,
}

impl Document {
    pub fn new() -> Self {
        let mut doc = Self {
            nodes: SlotMap::with_key(),
            ids: HashMap::new(),
            root: NodeKey::default(),
            transforms_changed: false,
            layered: false,
        };
        let root = doc
            .create(
                crate::ROOT_ID,
                NodeKind::Element(Element {
                    tag: "root".into(),
                    ..Default::default()
                }),
            )
            .expect("fresh document");
        doc.root = root;
        doc
    }

    pub fn root(&self) -> NodeKey {
        self.root
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn key(&self, id: NodeId) -> Option<NodeKey> {
        self.ids.get(&id).copied()
    }

    pub fn require(&self, id: NodeId) -> Result<NodeKey, Error> {
        self.key(id)
            .ok_or_else(|| Error::new(messages::unknown_node(id)))
    }

    pub fn contains(&self, key: NodeKey) -> bool {
        self.nodes.contains_key(key)
    }

    pub fn get(&self, key: NodeKey) -> &Node {
        &self.nodes[key]
    }

    pub fn get_mut(&mut self, key: NodeKey) -> &mut Node {
        &mut self.nodes[key]
    }

    pub fn create(&mut self, js_id: NodeId, kind: NodeKind) -> Result<NodeKey, Error> {
        if self.ids.contains_key(&js_id) {
            return Err(Error::new(messages::node_exists(js_id)));
        }
        let key = self.nodes.insert(Node {
            js_id,
            kind,
            parent: None,
            children: Vec::new(),
            style: ComputedStyle::default(),
            layout: None,
            scroll: [0.0, 0.0],
            flags: NodeFlags::ALL,
            styled: false,
        });
        self.ids.insert(js_id, key);
        Ok(key)
    }

    pub fn insert_before(
        &mut self,
        parent: NodeKey,
        child: NodeKey,
        before: Option<NodeKey>,
    ) -> Result<(), Error> {
        if matches!(self.nodes[parent].kind, NodeKind::Text(_)) {
            return Err(Error::new(messages::TEXT_NODE_CHILDREN));
        }
        if child == self.root || self.is_ancestor(child, parent) {
            return Err(Error::new(messages::INSERT_CYCLE));
        }
        self.detach(child);
        let siblings = &mut self.nodes[parent].children;
        let index = match before {
            Some(reference) => siblings
                .iter()
                .position(|&k| k == reference)
                .ok_or_else(|| Error::new(messages::REFERENCE_NOT_CHILD))?,
            None => siblings.len(),
        };
        siblings.insert(index, child);
        self.nodes[child].parent = Some(parent);
        self.mark_subtree(child);
        self.children_changed(parent, Some(index));
        Ok(())
    }

    pub fn remove_child(
        &mut self,
        parent: NodeKey,
        child: NodeKey,
    ) -> Result<Vec<(NodeKey, Node)>, Error> {
        if self.nodes[child].parent != Some(parent) {
            return Err(Error::new(messages::NOT_CHILD));
        }
        self.detach(child);
        let mut freed = Vec::new();
        let mut stack = vec![child];
        while let Some(key) = stack.pop() {
            if let Some(node) = self.nodes.remove(key) {
                self.ids.remove(&node.js_id);
                stack.extend(node.children.iter().copied());
                freed.push((key, node));
            }
        }
        Ok(freed)
    }

    pub fn mark_subtree(&mut self, key: NodeKey) {
        let mut stack = vec![key];
        while let Some(k) = stack.pop() {
            let node = &mut self.nodes[k];
            node.flags.restyle = true;
            stack.extend(node.children.iter().copied());
        }
    }

    pub fn mark_restyle(&mut self, key: NodeKey) {
        self.nodes[key].flags.restyle = true;
    }

    pub fn mark_all(&mut self) {
        for node in self.nodes.values_mut() {
            node.flags = NodeFlags::ALL;
        }
    }

    pub fn mark_text(&mut self, key: NodeKey) {
        self.nodes[key].flags.text = true;
        if let Some(parent) = self.nodes[key].parent {
            self.nodes[parent].flags.text = true;
        }
    }

    fn children_changed(&mut self, parent: NodeKey, index: Option<usize>) {
        self.nodes[parent].flags.children = true;
        let children = &self.nodes[parent].children;
        let mut touched: Vec<NodeKey> = match index {
            Some(i) => {
                let end = (i + 2).min(children.len());
                children[i.saturating_sub(1).min(end)..end].to_vec()
            }
            None => Vec::new(),
        };
        touched.extend(children.first().copied());
        touched.extend(children.last().copied());
        for key in touched {
            self.mark_subtree(key);
        }
    }

    fn detach(&mut self, child: NodeKey) {
        if let Some(old) = self.nodes[child].parent.take() {
            let siblings = &mut self.nodes[old].children;
            let index = siblings.iter().position(|&k| k == child);
            siblings.retain(|&k| k != child);
            self.children_changed(old, index);
        }
    }

    pub fn is_ancestor(&self, ancestor: NodeKey, mut node: NodeKey) -> bool {
        loop {
            if node == ancestor {
                return true;
            }
            match self.nodes[node].parent {
                Some(parent) => node = parent,
                None => return false,
            }
        }
    }

    pub fn text_content(&self, key: NodeKey) -> String {
        let mut out = String::new();
        let mut stack = vec![key];
        while let Some(k) = stack.pop() {
            let node = &self.nodes[k];
            if let NodeKind::Text(text) = &node.kind {
                out.push_str(text);
            }
            stack.extend(node.children.iter().rev().copied());
        }
        out
    }

    pub fn preorder(&self) -> Vec<NodeKey> {
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut stack = vec![self.root];
        while let Some(key) = stack.pop() {
            order.push(key);
            stack.extend(self.nodes[key].children.iter().rev().copied());
        }
        order
    }
}
