import { useState } from "react";
import { LANGUAGES } from "./languages";
import "./style.css";

export function App() {
  const [languageIndex, setLanguageIndex] = useState(0);
  const [selected, setSelected] = useState(0);
  const language = LANGUAGES[languageIndex];
  const nextLanguage = () => setLanguageIndex((i) => (i + 1) % LANGUAGES.length);
  return (
    <div className={`menu ${language.direction}`}>
      <div className="head">
        <span className="title">{language.title}</span>
        <button className="language primary" onClick={nextLanguage}>
          {LANGUAGES[(languageIndex + 1) % LANGUAGES.length].name}
        </button>
      </div>
      <div className="items">
        {language.items.map((item, i) => (
          <button
            key={item}
            className={i === selected ? "item selected" : "item"}
            onClick={() => setSelected(i)}
          >
            {item}
          </button>
        ))}
      </div>
      <span className="footer">{language.footer}</span>
    </div>
  );
}
