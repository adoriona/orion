export interface Supply {
  name: string;
  /** Its cell in the icon sheet. */
  cell: [column: number, row: number];
}

export const MATERIALS = ["Silver", "Gold", "Copper", "Jade"] as const;

export const SUPPLIES: Supply[] = [
  { name: "Gem", cell: [0, 0] },
  { name: "Leaf", cell: [1, 0] },
  { name: "Coin", cell: [2, 0] },
  { name: "Key", cell: [3, 0] },
  { name: "Potion", cell: [0, 1] },
  { name: "Shield", cell: [1, 1] },
  { name: "Star", cell: [2, 1] },
  { name: "Cog", cell: [3, 1] },
];

const CELL = 32;

export const cellBox = ([column, row]: Supply["cell"]): string =>
  `xywh(${column * CELL}px ${row * CELL}px ${CELL}px ${CELL}px)`;
