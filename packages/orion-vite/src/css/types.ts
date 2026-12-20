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
  | { list: Value[] };

export type Declaration = [string, Value];

export interface Rule {
  selector: Compound[];
  declarations: Declaration[];
}

export interface StyleTable {
  version: number;
  rules: Rule[];
}

export interface CssError {
  message: string;
  line: number;
  column: number;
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
