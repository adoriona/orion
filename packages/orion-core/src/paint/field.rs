use super::{DrawItem, Frame, Painter, faded, intersect};
use crate::Ui;
use crate::dom::NodeKey;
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
    pub(super) fn field(&mut self, key: NodeKey, origin: [f32; 2], frame: Frame) {
        if !text_input::is_input(self.doc, key) {
            return;
        }
        let node = self.doc.get(key);
        let style = field_style(&node.style);
        let content = self.layout.content_box(self.doc, key);
        let (text, placeholder) = text_input::shown(self.doc, key);
        let caret = self.field.filter(|f| f.key == key).map(|f| f.caret);
        let caret_x = caret.map_or(0.0, |i| {
            text_input::prefix_width(self.fonts, &style, text_input::value(self.doc, key), i)
        });
        let left = origin[0] + content[0] - text_input::scroll(caret_x, content[2]);
        let top = origin[1] + content[1];
        let layout = self.fonts.layout(text, &style, None);
        let line_top = top + (content[3] - layout.line_height) * 0.5;
        let scale = self.scale;
        let clip = intersect(
            frame.clip,
            [
                (origin[0] + content[0]) * scale,
                top * scale,
                content[2] * scale,
                content[3] * scale,
            ],
        );
        let color = faded(node.style.color, frame.opacity);
        let ink = match placeholder {
            true => [color[0], color[1], color[2], color[3] * PLACEHOLDER_ALPHA],
            false => color,
        };
        let size = (style.size * scale).round().max(1.0) as u16;
        let baseline = ((line_top + layout.baseline) * scale).round();
        if let Some(line) = layout.lines.first() {
            self.line(line, [left, baseline], size, ink, clip);
        }
        if caret.is_some() {
            self.out.items.push(DrawItem::Rect {
                rect: [
                    ((left + caret_x) * scale).round(),
                    (line_top * scale).round(),
                    (CARET_WIDTH * scale).max(1.0),
                    (layout.line_height * scale).round(),
                ],
                color,
                radius: 0.0,
                border_width: 0.0,
                border_color: [0.0; 4],
                clip,
            });
        }
    }
}
