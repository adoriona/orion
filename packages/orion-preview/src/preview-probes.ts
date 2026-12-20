export interface PreviewProbes {
  backend(): string;
  node_count(): number;
  text_by_class(cls: string): string;
  box_by_class(cls: string): ArrayLike<number>;
}
