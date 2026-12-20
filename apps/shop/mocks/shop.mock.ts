import { defineMock } from "@adoriona/orion-host/mock";
import { noItem, soldOut, tooExpensive } from "./messages.ts";

const ITEMS = [
  { id: 1, name: "Lantern", price: 12, stock: 3 },
  { id: 2, name: "Rope", price: 5, stock: 10 },
  { id: 3, name: "Map", price: 30, stock: 1 },
];

export default defineMock("shop", {
  state: { coins: 40, items: ITEMS },
  commands: {
    buy: ({ id }, host) => {
      const items = host.get("shop.items") ?? [];
      const item = items.find((entry) => entry.id === id);
      if (!item) throw new Error(noItem(id));
      if (item.stock === 0) throw new Error(soldOut(item.name));
      const coins = host.get("shop.coins") ?? 0;
      if (coins < item.price) throw new Error(tooExpensive(item.name, item.price));
      host.set("shop.coins", coins - item.price);
      host.set(
        "shop.items",
        items.map((entry) => (entry.id === id ? { ...entry, stock: entry.stock - 1 } : entry)),
      );
      return coins - item.price;
    },
  },
});
