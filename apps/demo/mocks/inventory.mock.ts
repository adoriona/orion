import { defineMock, type MockHost } from "@adoriona/orion-host/mock";
import { cannotUse, noSlot, used } from "./messages.ts";

type Kind = "potion" | "food" | "tool";

interface Item {
  slot: number;
  name: string;
  kind: Kind;
  count: number;
}

const GAIN_MS = 6000;

const CATALOG: Record<string, { kind: Kind; amount: number }> = {
  "Small potion": { kind: "potion", amount: 30 },
  "Large potion": { kind: "potion", amount: 80 },
  Bread: { kind: "food", amount: 20 },
  Apple: { kind: "food", amount: 10 },
  "Fishing rod": { kind: "tool", amount: 0 },
  Lantern: { kind: "tool", amount: 0 },
};

const START_ITEMS: [string, number][] = [
  ["Small potion", 3],
  ["Bread", 2],
  ["Apple", 5],
  ["Fishing rod", 1],
  ["Lantern", 1],
];

const GAIN_CYCLE: [string, number][] = [
  ["Small potion", 1],
  ["Apple", 2],
  ["Large potion", 1],
  ["Bread", 1],
];

type Restore = ["player.hp", "player.maxHp"] | ["player.energy", "player.maxEnergy"];

const RESTORES: Record<Kind, Restore | null> = {
  potion: ["player.hp", "player.maxHp"],
  food: ["player.energy", "player.maxEnergy"],
  tool: null,
};

const items = (host: MockHost): Item[] => (host.get("inventory.items") ?? []) as Item[];

function find(host: MockHost, slot: number): Item {
  const item = items(host).find((entry) => entry.slot === slot);
  if (!item) throw new Error(noSlot(slot));
  return item;
}

function takeOne(host: MockHost, slot: number): void {
  const next = items(host)
    .map((item) => (item.slot === slot ? { ...item, count: item.count - 1 } : item))
    .filter((item) => item.count > 0);
  host.set("inventory.items", next);
}

function add(host: MockHost, name: string, count: number): void {
  const current = items(host);
  const existing = current.find((item) => item.name === name);
  const nextSlot = Math.max(-1, ...current.map((item) => item.slot)) + 1;
  host.set(
    "inventory.items",
    existing
      ? current.map((item) => (item === existing ? { ...item, count: item.count + count } : item))
      : [...current, { slot: nextSlot, name, kind: CATALOG[name].kind, count }],
  );
}

export default defineMock("inventory", {
  state: {
    gold: 240,
    items: START_ITEMS.map(([name, count], slot) => ({
      slot,
      name,
      kind: CATALOG[name].kind,
      count,
    })),
  },
  commands: {
    use: ({ slot }, host) => {
      const item = find(host, slot);
      const restore = RESTORES[item.kind];
      if (!restore) return cannotUse(item.name);
      const [key, maxKey] = restore;
      const before = host.get(key) ?? 0;
      const after = Math.min(host.get(maxKey) ?? before, before + CATALOG[item.name].amount);
      host.set(key, after);
      takeOne(host, slot);
      return used(item.name, after - before);
    },
    drop: ({ slot }, host) => {
      find(host, slot);
      takeOne(host, slot);
      return true;
    },
  },
  start: (host) => {
    let gains = 0;
    setInterval(() => {
      const [name, count] = GAIN_CYCLE[gains % GAIN_CYCLE.length];
      gains += 1;
      add(host, name, count);
      host.emit("inventory.gained", { name, count });
    }, GAIN_MS);
  },
});
