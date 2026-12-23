import type { OrionElement } from "./element.ts";
import type { OrionNode } from "./node.ts";

export interface OrionEvent {
  readonly type: string;
  readonly target: OrionNode;
  currentTarget: OrionNode | null;
  readonly clientX: number;
  readonly clientY: number;
  defaultPrevented: boolean;
  stopPropagation(): void;
  preventDefault(): void;
}

export type Listener = (this: OrionElement, event: OrionEvent) => void;
export type EventWrapper = (run: () => void, type: string) => void;
export type Dispatch = (id: number, type: string, x: number, y: number, value?: string) => boolean;
export type TakeOps = () => string | null;
