import { document, type OrionElement, type OrionNode, type OrionText } from "@adoriona/orion-dom";
import { HIDDEN_ATTRIBUTE } from "./prop-names.ts";
import { setProp } from "./set-prop.ts";
import type { Props } from "./types.ts";

export const hostMutations = {
  createInstance(type: string, props: Props): OrionElement {
    const el = document.createElement(type);
    for (const key in props) setProp(el, key, props[key], undefined);
    return el;
  },
  createTextInstance(text: string): OrionText {
    return document.createTextNode(text);
  },
  appendInitialChild(parent: OrionElement, child: OrionNode) {
    parent.appendChild(child);
  },
  appendChild(parent: OrionElement, child: OrionNode) {
    parent.appendChild(child);
  },
  appendChildToContainer(container: OrionElement, child: OrionNode) {
    container.appendChild(child);
  },
  insertBefore(parent: OrionElement, child: OrionNode, before: OrionNode) {
    parent.insertBefore(child, before);
  },
  insertInContainerBefore(container: OrionElement, child: OrionNode, before: OrionNode) {
    container.insertBefore(child, before);
  },
  removeChild(parent: OrionElement, child: OrionNode) {
    parent.removeChild(child);
  },
  removeChildFromContainer(container: OrionElement, child: OrionNode) {
    container.removeChild(child);
  },
  clearContainer(container: OrionElement) {
    while (container.firstChild) container.removeChild(container.firstChild);
  },
  commitUpdate(el: OrionElement, _type: string, oldProps: Props, newProps: Props) {
    for (const key in oldProps) {
      if (!(key in newProps)) setProp(el, key, undefined, oldProps[key]);
    }
    for (const key in newProps) {
      if (oldProps[key] !== newProps[key]) setProp(el, key, newProps[key], oldProps[key]);
    }
  },
  commitTextUpdate(text: OrionText, _old: string, value: string) {
    text.nodeValue = value;
  },
  hideInstance(el: OrionElement) {
    el.setAttribute(HIDDEN_ATTRIBUTE, "");
  },
  unhideInstance(el: OrionElement) {
    el.removeAttribute(HIDDEN_ATTRIBUTE);
  },
  hideTextInstance(text: OrionText) {
    text.nodeValue = "";
  },
  unhideTextInstance(text: OrionText, value: string) {
    text.nodeValue = value;
  },
};
