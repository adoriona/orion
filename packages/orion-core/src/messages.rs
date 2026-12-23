use std::fmt::Display;

pub const TEXT_NODE_CHILDREN: &str = "text nodes cannot have children";
pub const INSERT_CYCLE: &str = "insertBefore would create a cycle";
pub const REFERENCE_NOT_CHILD: &str = "reference node is not a child of parent";
pub const NOT_CHILD: &str = "node is not a child of parent";

pub const OP_NOT_ARRAY: &str = "each op must be an array";
pub const ATTRIBUTE_ON_TEXT: &str = "attributes only exist on elements";
pub const STYLE_ON_TEXT: &str = "inline style only exists on elements";
pub const SET_TEXT_ON_ELEMENT: &str = "op s targets text nodes";

pub const STYLE_MISSING_RULES: &str = "style table: missing rules";
pub const STYLE_MISSING_SELECTOR: &str = "style rule: missing selector";
pub const STYLE_EMPTY_SELECTOR: &str = "style rule: empty selector";
pub const STYLE_MISSING_DECLARATIONS: &str = "style rule: missing declarations";
pub const STYLE_DECLARATION_SHAPE: &str = "declaration must be [name, value]";
pub const KEYFRAMES_SHAPE: &str = "keyframes: missing frames";
pub const KEYFRAME_OFFSET: &str = "keyframe: missing offset";

pub fn unknown_node(id: u32) -> String {
    format!("unknown node {id}")
}

pub fn node_exists(id: u32) -> String {
    format!("node {id} already exists")
}

pub const NO_SFNT: &str = "no OpenType data";

pub fn bad_font(error: impl Display) -> String {
    format!("font: {error}")
}

pub fn bad_ops(error: impl Display) -> String {
    format!("ops: {error}")
}

pub fn unknown_op(op: &str) -> String {
    format!("unknown op {op:?}")
}

pub fn op_argument_not_id(op: Option<&str>, index: usize) -> String {
    format!("op {op:?}: argument {index} must be a node id")
}

pub fn op_argument_not_string(op: Option<&str>, index: usize) -> String {
    format!("op {op:?}: argument {index} must be a string")
}

pub fn bad_style_table(error: impl Display) -> String {
    format!("style table: {error}")
}

pub fn style_version(found: Option<u64>, expected: u64) -> String {
    format!("style table version {found:?} is not supported (expected {expected})")
}

pub fn unsupported_pseudo(name: Option<&str>) -> String {
    format!("unsupported pseudo-class {name:?}")
}

pub fn unsupported_property(name: &str) -> String {
    format!("unsupported property {name:?}")
}

pub fn bad_value(property: &str) -> String {
    format!("bad value for {property}")
}

pub fn image_size(src: &str, found: usize, expected: usize) -> String {
    format!("image {src:?} has {found} bytes of pixels; width x height x 4 is {expected}")
}
