use super::{ALL_SIDES, DrawItem, Frame, Painter, faded};
use crate::dom::NodeKey;

const SIDES: usize = 4;

impl Painter<'_> {
    pub(super) fn background(&mut self, key: NodeKey, phys: [f32; 4], frame: Frame) {
        let walk = self.walk;
        let style = &walk.doc.get(key).style;
        let mut widths = [0.0; SIDES];
        if !self.has_border_image(style) {
            widths = walk
                .layout
                .borders(walk.doc, key)
                .map(|width| width * frame.scale);
        }
        let colors = style.border_colors;
        let sides = || (0..SIDES).filter(|&side| widths[side] > 0.0 && colors[side][3] > 0.0);
        let first = sides().next().map(|side| colors[side]);
        let uniform = (0..SIDES)
            .filter(|&side| widths[side] > 0.0)
            .all(|side| Some(colors[side]) == first);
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
        if let Some(color) = first.filter(|_| uniform) {
            items.push(rect(style.background, widths, color, ALL_SIDES));
        } else {
            if style.background[3] > 0.0 {
                items.push(rect(style.background, [0.0; SIDES], [0.0; 4], ALL_SIDES));
            }
            for side in sides() {
                if sides()
                    .take_while(|&other| other < side)
                    .any(|other| colors[other] == colors[side])
                {
                    continue;
                }
                let same = sides().filter(|&other| colors[other] == colors[side]);
                let mask = same.fold(0, |mask, other| mask | 1 << other);
                items.push(rect([0.0; 4], widths, colors[side], mask));
            }
        }
        self.border_image(key, phys, frame);
    }
}
