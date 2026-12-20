import { useHostCommand, useHostEvent, useHostState } from "@adoriona/orion-react";
import { useState } from "react";
import { ItemRow } from "./ItemRow";
import { NO_ITEMS, bought, restocked } from "./messages";
import "./style.css";

/** Drawn by the game: hosts register it with set_image. */
const COIN_TEXTURE = "host:coin";

export function App() {
  const coins = useHostState("shop.coins") ?? 0;
  const items = useHostState("shop.items") ?? [];
  const buy = useHostCommand("shop.buy");
  const [message, setMessage] = useState("");
  useHostEvent("shop.restocked", ({ name, count }) => setMessage(restocked(name, count)));
  const onBuy = (id: number, name: string) => {
    buy({ id })
      .then((left) => setMessage(bought(name, left)))
      .catch((failure: Error) => setMessage(failure.message));
  };
  return (
    <div className="shop">
      <div className="header">
        <span className="title">Shop</span>
        <span className="purse">
          <img className="coin" src={COIN_TEXTURE} />
          <span className="coins">{coins}</span>
        </span>
      </div>
      <div className="list">
        {items.length === 0 ? <span className="empty">{NO_ITEMS}</span> : null}
        {items.map((item) => (
          <ItemRow key={item.id} item={item} affordable={item.price <= coins} onBuy={onBuy} />
        ))}
      </div>
      <span className="message">{message}</span>
    </div>
  );
}
