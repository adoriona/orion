use serde_json::Value as Json;
use taffy::{Dimension, LengthPercentage, LengthPercentageAuto};

use crate::error::Error;
use crate::messages;

const AUTO: &str = "auto";
const OPAQUE_BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Length {
    Px(f32),
    Percent(f32),
    Em(f32),
    Auto,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Value {
    Color([f32; 4]),
    Length(Length),
    Number(f32),
    Keyword(String),
}

impl Value {
    pub fn from_json(json: &Json, property: &str) -> Result<Self, Error> {
        match json {
            Json::Number(n) => Ok(Value::Number(n.as_f64().unwrap_or_default() as f32)),
            Json::String(s) if s == AUTO => Ok(Value::Length(Length::Auto)),
            Json::String(s) => Ok(Value::Keyword(s.clone())),
            Json::Object(map) => Self::from_object(map, property),
            _ => Err(Error::new(messages::bad_value(property))),
        }
    }

    fn from_object(map: &serde_json::Map<String, Json>, property: &str) -> Result<Self, Error> {
        let number = |key: &str| map.get(key).and_then(Json::as_f64).map(|v| v as f32);
        if let Some(rgba) = map.get("color").and_then(Json::as_array) {
            let mut color = OPAQUE_BLACK;
            for (slot, channel) in color.iter_mut().zip(rgba) {
                *slot = channel.as_f64().unwrap_or_default() as f32;
            }
            return Ok(Value::Color(color));
        }
        let length = if let Some(v) = number("px") {
            Length::Px(v)
        } else if let Some(v) = number("pct") {
            Length::Percent(v / 100.0)
        } else if let Some(v) = number("em") {
            Length::Em(v)
        } else {
            return Err(Error::new(messages::bad_value(property)));
        };
        Ok(Value::Length(length))
    }

    pub fn keyword(&self) -> &str {
        match self {
            Value::Keyword(k) => k,
            Value::Length(Length::Auto) => AUTO,
            _ => "",
        }
    }

    pub fn color(&self) -> Option<[f32; 4]> {
        match self {
            Value::Color(c) => Some(*c),
            _ => None,
        }
    }

    pub fn px(&self, em: f32) -> Option<f32> {
        match self {
            Value::Length(Length::Px(px)) => Some(*px),
            Value::Length(Length::Em(e)) => Some(e * em),
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn dimension(&self, em: f32) -> Option<Dimension> {
        match self {
            Value::Length(Length::Auto) => Some(Dimension::auto()),
            Value::Length(Length::Percent(p)) => Some(Dimension::percent(*p)),
            _ => self.absolute(em).map(Dimension::length),
        }
    }

    pub fn length_percentage_auto(&self, em: f32) -> Option<LengthPercentageAuto> {
        match self {
            Value::Length(Length::Auto) => Some(LengthPercentageAuto::auto()),
            Value::Length(Length::Percent(p)) => Some(LengthPercentageAuto::percent(*p)),
            _ => self.absolute(em).map(LengthPercentageAuto::length),
        }
    }

    pub fn length_percentage(&self, em: f32) -> Option<LengthPercentage> {
        match self {
            Value::Length(Length::Percent(p)) => Some(LengthPercentage::percent(*p)),
            _ => self.absolute(em).map(LengthPercentage::length),
        }
    }

    fn absolute(&self, em: f32) -> Option<f32> {
        match self {
            Value::Length(Length::Px(px)) => Some(*px),
            Value::Length(Length::Em(e)) => Some(e * em),
            Value::Number(n) if *n == 0.0 => Some(0.0),
            _ => None,
        }
    }
}
