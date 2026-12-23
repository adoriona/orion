import type { FrameTarget } from "../frame-loop.ts";
import type { PreviewProbes } from "../preview-probes.ts";
import { keyframesText } from "./keyframes.ts";
import { MirrorTree } from "./mirror-tree.ts";
import { applyOps, type OpTarget } from "./op-handlers.ts";
import type { PointerTarget } from "./pointer-input.ts";
import { RecolouredPictures } from "./recoloured-pictures.ts";
import { restyle } from "./restyle.ts";
import { escapeIdent, ROOT_ATTRIBUTE } from "./selector-text.ts";
import type { SheetRule, StyleSheet } from "./style-table.ts";

const BACKEND = "dom";
const HOVERED = ":hover";
const CLASS_PREFIX = ".";
const TEXT_SEPARATOR = "\n";

export class DomPreview implements FrameTarget, PointerTarget, PreviewProbes {
  readonly #root: HTMLElement;
  readonly #fontFamilies: readonly string[];
  readonly #tree: MirrorTree;
  readonly #sheets = new Map<string, StyleSheet>();
  readonly #keyframes = document.createElement("style");
  readonly #written = new WeakMap<Element, string>();
  readonly #target: OpTarget;
  readonly #recoloured = new RecolouredPictures(() => {
    this.#dirty = true;
  });
  #dirty = true;

  constructor(root: HTMLElement, fontFamilies: readonly string[]) {
    root.setAttribute(ROOT_ATTRIBUTE, "");
    document.head.append(this.#keyframes);
    this.#root = root;
    this.#fontFamilies = fontFamilies;
    this.#tree = new MirrorTree(root);
    this.#target = {
      tree: this.#tree,
      setStyleSheet: (key, sheet) => this.#setSheet(key, sheet),
    };
  }

  apply(ops: string): void {
    this.#dirty = true;
    applyOps(this.#target, ops);
  }

  frame(): boolean {
    if (!this.#dirty) return false;
    this.#dirty = false;
    restyle({
      root: this.#root,
      rules: this.#rules(),
      fontFamilies: this.#fontFamilies,
      inline: (element) => this.#tree.inlineDeclarations(element),
      written: this.#written,
      recoloured: (url, rgba) => this.#recoloured.get(url, rgba),
    });
    return true;
  }

  idOf(target: Node | null): number | undefined {
    return this.#tree.idOf(target);
  }

  pointerStateChanged(): void {
    if (this.#rules().some((rule) => rule.pointerState)) this.#dirty = true;
  }

  backend(): string {
    return BACKEND;
  }

  node_count(): number {
    return this.#tree.size;
  }

  pointer_over(): boolean {
    return this.#root.querySelector(HOVERED) !== null;
  }

  text_by_class(cls: string): string {
    return this.#byClass(cls)
      .map((element) => element.textContent ?? "")
      .join(TEXT_SEPARATOR);
  }

  box_by_class(cls: string): number[] {
    const [element] = this.#byClass(cls);
    if (!element) return [];
    const box = element.getBoundingClientRect();
    const origin = this.#root.getBoundingClientRect();
    return [box.left - origin.left, box.top - origin.top, box.width, box.height];
  }

  #setSheet(key: string, sheet: StyleSheet): void {
    this.#sheets.set(key, sheet);
    const keyframes = [...this.#sheets.values()].flatMap((one) => one.keyframes);
    this.#keyframes.textContent = keyframesText(keyframes);
  }

  #rules(): SheetRule[] {
    return [...this.#sheets.values()].flatMap((sheet) => sheet.rules);
  }

  #byClass(cls: string): Element[] {
    if (cls === "") return [];
    return Array.from(this.#root.querySelectorAll(CLASS_PREFIX + escapeIdent(cls)));
  }
}
