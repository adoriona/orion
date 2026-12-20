import type { RendererOptions } from "@vue/runtime-core";
import { document, type OrionElement, type OrionNode, type OrionText } from "@adoriona/orion-dom";

type NodeOps = Omit<RendererOptions<OrionNode, OrionElement>, "patchProp">;

export const nodeOps: NodeOps = {
  insert: (child, parent, anchor) => {
    parent.insertBefore(child, anchor ?? null);
  },
  remove: (child) => child.remove(),
  createElement: (tag) => document.createElement(tag),
  createText: (text) => document.createTextNode(text),
  createComment: () => document.createTextNode(""),
  setText: (node, text) => {
    (node as OrionText).nodeValue = text;
  },
  setElementText: (el, text) => {
    el.textContent = text;
  },
  parentNode: (node) => node.parentNode,
  nextSibling: (node) => node.nextSibling,
};
