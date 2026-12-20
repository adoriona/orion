export const ROW_COUNT = 500;

export interface Row {
  id: number;
  name: string;
  kind: string;
  level: number;
  weight: string;
}

const NAMES = ["Iron sword", "Oak bow", "Herb pouch", "Silver ring", "Old map", "Lantern", "Rope"];
const KINDS = ["Weapon", "Weapon", "Supply", "Trinket", "Quest", "Tool", "Tool"];
const LEVEL_STEP = 7;
const MAX_LEVEL = 60;
const WEIGHT_STEP = 0.35;
const MAX_WEIGHT = 12;

export const ROWS: Row[] = Array.from({ length: ROW_COUNT }, (_, i) => {
  const kind = i % NAMES.length;
  return {
    id: i,
    name: `${NAMES[kind]} #${i + 1}`,
    kind: KINDS[kind],
    level: ((i * LEVEL_STEP) % MAX_LEVEL) + 1,
    weight: ((i * WEIGHT_STEP) % MAX_WEIGHT).toFixed(1),
  };
});
