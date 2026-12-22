const TABLE_COUNT = 4;
const FIRST_TABLE = 12;
const TABLE_ENTRY = 16;
const NAME_TABLE = "name";
const OS2_TABLE = "OS/2";
const WEIGHT_CLASS = 4;
const NAME_RECORDS = 6;
const NAME_RECORD = 12;
const FAMILY_NAMES = [16, 1];
const WINDOWS = 3;
const ENGLISH = 0x409;

export interface FontNames {
  family: string;
  weight: number;
}

interface NameRecord {
  name: number;
  english: boolean;
  at: number;
  length: number;
}

function tableOffset(file: DataView, tag: string): number | undefined {
  for (let i = 0; i < file.getUint16(TABLE_COUNT); i++) {
    const entry = FIRST_TABLE + i * TABLE_ENTRY;
    const found = String.fromCharCode(...[0, 1, 2, 3].map((k) => file.getUint8(entry + k)));
    if (found === tag) return file.getUint32(entry + 8);
  }
  return undefined;
}

function windowsNames(file: DataView, table: number): NameRecord[] {
  const strings = table + file.getUint16(table + 4);
  return Array.from({ length: file.getUint16(table + 2) }, (_, i) => {
    const record = table + NAME_RECORDS + i * NAME_RECORD;
    return {
      platform: file.getUint16(record),
      english: file.getUint16(record + 4) === ENGLISH,
      name: file.getUint16(record + 6),
      length: file.getUint16(record + 8),
      at: strings + file.getUint16(record + 10),
    };
  }).filter((record) => record.platform === WINDOWS);
}

function familyName(file: DataView): string | undefined {
  const table = tableOffset(file, NAME_TABLE);
  if (table === undefined) return undefined;
  const records = windowsNames(file, table);
  const found = FAMILY_NAMES.flatMap((name) => records.filter((record) => record.name === name));
  const record = found.find(({ english }) => english) ?? found[0];
  if (!record) return undefined;
  const units = Array.from({ length: record.length / 2 }, (_, i) =>
    file.getUint16(record.at + i * 2),
  );
  return String.fromCharCode(...units);
}

/** What a TrueType or OpenType file says of itself; undefined when it is not one. */
export function fontNames(bytes: Uint8Array): FontNames | undefined {
  const file = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  try {
    const os2 = tableOffset(file, OS2_TABLE);
    const family = familyName(file);
    if (os2 === undefined || !family) return undefined;
    return { family, weight: file.getUint16(os2 + WEIGHT_CLASS) };
  } catch (error) {
    if (error instanceof RangeError) return undefined;
    throw error;
  }
}
