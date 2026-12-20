import { useHostCommand, useHostEvent } from "@adoriona/orion-react";
import { Clock } from "./Clock";
import { PlayerCard } from "./PlayerCard";
import { useToasts } from "./use-toasts";
import "./style.css";

export function App() {
  const [toasts, pushToast] = useToasts();
  const rest = useHostCommand("player.rest");
  useHostEvent("inventory.gained", ({ name, count }) => pushToast(`+${count} ${name}`));
  useHostEvent("player.levelUp", ({ level }) => pushToast(`Level up! Now level ${level}`));
  const onRest = () => {
    rest().then(
      (hp) => pushToast(`Rested, HP ${hp}`),
      (error: Error) => pushToast(error.message),
    );
  };
  return (
    <div className="hud">
      <div className="top">
        <PlayerCard />
        <Clock />
      </div>
      <div className="toasts">
        {toasts.map((toast) => (
          <span key={toast.id} className="toast">
            {toast.text}
          </span>
        ))}
      </div>
      <div className="bottom">
        <button className="button primary" onClick={onRest}>
          Rest
        </button>
      </div>
    </div>
  );
}
