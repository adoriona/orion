import { useHostCommand, useHostState } from "@adoriona/orion-react";

const STEP = 10;
const PIPS = 10;

const MAX = STEP * PIPS;

export function Volume({
  onError,
  labelledBy,
}: {
  onError: (error: Error) => void;
  labelledBy: string;
}) {
  const volume = useHostState("settings.volume") ?? 0;
  const setVolume = useHostCommand("settings.setVolume");
  const change = (delta: number) => () => {
    setVolume({ value: volume + delta }).catch(onError);
  };
  const filled = Math.round((volume / MAX) * PIPS);
  return (
    <>
      <button className="button small" aria-label="Volume down" onClick={change(-STEP)}>
        -
      </button>
      <div
        className="pips"
        role="meter"
        aria-labelledby={labelledBy}
        aria-valuenow={volume}
        aria-valuemin={0}
        aria-valuemax={MAX}
      >
        {Array.from({ length: PIPS }, (_, index) => (
          <span key={index} className={index < filled ? "pip on" : "pip"} />
        ))}
      </div>
      <button className="button small primary" aria-label="Volume up" onClick={change(STEP)}>
        +
      </button>
      <span className="value volume" aria-hidden>
        {volume}
      </span>
    </>
  );
}
