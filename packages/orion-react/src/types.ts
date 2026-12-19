import type { ReactNode } from "react";
import type { OrionEvent } from "@adoriona/orion-dom";

export type Props = Record<string, unknown>;
export type Handler = (event: OrionEvent) => void;

export interface Root {
  render(children: ReactNode): void;
  unmount(): void;
}
