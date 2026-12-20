import { useHostCommand } from "@adoriona/orion-react";
import type { Item } from "./ItemCard";

export function Details({ item, onResult }: { item?: Item; onResult: (text: string) => void }) {
  const useItem = useHostCommand("inventory.use");
  const dropItem = useHostCommand("inventory.drop");
  const fail = (error: Error) => onResult(error.message);
  if (!item) return <div className="details empty">Select an item</div>;
  const onUse = () => {
    useItem({ slot: item.slot }).then(onResult, fail);
  };
  const onDrop = () => {
    dropItem({ slot: item.slot }).then(() => onResult(`Dropped one ${item.name}`), fail);
  };
  return (
    <div className="details">
      <span className="details-name">{item.name}</span>
      <span className="details-kind">
        {item.kind} · {item.count} left
      </span>
      <div className="actions">
        <button className="button primary" onClick={onUse}>
          Use
        </button>
        <button className="button" onClick={onDrop}>
          Drop
        </button>
      </div>
    </div>
  );
}
