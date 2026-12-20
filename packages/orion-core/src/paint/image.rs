use super::{DrawItem, Frame, Painter};
use crate::dom::NodeKey;
use crate::images;

impl Painter<'_> {
    pub(super) fn image(&mut self, key: NodeKey, origin: [f32; 2], frame: Frame) {
        let Some(image) = images::src(self.doc, key).and_then(|src| self.images.id(src)) else {
            return;
        };
        let content = self.layout.content_box(self.doc, key);
        let scale = self.scale;
        let rect = [
            (origin[0] + content[0]) * scale,
            (origin[1] + content[1]) * scale,
            content[2] * scale,
            content[3] * scale,
        ];
        self.out.items.push(DrawItem::Image {
            rect,
            image,
            opacity: frame.opacity,
            radius: self.doc.get(key).style.border_radius * scale,
            clip: frame.clip,
        });
    }
}
