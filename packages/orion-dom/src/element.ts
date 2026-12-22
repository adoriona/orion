import type { Listener } from "./event-types.ts";
import { type ElementStyle, elementStyle } from "./inline-style.ts";
import { NODE_NOT_A_CHILD, REFERENCE_NOT_A_CHILD } from "./messages.ts";
import { allocateNodeId, findNode, unregisterNode } from "./node-registry.ts";
import { OrionNode } from "./node.ts";
import { ELEMENT_NODE } from "./node-types.ts";
import {
  OP_CREATE_ELEMENT,
  OP_FOCUS,
  OP_INSERT,
  OP_REMOVE,
  OP_REMOVE_ATTRIBUTE,
  OP_SET_ATTRIBUTE,
  OP_SET_STYLE,
} from "./op-codes.ts";
import { queueOp } from "./op-queue.ts";
import { OrionText } from "./text.ts";

const VALUE_ATTRIBUTE = "value";

export class OrionElement extends OrionNode {
  readonly nodeType = ELEMENT_NODE;
  readonly tagName: string;
  firstChild: OrionNode | null = null;
  lastChild: OrionNode | null = null;
  readonly #attributes = new Map<string, string>();
  #style: ElementStyle | null = null;
  readonly #listeners = new Map<string, Set<Listener>>();

  constructor(id: number, tag: string, created = true) {
    super(id);
    this.tagName = tag;
    if (created) queueOp([OP_CREATE_ELEMENT, id, tag]);
  }

  insertBefore<T extends OrionNode>(node: T, ref: OrionNode | null): T {
    if (ref && ref.parentNode !== this) throw new Error(REFERENCE_NOT_A_CHILD);
    if (node.parentNode) node.parentNode.#unlink(node);
    node.parentNode = this;
    node.nextSibling = ref;
    node.previousSibling = ref ? ref.previousSibling : this.lastChild;
    if (node.previousSibling) node.previousSibling.nextSibling = node;
    else this.firstChild = node;
    if (ref) ref.previousSibling = node;
    else this.lastChild = node;
    if (node.inCore) this.insertInCore(node);
    return node;
  }

  /** @internal */
  insertInCore(node: OrionNode): void {
    let ref = node.nextSibling;
    while (ref && !ref.inCore) ref = ref.nextSibling;
    queueOp([OP_INSERT, this.id, node.id, ref ? ref.id : null]);
  }

  appendChild<T extends OrionNode>(node: T): T {
    return this.insertBefore(node, null);
  }

  removeChild<T extends OrionNode>(node: T): T {
    if (node.parentNode !== this) throw new Error(NODE_NOT_A_CHILD);
    this.#unlink(node);
    node.parentNode = null;
    if (node.inCore) queueOp([OP_REMOVE, this.id, node.id]);
    OrionElement.#forgetTree(node);
    return node;
  }

  #unlink(node: OrionNode): void {
    if (node.previousSibling) node.previousSibling.nextSibling = node.nextSibling;
    else this.firstChild = node.nextSibling;
    if (node.nextSibling) node.nextSibling.previousSibling = node.previousSibling;
    else this.lastChild = node.previousSibling;
    node.nextSibling = node.previousSibling = null;
  }

  static #forgetTree(node: OrionNode): void {
    unregisterNode(node);
    if (!(node instanceof OrionElement)) return;
    for (let child = node.firstChild; child; child = child.nextSibling) {
      OrionElement.#forgetTree(child);
    }
  }

  setAttribute(name: string, value: string): void {
    const text = String(value);
    if (this.#attributes.get(name) === text) return;
    this.#attributes.set(name, text);
    queueOp([OP_SET_ATTRIBUTE, this.id, name, text]);
  }

  /** `<input>` text; setting it writes the `value` attribute like any other. */
  get value(): string {
    return this.getAttribute(VALUE_ATTRIBUTE) ?? "";
  }

  set value(text: string) {
    this.setAttribute(VALUE_ATTRIBUTE, text);
  }

  /** @internal The core already holds this value (the player typed it): no op goes back. */
  syncValue(text: string): void {
    this.#attributes.set(VALUE_ATTRIBUTE, text);
  }

  getAttribute(name: string): string | null {
    return this.#attributes.get(name) ?? null;
  }

  removeAttribute(name: string): void {
    if (!this.#attributes.delete(name)) return;
    queueOp([OP_REMOVE_ATTRIBUTE, this.id, name]);
  }

  /** Position, size, opacity and transform, for values that change from code. */
  get style(): ElementStyle {
    return (this.#style ??= elementStyle((name, value) => {
      if (findNode(this.id) === this) queueOp([OP_SET_STYLE, this.id, name, value]);
    }));
  }

  focus(): void {
    queueOp([OP_FOCUS, this.id]);
  }

  blur(): void {
    queueOp([OP_FOCUS, null]);
  }

  addEventListener(type: string, fn: Listener): void {
    let set = this.#listeners.get(type);
    if (!set) this.#listeners.set(type, (set = new Set()));
    set.add(fn);
  }

  removeEventListener(type: string, fn: Listener): void {
    this.#listeners.get(type)?.delete(fn);
  }

  /** @internal */
  listenersFor(type: string): Listener[] {
    return [...(this.#listeners.get(type) ?? [])];
  }

  get textContent(): string {
    let out = "";
    for (let n = this.firstChild; n; n = n.nextSibling) out += n.textContent;
    return out;
  }

  set textContent(value: string) {
    while (this.firstChild) this.removeChild(this.firstChild);
    if (value !== "") this.appendChild(new OrionText(allocateNodeId(), String(value)));
  }
}
