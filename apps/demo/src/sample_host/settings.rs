use serde_json::{Value as Json, json};

use super::{SampleHost, int_arg, text_arg};
use crate::messages;

const MAX_VOLUME: i64 = 100;
const LANGUAGES: &[&str] = &["English", "Español", "Français", "Deutsch", "Italiano"];
const TOGGLES: &[&str] = &["music", "subtitles"];

pub struct Settings {
    volume: i64,
    music: bool,
    subtitles: bool,
    language: &'static str,
}

impl Settings {
    pub fn new() -> Self {
        Self {
            volume: 70,
            music: true,
            subtitles: false,
            language: LANGUAGES[0],
        }
    }

    pub fn state(&self) -> Vec<(&'static str, Json)> {
        vec![
            ("settings.volume", json!(self.volume)),
            ("settings.music", json!(self.music)),
            ("settings.subtitles", json!(self.subtitles)),
            ("settings.language", json!(self.language)),
            ("settings.languages", json!(LANGUAGES)),
        ]
    }

    fn flag(&mut self, key: &str) -> Option<&mut bool> {
        match key {
            "music" => Some(&mut self.music),
            "subtitles" => Some(&mut self.subtitles),
            _ => None,
        }
    }
}

pub fn set_volume(host: &mut SampleHost, args: &Json) -> Result<Json, String> {
    host.settings.volume = int_arg(args, "value")?.clamp(0, MAX_VOLUME);
    Ok(json!(host.settings.volume))
}

pub fn toggle(host: &mut SampleHost, args: &Json) -> Result<Json, String> {
    let key = text_arg(args, "key")?;
    let flag = host
        .settings
        .flag(key)
        .ok_or_else(|| messages::no_toggle(key, TOGGLES))?;
    *flag = !*flag;
    Ok(json!(*flag))
}

pub fn set_language(host: &mut SampleHost, args: &Json) -> Result<Json, String> {
    let value = text_arg(args, "value")?;
    let language = LANGUAGES
        .iter()
        .find(|&&language| language == value)
        .ok_or_else(|| messages::no_language(value))?;
    host.settings.language = language;
    Ok(json!(language))
}
