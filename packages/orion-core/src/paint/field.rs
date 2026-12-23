use super::text::Ink;
use super::{ALL_SIDES, DrawItem, Frame, Painter, faded};
use crate::Ui;
use crate::dom::NodeKey;
use crate::geometry::intersect;
use crate::text_input::{self, CARET_WIDTH, PLACEHOLDER_ALPHA, field_style};

/// The focused `<input>` and its caret (byte index into the value).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Field {
    key: NodeKey,
    caret: usize,
}

impl Field {
    pub fn of(ui: &Ui) -> Option<Self> {
        let key = crate::focus::current(ui).filter(|&k| text_input::is_input(&ui.doc, k))?;
        Some(Self {
            key,
            caret: ui.caret.index(&ui.doc, key),
        })
    }
}

impl Painter<'_> {
    /// Value or placeholder of an `<input>`, one line, slid left to keep the caret visible.
    pub(super) fn field(&mut self, key: NodeKey, frame: Frame) {
        if !text_input::is_input(self.walk.doc, key) {
            return;
        }
        let node = self.walk.doc.get(key);
        let style = field_style(&node.style);
        let content = self.walk.layout.content_box(self.walk.doc, key);
        let (text, placeholder) = text_input::shown(self.walk.doc, key);
        let caret = self.field.filter(|f| f.key == key).map(|f| f.caret);
        let caret_x = caret.map_or(0.0, |i| {
            text_input::prefix_width(self.fonts, &style, text_input::value(self.walk.doc, key), i)
        });
        let left = content[0] - text_input::scroll(caret_x, content[2]);
        let layout = self.fonts.layout(text, &style, None);
        let line_top = content[1] + (content[3] - layout.line_height) * 0.5;
        let clip = intersect(frame.clip, frame.rect(content));
        let color = faded(node.style.color, frame.opacity);
        let ink = match placeholder {
            true => [color[0], color[1], color[2], color[3] * PLACEHOLDER_ALPHA],
            false => color,
        };
        if let Some(line) = layout.lines.first() {
            let ink = Ink::new(style.size, ink, Frame { clip, ..frame });
            self.line(&line.glyphs, [left, line_top + layout.baseline], ink);
        }
        if caret.is_some() {
            let caret = [left + caret_x, line_top, CARET_WIDTH, layout.line_height];
            let [x, y, width, height] = frame.rect(caret);
            self.out.items.push(DrawItem::Rect {
                rect: [x.round(), y.round(), width.max(1.0), height.round()],
                color,
                radius: 0.0,
                border_widths: [0.0; 4],
                border_color: [0.0; 4],
                sides: ALL_SIDES,
                clip,
            });
        }
    }
}
