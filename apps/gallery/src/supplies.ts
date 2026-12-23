export interface Supply {
  name: string;
  /** Its cell in the icon sheet. */
  cell: [column: number, row: number];
  count: number;
  note: string;
}

export const MATERIALS = ["Silver", "Gold", "Copper", "Jade"] as const;

export const SUPPLIES: Supply[] = [
  { name: "Gem", cell: [0, 0], count: 3, note: "Cut by hand.\nCatches the light." },
  { name: "Leaf", cell: [1, 0], count: 12, note: "Dry and light." },
  { name: "Coin", cell: [2, 0], count: 48, note: "Old mint.\nStill good." },
  { name: "Key", cell: [3, 0], count: 1, note: "Opens one door.\nNobody knows which." },
  { name: "Potion", cell: [0, 1], count: 5, note: "Tastes of mint." },
  { name: "Shield", cell: [1, 1], count: 1, note: "A dent on the left side." },
  { name: "Star", cell: [2, 1], count: 7, note: "Warm to the touch." },
  { name: "Cog", cell: [3, 1], count: 20, note: "Fits most clocks." },
];

const total = SUPPLIES.reduce((sum, { count }) => sum + count, 0);

export const PIECES = `${total} pieces`;

const CELL = 32;

export const cellBox = ([column, row]: Supply["cell"]): string =>
  `xywh(${column * CELL}px ${row * CELL}px ${CELL}px ${CELL}px)`;
