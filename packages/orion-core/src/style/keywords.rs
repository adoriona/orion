use taffy::{
    AlignContent, AlignItems, Display, FlexDirection, FlexWrap, GridAutoFlow, Overflow, Position,
};

use super::computed::{TextAlign, TextOverflow};
use super::keyframes::{Direction as PlayDirection, Fill};
use crate::text::{Direction, WhiteSpace};

pub(super) const DISPLAY: &[(&str, Display)] = &[
    ("block", Display::Block),
    ("flex", Display::Flex),
    ("grid", Display::Grid),
    ("none", Display::None),
];

pub(super) const POSITION: &[(&str, Position)] = &[
    ("relative", Position::Relative),
    ("absolute", Position::Absolute),
];

pub(super) const FLEX_DIRECTION: &[(&str, FlexDirection)] = &[
    ("row", FlexDirection::Row),
    ("column", FlexDirection::Column),
    ("row-reverse", FlexDirection::RowReverse),
    ("column-reverse", FlexDirection::ColumnReverse),
];

pub(super) const FLEX_WRAP: &[(&str, FlexWrap)] = &[
    ("nowrap", FlexWrap::NoWrap),
    ("wrap", FlexWrap::Wrap),
    ("wrap-reverse", FlexWrap::WrapReverse),
];

pub(super) const ALIGN_ITEMS: &[(&str, AlignItems)] = &[
    ("normal", AlignItems::NORMAL),
    ("flex-start", AlignItems::FLEX_START),
    ("start", AlignItems::START),
    ("flex-end", AlignItems::FLEX_END),
    ("end", AlignItems::END),
    ("center", AlignItems::CENTER),
    ("baseline", AlignItems::BASELINE),
    ("stretch", AlignItems::STRETCH),
];

pub(super) const ALIGN_CONTENT: &[(&str, AlignContent)] = &[
    ("normal", AlignContent::NORMAL),
    ("flex-start", AlignContent::FLEX_START),
    ("start", AlignContent::START),
    ("flex-end", AlignContent::FLEX_END),
    ("end", AlignContent::END),
    ("center", AlignContent::CENTER),
    ("stretch", AlignContent::STRETCH),
    ("space-between", AlignContent::SPACE_BETWEEN),
    ("space-around", AlignContent::SPACE_AROUND),
    ("space-evenly", AlignContent::SPACE_EVENLY),
];

pub(super) const TEXT_ALIGN: &[(&str, TextAlign)] = &[
    ("left", TextAlign::Left),
    ("start", TextAlign::Start),
    ("center", TextAlign::Center),
    ("right", TextAlign::Right),
    ("end", TextAlign::End),
];

pub(super) const OVERFLOW: &[(&str, Overflow)] = &[
    ("visible", Overflow::Visible),
    ("clip", Overflow::Clip),
    ("hidden", Overflow::Hidden),
    ("scroll", Overflow::Scroll),
    ("auto", Overflow::Scroll),
];

pub(super) const GRID_FLOW: &[(&str, GridAutoFlow)] = &[
    ("row", GridAutoFlow::Row),
    ("column", GridAutoFlow::Column),
    ("row dense", GridAutoFlow::RowDense),
    ("column dense", GridAutoFlow::ColumnDense),
];

pub(super) const POINTER_EVENTS: &[(&str, bool)] = &[("auto", true), ("none", false)];

pub(super) const IMAGE_RENDERING: &[(&str, bool)] = &[("auto", false), ("pixelated", true)];

pub(super) const WHITE_SPACE: &[(&str, WhiteSpace)] = &[
    ("normal", WhiteSpace::NORMAL),
    ("nowrap", WhiteSpace::NOWRAP),
    ("pre", WhiteSpace::PRE),
    ("pre-wrap", WhiteSpace::PRE_WRAP),
    ("pre-line", WhiteSpace::PRE_LINE),
];

pub(super) const TEXT_OVERFLOW: &[(&str, TextOverflow)] = &[
    ("clip", TextOverflow::Clip),
    ("ellipsis", TextOverflow::Ellipsis),
];

const fn play(reverse: bool, alternate: bool) -> PlayDirection {
    PlayDirection { reverse, alternate }
}

pub(super) const PLAY_DIRECTION: &[(&str, PlayDirection)] = &[
    ("normal", play(false, false)),
    ("reverse", play(true, false)),
    ("alternate", play(false, true)),
    ("alternate-reverse", play(true, true)),
];

const fn fill(before: bool, after: bool) -> Fill {
    Fill { before, after }
}

pub(super) const FILL: &[(&str, Fill)] = &[
    ("none", fill(false, false)),
    ("forwards", fill(false, true)),
    ("backwards", fill(true, false)),
    ("both", fill(true, true)),
];

pub(super) const PLAY_STATE: &[(&str, bool)] = &[("running", false), ("paused", true)];

pub(super) const DIRECTION: &[(&str, Direction)] =
    &[("ltr", Direction::Ltr), ("rtl", Direction::Rtl)];

pub(super) fn lookup<T: Copy>(table: &[(&str, T)], keyword: &str) -> Option<T> {
    table
        .iter()
        .find(|(name, _)| *name == keyword)
        .map(|&(_, value)| value)
}
