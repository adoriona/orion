import { useState } from "react";
import icons from "./art/icons.png";
import { cellBox, MATERIALS, SUPPLIES } from "./supplies";
import "./style.css";

export function App() {
  const [turn, setTurn] = useState(0);
  const [selected, setSelected] = useState(SUPPLIES[0]);
  const material = MATERIALS[turn % MATERIALS.length];
  return (
    <div className={`screen ${material.toLowerCase()}`}>
      <div className="supplies">
        {SUPPLIES.map((supply) => (
          <button
            key={supply.name}
            className={supply === selected ? "slot selected" : "slot"}
            onClick={() => setSelected(supply)}
          >
            <img className="icon" src={icons} style={{ objectViewBox: cellBox(supply.cell) }} />
          </button>
        ))}
      </div>
      <div className="details">
        <img className="portrait" src={icons} style={{ objectViewBox: cellBox(selected.cell) }} />
        <span className="name">{selected.name}</span>
        <span className="material">{material}</span>
        <button className="primary" onClick={() => setTurn(turn + 1)}>
          Change material
        </button>
      </div>
    </div>
  );
}
