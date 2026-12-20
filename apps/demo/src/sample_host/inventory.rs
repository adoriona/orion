use serde_json::{Value as Json, json};

use super::{SampleHost, int_arg};
use crate::messages;

const START_GOLD: i64 = 240;
const GAIN_MS: f64 = 6000.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Potion,
    Food,
    Tool,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Potion => "potion",
            Kind::Food => "food",
            Kind::Tool => "tool",
        }
    }
}

struct ItemType {
    name: &'static str,
    kind: Kind,
    amount: i64,
}

const CATALOG: &[ItemType] = &[
    ItemType {
        name: "Small potion",
        kind: Kind::Potion,
        amount: 30,
    },
    ItemType {
        name: "Large potion",
        kind: Kind::Potion,
        amount: 80,
    },
    ItemType {
        name: "Bread",
        kind: Kind::Food,
        amount: 20,
    },
    ItemType {
        name: "Apple",
        kind: Kind::Food,
        amount: 10,
    },
    ItemType {
        name: "Fishing rod",
        kind: Kind::Tool,
        amount: 0,
    },
    ItemType {
        name: "Lantern",
        kind: Kind::Tool,
        amount: 0,
    },
];

const START_ITEMS: &[(usize, i64)] = &[(0, 3), (2, 2), (3, 5), (4, 1), (5, 1)];
const GAIN_CYCLE: &[(usize, i64)] = &[(0, 1), (3, 2), (1, 1), (2, 1)];

struct Stack {
    slot: i64,
    item: usize,
    count: i64,
}

pub struct Inventory {
    gold: i64,
    stacks: Vec<Stack>,
    next_slot: i64,
    gain_ms: f64,
    gains: usize,
}

impl Inventory {
    pub fn new() -> Self {
        let mut inventory = Self {
            gold: START_GOLD,
            stacks: Vec::new(),
            next_slot: 0,
            gain_ms: 0.0,
            gains: 0,
        };
        for &(item, count) in START_ITEMS {
            inventory.add(item, count);
        }
        inventory
    }

    pub fn advance(&mut self, elapsed_ms: f64) -> Option<Json> {
        self.gain_ms += elapsed_ms;
        if self.gain_ms < GAIN_MS {
            return None;
        }
        self.gain_ms -= GAIN_MS;
        let (item, count) = GAIN_CYCLE[self.gains % GAIN_CYCLE.len()];
        self.gains += 1;
        self.add(item, count);
        Some(json!({ "name": CATALOG[item].name, "count": count }))
    }

    pub fn state(&self) -> Vec<(&'static str, Json)> {
        let items: Vec<Json> = self
            .stacks
            .iter()
            .map(|stack| {
                let item = &CATALOG[stack.item];
                json!({
                    "slot": stack.slot,
                    "name": item.name,
                    "kind": item.kind.name(),
                    "count": stack.count,
                })
            })
            .collect();
        vec![
            ("inventory.gold", json!(self.gold)),
            ("inventory.items", json!(items)),
        ]
    }

    fn add(&mut self, item: usize, count: i64) {
        if let Some(stack) = self.stacks.iter_mut().find(|stack| stack.item == item) {
            stack.count += count;
            return;
        }
        self.stacks.push(Stack {
            slot: self.next_slot,
            item,
            count,
        });
        self.next_slot += 1;
    }

    fn find(&self, slot: i64) -> Result<usize, String> {
        self.stacks
            .iter()
            .position(|stack| stack.slot == slot)
            .ok_or_else(|| messages::no_slot(slot))
    }

    fn take_one(&mut self, index: usize) {
        self.stacks[index].count -= 1;
        if self.stacks[index].count == 0 {
            self.stacks.remove(index);
        }
    }
}

pub fn use_item(host: &mut SampleHost, args: &Json) -> Result<Json, String> {
    let index = host.inventory.find(int_arg(args, "slot")?)?;
    let item = &CATALOG[host.inventory.stacks[index].item];
    let restored = match item.kind {
        Kind::Potion => host.player.heal(item.amount),
        Kind::Food => host.player.refresh(item.amount),
        Kind::Tool => return Ok(json!(messages::cannot_use(item.name))),
    };
    host.inventory.take_one(index);
    Ok(json!(messages::used(item.name, restored)))
}

pub fn drop_item(host: &mut SampleHost, args: &Json) -> Result<Json, String> {
    let index = host.inventory.find(int_arg(args, "slot")?)?;
    host.inventory.take_one(index);
    Ok(json!(true))
}
