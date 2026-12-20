import { useHostState } from "@adoriona/orion-react";
import { useState } from "react";
import { Language } from "./Language";
import { Name } from "./Name";
import { labelId, Row } from "./Row";
import { Toggle } from "./Toggle";
import { Volume } from "./Volume";
import "./style.css";

const playingAs = (name: string): string => `Playing as ${name || "nobody"}`;

export function App() {
  const music = useHostState("settings.music") ?? false;
  const subtitles = useHostState("settings.subtitles") ?? false;
  const hostName = useHostState("player.name") ?? "";
  const [name, setName] = useState<string | null>(null);
  const shown = name ?? hostName;
  const [error, setError] = useState("");
  const onError = (failure: Error) => setError(failure.message);
  return (
    <div className="settings">
      <div className="header">
        <span className="title" role="heading" aria-level={1}>
          Settings
        </span>
        <span className="hello">{playingAs(shown)}</span>
      </div>
      <div className="list">
        <Row label="Name">
          <Name value={shown} onChange={setName} labelledBy={labelId("Name")} />
        </Row>
        <Row label="Volume">
          <Volume onError={onError} labelledBy={labelId("Volume")} />
        </Row>
        <Row label="Music">
          <Toggle name="music" value={music} onError={onError} labelledBy={labelId("Music")} />
        </Row>
        <Row label="Subtitles">
          <Toggle
            name="subtitles"
            value={subtitles}
            onError={onError}
            labelledBy={labelId("Subtitles")}
          />
        </Row>
        <Row label="Language">
          <Language onError={onError} />
        </Row>
      </div>
      <span className="error" role="alert">
        {error}
      </span>
    </div>
  );
}
