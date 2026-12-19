import type { OrionElement } from "./element.ts";
import { registerNode } from "./node-registry.ts";

export abstract class OrionNode {
  readonly id: number;
  parentNode: OrionElement | null = null;
  nextSibling: OrionNode | null = null;
  previousSibling: OrionNode | null = null;
  abstract readonly nodeType: number;

  constructor(id: number) {
    this.id = id;
    registerNode(this);
  }

  abstract get textContent(): string;
}
