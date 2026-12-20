import { OrionNode } from "./node.ts";
import { TEXT_NODE } from "./node-types.ts";
import { OP_CREATE_TEXT, OP_SET_TEXT } from "./op-codes.ts";
import { queueOp } from "./op-queue.ts";

// A text node created empty (a framework anchor or placeholder) stays out of the core until it
// gets text, so it never becomes a layout item.
export class OrionText extends OrionNode {
  readonly nodeType = TEXT_NODE;
  #value: string;
  #created = false;

  constructor(id: number, value: string) {
    super(id);
    this.#value = value;
    if (value !== "") this.#create();
  }

  #create(): void {
    this.#created = true;
    queueOp([OP_CREATE_TEXT, this.id, this.#value]);
  }

  override get inCore(): boolean {
    return this.#created;
  }

  get nodeValue(): string {
    return this.#value;
  }

  set nodeValue(value: string) {
    this.#value = String(value);
    if (this.#created) {
      queueOp([OP_SET_TEXT, this.id, this.#value]);
    } else if (this.#value !== "") {
      this.#create();
      this.parentNode?.insertInCore(this);
    }
  }

  get data(): string {
    return this.#value;
  }

  set data(value: string) {
    this.nodeValue = value;
  }

  get textContent(): string {
    return this.#value;
  }

  set textContent(value: string) {
    this.nodeValue = value;
  }
}
