use taffy::prelude::*;
use taffy::{GridTemplateRepetition, LengthPercentage, RepetitionCount, TrackSizingFunction};

use super::keywords::{self, lookup};
use super::property::{Axis, GridEdge, Property};
use super::value::{Length, Value};

const AUTO: &str = "auto";
const MIN_CONTENT: &str = "min-content";
const MAX_CONTENT: &str = "max-content";
const MINMAX: &str = "minmax";
const FIT_CONTENT: &str = "fit-content";
const REPEAT: &str = "repeat";
const SPAN: &str = "span";
const REPETITIONS: &[(&str, RepetitionCount)] = &[
    ("auto-fill", RepetitionCount::AutoFill),
    ("auto-fit", RepetitionCount::AutoFit),
];

/// Sizes that a track, and each end of a `minmax()`, have in common.
fn keyword_or_length<T>(value: &Value, em: f32) -> T
where
    T: TaffyAuto + TaffyMinContent + TaffyMaxContent + FromLength + FromPercent,
{
    match value {
        Value::Length(Length::Percent(fraction)) => percent(*fraction),
        value => match value.keyword() {
            AUTO => auto(),
            MIN_CONTENT => min_content(),
            MAX_CONTENT => max_content(),
            _ => length(value.px(em).unwrap_or_default()),
        },
    }
}

fn track(value: &Value, em: f32) -> TrackSizingFunction {
    match value {
        Value::Fraction(share) => fr(*share),
        Value::Call(name, args) => match (name.as_str(), args.as_slice()) {
            (MINMAX, [min, max]) => minmax(
                keyword_or_length(min, em),
                match max {
                    Value::Fraction(share) => fr(*share),
                    max => keyword_or_length(max, em),
                },
            ),
            (FIT_CONTENT, [limit]) => fit_content(
                limit
                    .length_percentage(em)
                    .unwrap_or(LengthPercentage::ZERO),
            ),
            _ => auto(),
        },
        value => keyword_or_length(value, em),
    }
}

fn tracks(value: &Value, em: f32) -> Vec<TrackSizingFunction> {
    value.items().iter().map(|item| track(item, em)).collect()
}

fn component(value: &Value, em: f32) -> GridTemplateComponent<String> {
    let Value::Call(name, args) = value else {
        return GridTemplateComponent::Single(track(value, em));
    };
    match (name.as_str(), args.as_slice()) {
        (REPEAT, [count, list]) => GridTemplateComponent::Repeat(GridTemplateRepetition {
            count: lookup(REPETITIONS, count.keyword())
                .unwrap_or_else(|| RepetitionCount::Count(count.px(em).unwrap_or(1.0) as u16)),
            tracks: tracks(list, em),
            line_names: Vec::new(),
        }),
        _ => GridTemplateComponent::Single(track(value, em)),
    }
}

fn placement(value: &Value) -> GridPlacement {
    match value {
        Value::Number(index) => line(*index as i16),
        Value::Call(name, args) if name == SPAN => {
            let count = args.first().and_then(|count| count.px(0.0));
            span(count.unwrap_or(1.0) as u16)
        }
        _ => auto(),
    }
}

pub(super) fn apply(layout: &mut Style, property: Property, value: &Value, em: f32) -> bool {
    match property {
        Property::GridTemplate(axis) => {
            let list = value
                .items()
                .iter()
                .map(|item| component(item, em))
                .collect();
            match axis {
                Axis::Width => layout.grid_template_columns = list,
                Axis::Height => layout.grid_template_rows = list,
            }
        }
        Property::GridAuto(Axis::Width) => layout.grid_auto_columns = tracks(value, em),
        Property::GridAuto(Axis::Height) => layout.grid_auto_rows = tracks(value, em),
        Property::GridAutoFlow => {
            layout.grid_auto_flow =
                lookup(keywords::GRID_FLOW, value.keyword()).unwrap_or(layout.grid_auto_flow);
        }
        Property::GridLine(axis, edge) => {
            let lines = match axis {
                Axis::Width => &mut layout.grid_column,
                Axis::Height => &mut layout.grid_row,
            };
            match edge {
                GridEdge::Start => lines.start = placement(value),
                GridEdge::End => lines.end = placement(value),
            }
        }
        Property::JustifyItems => {
            layout.justify_items =
                lookup(keywords::ALIGN_ITEMS, value.keyword()).unwrap_or(layout.justify_items);
        }
        Property::JustifySelf => {
            layout.justify_self = lookup(keywords::ALIGN_ITEMS, value.keyword());
        }
        _ => return false,
    }
    true
}
