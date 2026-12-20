import { document, type OrionElement } from "@adoriona/orion-dom";
import { type ComponentChild, type ContainerNode, render as renderPreact } from "preact";

export function render(vnode: ComponentChild, container: OrionElement = document.root): void {
  renderPreact(vnode, container as unknown as ContainerNode);
}
