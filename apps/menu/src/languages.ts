export type Direction = "ltr" | "rtl";

export interface Language {
  code: string;
  name: string;
  direction: Direction;
  title: string;
  items: string[];
  footer: string;
}

export const LANGUAGES: Language[] = [
  {
    code: "ar",
    name: "العربية",
    direction: "rtl",
    title: "القائمة الرئيسية",
    items: ["متابعة اللعب", "الإعدادات", "حفظ اللعبة", "الخروج إلى سطح المكتب"],
    footer: "الإصدار 1.2 — تم الحفظ قبل 5 دقائق",
  },
  {
    code: "th",
    name: "ไทย",
    direction: "ltr",
    title: "เมนูหลัก",
    items: ["เล่นต่อ", "การตั้งค่า", "บันทึกเกม", "ออกไปยังเดสก์ท็อป"],
    footer: "เวอร์ชัน 1.2 บันทึกล่าสุดเมื่อห้านาทีที่แล้วและพร้อมเล่นต่อได้ทันที",
  },
  {
    code: "en",
    name: "English",
    direction: "ltr",
    title: "Main menu",
    items: ["Continue", "Settings", "Save game", "Quit to desktop"],
    footer: "Version 1.2 — saved 5 minutes ago",
  },
];
