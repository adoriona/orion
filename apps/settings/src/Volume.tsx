import { useHostCommand, useHostState } from "@adoriona/orion-react";

const STEP = 10;
const PIPS = 10;

export function Volume({ onError }: { onError: (error: Error) => void }) {
  const volume = useHostState("settings.volume") ?? 0;
  const setVolume = useHostCommand("settings.setVolume");
  const change = (delta: number) => () => {
    setVolume({ value: volume + delta }).catch(onError);
  };
  const filled = Math.round((volume / (STEP * PIPS)) * PIPS);
  return (
    <>
      <button className="button small" onClick={change(-STEP)}>
        -
      </button>
      <div className="pips">
        {Array.from({ length: PIPS }, (_, index) => (
          <span key={index} className={index < filled ? "pip on" : "pip"} />
        ))}
      </div>
      <button className="button small primary" onClick={change(STEP)}>
        +
      </button>
      <span className="value volume">{volume}</span>
    </>
  );
}
