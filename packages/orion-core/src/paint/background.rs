use super::{ALL_SIDES, DrawItem, Frame, Painter, faded};
use crate::dom::NodeKey;
use crate::style::ComputedStyle;

const SIDES: usize = 4;

impl Painter<'_> {
    pub(super) fn background(&mut self, key: NodeKey, phys: [f32; 4], frame: &Frame) {
        // The edge of a box is smoothed, so an empty one would still tint the pixels around it.
        if phys[2] <= 0.0 || phys[3] <= 0.0 {
            return;
        }
        let walk = self.walk;
        let style = &walk.doc.get(key).style;
        let mut widths = [0.0; SIDES];
        if !self.has_border_image(style) {
            widths = walk
                .layout
                .borders(walk.doc, key)
                .map(|width| width * frame.scale);
        }
        let rect = |color, border_widths, border_color, sides| DrawItem::Rect {
            rect: phys,
            color: faded(color, frame.opacity),
            radius: style.border_radius * frame.scale,
            border_widths,
            border_color: faded(border_color, frame.opacity),
            sides,
            clip: frame.clip,
        };
        let items = &mut self.out.items;
        let bordered = widths.iter().any(|&width| width > 0.0);
        let color = bordered.then(|| one_color(style, widths)).flatten();
        if let Some(color) = color {
            items.push(rect(style.background, widths, color, ALL_SIDES));
        } else if style.background[3] > 0.0 {
            items.push(rect(style.background, [0.0; SIDES], [0.0; 4], ALL_SIDES));
        }
        if bordered && color.is_none() {
            for (color, sides) in colored_sides(style, widths) {
                items.push(rect([0.0; 4], widths, color, sides));
            }
        }
        self.border_image(key, phys, frame);
    }
}

fn shown(style: &ComputedStyle, widths: [f32; SIDES], side: usize) -> bool {
    widths[side] > 0.0 && style.border_colors[side][3] > 0.0
}

/// The colour of the border when all its sides share it.
fn one_color(style: &ComputedStyle, widths: [f32; SIDES]) -> Option<[f32; 4]> {
    let colors = &style.border_colors;
    let first = (0..SIDES).find(|&side| shown(style, widths, side))?;
    let mut drawn = (0..SIDES).filter(|&side| widths[side] > 0.0);
    drawn
        .all(|side| colors[side] == colors[first])
        .then_some(colors[first])
}

/// Each colour of the border with the sides it paints.
fn colored_sides(style: &ComputedStyle, widths: [f32; SIDES]) -> Vec<([f32; 4], u8)> {
    let mut groups: Vec<([f32; 4], u8)> = Vec::with_capacity(SIDES);
    for side in (0..SIDES).filter(|&side| shown(style, widths, side)) {
        let color = style.border_colors[side];
        match groups.iter_mut().find(|(other, _)| *other == color) {
            Some((_, sides)) => *sides |= 1 << side,
            None => groups.push((color, 1 << side)),
        }
    }
    groups
}
