import type { HostState } from "@adoriona/orion-host";
import { price, stock } from "./messages";

type Item = HostState["shop.items"][number];

export function ItemRow({
  item,
  affordable,
  onBuy,
}: {
  item: Item;
  affordable: boolean;
  onBuy: (id: number, name: string) => void;
}) {
  const available = affordable && item.stock > 0;
  return (
    <div className="row">
      <span className="name">{item.name}</span>
      <span className="stock">{stock(item.stock)}</span>
      <span className="price">{price(item.price)}</span>
      <button className={available ? "buy" : "buy off"} onClick={() => onBuy(item.id, item.name)}>
        Buy
      </button>
    </div>
  );
}
