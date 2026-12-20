import { memo, useCallback, useState } from "react";
import { type Row, ROW_COUNT, ROWS } from "./rows";
import "./style.css";

const NOTHING_SELECTED = "Nothing selected";

interface RowViewProps {
  row: Row;
  selected: boolean;
  onToggle: (id: number) => void;
}

const RowView = memo(function RowView({ row, selected, onToggle }: RowViewProps) {
  return (
    <div
      className={selected ? "row selected" : "row"}
      tabIndex={0}
      onClick={() => onToggle(row.id)}
    >
      <span className="name">{row.name}</span>
      <span className="kind">{row.kind}</span>
      <span className="level">Lv {row.level}</span>
      <span className="weight">{row.weight} kg</span>
    </div>
  );
});

export function App() {
  const [selected, setSelected] = useState<number | null>(null);
  const toggle = useCallback((id: number) => setSelected((s) => (s === id ? null : id)), []);
  return (
    <div className="list">
      <div className="head">
        <span className="title">Storage</span>
        <span className="count">{ROW_COUNT} items</span>
      </div>
      <div className="rows">
        {ROWS.map((row) => (
          <RowView key={row.id} row={row} selected={row.id === selected} onToggle={toggle} />
        ))}
      </div>
      <span className="status">
        {selected === null ? NOTHING_SELECTED : `Selected: ${ROWS[selected].name}`}
      </span>
    </div>
  );
}
