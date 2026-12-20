import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { hostTypes } from "./host-types.ts";

export const HOST_MODULE_ID = "virtual:orion-host";
const RESOLVED_ID = "\0" + HOST_MODULE_ID;
const MOCK_GLOB = "*.mock.ts";

export interface HostFiles {
  schema?: string;
  mocks: string;
  types: string;
}

export function resolveHostModule(source: string): string | undefined {
  return source === HOST_MODULE_ID ? RESOLVED_ID : undefined;
}

export function readSchema(root: string, files: HostFiles): unknown {
  return files.schema ? JSON.parse(readFileSync(resolve(root, files.schema), "utf8")) : undefined;
}

export function writeHostTypes(root: string, files: HostFiles): void {
  const schema = readSchema(root, files);
  if (!schema) return;
  const path = resolve(root, files.types);
  const text = hostTypes(schema as Parameters<typeof hostTypes>[0]);
  if (existsSync(path) && readFileSync(path, "utf8") === text) return;
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
}

export function loadHostModule(id: string, root: string, files: HostFiles): string | undefined {
  if (id !== RESOLVED_ID) return;
  const schema = readSchema(root, files) ?? null;
  const glob = "/" + relative(root, resolve(root, files.mocks, MOCK_GLOB));
  return [
    `export const schema = ${JSON.stringify(schema)};`,
    `const modules = import.meta.glob(${JSON.stringify(glob)}, { eager: true });`,
    `export const mocks = Object.values(modules).map((m) => m.default);`,
  ].join("\n");
}
