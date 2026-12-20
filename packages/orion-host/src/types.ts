export interface HostState {}
export interface HostEvents {}
export interface HostCommands {}

export type StateKey = keyof HostState & string;
export type EventName = keyof HostEvents & string;
export type CommandName = keyof HostCommands & string;

type CommandField<K, F extends string> = K extends keyof HostCommands
  ? HostCommands[K] extends Record<F, infer T>
    ? T
    : never
  : never;

export type CommandArgs<K extends CommandName> = CommandField<K, "args">;
export type CommandResult<K extends CommandName> = CommandField<K, "result">;

export type Reply = [id: number, ok: boolean, value: unknown];

export interface Batch {
  s: Record<string, unknown>;
  e: [name: string, payload: unknown][];
  r: Reply[];
}
