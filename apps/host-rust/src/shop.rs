use orion_js::{Error, UiRuntime};
use serde_json::{Value, json};

use crate::messages;

const START_COINS: i64 = 40;
const COINS: &str = "shop.coins";
const ITEMS: &str = "shop.items";
const RESTOCKED: &str = "shop.restocked";
const BUY: &str = "shop.buy";
const ID: &str = "id";

struct Item {
    id: i64,
    name: &'static str,
    price: i64,
    stock: i64,
}

const STOCK: [Item; 3] = [
    Item {
        id: 1,
        name: "Lantern",
        price: 12,
        stock: 3,
    },
    Item {
        id: 2,
        name: "Rope",
        price: 5,
        stock: 10,
    },
    Item {
        id: 3,
        name: "Map",
        price: 30,
        stock: 1,
    },
];

pub struct Shop {
    coins: i64,
    items: Vec<Item>,
}

impl Shop {
    pub fn new() -> Self {
        Self {
            coins: START_COINS,
            items: STOCK.into(),
        }
    }

    pub fn publish(&self, runtime: &mut UiRuntime) -> Result<(), Error> {
        runtime.set_state(COINS, json!(self.coins))?;
        runtime.set_state(ITEMS, self.items_json())
    }

    pub fn handle_commands(&mut self, runtime: &mut UiRuntime) -> Result<(), Error> {
        for command in runtime.take_commands() {
            let result = match command.name.as_str() {
                BUY => self.buy(&command.args),
                name => Err(messages::unknown_command(name)),
            };
            if result.is_ok() {
                self.publish(runtime)?;
            }
            runtime.reply(command.id, result)?;
        }
        Ok(())
    }

    pub fn restock(&mut self, runtime: &mut UiRuntime, id: i64, count: i64) -> Result<(), Error> {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return Ok(());
        };
        item.stock += count;
        let payload = json!({ "name": item.name, "count": count });
        runtime.set_state(ITEMS, self.items_json())?;
        runtime.emit(RESTOCKED, payload)
    }

    fn buy(&mut self, args: &Value) -> Result<Value, String> {
        let id = args.get(ID).and_then(Value::as_i64);
        let item = id
            .and_then(|id| self.items.iter_mut().find(|item| item.id == id))
            .ok_or_else(|| messages::no_item(args))?;
        if item.stock == 0 {
            return Err(messages::sold_out(item.name));
        }
        if self.coins < item.price {
            return Err(messages::too_expensive(item.name, item.price));
        }
        self.coins -= item.price;
        item.stock -= 1;
        Ok(json!(self.coins))
    }

    fn items_json(&self) -> Value {
        self.items
            .iter()
            .map(|item| json!({ "id": item.id, "name": item.name, "price": item.price, "stock": item.stock }))
            .collect()
    }
}
