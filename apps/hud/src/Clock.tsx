import { useHostState } from "@adoriona/orion-react";

export function Clock() {
  const time = useHostState("clock.time") ?? "--:--";
  const day = useHostState("clock.day") ?? 0;
  return (
    <div className="clock">
      <span className="day">Day {day}</span>
      <span className="time">{time}</span>
    </div>
  );
}
