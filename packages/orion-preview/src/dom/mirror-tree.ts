import { ROOT_ID } from "@adoriona/orion-dom";
import {
  ATTRIBUTE_ON_TEXT,
  INSERT_CYCLE,
  NOT_CHILD,
  nodeExists,
  REFERENCE_NOT_CHILD,
  SET_TEXT_ON_ELEMENT,
  STYLE_ON_TEXT,
  TEXT_NODE_CHILDREN,
  unknownNode,
} from "../messages.ts";
import type { CoreDeclaration } from "./inline-style.ts";
import type { TreeTarget } from "./op-handlers.ts";

// Other attributes stay out of the DOM: the core keeps them inert, but the browser would act on
// some (disabled, href, style). A few per tag are kept so pictures and text fields work.
const MIRRORED_ATTRIBUTE = /^(?:class|id|tabindex|(?:data|aria)-[\w.-]+)$/;
const TAG_ATTRIBUTES: Record<string, readonly string[]> = {
  IMG: ["src"],
  INPUT: ["value", "placeholder"],
};
const VALUE = "value";

const mirrored = (element: Element, name: string): boolean =>
  MIRRORED_ATTRIBUTE.test(name) || (TAG_ATTRIBUTES[element.tagName]?.includes(name) ?? false);

export class MirrorTree implements TreeTarget {
  readonly #root: HTMLElement;
  readonly #nodes = new Map<number, Node>();
  readonly #ids = new WeakMap<Node, number>();
  readonly #styles = new WeakMap<Element, Map<string, CoreDeclaration>>();

  constructor(root: HTMLElement) {
    this.#root = root;
    this.#register(ROOT_ID, root);
  }

  get size(): number {
    return this.#nodes.size;
  }

  idOf(target: Node | null): number | undefined {
    for (let node = target; node; node = node.parentNode) {
      const id = this.#ids.get(node);
      if (id !== undefined) return id;
    }
    return undefined;
  }

  createElement(id: number, tag: string): void {
    this.#create(id, document.createElement(tag));
  }

  createText(id: number, text: string): void {
    this.#create(id, document.createTextNode(text));
  }

  insert(parentId: number, childId: number, beforeId: number | null): void {
    const parent = this.#require(parentId);
    const child = this.#require(childId);
    const before = beforeId === null ? null : this.#require(beforeId);
    if (parent instanceof Text) throw new Error(TEXT_NODE_CHILDREN);
    if (child === this.#root || child.contains(parent)) throw new Error(INSERT_CYCLE);
    child.parentNode?.removeChild(child);
    if (before && before.parentNode !== parent) throw new Error(REFERENCE_NOT_CHILD);
    parent.insertBefore(child, before);
  }

  remove(parentId: number, childId: number): void {
    const parent = this.#require(parentId);
    const child = this.#require(childId);
    if (child.parentNode !== parent) throw new Error(NOT_CHILD);
    parent.removeChild(child);
    this.#forget(child);
  }

  setAttribute(id: number, name: string, value: string | null): void {
    const node = this.#require(id);
    if (!(node instanceof Element)) throw new Error(ATTRIBUTE_ON_TEXT);
    if (!mirrored(node, name)) return;
    if (value === null) node.removeAttribute(name);
    else node.setAttribute(name, value);
    if (name === VALUE && node instanceof HTMLInputElement) node.value = value ?? "";
  }

  setStyle(id: number, property: string, declaration: CoreDeclaration | null): void {
    const node = this.#require(id);
    if (!(node instanceof Element)) throw new Error(STYLE_ON_TEXT);
    const styles = this.#styles.get(node) ?? new Map<string, CoreDeclaration>();
    this.#styles.set(node, styles);
    if (declaration) styles.set(property, declaration);
    else styles.delete(property);
  }

  inlineDeclarations(element: Element): CoreDeclaration[] {
    return [...(this.#styles.get(element)?.values() ?? [])];
  }

  setText(id: number, text: string): void {
    const node = this.#require(id);
    if (!(node instanceof Text)) throw new Error(SET_TEXT_ON_ELEMENT);
    node.data = text;
  }

  #create(id: number, node: Node): void {
    if (this.#nodes.has(id)) throw new Error(nodeExists(id));
    this.#register(id, node);
  }

  #register(id: number, node: Node): void {
    this.#nodes.set(id, node);
    this.#ids.set(node, id);
  }

  #require(id: number): Node {
    const node = this.#nodes.get(id);
    if (!node) throw new Error(unknownNode(id));
    return node;
  }

  #forget(node: Node): void {
    const id = this.#ids.get(node);
    if (id !== undefined) this.#nodes.delete(id);
    this.#ids.delete(node);
    for (const child of Array.from(node.childNodes)) this.#forget(child);
  }
}
