export interface OrionOptions {
  /** The UI entry module, relative to the Vite root. */
  entry?: string;
  /** Font files bundled with the UI, relative to the Vite root. The first one is the default. */
  fonts?: string[];
}

export const DEFAULT_ENTRY = "src/main.tsx";
