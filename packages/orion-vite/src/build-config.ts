import type { UserConfig } from "vite";

export const APP_FILE = "app.js";
const GLOBAL_NAME = "OrionApp";
const TARGET = "es2020";
const PRODUCTION = "production";

export function buildConfig(entry: string): UserConfig {
  return {
    define: { "process.env.NODE_ENV": JSON.stringify(PRODUCTION) },
    build: {
      target: TARGET,
      copyPublicDir: false,
      lib: { entry, formats: ["iife"], name: GLOBAL_NAME, fileName: () => APP_FILE },
    },
  };
}
