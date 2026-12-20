import type { Mock, MockBody, ModuleName } from "./mock-types.ts";

export type {
  AnyMock,
  Mock,
  MockBody,
  MockHost,
  ModuleCommands,
  ModuleName,
  ModuleState,
} from "./mock-types.ts";
export { connectMocks } from "./mock-host.ts";
export { schemaChecks, SCHEMA_VERSION } from "./schema-check.ts";

export function defineMock<M extends ModuleName>(module: M, body: NoInfer<MockBody<M>>): Mock<M> {
  return { module, ...body };
}
