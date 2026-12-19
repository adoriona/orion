import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { UserConfig } from "vite";

const PACKAGE_JSON = "package.json";
const REACT_ADAPTER = "@adoriona/orion-react";
const REACT = "react";
const REACT_RUNTIME = [
  REACT,
  `${REACT_ADAPTER} > react-reconciler`,
  `${REACT_ADAPTER} > react-reconciler/constants.js`,
];

function dependencies(root: string): Set<string> {
  try {
    const pkg = JSON.parse(readFileSync(resolve(root, PACKAGE_JSON), "utf8"));
    return new Set(Object.keys({ ...pkg.dependencies, ...pkg.devDependencies }));
  } catch {
    return new Set();
  }
}

// Pre-bundle the adapter's runtime up front: if Vite discovers it mid-load it re-optimizes and the
// page can end up with two copies of the framework.
export function adapterDeps(root: string): UserConfig {
  if (!dependencies(root).has(REACT_ADAPTER)) return {};
  return {
    resolve: { dedupe: [REACT] },
    optimizeDeps: { include: REACT_RUNTIME },
  };
}
