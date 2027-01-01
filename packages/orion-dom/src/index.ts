import { installBridge } from "./install-bridge.ts";

export type { OrionEvent } from "./event-types.ts";
export type { OrionDocument } from "./document.ts";
export { OrionNode } from "./node.ts";
export { OrionText } from "./text.ts";
export { OrionElement } from "./element.ts";
export type { ElementStyle, StyleInput, StyleProps } from "./inline-style.ts";
export type { Motion } from "./transform-values.ts";
export { ROOT_ID, document } from "./document.ts";
export { setEventWrapper, dispatch } from "./dispatch.ts";
export { setStyleSheet } from "./style-sheets.ts";
export { takeOps } from "./op-queue.ts";

installBridge();
