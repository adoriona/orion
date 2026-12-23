use taffy::{Rect, Size};

use super::computed::ComputedStyle;
use super::grid;
use super::keywords::{self, lookup};
use super::motion::{ALL_PROPERTIES, Animatable, Easing, Translate};
use super::pictures;
use super::property::{Axis, Property, Side};
use super::sheet::Declaration;
use super::value::{Length, Value};

fn set<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

fn side<T>(rect: &mut Rect<T>, side: Side) -> &mut T {
    match side {
        Side::Top => &mut rect.top,
        Side::Right => &mut rect.right,
        Side::Bottom => &mut rect.bottom,
        Side::Left => &mut rect.left,
    }
}

fn axis<T>(size: &mut Size<T>, axis: Axis) -> &mut T {
    match axis {
        Axis::Width => &mut size.width,
        Axis::Height => &mut size.height,
    }
}

pub(super) fn apply(style: &mut ComputedStyle, declaration: &Declaration, em: f32) {
    let value = &declaration.value;
    let property = declaration.property;
    if !apply_flex(style, property, value, em)
        && !grid::apply(&mut style.layout, property, value, em)
    {
        apply_box(style, declaration.property, value, em);
        apply_paint(style, declaration.property, value, em);
    }
}

fn apply_flex(style: &mut ComputedStyle, property: Property, value: &Value, em: f32) -> bool {
    let layout = &mut style.layout;
    let keyword = value.keyword();
    match property {
        Property::Display => set(&mut layout.display, lookup(keywords::DISPLAY, keyword)),
        Property::Position => set(&mut layout.position, lookup(keywords::POSITION, keyword)),
        Property::FlexDirection => set(
            &mut layout.flex_direction,
            lookup(keywords::FLEX_DIRECTION, keyword),
        ),
        Property::FlexWrap => set(&mut layout.flex_wrap, lookup(keywords::FLEX_WRAP, keyword)),
        Property::JustifyContent => set(
            &mut layout.justify_content,
            lookup(keywords::ALIGN_CONTENT, keyword),
        ),
        Property::AlignItems => set(
            &mut layout.align_items,
            lookup(keywords::ALIGN_ITEMS, keyword),
        ),
        Property::AlignSelf => layout.align_self = lookup(keywords::ALIGN_ITEMS, keyword),
        Property::AlignContent => set(
            &mut layout.align_content,
            lookup(keywords::ALIGN_CONTENT, keyword),
        ),
        Property::FlexGrow => set(&mut layout.flex_grow, value.px(em)),
        Property::FlexShrink => set(&mut layout.flex_shrink, value.px(em)),
        Property::FlexBasis => set(&mut layout.flex_basis, value.dimension(em)),
        _ => return false,
    }
    true
}

fn apply_box(style: &mut ComputedStyle, property: Property, value: &Value, em: f32) {
    let layout = &mut style.layout;
    match property {
        Property::Size(a) => set(axis(&mut layout.size, a), value.dimension(em)),
        Property::MinSize(a) => set(
            axis(&mut layout.min_size, a),
            value.length_percentage_auto(em),
        ),
        Property::MaxSize(a) => set(
            axis(&mut layout.max_size, a),
            value.length_percentage_auto(em),
        ),
        Property::Margin(s) => set(
            side(&mut layout.margin, s),
            value.length_percentage_auto(em),
        ),
        Property::Padding(s) => set(side(&mut layout.padding, s), value.length_percentage(em)),
        Property::BorderWidth(s) => set(side(&mut layout.border, s), value.length_percentage(em)),
        Property::Inset(s) => set(side(&mut layout.inset, s), value.length_percentage_auto(em)),
        Property::Gap(a) => set(axis(&mut layout.gap, a), value.length_percentage(em)),
        Property::Overflow(Axis::Width) => set(
            &mut layout.overflow.x,
            lookup(keywords::OVERFLOW, value.keyword()),
        ),
        Property::Overflow(Axis::Height) => set(
            &mut layout.overflow.y,
            lookup(keywords::OVERFLOW, value.keyword()),
        ),
        _ => {}
    }
}

fn apply_paint(style: &mut ComputedStyle, property: Property, value: &Value, em: f32) {
    match property {
        Property::BackgroundColor => set(&mut style.background, value.color()),
        Property::Color => set(&mut style.color, value.color()),
        Property::BorderColor => {
            if let Some(color) = value.color() {
                style.border_colors = [color; 4];
            }
        }
        Property::BorderSideColor(s) => {
            set(&mut style.border_colors[s as usize], value.color());
        }
        Property::BorderRadius => set(&mut style.border_radius, value.px(em)),
        Property::FontFamily => {
            style.font_families = crate::text::families(value.items().iter().map(Value::keyword));
        }
        Property::FontWeight => set(&mut style.font_weight, value.px(em).map(|w| w as u16)),
        Property::LineHeight => set(&mut style.line_height, line_height(value, style.font_size)),
        Property::TextAlign => set(
            &mut style.text_align,
            lookup(keywords::TEXT_ALIGN, value.keyword()),
        ),
        Property::WhiteSpace => set(
            &mut style.white_space,
            lookup(keywords::WHITE_SPACE, value.keyword()),
        ),
        Property::TextOverflow => set(
            &mut style.text_overflow,
            lookup(keywords::TEXT_OVERFLOW, value.keyword()),
        ),
        Property::ZIndex => {
            style.z_index = match value {
                Value::Number(level) => Some(*level as i32),
                _ => None,
            };
        }
        Property::Direction => {
            if let Some(direction) = lookup(keywords::DIRECTION, value.keyword()) {
                style.direction = direction;
                style.layout.direction = direction.into();
            }
        }
        Property::Opacity => style.opacity = value.px(em).unwrap_or(1.0).clamp(0.0, 1.0),
        _ => apply_motion(style, property, value, em),
    }
}

fn apply_motion(style: &mut ComputedStyle, property: Property, value: &Value, em: f32) {
    let items = value.items();
    let transition = &mut style.transition;
    match property {
        Property::TransitionProperties => {
            transition.properties = items
                .iter()
                .filter_map(|item| match item.keyword() {
                    ALL_PROPERTIES => Some(None),
                    name => Animatable::parse(name).map(Some),
                })
                .collect();
        }
        Property::TransitionDuration => transition.durations = times(items),
        Property::TransitionDelay => transition.delays = times(items),
        Property::TransitionTimingFunction => {
            transition.easings = items
                .iter()
                .filter_map(|item| match item {
                    Value::Bezier(points) => Some(Easing(*points)),
                    _ => None,
                })
                .collect();
        }
        Property::Transform => {
            if let Value::Translate(axes) = value {
                style.translate = translate(axes, em);
            }
        }
        Property::ObjectViewBox
        | Property::Tint
        | Property::BorderImageSource
        | Property::BorderImageSlice
        | Property::BorderImageWidth => pictures::apply(style, property, value, em),
        _ => {}
    }
}

fn times(items: &[Value]) -> Vec<f32> {
    items
        .iter()
        .filter_map(|item| match item {
            Value::Time(ms) => Some(*ms),
            _ => None,
        })
        .collect()
}

fn translate(axes: &[Length; 2], em: f32) -> Translate {
    let mut out = Translate::default();
    for (axis, length) in axes.iter().enumerate() {
        match *length {
            Length::Px(px) => out.px[axis] = px,
            Length::Em(e) => out.px[axis] = e * em,
            Length::Percent(p) => out.fraction[axis] = p,
            Length::Auto => {}
        }
    }
    out
}

fn line_height(value: &Value, font_size: f32) -> Option<f32> {
    match value {
        Value::Number(n) => Some(*n),
        Value::Length(Length::Px(px)) => Some(px / font_size),
        Value::Length(Length::Em(em)) => Some(*em),
        _ => None,
    }
}
