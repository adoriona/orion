import { BATCH_NOT_ARRAY, badOps, OP_NOT_ARRAY, unknownOp } from "../messages.ts";
import type { CoreDeclaration } from "./inline-style.ts";
import { idArg, type Op, optionalIdArg, stringArg } from "./op-args.ts";
import { parseInlineValue, parseStyleTable, type StyleSheet } from "./style-table.ts";

export interface TreeTarget {
  createElement(id: number, tag: string): void;
  createText(id: number, text: string): void;
  insert(parent: number, child: number, before: number | null): void;
  remove(parent: number, child: number): void;
  setAttribute(id: number, name: string, value: string | null): void;
  setText(id: number, text: string): void;
  setStyle(id: number, property: string, value: CoreDeclaration | null): void;
}

export interface OpTarget {
  tree: TreeTarget;
  setStyleSheet(key: string, sheet: StyleSheet): void;
}

type Handler = (target: OpTarget, op: Op) => void;

const OP_CREATE_ELEMENT = "c";
const OP_CREATE_TEXT = "t";
const OP_INSERT = "i";
const OP_REMOVE = "r";
const OP_SET_ATTRIBUTE = "a";
const OP_REMOVE_ATTRIBUTE = "x";
const OP_SET_TEXT = "s";
const OP_SET_STYLE = "y";
const OP_STYLE_SHEET = "S";

const HANDLERS = new Map<string, Handler>([
  [
    OP_CREATE_ELEMENT,
    ({ tree }, op) => {
      const tag = stringArg(op, 2);
      tree.createElement(idArg(op, 1), tag);
    },
  ],
  [OP_CREATE_TEXT, ({ tree }, op) => tree.createText(idArg(op, 1), stringArg(op, 2))],
  [OP_INSERT, ({ tree }, op) => tree.insert(idArg(op, 1), idArg(op, 2), optionalIdArg(op, 3))],
  [OP_REMOVE, ({ tree }, op) => tree.remove(idArg(op, 1), idArg(op, 2))],
  [
    OP_SET_ATTRIBUTE,
    ({ tree }, op) => {
      const value = stringArg(op, 3);
      tree.setAttribute(idArg(op, 1), stringArg(op, 2), value);
    },
  ],
  [OP_REMOVE_ATTRIBUTE, ({ tree }, op) => tree.setAttribute(idArg(op, 1), stringArg(op, 2), null)],
  [OP_SET_TEXT, ({ tree }, op) => tree.setText(idArg(op, 1), stringArg(op, 2))],
  [
    OP_SET_STYLE,
    ({ tree }, op) => {
      const property = stringArg(op, 2);
      tree.setStyle(idArg(op, 1), property, parseInlineValue(property, op[3] ?? null));
    },
  ],
  [
    OP_STYLE_SHEET,
    (target, op) => {
      const sheet = parseStyleTable(op[2] ?? null);
      target.setStyleSheet(stringArg(op, 1), sheet);
    },
  ],
]);

function parseBatch(json: string): unknown[] {
  let batch: unknown;
  try {
    batch = JSON.parse(json);
  } catch (error) {
    throw new Error(badOps(error), { cause: error });
  }
  if (!Array.isArray(batch)) throw new Error(badOps(BATCH_NOT_ARRAY));
  return batch;
}

export function applyOps(target: OpTarget, json: string): void {
  for (const op of parseBatch(json)) {
    if (!Array.isArray(op)) throw new Error(OP_NOT_ARRAY);
    const name = stringArg(op, 0);
    const handler = HANDLERS.get(name);
    if (!handler) throw new Error(unknownOp(name));
    handler(target, op);
  }
}
