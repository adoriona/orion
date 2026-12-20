use std::collections::BTreeMap;

use serde_json::Value as Json;

use super::value_type::ValueType;
use crate::host_api::ApiVersion;
use crate::messages;
use crate::sandbox::CommandLevel;

pub const SCHEMA_VERSION: u64 = 0;
const KEY_SEPARATOR: char = '.';
const SECTION_STATE: &str = "state";
const SECTION_EVENTS: &str = "events";
const SECTION_COMMANDS: &str = "commands";
const FIELD_ARGS: &str = "args";
const FIELD_RESULT: &str = "result";
const FIELD_LEVEL: &str = "level";
const FIELD_API: &str = "api";

#[derive(Debug, Clone, PartialEq)]
pub struct CommandType {
    pub args: ValueType,
    pub result: ValueType,
    pub level: CommandLevel,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostSchema {
    pub state: BTreeMap<String, ValueType>,
    pub events: BTreeMap<String, ValueType>,
    pub commands: BTreeMap<String, CommandType>,
    pub api: Option<ApiVersion>,
}

impl HostSchema {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let json: Json = serde_json::from_str(text).map_err(messages::bad_schema)?;
        let version = json["version"].as_u64();
        if version != Some(SCHEMA_VERSION) {
            return Err(messages::schema_version(version, SCHEMA_VERSION));
        }
        let modules = json["modules"]
            .as_object()
            .ok_or(messages::SCHEMA_MISSING_MODULES)?;
        let mut schema = Self {
            api: json[FIELD_API]
                .as_str()
                .map(ApiVersion::parse)
                .transpose()?,
            ..Self::default()
        };
        for (module, sections) in modules {
            schema.add_module(module, sections)?;
        }
        Ok(schema)
    }

    fn add_module(&mut self, module: &str, sections: &Json) -> Result<(), String> {
        for (key, json) in entries(sections, SECTION_STATE) {
            self.state
                .insert(full_key(module, key), ValueType::parse(json)?);
        }
        for (key, json) in entries(sections, SECTION_EVENTS) {
            self.events
                .insert(full_key(module, key), ValueType::parse(json)?);
        }
        for (key, json) in entries(sections, SECTION_COMMANDS) {
            let name = full_key(module, key);
            let level = match json[FIELD_LEVEL].as_str() {
                None => CommandLevel::default(),
                Some(level) => CommandLevel::parse(level)
                    .ok_or_else(|| messages::unknown_level(&name, level))?,
            };
            let command = CommandType {
                args: ValueType::parse(&json[FIELD_ARGS])?,
                result: ValueType::parse(&json[FIELD_RESULT])?,
                level,
            };
            self.commands.insert(name, command);
        }
        Ok(())
    }
}

fn entries<'a>(sections: &'a Json, section: &str) -> impl Iterator<Item = (&'a String, &'a Json)> {
    sections[section].as_object().into_iter().flatten()
}

fn full_key(module: &str, key: &str) -> String {
    format!("{module}{KEY_SEPARATOR}{key}")
}
