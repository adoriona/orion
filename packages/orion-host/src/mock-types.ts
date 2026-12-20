import type {
  CommandArgs,
  CommandName,
  CommandResult,
  EventName,
  HostEvents,
  HostState,
  StateKey,
} from "./types.ts";

type ModuleOf<K> = K extends `${infer M}.${string}` ? M : never;

export type ModuleName = ModuleOf<StateKey | EventName | CommandName>;

type Local<M extends string, K> = K extends `${M}.${infer R}` ? R : never;

export type ModuleState<M extends string> = {
  [K in StateKey as Local<M, K>]: HostState[K];
};

export interface MockHost {
  get<K extends StateKey>(key: K): HostState[K] | undefined;
  set<K extends StateKey>(key: K, value: HostState[K]): void;
  emit<K extends EventName>(name: K, payload: HostEvents[K]): void;
}

type Handler<K extends CommandName> = (
  args: CommandArgs<K>,
  host: MockHost,
) => CommandResult<K> | Promise<CommandResult<K>>;

export type ModuleCommands<M extends string> = {
  [K in CommandName as Local<M, K>]?: Handler<K>;
};

export interface MockBody<M extends string> {
  state: ModuleState<M>;
  commands?: ModuleCommands<M>;
  start?: (host: MockHost) => void;
}

export interface Mock<M extends string = string> extends MockBody<M> {
  module: M;
}

export interface AnyMock {
  module: string;
  state: object;
  commands?: object;
  start?: (host: MockHost) => void;
}
