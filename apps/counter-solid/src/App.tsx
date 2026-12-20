/** @jsxImportSource solid-js */
import { createSignal } from "solid-js";
import { useFrameCount } from "./use-frame-count";
import "./style.css";

export function App() {
  const [count, setCount] = createSignal(0);
  const frames = useFrameCount();
  return (
    <div class="panel">
      <span class="title">Orion counter · Solid</span>
      <span class="count">{count()}</span>
      <div class="row">
        <button class="button" onClick={() => setCount((c) => c - 1)}>
          -1
        </button>
        <button class="button primary" onClick={() => setCount((c) => c + 1)}>
          +1
        </button>
      </div>
      <span class="frames">frame {frames()}</span>
    </div>
  );
}
