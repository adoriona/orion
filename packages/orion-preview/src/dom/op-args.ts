import { opArgumentNotId, opArgumentNotString } from "../messages.ts";
import { textOrNone, unsignedInteger } from "./json-fields.ts";

export type Op = readonly unknown[];

const opName = (op: Op): string | undefined => textOrNone(op[0]);

export function idArg(op: Op, index: number): number {
  const id = unsignedInteger(op[index]);
  if (id === undefined) throw new Error(opArgumentNotId(opName(op), index));
  return id;
}

export function optionalIdArg(op: Op, index: number): number | null {
  return op[index] === null || op[index] === undefined ? null : idArg(op, index);
}

export function stringArg(op: Op, index: number): string {
  const text = textOrNone(op[index]);
  if (text === undefined) throw new Error(opArgumentNotString(opName(op), index));
  return text;
}
