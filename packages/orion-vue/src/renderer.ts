import {
  type App,
  type Component,
  type ComponentPublicInstance,
  createRenderer,
} from "@vue/runtime-core";
import { document, type OrionElement, type OrionNode } from "@adoriona/orion-dom";
import { nodeOps } from "./node-ops.ts";
import { patchProp } from "./patch-prop.ts";

export type OrionApp = Omit<App<OrionElement>, "mount"> & {
  mount(container?: OrionElement): ComponentPublicInstance;
};

const renderer = createRenderer<OrionNode, OrionElement>({ ...nodeOps, patchProp });

export const render = renderer.render;

export function createApp(root: Component, props?: Record<string, unknown> | null): OrionApp {
  const app = renderer.createApp(root, props);
  const mount = app.mount;
  return Object.assign(app, {
    mount: (container: OrionElement = document.root) => mount(container),
  });
}
