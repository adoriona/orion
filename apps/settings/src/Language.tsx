import { useHostCommand, useHostState } from "@adoriona/orion-react";

export function Language({ onError }: { onError: (error: Error) => void }) {
  const language = useHostState("settings.language") ?? "";
  const languages = useHostState("settings.languages") ?? [];
  const setLanguage = useHostCommand("settings.setLanguage");
  const step = (delta: number) => () => {
    if (languages.length === 0) return;
    const index = (languages.indexOf(language) + delta + languages.length) % languages.length;
    setLanguage({ value: languages[index] }).catch(onError);
  };
  return (
    <>
      <button className="button small" aria-label="Previous language" onClick={step(-1)}>
        {"<"}
      </button>
      <span className="value language">{language}</span>
      <button className="button small" aria-label="Next language" onClick={step(1)}>
        {">"}
      </button>
    </>
  );
}
