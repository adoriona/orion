export const noSlot = (slot: number): string => `no item in slot ${slot}`;
export const cannotUse = (name: string): string => `${name} can't be used here`;
export const used = (name: string, restored: number): string => `Used ${name} (+${restored})`;
export const noToggle = (key: string, toggles: string[]): string =>
  `${key} is not a toggle; use one of ${toggles.join(", ")}`;
export const noLanguage = (value: string): string => `${value} is not an available language`;
