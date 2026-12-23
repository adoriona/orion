use std::rc::Rc;

use super::computed::ComputedStyle;
use super::property::Property;
use super::value::{Length, Value};

const FILL: &str = "fill";

/// A distance along one side of a picture: pixels of the picture plus a part of its size.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Offset {
    pub px: f32,
    pub fraction: f32,
}

impl Offset {
    pub fn of(self, size: f32) -> f32 {
        self.px + self.fraction * size
    }
}

/// `object-view-box`: the piece of the picture an `<img>` shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ViewBox {
    pub origin: [Offset; 2],
    pub size: [Offset; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FrameWidth {
    /// Times the border width of that side.
    Borders(f32),
    Px(f32),
    /// The size of the slice, in pixels of the picture.
    Slice,
}

/// `border-image`, sides in CSS order: top, right, bottom, left.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BorderImage {
    pub source: Option<Rc<str>>,
    pub slices: [Offset; 4],
    pub fill: bool,
    pub widths: [FrameWidth; 4],
}

impl Default for BorderImage {
    fn default() -> Self {
        let whole = Offset {
            px: 0.0,
            fraction: 1.0,
        };
        Self {
            source: None,
            slices: [whole; 4],
            fill: false,
            widths: [FrameWidth::Borders(1.0); 4],
        }
    }
}

fn slice(value: &Value) -> Offset {
    match value {
        Value::Length(Length::Percent(fraction)) => Offset {
            px: 0.0,
            fraction: *fraction,
        },
        value => Offset {
            px: value.px(0.0).unwrap_or_default(),
            fraction: 0.0,
        },
    }
}

fn width(value: &Value, em: f32) -> FrameWidth {
    match value {
        Value::Length(Length::Auto) => FrameWidth::Slice,
        Value::Number(times) => FrameWidth::Borders(*times),
        value => FrameWidth::Px(value.px(em).unwrap_or_default()),
    }
}

fn sides<T: Copy>(items: &[Value], fallback: [T; 4], parse: impl Fn(&Value) -> T) -> [T; 4] {
    let mut out = fallback;
    for (slot, item) in out.iter_mut().zip(items) {
        *slot = parse(item);
    }
    out
}

pub(super) fn apply(style: &mut ComputedStyle, property: Property, value: &Value, em: f32) {
    match property {
        Property::Tint => style.tint = value.color().unwrap_or(style.tint),
        Property::ObjectViewBox => {
            style.view_box = match value {
                Value::ViewBox(view_box) => Some(*view_box),
                _ => None,
            };
        }
        _ => {
            let image = Rc::make_mut(style.border_image.get_or_insert_default());
            apply_border_image(image, property, value, em);
        }
    }
}

fn apply_border_image(image: &mut BorderImage, property: Property, value: &Value, em: f32) {
    match property {
        Property::BorderImageSource => {
            image.source = match value {
                Value::Url(url) => Some(Rc::clone(url)),
                _ => None,
            };
        }
        Property::BorderImageSlice => {
            let items = value.items();
            image.slices = sides(items, image.slices, slice);
            image.fill = items.iter().any(|item| item.keyword() == FILL);
        }
        Property::BorderImageWidth => {
            image.widths = sides(value.items(), image.widths, |item| width(item, em));
        }
        _ => {}
    }
}
