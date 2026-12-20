import { defineMock } from "@adoriona/orion-host/mock";
import { noLanguage, noToggle } from "./messages.ts";

const MAX_VOLUME = 100;
const LANGUAGES = ["English", "Español", "Français", "Deutsch", "Italiano"];
const TOGGLES = { music: "settings.music", subtitles: "settings.subtitles" } as const;

export default defineMock("settings", {
  state: {
    volume: 70,
    music: true,
    subtitles: false,
    language: LANGUAGES[0],
    languages: LANGUAGES,
  },
  commands: {
    setVolume: ({ value }, host) => {
      const volume = Math.min(MAX_VOLUME, Math.max(0, Math.trunc(value)));
      host.set("settings.volume", volume);
      return volume;
    },
    toggle: ({ key }, host) => {
      const stateKey = TOGGLES[key as keyof typeof TOGGLES];
      if (!stateKey) throw new Error(noToggle(key, Object.keys(TOGGLES)));
      const value = !host.get(stateKey);
      host.set(stateKey, value);
      return value;
    },
    setLanguage: ({ value }, host) => {
      if (!LANGUAGES.includes(value)) throw new Error(noLanguage(value));
      host.set("settings.language", value);
      return value;
    },
  },
});
