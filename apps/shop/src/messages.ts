export const bought = (name: string, coins: number): string =>
  `Bought ${name}, ${coins} coins left`;
export const restocked = (name: string, count: number): string => `${name} restocked (+${count})`;
export const price = (coins: number): string => `${coins} c`;
export const stock = (count: number): string => `x${count}`;
export const NO_ITEMS = "Nothing for sale";
