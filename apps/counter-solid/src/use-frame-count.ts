import { type Accessor, createSignal, onCleanup } from "solid-js";

export function useFrameCount(): Accessor<number> {
  const [frames, setFrames] = createSignal(0);
  let id = requestAnimationFrame(function tick() {
    setFrames((n) => n + 1);
    id = requestAnimationFrame(tick);
  });
  onCleanup(() => cancelAnimationFrame(id));
  return frames;
}
