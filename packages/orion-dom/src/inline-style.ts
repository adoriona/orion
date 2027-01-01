import { badStyleValue, unsupportedStyle } from "./messages.ts";
import { STYLE_PARSERS, type StyleValue } from "./style-values.ts";
import { type Motion, motionText, motionValue } from "./transform-values.ts";
import { warnOnce } from "./warn-once.ts";

type StyleName = keyof typeof STYLE_PARSERS;
export type StyleInput = string | number | boolean | null | undefined;
export type StyleProps = string | Readonly<Record<string, StyleInput>> | null | undefined | false;
type Send = (name: StyleName, value: StyleValue | null) => void;
type CamelCase<Name extends string> = Name extends `${infer Head}-${infer Tail}`
  ? `${Head}${Capitalize<Tail>}`
  : Name;

/** The same properties as fields: `style.maxWidth = "50%"`. */
type StyleFields = { [Name in StyleName as Name | CamelCase<Name>]: StyleInput };
export type ElementStyle = InlineStyle & StyleFields;

const NAMES = Object.keys(STYLE_PARSERS) as StyleName[];
const camelCase = (name: string): string =>
  name.replace(/-(.)/g, (_, letter: string) => letter.toUpperCase());
const NAME_OF = new Map(
  NAMES.flatMap((name) => [[name, name] as const, [camelCase(name), name] as const]),
);

const isUnset = (value: unknown): value is null | undefined | boolean | "" =>
  value === null || value === undefined || value === "" || typeof value === "boolean";

function parseStyleText(text: string): Record<string, string> {
  const pairs = text.split(";").filter((part) => part.trim() !== "");
  return Object.fromEntries(
    pairs.map((pair) => {
      const [name = "", ...value] = pair.split(":");
      return [name.trim(), value.join(":").trim()];
    }),
  );
}

const propsOf = (style: StyleProps): Readonly<Record<string, StyleInput>> =>
  typeof style === "string" ? parseStyleText(style) : style || {};

/** What one element says of itself, on top of its style sheets: STYLE_PARSERS has the list. */
class InlineStyle {
  readonly #values = new Map<StyleName, string | readonly Motion[]>();
  readonly #send: Send;

  constructor(send: Send) {
    this.#send = send;
  }

  setProperty(property: string, value: StyleInput): void {
    const name = NAME_OF.get(property);
    if (!name) return warnOnce(property, unsupportedStyle(property));
    if (isUnset(value)) return this.#clear(name);
    const text = String(value);
    if (this.#values.get(name) === text) return;
    const parsed = STYLE_PARSERS[name](typeof value === "number" ? value : text.trim());
    if (parsed === undefined) return warnOnce(name, badStyleValue(name, text));
    this.#values.set(name, text);
    this.#send(name, parsed);
  }

  /** `transform` in numbers, for code that moves things on every frame: no text is written or read. */
  setTransform(...steps: Motion[]): void {
    const value = motionValue(steps);
    if (!value) return warnOnce("transform", badStyleValue("transform", motionText(steps)));
    this.#values.set("transform", steps);
    this.#send("transform", value);
  }

  removeProperty(property: string): void {
    this.setProperty(property, null);
  }

  getPropertyValue(property: string): string {
    const value = this.#values.get(NAME_OF.get(property) as StyleName) ?? "";
    return typeof value === "string" ? value : motionText(value);
  }

  get cssText(): string {
    const names = [...this.#values.keys()];
    return names.map((name) => `${name}: ${this.getPropertyValue(name)};`).join(" ");
  }

  set cssText(text: string) {
    this.update(text, this.cssText);
  }

  /** What an adapter calls with the new and the old `style` prop: only the differences count. */
  update(next: StyleProps, previous: StyleProps): void {
    const [after, before] = [propsOf(next), propsOf(previous)];
    for (const name in before) if (!(name in after)) this.removeProperty(name);
    for (const name in after) {
      if (after[name] !== before[name]) this.setProperty(name, after[name]);
    }
  }

  #clear(name: StyleName): void {
    if (this.#values.delete(name)) this.#send(name, null);
  }
}

export const elementStyle = (send: Send): ElementStyle => new InlineStyle(send) as ElementStyle;

for (const [field, name] of NAME_OF) {
  Object.defineProperty(InlineStyle.prototype, field, {
    get(this: InlineStyle) {
      return this.getPropertyValue(name);
    },
    set(this: InlineStyle, value: StyleInput) {
      this.setProperty(name, value);
    },
  });
}

// Writes to any other name end here, so they warn instead of doing nothing.
Object.setPrototypeOf(
  InlineStyle.prototype,
  new Proxy(Object.prototype, {
    set(_target, name) {
      warnOnce(String(name), unsupportedStyle(String(name)));
      return true;
    },
  }),
);
