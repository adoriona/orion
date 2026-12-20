import type { HostState } from "@adoriona/orion-host";
import { ICONS } from "./icons";

export type Item = HostState["inventory.items"][number];

export function ItemCard({
  item,
  selected,
  onSelect,
}: {
  item: Item;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <div className={selected ? "item selected" : "item"} tabIndex={0} onClick={onSelect}>
      <img className="icon" src={ICONS[item.kind]} />
      <span className={`kind ${item.kind}`}>{item.kind}</span>
      <span className="item-name">{item.name}</span>
      <span className="count">x{item.count}</span>
    </div>
  );
}
