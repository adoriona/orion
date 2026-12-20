use serde_json::{Value as Json, json};

use super::SampleHost;

const NAME: &str = "Avery";
const MAX_HP: i64 = 120;
const MAX_ENERGY: i64 = 100;
const TICK_MS: f64 = 1000.0;
const ENERGY_PER_TICK: i64 = 3;
const HP_LOSS_WHEN_TIRED: i64 = 4;
const LEVEL_UP_MS: f64 = 30_000.0;

pub struct Player {
    level: i64,
    hp: i64,
    energy: i64,
    tick_ms: f64,
    level_ms: f64,
}

impl Player {
    pub fn new() -> Self {
        Self {
            level: 1,
            hp: MAX_HP,
            energy: MAX_ENERGY,
            tick_ms: 0.0,
            level_ms: 0.0,
        }
    }

    pub fn advance(&mut self, elapsed_ms: f64) -> Option<i64> {
        self.tick_ms += elapsed_ms;
        while self.tick_ms >= TICK_MS {
            self.tick_ms -= TICK_MS;
            if self.energy > 0 {
                self.energy = (self.energy - ENERGY_PER_TICK).max(0);
            } else {
                self.hp = (self.hp - HP_LOSS_WHEN_TIRED).max(1);
            }
        }
        self.level_ms += elapsed_ms;
        if self.level_ms < LEVEL_UP_MS {
            return None;
        }
        self.level_ms -= LEVEL_UP_MS;
        self.level += 1;
        Some(self.level)
    }

    pub fn heal(&mut self, amount: i64) -> i64 {
        let before = self.hp;
        self.hp = (self.hp + amount).min(MAX_HP);
        self.hp - before
    }

    pub fn refresh(&mut self, amount: i64) -> i64 {
        let before = self.energy;
        self.energy = (self.energy + amount).min(MAX_ENERGY);
        self.energy - before
    }

    pub fn state(&self) -> Vec<(&'static str, Json)> {
        vec![
            ("player.name", json!(NAME)),
            ("player.level", json!(self.level)),
            ("player.hp", json!(self.hp)),
            ("player.maxHp", json!(MAX_HP)),
            ("player.energy", json!(self.energy)),
            ("player.maxEnergy", json!(MAX_ENERGY)),
        ]
    }
}

pub fn rest(host: &mut SampleHost, _args: &Json) -> Result<Json, String> {
    host.player.heal(MAX_HP);
    host.player.refresh(MAX_ENERGY);
    Ok(json!(host.player.hp))
}
