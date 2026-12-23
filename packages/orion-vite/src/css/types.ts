export interface Compound {
  tag?: string;
  id?: string;
  classes?: string[];
  pseudo?: string[];
  combinator?: "descendant" | "child";
}

export type Value =
  | string
  | number
  | { px: number }
  | { pct: number }
  | { em: number }
  | { color: number[] }
  | { ms: number }
  | { bezier: number[] }
  | { translate: [Value, Value] }
  | { url: string }
  | { view_box: [px: number, pct: number][] }
  | { fr: number }
  | { call: [name: string, ...args: Value[]] }
  | { list: Value[] };

export type Declaration = [string, Value];

/** A declaration and where the source has it. */
export interface PlacedDeclaration {
  declaration: Declaration;
  at: number;
}

export interface Rule {
  selector: Compound[];
  declarations: Declaration[];
}

export interface Keyframe {
  /** From 0 to 1. */
  offset: number;
  /** How it goes on to the next one; the animation's own easing when it has none. */
  easing?: Value;
  declarations: Declaration[];
}

export interface Keyframes {
  name: string;
  frames: Keyframe[];
}

export interface StyleTable {
  version: number;
  rules: Rule[];
  keyframes?: Keyframes[];
}

export interface CssError {
  message: string;
  line: number;
  column: number;
}

/** A font of the bundle, as the lint needs it. */
export interface LintFont {
  family: string;
  weight: number;
}

export interface CompileTarget {
  /** The contract version the UI pins; the newest by default. */
  contract?: number;
  /** The bundle's fonts; without them, family names and weights are not checked. */
  fonts?: readonly LintFont[];
}

export interface CompileResult {
  table: StyleTable;
  errors: CssError[];
}

export interface LengthOptions {
  auto?: boolean;
  percent?: boolean;
}

export interface PropertyValue {
  prop: string;
  tokens: string[];
  single(): string;
}

export type Expander = (value: PropertyValue) => Declaration[];

export type Reporter = (message: string, offset: number) => void;
