import { useState } from "react";
import { useFrameCount } from "./use-frame-count";
import "./style.css";

export function App() {
  const [count, setCount] = useState(0);
  const frames = useFrameCount();
  return (
    <div className="panel">
      <span className="title">Orion counter</span>
      <span className="count">{count}</span>
      <div className="row">
        <button className="button" onClick={() => setCount((c) => c - 1)}>
          -1
        </button>
        <button className="button primary" onClick={() => setCount((c) => c + 1)}>
          +1
        </button>
      </div>
      <span className="frames">frame {frames}</span>
    </div>
  );
}
