import { useEffect, useState } from "preact/hooks";

export function useFrameCount(): number {
  const [frames, setFrames] = useState(0);
  useEffect(() => {
    let id = requestAnimationFrame(function tick() {
      setFrames((n) => n + 1);
      id = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(id);
  }, []);
  return frames;
}
