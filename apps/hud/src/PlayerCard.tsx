import { useHostState } from "@adoriona/orion-react";
import { Bar } from "./Bar";

export function PlayerCard() {
  const name = useHostState("player.name") ?? "";
  const level = useHostState("player.level") ?? 0;
  const hp = useHostState("player.hp") ?? 0;
  const maxHp = useHostState("player.maxHp") ?? 0;
  const energy = useHostState("player.energy") ?? 0;
  const maxEnergy = useHostState("player.maxEnergy") ?? 0;
  return (
    <div className="card">
      <div className="card-head">
        <span className="name">{name}</span>
        <span className="level">Lv {level}</span>
      </div>
      <div className="stat">
        <span className="stat-label">HP</span>
        <Bar kind="hp" value={hp} max={maxHp} />
        <span className="stat-value hp-value">
          {hp}/{maxHp}
        </span>
      </div>
      <div className="stat">
        <span className="stat-label">EN</span>
        <Bar kind="energy" value={energy} max={maxEnergy} />
        <span className="stat-value energy-value">
          {energy}/{maxEnergy}
        </span>
      </div>
    </div>
  );
}
