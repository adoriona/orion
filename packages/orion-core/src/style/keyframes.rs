use std::rc::Rc;

use serde_json::Value as Json;

use super::apply::apply;
use super::computed::ComputedStyle;
use super::keywords::{self, lookup};
use super::motion::{AnimValue, Animatable, Easing, cycled, easings, times};
use super::property::{AnimationPart, Property};
use super::sheet::{Declaration, StyleSheet, array, declarations};
use super::value::Value;
use crate::error::Error;
use crate::messages;

const KEYFRAMES: &str = "keyframes";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Direction {
    /// The first time goes from the end to the start.
    pub reverse: bool,
    /// Each time goes the opposite way to the one before.
    pub alternate: bool,
}

/// Whether the first keyframe shows during the delay, and the last one after the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Fill {
    pub before: bool,
    pub after: bool,
}

/// One item of `animation`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Animation {
    pub name: Rc<str>,
    pub duration: f32,
    pub delay: f32,
    pub easing: Easing,
    pub iterations: f32,
    pub direction: Direction,
    pub fill: Fill,
    pub paused: bool,
}

/// The `animation-*` lists, matched one to one when they are read.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct AnimationLists {
    names: Vec<Rc<str>>,
    durations: Vec<f32>,
    delays: Vec<f32>,
    easings: Vec<Easing>,
    iterations: Vec<f32>,
    directions: Vec<Direction>,
    fills: Vec<Fill>,
    paused: Vec<bool>,
}

impl AnimationLists {
    pub(super) fn set(&mut self, part: AnimationPart, items: &[Value]) {
        fn each<T: Copy>(items: &[Value], table: &[(&str, T)]) -> Vec<T> {
            let found = items.iter().map(|item| lookup(table, item.keyword()));
            found.flatten().collect()
        }
        match part {
            AnimationPart::Name => {
                self.names = items.iter().map(|item| item.keyword().into()).collect();
            }
            AnimationPart::Duration => self.durations = times(items),
            AnimationPart::Delay => self.delays = times(items),
            AnimationPart::Easing => self.easings = easings(items),
            AnimationPart::Iterations => {
                let counts = items.iter().map(|item| item.px(0.0));
                self.iterations = counts.map(|n| n.unwrap_or(f32::INFINITY)).collect();
            }
            AnimationPart::Direction => self.directions = each(items, keywords::PLAY_DIRECTION),
            AnimationPart::Fill => self.fills = each(items, keywords::FILL),
            AnimationPart::Paused => self.paused = each(items, keywords::PLAY_STATE),
        }
    }

    pub fn each(&self) -> impl Iterator<Item = Animation> {
        self.names.iter().enumerate().map(|(i, name)| Animation {
            name: Rc::clone(name),
            duration: cycled(&self.durations, i, 0.0).max(0.0),
            delay: cycled(&self.delays, i, 0.0),
            easing: cycled(&self.easings, i, Easing::EASE),
            iterations: cycled(&self.iterations, i, 1.0).max(0.0),
            direction: cycled(&self.directions, i, Direction::default()),
            fill: cycled(&self.fills, i, Fill::default()),
            paused: cycled(&self.paused, i, false),
        })
    }
}

#[derive(Debug, Clone)]
struct Keyframe {
    offset: f32,
    /// How it goes on to the next one; the animation's own easing when it has none.
    easing: Option<Easing>,
    declarations: Vec<Declaration>,
}

/// One `@keyframes`, its frames in order.
#[derive(Debug, Clone)]
pub(crate) struct Keyframes {
    name: String,
    frames: Vec<Keyframe>,
}

#[derive(Debug, Clone)]
pub(crate) struct Stop {
    pub offset: f32,
    pub easing: Option<Easing>,
    pub value: AnimValue,
}

/// The way of one property through an animation, from offset 0 to 1.
#[derive(Debug, Clone)]
pub(crate) struct Track {
    pub property: Animatable,
    pub stops: Vec<Stop>,
}

impl Keyframe {
    fn from_json(json: &Json) -> Result<Self, Error> {
        let number = json.get("offset").and_then(Json::as_f64);
        let offset = number.ok_or_else(|| Error::new(messages::KEYFRAME_OFFSET))? as f32;
        let easing = match json.get("easing") {
            Some(easing) => {
                let easing = Value::from_json(easing, "animation-timing-function")?;
                easings(easing.items()).first().copied()
            }
            None => None,
        };
        Ok(Self {
            offset,
            easing,
            declarations: declarations(json)?,
        })
    }

    /// Its value for a property, over the style the element has without the animation.
    fn value(&self, property: Animatable, base: &ComputedStyle) -> Option<AnimValue> {
        let own = |d: &&Declaration| Animatable::of(d.property) == Some(property);
        let mut declarations = self.declarations.iter().filter(own).peekable();
        declarations.peek()?;
        let mut style = base.clone();
        for declaration in declarations {
            apply(&mut style, declaration, base.font_size);
        }
        Some(property.read(&style))
    }
}

impl Keyframes {
    fn from_json(json: &Json) -> Result<Self, Error> {
        let name = json.get("name").and_then(Json::as_str);
        let frames = array(json, "frames", messages::KEYFRAMES_SHAPE)?;
        let frames: Result<Vec<Keyframe>, Error> = frames.iter().map(Keyframe::from_json).collect();
        let mut frames = frames?;
        frames.sort_by(|a, b| a.offset.total_cmp(&b.offset));
        Ok(Self {
            name: name.unwrap_or_default().to_owned(),
            frames,
        })
    }

    pub(super) fn all_from_json(sheet: &Json) -> Result<Vec<Self>, Error> {
        let list = sheet.get(KEYFRAMES).and_then(Json::as_array);
        list.into_iter().flatten().map(Self::from_json).collect()
    }

    /// The last one with that name wins, as in CSS.
    pub fn find<'a>(sheets: &'a [(String, StyleSheet)], name: &str) -> Option<&'a Self> {
        let all = sheets.iter().flat_map(|(_, sheet)| &sheet.keyframes);
        all.rev().find(|keyframes| keyframes.name == name)
    }

    /// Where a property is missing at 0 or 1, the style of the element fills in.
    pub fn tracks(&self, base: &ComputedStyle) -> Vec<Track> {
        let mut tracks = Vec::new();
        for property in Animatable::EVERY {
            let stop = |frame: &Keyframe| {
                Some(Stop {
                    offset: frame.offset,
                    easing: frame.easing,
                    value: frame.value(property, base)?,
                })
            };
            let mut stops: Vec<Stop> = self.frames.iter().filter_map(stop).collect();
            if stops.is_empty() {
                continue;
            }
            let own = |offset| Stop {
                offset,
                easing: None,
                value: property.read(base),
            };
            if stops[0].offset > 0.0 {
                stops.insert(0, own(0.0));
            }
            if stops[stops.len() - 1].offset < 1.0 {
                stops.push(own(1.0));
            }
            tracks.push(Track { property, stops });
        }
        tracks
    }
}

impl Track {
    pub fn at(&self, progress: f32, easing: Easing) -> AnimValue {
        let next = self.stops.partition_point(|stop| stop.offset <= progress);
        let from = &self.stops[next.max(1) - 1];
        let Some(to) = self.stops.get(next) else {
            return from.value.clone();
        };
        let along = (progress - from.offset) / (to.offset - from.offset);
        let eased = from.easing.unwrap_or(easing).at(along);
        from.value.mix(&to.value, eased)
    }
}

pub(super) fn apply_animation(style: &mut ComputedStyle, property: Property, value: &Value) {
    if let Property::Animation(part) = property {
        let lists = style.animation.get_or_insert_default();
        Rc::make_mut(lists).set(part, value.items());
    }
}
