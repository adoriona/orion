import { defineMock } from "@adoriona/orion-host/mock";

const REAL_MS_PER_MINUTE = 250;
const START_MINUTE = 8 * 60;
const MINUTES_PER_DAY = 24 * 60;
const MINUTES_PER_HOUR = 60;

const pad = (value: number) => String(value).padStart(2, "0");

export default defineMock("clock", {
  state: { time: "08:00", day: 1 },
  start: (host) => {
    let minutes = START_MINUTE;
    setInterval(() => {
      minutes += 1;
      const minuteOfDay = minutes % MINUTES_PER_DAY;
      const hours = Math.floor(minuteOfDay / MINUTES_PER_HOUR);
      host.set("clock.time", `${pad(hours)}:${pad(minuteOfDay % MINUTES_PER_HOUR)}`);
      host.set("clock.day", Math.floor(minutes / MINUTES_PER_DAY) + 1);
    }, REAL_MS_PER_MINUTE);
  },
});
