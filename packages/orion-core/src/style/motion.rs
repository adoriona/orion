use super::computed::ComputedStyle;
use super::property::Property;
use super::transform::Transform;
use super::value::Value;

const SOLVE_STEPS: u32 = 24;
const SOLVE_EPSILON: f32 = 1e-5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Animatable {
    Opacity,
    Color,
    BackgroundColor,
    BorderColor,
    Transform,
    Tint,
}

pub(super) const ALL_PROPERTIES: &str = "all";

const ANIMATABLE: &[(&str, Animatable)] = &[
    ("opacity", Animatable::Opacity),
    ("color", Animatable::Color),
    ("background-color", Animatable::BackgroundColor),
    ("border-color", Animatable::BorderColor),
    ("transform", Animatable::Transform),
    ("-orion-tint", Animatable::Tint),
];

impl Animatable {
    pub const EVERY: [Animatable; 6] = [
        Animatable::Opacity,
        Animatable::Color,
        Animatable::BackgroundColor,
        Animatable::BorderColor,
        Animatable::Transform,
        Animatable::Tint,
    ];

    pub(super) fn parse(name: &str) -> Option<Self> {
        ANIMATABLE
            .iter()
            .find(|(key, _)| *key == name)
            .map(|&(_, property)| property)
    }

    pub(super) fn of(property: Property) -> Option<Self> {
        match property {
            Property::Opacity => Some(Animatable::Opacity),
            Property::Color => Some(Animatable::Color),
            Property::BackgroundColor => Some(Animatable::BackgroundColor),
            Property::BorderColor => Some(Animatable::BorderColor),
            Property::Transform => Some(Animatable::Transform),
            Property::Tint => Some(Animatable::Tint),
            _ => None,
        }
    }

    pub fn inherited(self) -> bool {
        self == Animatable::Color
    }

    pub fn read(self, style: &ComputedStyle) -> AnimValue {
        match self {
            Animatable::Opacity => AnimValue::Number(style.opacity),
            Animatable::Color => AnimValue::Color(style.color),
            Animatable::BackgroundColor => AnimValue::Color(style.background),
            Animatable::BorderColor => AnimValue::Borders(style.border_colors),
            Animatable::Transform => AnimValue::Transform(style.transform.clone()),
            Animatable::Tint => AnimValue::Color(style.tint),
        }
    }

    pub fn write(self, style: &mut ComputedStyle, value: AnimValue) {
        match (self, value) {
            (Animatable::Opacity, AnimValue::Number(n)) => style.opacity = n.clamp(0.0, 1.0),
            (Animatable::Color, AnimValue::Color(c)) => style.color = c,
            (Animatable::BackgroundColor, AnimValue::Color(c)) => style.background = c,
            (Animatable::BorderColor, AnimValue::Borders(c)) => style.border_colors = c,
            (Animatable::Transform, AnimValue::Transform(t)) => style.transform = t,
            (Animatable::Tint, AnimValue::Color(c)) => style.tint = c,
            _ => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AnimValue {
    Number(f32),
    Color([f32; 4]),
    Borders([[f32; 4]; 4]),
    Transform(Transform),
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix_colors(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let alpha = lerp(a[3], b[3], t);
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let mut out = [0.0, 0.0, 0.0, alpha];
    for channel in 0..3 {
        out[channel] = lerp(a[channel] * a[3], b[channel] * b[3], t) / alpha;
    }
    out
}

impl AnimValue {
    pub fn mix(&self, to: &AnimValue, t: f32) -> AnimValue {
        match (self, to) {
            (AnimValue::Number(a), AnimValue::Number(b)) => AnimValue::Number(lerp(*a, *b, t)),
            (AnimValue::Color(a), AnimValue::Color(b)) => AnimValue::Color(mix_colors(*a, *b, t)),
            (AnimValue::Borders(a), AnimValue::Borders(b)) => {
                AnimValue::Borders([0, 1, 2, 3].map(|side| mix_colors(a[side], b[side], t)))
            }
            (AnimValue::Transform(a), AnimValue::Transform(b)) => AnimValue::Transform(a.mix(b, t)),
            (_, to) => to.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Easing(pub [f32; 4]);

impl Easing {
    pub const EASE: Easing = Easing([0.25, 0.1, 0.25, 1.0]);

    pub fn at(self, x: f32) -> f32 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let [x1, y1, x2, y2] = self.0;
        let curve = |a: f32, b: f32, t: f32| {
            let u = 1.0 - t;
            3.0 * a * u * u * t + 3.0 * b * u * t * t + t * t * t
        };
        let (mut low, mut high, mut t) = (0.0, 1.0, x);
        for _ in 0..SOLVE_STEPS {
            let found = curve(x1, x2, t);
            if (found - x).abs() < SOLVE_EPSILON {
                break;
            }
            if found < x {
                low = t;
            } else {
                high = t;
            }
            t = (low + high) / 2.0;
        }
        curve(y1, y2, t)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Timing {
    pub duration: f32,
    pub delay: f32,
    pub easing: Easing,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TransitionSpec {
    pub properties: Vec<Option<Animatable>>,
    pub durations: Vec<f32>,
    pub delays: Vec<f32>,
    pub easings: Vec<Easing>,
}

impl Default for TransitionSpec {
    fn default() -> Self {
        Self {
            properties: vec![None],
            durations: vec![0.0],
            delays: vec![0.0],
            easings: vec![Easing::EASE],
        }
    }
}

pub(super) fn times(items: &[Value]) -> Vec<f32> {
    items
        .iter()
        .filter_map(|item| match item {
            Value::Time(ms) => Some(*ms),
            _ => None,
        })
        .collect()
}

pub(super) fn easings(items: &[Value]) -> Vec<Easing> {
    items
        .iter()
        .filter_map(|item| match item {
            Value::Bezier(points) => Some(Easing(*points)),
            _ => None,
        })
        .collect()
}

pub(super) fn cycled<T: Copy>(list: &[T], index: usize, fallback: T) -> T {
    if list.is_empty() {
        fallback
    } else {
        list[index % list.len()]
    }
}

impl TransitionSpec {
    pub fn timing(&self, property: Animatable) -> Option<Timing> {
        let index = self
            .properties
            .iter()
            .rposition(|p| p.is_none_or(|p| p == property))?;
        let timing = Timing {
            duration: cycled(&self.durations, index, 0.0).max(0.0),
            delay: cycled(&self.delays, index, 0.0),
            easing: cycled(&self.easings, index, Easing::EASE),
        };
        (timing.duration > 0.0 || timing.delay > 0.0).then_some(timing)
    }
}
