const LOG_PREFIX = "[orion]";

const errorText = (error: unknown): string => (error instanceof Error ? error.message : `${error}`);

const debugOption = (value: string | number | undefined): string =>
  value === undefined ? "None" : `Some(${JSON.stringify(value)})`;

export const batchRejected = (error: unknown): string =>
  `Orion core rejected a DOM batch: ${errorText(error)}`;

export const cssLintFailed = (details: string): string => `Orion CSS lint failed:\n${details}`;

export const imageFailed = (src: string, error: unknown): string =>
  `${LOG_PREFIX} image ${JSON.stringify(src)} failed: ${errorText(error)}`;

export const previewRunning = (backend: string): string =>
  `${LOG_PREFIX} preview running on ${backend}`;

export const TEXT_NODE_CHILDREN = "text nodes cannot have children";
export const INSERT_CYCLE = "insertBefore would create a cycle";
export const REFERENCE_NOT_CHILD = "reference node is not a child of parent";
export const NOT_CHILD = "node is not a child of parent";

export const OP_NOT_ARRAY = "each op must be an array";
export const BATCH_NOT_ARRAY = "a batch must be an array of ops";
export const ATTRIBUTE_ON_TEXT = "attributes only exist on elements";
export const STYLE_ON_TEXT = "inline style only exists on elements";
export const SET_TEXT_ON_ELEMENT = "op s targets text nodes";

export const STYLE_MISSING_RULES = "style table: missing rules";
export const KEYFRAMES_SHAPE = "keyframes: missing frames";
export const KEYFRAME_OFFSET = "keyframe: missing offset";
export const STYLE_MISSING_SELECTOR = "style rule: missing selector";
export const STYLE_EMPTY_SELECTOR = "style rule: empty selector";
export const STYLE_MISSING_DECLARATIONS = "style rule: missing declarations";
export const STYLE_DECLARATION_SHAPE = "declaration must be [name, value]";

export const unknownNode = (id: number): string => `unknown node ${id}`;

export const nodeExists = (id: number): string => `node ${id} already exists`;

export const badOps = (error: unknown): string => `ops: ${errorText(error)}`;

export const unknownOp = (op: string): string => `unknown op ${JSON.stringify(op)}`;

export const opArgumentNotId = (op: string | undefined, index: number): string =>
  `op ${debugOption(op)}: argument ${index} must be a node id`;

export const opArgumentNotString = (op: string | undefined, index: number): string =>
  `op ${debugOption(op)}: argument ${index} must be a string`;

export const styleVersion = (found: number | undefined, expected: number): string =>
  `style table version ${debugOption(found)} is not supported (expected ${expected})`;

export const unsupportedPseudo = (name: string | undefined): string =>
  `unsupported pseudo-class ${debugOption(name)}`;

export const unsupportedProperty = (name: string): string =>
  `unsupported property ${JSON.stringify(name)}`;

export const badValue = (property: string): string => `bad value for ${property}`;
