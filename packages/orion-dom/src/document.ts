import { OrionElement } from "./element.ts";
import { allocateNodeId } from "./node-registry.ts";
import { setOwnerDocument } from "./node.ts";
import { OrionText } from "./text.ts";

export const ROOT_ID = 0;
const ROOT_TAG = "root";

export const document = {
  root: new OrionElement(ROOT_ID, ROOT_TAG, false),
  createElement(tag: string): OrionElement {
    return new OrionElement(allocateNodeId(), tag);
  },
  createElementNS(_namespace: string | null, tag: string): OrionElement {
    return new OrionElement(allocateNodeId(), tag);
  },
  createTextNode(text: string): OrionText {
    return new OrionText(allocateNodeId(), String(text));
  },
};

export type OrionDocument = typeof document;

setOwnerDocument(document);
