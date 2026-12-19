import type { OrionNode } from "./node.ts";

const liveNodes = new Map<number, OrionNode>();
let nextId = 1;

export function allocateNodeId(): number {
  return nextId++;
}

export function registerNode(node: OrionNode): void {
  liveNodes.set(node.id, node);
}

export function unregisterNode(node: OrionNode): void {
  liveNodes.delete(node.id);
}

export function findNode(id: number): OrionNode | undefined {
  return liveNodes.get(id);
}
