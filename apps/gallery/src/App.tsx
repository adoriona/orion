import { useState } from "react";
import icons from "./art/icons.png";
import { cellBox, MATERIALS, PIECES, SUPPLIES } from "./supplies";
import "./style.css";

export function App() {
  const [turn, setTurn] = useState(0);
  const [selected, setSelected] = useState(SUPPLIES[0]);
  const material = MATERIALS[turn % MATERIALS.length];
  return (
    <div className={`screen ${material.toLowerCase()}`}>
      <div className="supplies" data-focus-wrap="both">
        {SUPPLIES.map((supply) => (
          <button
            key={supply.name}
            className={supply === selected ? "slot selected" : "slot"}
            onClick={() => setSelected(supply)}
          >
            <img className="icon" src={icons} style={{ objectViewBox: cellBox(supply.cell) }} />
            <span className="count">{supply.count}</span>
          </button>
        ))}
        <span className="total">{PIECES}</span>
      </div>
      <div className="details">
        <img
          key={selected.name}
          className="portrait"
          src={icons}
          style={{ objectViewBox: cellBox(selected.cell) }}
        />
        <span className="name">{`${material} ${selected.name.toLowerCase()} of the old workshop`}</span>
        <span className="material">{material}</span>
        <p className="note">{selected.note}</p>
        <button className="primary" onClick={() => setTurn(turn + 1)}>
          Change material
        </button>
      </div>
    </div>
  );
}
