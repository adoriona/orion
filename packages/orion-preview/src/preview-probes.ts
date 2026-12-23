export interface PreviewProbes {
  backend(): string;
  node_count(): number;
  /** Whether the mouse is over something of the UI, as a host is told. */
  pointer_over(): boolean;
  text_by_class(cls: string): string;
  box_by_class(cls: string): ArrayLike<number>;
}
