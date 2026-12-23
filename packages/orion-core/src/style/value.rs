use std::rc::Rc;

use serde_json::Value as Json;
use taffy::{Dimension, LengthPercentage, LengthPercentageAuto};

use super::pictures::{Offset, ViewBox};
use crate::error::Error;
use crate::messages;

const AUTO: &str = "auto";
const LIST: &str = "list";
const MS: &str = "ms";
const BEZIER: &str = "bezier";
const TRANSLATE: &str = "translate";
const URL: &str = "url";
const VIEW_BOX: &str = "view_box";
const FRACTION: &str = "fr";
const CALL: &str = "call";
const PERCENT: f32 = 100.0;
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
    Time(f32),
    Bezier([f32; 4]),
    Translate([Length; 2]),
    Url(Rc<str>),
    ViewBox(ViewBox),
    /// A share of the free space of a grid, `fr`.
    Fraction(f32),
    Call(String, Vec<Value>),
    List(Vec<Value>),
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
        if let Some(items) = map.get(LIST).and_then(Json::as_array) {
            return items
                .iter()
                .map(|item| Self::from_json(item, property))
                .collect::<Result<_, _>>()
                .map(Value::List);
        }
        if let Some([name, args @ ..]) = map.get(CALL).and_then(Json::as_array).map(Vec::as_slice) {
            let args = args.iter().map(|arg| Self::from_json(arg, property));
            let name = name.as_str().unwrap_or_default().to_owned();
            return Ok(Value::Call(name, args.collect::<Result<_, _>>()?));
        }
        if let Some(share) = number(FRACTION) {
            return Ok(Value::Fraction(share));
        }
        if let Some(ms) = number(MS) {
            return Ok(Value::Time(ms));
        }
        if let Some(points) = map.get(BEZIER).and_then(Json::as_array) {
            return numbers(points)
                .map(Value::Bezier)
                .ok_or_else(|| Error::new(messages::bad_value(property)));
        }
        if let Some(axes) = map.get(TRANSLATE).and_then(Json::as_array) {
            return translate(axes, property);
        }
        if let Some(url) = map.get(URL).and_then(Json::as_str) {
            return Ok(Value::Url(url.into()));
        }
        if let Some(sides) = map.get(VIEW_BOX).and_then(Json::as_array) {
            return view_box(sides)
                .map(Value::ViewBox)
                .ok_or_else(|| Error::new(messages::bad_value(property)));
        }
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
            Length::Percent(v / PERCENT)
        } else if let Some(v) = number("em") {
            Length::Em(v)
        } else {
            return Err(Error::new(messages::bad_value(property)));
        };
        Ok(Value::Length(length))
    }

    pub fn items(&self) -> &[Value] {
        match self {
            Value::List(items) => items,
            _ => std::slice::from_ref(self),
        }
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

fn numbers<const N: usize>(items: &[Json]) -> Option<[f32; N]> {
    let values: Vec<f32> = items
        .iter()
        .map(|v| v.as_f64().map(|v| v as f32))
        .collect::<Option<_>>()?;
    values.try_into().ok()
}

fn view_box(sides: &[Json]) -> Option<ViewBox> {
    let offsets: Vec<Offset> = sides
        .iter()
        .map(|side| {
            let [px, percent] = numbers(side.as_array()?)?;
            Some(Offset {
                px,
                fraction: percent / PERCENT,
            })
        })
        .collect::<Option<_>>()?;
    let [x, y, width, height] = offsets.try_into().ok()?;
    Some(ViewBox {
        origin: [x, y],
        size: [width, height],
    })
}

fn translate(axes: &[Json], property: &str) -> Result<Value, Error> {
    let lengths: Vec<Length> = axes
        .iter()
        .map(|axis| match Value::from_json(axis, property)? {
            Value::Length(length) if length != Length::Auto => Ok(length),
            _ => Err(Error::new(messages::bad_value(property))),
        })
        .collect::<Result<_, _>>()?;
    lengths
        .try_into()
        .map(Value::Translate)
        .map_err(|_| Error::new(messages::bad_value(property)))
}
