mod clock;
mod inventory;
mod player;
mod settings;

use orion_js::{Error, HostSchema, UiRuntime};
use serde_json::Value as Json;

use clock::Clock;
use inventory::Inventory;
use player::Player;
use settings::Settings;

use crate::messages;

const SCHEMA: &str = include_str!("../host.schema.json");

type Handler = fn(&mut SampleHost, &Json) -> Result<Json, String>;

const COMMANDS: &[(&str, Handler)] = &[
    ("player.rest", player::rest),
    ("inventory.use", inventory::use_item),
    ("inventory.drop", inventory::drop_item),
    ("settings.setVolume", settings::set_volume),
    ("settings.toggle", settings::toggle),
    ("settings.setLanguage", settings::set_language),
];

pub struct SampleHost {
    player: Player,
    clock: Clock,
    inventory: Inventory,
    settings: Settings,
    last_ms: f64,
}

impl SampleHost {
    pub fn install(runtime: &mut UiRuntime) -> Result<Self, Error> {
        let schema = HostSchema::from_json(SCHEMA).map_err(Error::Host)?;
        runtime.set_host(schema)?;
        let host = Self {
            player: Player::new(),
            clock: Clock::default(),
            inventory: Inventory::new(),
            settings: Settings::new(),
            last_ms: 0.0,
        };
        host.publish(runtime)?;
        Ok(host)
    }

    pub fn step(&mut self, runtime: &mut UiRuntime, now_ms: f64) -> Result<(), Error> {
        let elapsed = (now_ms - self.last_ms).max(0.0);
        self.last_ms = now_ms;
        self.clock.advance(elapsed);
        if let Some(level) = self.player.advance(elapsed) {
            runtime.emit("player.levelUp", serde_json::json!({ "level": level }))?;
        }
        if let Some(gained) = self.inventory.advance(elapsed) {
            runtime.emit("inventory.gained", gained)?;
        }
        for command in runtime.take_commands() {
            let result = self.run(&command.name, &command.args);
            runtime.reply(command.id, result)?;
        }
        self.publish(runtime)
    }

    fn run(&mut self, name: &str, args: &Json) -> Result<Json, String> {
        let (_, handler) = COMMANDS
            .iter()
            .find(|(command, _)| *command == name)
            .ok_or_else(|| messages::no_handler(name))?;
        handler(self, args)
    }

    fn publish(&self, runtime: &mut UiRuntime) -> Result<(), Error> {
        let entries = self
            .player
            .state()
            .into_iter()
            .chain(self.clock.state())
            .chain(self.inventory.state())
            .chain(self.settings.state());
        for (key, value) in entries {
            runtime.set_state(key, value)?;
        }
        Ok(())
    }
}

fn int_arg(args: &Json, name: &str) -> Result<i64, String> {
    args[name]
        .as_f64()
        .map(|value| value as i64)
        .ok_or_else(|| messages::bad_arg(name))
}

fn text_arg<'a>(args: &'a Json, name: &str) -> Result<&'a str, String> {
    args[name].as_str().ok_or_else(|| messages::bad_arg(name))
}
