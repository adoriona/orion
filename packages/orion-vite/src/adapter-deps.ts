import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { mergeConfig, type UserConfig } from "vite";

const PACKAGE_JSON = "package.json";
const REACT_ADAPTER = "@adoriona/orion-react";
const VUE_ADAPTER = "@adoriona/orion-vue";
const PREACT_ADAPTER = "@adoriona/orion-preact";
const REACT = "react";
const PREACT = "preact";
const VUE = /^vue$/;

// Pre-bundle each adapter's runtime up front: if Vite discovers it mid-load it re-optimizes and
// the page can end up with two copies of the framework. Vue's compiled templates import "vue",
// which would pull in the browser renderer; the alias points them at the Orion one.
const ADAPTERS: Record<string, UserConfig> = {
  [REACT_ADAPTER]: {
    resolve: { dedupe: [REACT] },
    optimizeDeps: {
      include: [
        REACT,
        `${REACT_ADAPTER} > react-reconciler`,
        `${REACT_ADAPTER} > react-reconciler/constants.js`,
      ],
    },
  },
  [VUE_ADAPTER]: {
    resolve: { alias: [{ find: VUE, replacement: VUE_ADAPTER }] },
    optimizeDeps: { include: [`${VUE_ADAPTER} > @vue/runtime-core`] },
  },
  [PREACT_ADAPTER]: {
    resolve: { dedupe: [PREACT] },
    optimizeDeps: { include: [PREACT, `${PREACT}/hooks`, `${PREACT}/jsx-runtime`] },
  },
};

function dependencies(root: string): Set<string> {
  try {
    const pkg = JSON.parse(readFileSync(resolve(root, PACKAGE_JSON), "utf8"));
    return new Set(Object.keys({ ...pkg.dependencies, ...pkg.devDependencies }));
  } catch {
    return new Set();
  }
}

export function adapterDeps(root: string): UserConfig {
  const deps = dependencies(root);
  return Object.entries(ADAPTERS)
    .filter(([adapter]) => deps.has(adapter))
    .reduce<UserConfig>((config, [, adapter]) => mergeConfig(config, adapter), {});
}
