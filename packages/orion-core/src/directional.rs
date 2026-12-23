use crate::Ui;
use crate::dom::{Document, NodeKey};
use crate::focus::{Action, attribute, element, focusables};
use crate::input::chain;

const ORTHOGONAL_WEIGHT: f32 = 2.0;
const ALIGNMENT_WEIGHT: f32 = 0.1;
const AHEAD_EPSILON: f32 = 0.5;

/// On a container: the arrows go round inside it instead of stopping at its ends.
const ATTR_WRAP: &str = "data-focus-wrap";
const WRAP_VERTICAL: &str = "vertical";
const WRAP_HORIZONTAL: &str = "horizontal";

#[derive(Clone, Copy)]
struct Span {
    start: f32,
    end: f32,
    cross_start: f32,
    cross_end: f32,
}

fn project(b: [f32; 4], action: Action) -> Span {
    let (x0, y0, x1, y1) = (b[0], b[1], b[0] + b[2], b[1] + b[3]);
    let (start, end, cross_start, cross_end) = match action {
        Action::Down => (y0, y1, x0, x1),
        Action::Up => (-y1, -y0, x0, x1),
        Action::Right => (x0, x1, y0, y1),
        _ => (-x1, -x0, y0, y1),
    };
    Span {
        start,
        end,
        cross_start,
        cross_end,
    }
}

fn score(from: &Span, to: &Span) -> Option<(bool, f32)> {
    let center = |s: &Span| (s.start + s.end) * 0.5;
    let cross_center = |s: &Span| (s.cross_start + s.cross_end) * 0.5;
    if center(to) <= center(from) + AHEAD_EPSILON || to.end <= from.end {
        return None;
    }
    let gap = (to.start - from.end).max(0.0);
    let overlap = to.cross_end.min(from.cross_end) - to.cross_start.max(from.cross_start);
    let alignment = (cross_center(to) - cross_center(from)).abs();
    let value = gap + ORTHOGONAL_WEIGHT * (-overlap).max(0.0) + ALIGNMENT_WEIGHT * alignment;
    Some((overlap <= 0.0, value))
}

impl Span {
    /// The same box, moved to end just before `start`.
    fn before(self, start: f32) -> Self {
        let back = self.end - start + 2.0 * AHEAD_EPSILON;
        Self {
            start: self.start - back,
            end: self.end - back,
            ..self
        }
    }
}

/// Off to one side, and how far.
type Score = (bool, f32);

fn nearest(from: &Span, boxes: &[(NodeKey, Span)]) -> Option<(Score, NodeKey)> {
    let ahead = boxes
        .iter()
        .filter_map(|(key, to)| Some((score(from, to)?, *key)));
    ahead.min_by(|(a, _), (b, _)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
}

fn wraps(doc: &Document, key: NodeKey, action: Action) -> bool {
    let other_axis = match action {
        Action::Up | Action::Down => WRAP_HORIZONTAL,
        _ => WRAP_VERTICAL,
    };
    let value = element(doc, key).and_then(|element| attribute(element, ATTR_WRAP));
    value.is_some_and(|axis| axis.trim() != other_axis)
}

/// The nearest focusable box that way. In a container that wraps, one in the same line but at the
/// other end comes before one ahead in another line.
pub(crate) fn next(ui: &Ui, from: NodeKey, action: Action) -> Option<NodeKey> {
    let doc = &ui.doc;
    let span = |key| project(ui.layout.absolute_box(doc, key), action);
    let mut ancestors = chain(doc, Some(from)).into_iter().skip(1);
    let around = ancestors.find(|&key| wraps(doc, key, action));
    let inside = |key: NodeKey| around.is_none_or(|a| chain(doc, Some(key)).contains(&a));
    let others = focusables(doc).into_iter().filter(|&key| key != from);
    let boxes: Vec<(NodeKey, Span)> = (others
        .filter(|&key| inside(key))
        .map(|key| (key, span(key))))
    .collect();
    let here = span(from);
    let ahead = nearest(&here, &boxes);
    let first = boxes.iter().map(|(_, to)| to.start).reduce(f32::min);
    let round = around.and(first).map(|first| here.before(first));
    let round = round.and_then(|start| nearest(&start, &boxes));
    let found = ahead.into_iter().chain(round);
    found
        .min_by_key(|((aside, _), _)| *aside)
        .map(|(_, key)| key)
}
