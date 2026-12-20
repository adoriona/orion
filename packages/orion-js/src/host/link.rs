use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde_json::{Value as Json, json};

use super::schema::HostSchema;
use crate::messages;
use crate::sandbox::{Permission, Permissions};

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub id: u64,
    pub name: String,
    pub args: Json,
}

pub(crate) type CallQueue = Rc<RefCell<Vec<(u64, String, String)>>>;

type Reply = (u64, Result<Json, String>);

pub(crate) struct HostLink {
    schema: HostSchema,
    values: BTreeMap<String, Json>,
    changed: BTreeSet<String>,
    events: Vec<(String, Json)>,
    replies: Vec<Reply>,
    pending: BTreeMap<u64, String>,
    pub(crate) calls: CallQueue,
    pub(crate) permissions: Option<Permissions>,
}

impl HostLink {
    pub fn new(schema: HostSchema) -> Self {
        Self {
            schema,
            values: BTreeMap::new(),
            changed: BTreeSet::new(),
            events: Vec::new(),
            replies: Vec::new(),
            pending: BTreeMap::new(),
            calls: CallQueue::default(),
            permissions: None,
        }
    }

    pub fn set(&mut self, key: &str, value: Json) -> Result<(), String> {
        let value_type = self
            .schema
            .state
            .get(key)
            .ok_or_else(|| messages::unknown_state(key))?;
        value_type.check(&value, key)?;
        if self.values.get(key) != Some(&value) {
            self.values.insert(key.to_owned(), value);
            self.changed.insert(key.to_owned());
        }
        Ok(())
    }

    pub fn emit(&mut self, name: &str, payload: Json) -> Result<(), String> {
        let value_type = self
            .schema
            .events
            .get(name)
            .ok_or_else(|| messages::unknown_event(name))?;
        value_type.check(&payload, name)?;
        self.events.push((name.to_owned(), payload));
        Ok(())
    }

    pub fn take_commands(&mut self) -> Vec<Command> {
        let calls = std::mem::take(&mut *self.calls.borrow_mut());
        calls
            .into_iter()
            .filter_map(|(id, name, args)| match self.accept(id, &name, &args) {
                Ok(args) => {
                    self.pending.insert(id, name.clone());
                    Some(Command { id, name, args })
                }
                Err(message) => {
                    self.replies.push((id, Err(message)));
                    None
                }
            })
            .collect()
    }

    fn accept(&self, id: u64, name: &str, args: &str) -> Result<Json, String> {
        let command = self
            .schema
            .commands
            .get(name)
            .ok_or_else(|| messages::unknown_command(name))?;
        let needed = command.level.permission();
        if !self.allows(needed) {
            return Err(messages::not_permitted(name, needed.name()));
        }
        let args: Json = serde_json::from_str(args).map_err(|e| messages::bad_args(id, e))?;
        command.args.check(&args, name)?;
        Ok(args)
    }

    pub fn reply(&mut self, id: u64, result: Result<Json, String>) -> Result<(), String> {
        let name = self
            .pending
            .get(&id)
            .ok_or_else(|| messages::unknown_reply(id))?;
        if let Ok(value) = &result {
            self.schema.commands[name].result.check(value, name)?;
        }
        self.pending.remove(&id);
        self.replies.push((id, result));
        Ok(())
    }

    fn allows(&self, permission: Permission) -> bool {
        self.permissions
            .is_none_or(|granted| granted.contains(permission))
    }

    pub fn take_batch(&mut self) -> Option<String> {
        if !self.allows(Permission::StateRead) {
            self.changed.clear();
            self.events.clear();
        }
        if self.changed.is_empty() && self.events.is_empty() && self.replies.is_empty() {
            return None;
        }
        let state: serde_json::Map<String, Json> = std::mem::take(&mut self.changed)
            .into_iter()
            .map(|key| {
                let value = self.values[&key].clone();
                (key, value)
            })
            .collect();
        let events: Vec<Json> = self
            .events
            .drain(..)
            .map(|(name, payload)| json!([name, payload]))
            .collect();
        let replies: Vec<Json> = self.replies.drain(..).map(reply_json).collect();
        Some(json!({ "s": state, "e": events, "r": replies }).to_string())
    }

    pub fn resend_all(&mut self) {
        self.changed.extend(self.values.keys().cloned());
    }
}

fn reply_json((id, result): Reply) -> Json {
    match result {
        Ok(value) => json!([id, true, value]),
        Err(message) => json!([id, false, message]),
    }
}
