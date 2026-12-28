#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
    Width,
    Height,
}

/// The longhands of `animation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AnimationPart {
    Name,
    Duration,
    Easing,
    Delay,
    Iterations,
    Direction,
    Fill,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GridEdge {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Property {
    Display,
    Position,
    FlexDirection,
    FlexWrap,
    JustifyContent,
    AlignItems,
    AlignSelf,
    AlignContent,
    FlexGrow,
    FlexShrink,
    FlexBasis,
    Size(Axis),
    MinSize(Axis),
    MaxSize(Axis),
    Margin(Side),
    Padding(Side),
    BorderWidth(Side),
    Inset(Side),
    Gap(Axis),
    BackgroundColor,
    Color,
    BorderColor,
    BorderSideColor(Side),
    BorderRadius,
    FontSize,
    FontFamily,
    FontWeight,
    LineHeight,
    LetterSpacing,
    TextAlign,
    Direction,
    Opacity,
    Overflow(Axis),
    TransitionProperties,
    TransitionDuration,
    TransitionTimingFunction,
    TransitionDelay,
    Animation(AnimationPart),
    Transform,
    TransformOrigin,
    ObjectViewBox,
    Tint,
    ImageRendering,
    BorderImageSource,
    BorderImageSlice,
    BorderImageWidth,
    ZIndex,
    WhiteSpace,
    PointerEvents,
    TextOverflow,
    GridTemplate(Axis),
    GridAuto(Axis),
    GridAutoFlow,
    GridLine(Axis, GridEdge),
    JustifyItems,
    JustifySelf,
}

const SINGLE: &[(&str, Property)] = &[
    ("display", Property::Display),
    ("position", Property::Position),
    ("flex-direction", Property::FlexDirection),
    ("flex-wrap", Property::FlexWrap),
    ("justify-content", Property::JustifyContent),
    ("align-items", Property::AlignItems),
    ("align-self", Property::AlignSelf),
    ("align-content", Property::AlignContent),
    ("flex-grow", Property::FlexGrow),
    ("flex-shrink", Property::FlexShrink),
    ("flex-basis", Property::FlexBasis),
    ("background-color", Property::BackgroundColor),
    ("color", Property::Color),
    ("border-color", Property::BorderColor),
    ("border-radius", Property::BorderRadius),
    ("font-size", Property::FontSize),
    ("font-family", Property::FontFamily),
    ("font-weight", Property::FontWeight),
    ("line-height", Property::LineHeight),
    ("letter-spacing", Property::LetterSpacing),
    ("text-align", Property::TextAlign),
    ("direction", Property::Direction),
    ("opacity", Property::Opacity),
    ("row-gap", Property::Gap(Axis::Height)),
    ("column-gap", Property::Gap(Axis::Width)),
    ("overflow-x", Property::Overflow(Axis::Width)),
    ("overflow-y", Property::Overflow(Axis::Height)),
    ("transition-property", Property::TransitionProperties),
    ("transition-duration", Property::TransitionDuration),
    (
        "transition-timing-function",
        Property::TransitionTimingFunction,
    ),
    ("transition-delay", Property::TransitionDelay),
    ("animation-name", Property::Animation(AnimationPart::Name)),
    (
        "animation-duration",
        Property::Animation(AnimationPart::Duration),
    ),
    (
        "animation-timing-function",
        Property::Animation(AnimationPart::Easing),
    ),
    ("animation-delay", Property::Animation(AnimationPart::Delay)),
    (
        "animation-iteration-count",
        Property::Animation(AnimationPart::Iterations),
    ),
    (
        "animation-direction",
        Property::Animation(AnimationPart::Direction),
    ),
    (
        "animation-fill-mode",
        Property::Animation(AnimationPart::Fill),
    ),
    (
        "animation-play-state",
        Property::Animation(AnimationPart::Paused),
    ),
    ("transform", Property::Transform),
    ("transform-origin", Property::TransformOrigin),
    ("object-view-box", Property::ObjectViewBox),
    ("-orion-tint", Property::Tint),
    ("image-rendering", Property::ImageRendering),
    ("border-image-source", Property::BorderImageSource),
    ("border-image-slice", Property::BorderImageSlice),
    ("border-image-width", Property::BorderImageWidth),
    ("z-index", Property::ZIndex),
    ("white-space", Property::WhiteSpace),
    ("pointer-events", Property::PointerEvents),
    ("text-overflow", Property::TextOverflow),
    ("grid-template-columns", Property::GridTemplate(Axis::Width)),
    ("grid-template-rows", Property::GridTemplate(Axis::Height)),
    ("grid-auto-columns", Property::GridAuto(Axis::Width)),
    ("grid-auto-rows", Property::GridAuto(Axis::Height)),
    ("grid-auto-flow", Property::GridAutoFlow),
    (
        "grid-column-start",
        Property::GridLine(Axis::Width, GridEdge::Start),
    ),
    (
        "grid-column-end",
        Property::GridLine(Axis::Width, GridEdge::End),
    ),
    (
        "grid-row-start",
        Property::GridLine(Axis::Height, GridEdge::Start),
    ),
    (
        "grid-row-end",
        Property::GridLine(Axis::Height, GridEdge::End),
    ),
    ("justify-items", Property::JustifyItems),
    ("justify-self", Property::JustifySelf),
];

const SIDES: &[(&str, Side)] = &[
    ("top", Side::Top),
    ("right", Side::Right),
    ("bottom", Side::Bottom),
    ("left", Side::Left),
];

const AXES: &[(&str, Axis)] = &[("width", Axis::Width), ("height", Axis::Height)];

fn find<T: Copy>(table: &[(&str, T)], name: &str) -> Option<T> {
    table
        .iter()
        .find(|(key, _)| *key == name)
        .map(|&(_, value)| value)
}

impl Property {
    pub fn from_name(name: &str) -> Option<Self> {
        find(SINGLE, name)
            .or_else(|| Self::per_side(name))
            .or_else(|| Self::per_axis(name))
    }

    fn per_side(name: &str) -> Option<Self> {
        if let Some(side) = name.strip_prefix("margin-") {
            return find(SIDES, side).map(Property::Margin);
        }
        if let Some(side) = name.strip_prefix("padding-") {
            return find(SIDES, side).map(Property::Padding);
        }
        if let Some(border) = name.strip_prefix("border-") {
            let side = |suffix| find(SIDES, border.strip_suffix(suffix)?);
            return side("-width")
                .map(Property::BorderWidth)
                .or_else(|| side("-color").map(Property::BorderSideColor));
        }
        find(SIDES, name).map(Property::Inset)
    }

    fn per_axis(name: &str) -> Option<Self> {
        if let Some(axis) = name.strip_prefix("min-") {
            return find(AXES, axis).map(Property::MinSize);
        }
        if let Some(axis) = name.strip_prefix("max-") {
            return find(AXES, axis).map(Property::MaxSize);
        }
        find(AXES, name).map(Property::Size)
    }
}
