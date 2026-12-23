use super::{DrawItem, Frame, Painter, faded};
use crate::dom::NodeKey;
use crate::images;

/// The part of `source` inside the picture, and the part of `rect` it falls on.
fn inside(rect: [f32; 4], source: [f32; 4], size: [f32; 2]) -> Option<([f32; 4], [f32; 4])> {
    let (mut rect, mut source) = (rect, source);
    for axis in 0..2 {
        let (start, length) = (source[axis], source[axis + 2]);
        let from = start.max(0.0);
        let to = (start + length).min(size[axis]);
        if to <= from {
            return None;
        }
        let stretch = rect[axis + 2] / length;
        rect[axis] += (from - start) * stretch;
        rect[axis + 2] = (to - from) * stretch;
        source[axis] = from;
        source[axis + 2] = to - from;
    }
    Some((rect, source))
}

impl Painter<'_> {
    pub(super) fn image(&mut self, key: NodeKey, frame: Frame) {
        let Some(src) = images::src(self.walk.doc, key) else {
            return;
        };
        let (Some(image), Some(size)) = (self.images.id(src), self.images.size(src)) else {
            return;
        };
        let content = self.walk.layout.content_box(self.walk.doc, key);
        let scale = self.walk.scale;
        let rect = [
            (frame.origin[0] + content[0]) * scale,
            (frame.origin[1] + content[1]) * scale,
            content[2] * scale,
            content[3] * scale,
        ];
        let style = &self.walk.doc.get(key).style;
        let Some((rect, source)) =
            images::source(self.walk.doc, self.images, key).and_then(|s| inside(rect, s, size))
        else {
            return;
        };
        self.out.items.push(DrawItem::Image {
            rect,
            image,
            source,
            color: faded(style.tint, frame.opacity),
            radius: style.border_radius * scale,
            clip: frame.clip,
        });
    }
}
