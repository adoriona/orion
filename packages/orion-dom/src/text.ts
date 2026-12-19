import { OrionNode } from "./node.ts";
import { TEXT_NODE } from "./node-types.ts";
import { OP_CREATE_TEXT, OP_SET_TEXT } from "./op-codes.ts";
import { queueOp } from "./op-queue.ts";

export class OrionText extends OrionNode {
  readonly nodeType = TEXT_NODE;
  #value: string;

  constructor(id: number, value: string) {
    super(id);
    this.#value = value;
    queueOp([OP_CREATE_TEXT, id, value]);
  }

  get nodeValue(): string {
    return this.#value;
  }

  set nodeValue(value: string) {
    this.#value = String(value);
    queueOp([OP_SET_TEXT, this.id, this.#value]);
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
