import { defineMock } from "@adoriona/orion-host/mock";

const MAX_HP = 120;
const MAX_ENERGY = 100;
const TICK_MS = 1000;
const ENERGY_PER_TICK = 3;
const HP_LOSS_WHEN_TIRED = 4;
const LEVEL_UP_MS = 30_000;

export default defineMock("player", {
  state: {
    name: "Avery",
    level: 1,
    hp: MAX_HP,
    maxHp: MAX_HP,
    energy: MAX_ENERGY,
    maxEnergy: MAX_ENERGY,
  },
  commands: {
    rest: (_args, host) => {
      host.set("player.hp", MAX_HP);
      host.set("player.energy", MAX_ENERGY);
      return MAX_HP;
    },
  },
  start: (host) => {
    setInterval(() => {
      const energy = host.get("player.energy") ?? 0;
      if (energy > 0) host.set("player.energy", Math.max(0, energy - ENERGY_PER_TICK));
      else host.set("player.hp", Math.max(1, (host.get("player.hp") ?? 0) - HP_LOSS_WHEN_TIRED));
    }, TICK_MS);
    setInterval(() => {
      const level = (host.get("player.level") ?? 0) + 1;
      host.set("player.level", level);
      host.emit("player.levelUp", { level });
    }, LEVEL_UP_MS);
  },
});
