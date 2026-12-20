import { useState } from "react";
import { ROW_COUNT, ROWS } from "./rows";
import "./style.css";

const NOTHING_SELECTED = "Nothing selected";

export function App() {
  const [selected, setSelected] = useState<number | null>(null);
  return (
    <div className="list">
      <div className="head">
        <span className="title">Storage</span>
        <span className="count">{ROW_COUNT} items</span>
      </div>
      <div className="rows">
        {ROWS.map((r) => (
          <div
            key={r.id}
            className={r.id === selected ? "row selected" : "row"}
            onClick={() => setSelected((s) => (s === r.id ? null : r.id))}
          >
            <span className="name">{r.name}</span>
            <span className="kind">{r.kind}</span>
            <span className="level">Lv {r.level}</span>
            <span className="weight">{r.weight} kg</span>
          </div>
        ))}
      </div>
      <span className="status">
        {selected === null ? NOTHING_SELECTED : `Selected: ${ROWS[selected].name}`}
      </span>
    </div>
  );
}
