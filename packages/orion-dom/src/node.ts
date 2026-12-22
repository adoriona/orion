import type { OrionDocument } from "./document.ts";
import type { OrionElement } from "./element.ts";
import { registerNode } from "./node-registry.ts";

let owner: OrionDocument | null = null;

export function setOwnerDocument(document: OrionDocument): void {
  owner = document;
}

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

  /** Vue's `ref()` wraps plain objects in a proxy; the tag says a node is not one. */
  get [Symbol.toStringTag](): string {
    return "OrionNode";
  }

  get ownerDocument(): OrionDocument | null {
    return owner;
  }

  /** @internal */
  get inCore(): boolean {
    return true;
  }

  remove(): void {
    this.parentNode?.removeChild(this);
  }

  abstract get textContent(): string;
}
