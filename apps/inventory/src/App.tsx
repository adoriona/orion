import { useHostEvent, useHostState } from "@adoriona/orion-react";
import { useState } from "react";
import { Details } from "./Details";
import { ItemCard } from "./ItemCard";
import "./style.css";

export function App() {
  const gold = useHostState("inventory.gold") ?? 0;
  const items = useHostState("inventory.items") ?? [];
  const hp = useHostState("player.hp") ?? 0;
  const [selectedSlot, setSelectedSlot] = useState(0);
  const [message, setMessage] = useState("");
  useHostEvent("inventory.gained", ({ name, count }) => setMessage(`Found ${count} ${name}`));
  const selected = items.find((item) => item.slot === selectedSlot) ?? items[0];
  return (
    <div className="inventory">
      <div className="header">
        <span className="title">Inventory</span>
        <span className="hp">HP {hp}</span>
        <span className="gold">{gold} gold</span>
      </div>
      <div className="body">
        <div className="grid">
          {items.map((item) => (
            <ItemCard
              key={item.slot}
              item={item}
              selected={item === selected}
              onSelect={() => setSelectedSlot(item.slot)}
            />
          ))}
        </div>
        <Details item={selected} onResult={setMessage} />
      </div>
      <span className="message">{message}</span>
    </div>
  );
}
