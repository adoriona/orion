export type Length = typeof AUTO | { px: number } | { pct: number } | { em: number };

export const AUTO = "auto";
const REM_PX = 16;
const LENGTH = /^([-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?)(px|%|em|rem)$/;
const UNITS: Record<string, (amount: number) => Length> = {
  px: (amount) => ({ px: amount }),
  rem: (amount) => ({ px: amount * REM_PX }),
  em: (amount) => ({ em: amount }),
  "%": (amount) => ({ pct: amount }),
};

/** Numbers are pixels, as in React. */
export function length(value: string | number): Length | undefined {
  const amount = Number(value);
  if (typeof value === "number" || amount === 0)
    return Number.isFinite(amount) ? { px: amount } : undefined;
  const match = LENGTH.exec(value);
  return UNITS[match?.[2] ?? ""]?.(Number(match?.[1]));
}

export const lengthOrAuto = (value: string | number): Length | undefined =>
  value === AUTO ? AUTO : length(value);
