import { document, type OrionElement, type OrionNode, OrionText } from "@adoriona/orion-dom";
import type { JSX } from "solid-js";
import { createRenderer } from "solid-js/universal";
import { setProperty } from "./set-property.ts";

const asElement = (node: OrionNode) => node as OrionElement;

const renderer = createRenderer<OrionNode>({
  createElement: (tag) => document.createElement(tag),
  createTextNode: (value) => document.createTextNode(value),
  replaceText: (node, value) => {
    (node as OrionText).data = value;
  },
  isTextNode: (node) => node instanceof OrionText,
  setProperty: (node, name, value, previous) => setProperty(asElement(node), name, value, previous),
  insertNode: (parent, node, anchor) => {
    asElement(parent).insertBefore(node, anchor ?? null);
  },
  removeNode: (parent, node) => {
    asElement(parent).removeChild(node);
  },
  getParentNode: (node) => node.parentNode ?? undefined,
  getFirstChild: (node) => asElement(node).firstChild ?? undefined,
  getNextSibling: (node) => node.nextSibling ?? undefined,
});

export const {
  effect,
  memo,
  createComponent,
  createElement,
  createTextNode,
  insertNode,
  insert,
  spread,
  setProp,
  mergeProps,
  use,
} = renderer;

export function render(code: () => JSX.Element, container: OrionElement = document.root) {
  return renderer.render(code as unknown as () => OrionNode, container);
}
