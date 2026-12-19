const GRAY = [128 / 255, 128 / 255, 128 / 255, 1];

export const NAMED_COLORS = new Map<string, number[]>([
  ["transparent", [0, 0, 0, 0]],
  ["black", [0, 0, 0, 1]],
  ["white", [1, 1, 1, 1]],
  ["red", [1, 0, 0, 1]],
  ["green", [0, 128 / 255, 0, 1]],
  ["blue", [0, 0, 1, 1]],
  ["yellow", [1, 1, 0, 1]],
  ["orange", [1, 165 / 255, 0, 1]],
  ["purple", [128 / 255, 0, 128 / 255, 1]],
  ["gray", GRAY],
  ["grey", GRAY],
]);
