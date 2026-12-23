use super::{DrawItem, Frame, Painter, faded};
use crate::dom::NodeKey;
use crate::images::ImageId;
use crate::style::{BorderImage, ComputedStyle, FrameWidth};

const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;
const PIECES: usize = 3;
const MIDDLE: usize = 1;

/// Where the four cuts of a frame fall along one axis: outer edge, two cuts, outer edge.
type Cuts = [f32; PIECES + 1];

impl Painter<'_> {
    fn border_picture<'s>(&self, style: &'s ComputedStyle) -> Option<(&'s BorderImage, ImageId)> {
        let border = style.border_image.as_deref()?;
        let image = self.images.id(border.source.as_deref()?)?;
        Some((border, image))
    }

    /// Its border colour shows until the picture is there, and when there is none.
    pub(super) fn has_border_image(&self, style: &ComputedStyle) -> bool {
        self.border_picture(style).is_some()
    }

    /// The nine pieces of `border-image`. The cuts fall on whole pixels, so no seam shows.
    pub(super) fn border_image(&mut self, key: NodeKey, phys: [f32; 4], frame: &Frame) {
        let style = &self.walk.doc.get(key).style;
        let Some((border, image)) = self.border_picture(style) else {
            return;
        };
        let Some(size) = self
            .images
            .size(border.source.as_deref().unwrap_or_default())
        else {
            return;
        };
        let slice = |side: usize| {
            let length = size[usize::from(side == TOP || side == BOTTOM)];
            border.slices[side].of(length).min(length)
        };
        let slices = [slice(TOP), slice(RIGHT), slice(BOTTOM), slice(LEFT)];
        let widths = self.frame_widths(key, border, slices, phys, frame.scale);
        let across = cuts(phys[0], phys[2], widths[LEFT], widths[RIGHT]);
        let down = cuts(phys[1], phys[3], widths[TOP], widths[BOTTOM]);
        let source_across = [0.0, slices[LEFT], size[0] - slices[RIGHT], size[0]];
        let source_down = [0.0, slices[TOP], size[1] - slices[BOTTOM], size[1]];
        let color = faded(style.tint, frame.opacity);
        for row in 0..PIECES {
            for column in 0..PIECES {
                if row == MIDDLE && column == MIDDLE && !border.fill {
                    continue;
                }
                let rect = piece(&across, &down, column, row);
                let source = piece(&source_across, &source_down, column, row);
                if [rect[2], rect[3], source[2], source[3]]
                    .iter()
                    .any(|&v| v <= 0.0)
                {
                    continue;
                }
                self.out.items.push(DrawItem::Image {
                    rect,
                    image,
                    source,
                    color,
                    radius: 0.0,
                    joined: true,
                    pixelated: style.pixelated,
                    clip: frame.clip,
                });
            }
        }
    }

    /// In physical pixels; frames wider than the box shrink together, as in CSS.
    fn frame_widths(
        &self,
        key: NodeKey,
        border: &BorderImage,
        slices: [f32; 4],
        phys: [f32; 4],
        scale: f32,
    ) -> [f32; 4] {
        let borders = self.walk.layout.borders(self.walk.doc, key);
        let widths = [TOP, RIGHT, BOTTOM, LEFT].map(|side| {
            let width = match border.widths[side] {
                FrameWidth::Borders(times) => borders[side] * times,
                FrameWidth::Px(px) => px,
                FrameWidth::Slice => slices[side],
            };
            width * scale
        });
        let fit = |available: f32, sum: f32| {
            if sum > available {
                available / sum
            } else {
                1.0
            }
        };
        let shrink = fit(phys[2], widths[LEFT] + widths[RIGHT])
            .min(fit(phys[3], widths[TOP] + widths[BOTTOM]));
        widths.map(|width| width * shrink)
    }
}

fn cuts(start: f32, length: f32, before: f32, after: f32) -> Cuts {
    let end = start + length;
    [start, start + before, end - after, end].map(f32::round)
}

fn piece(across: &Cuts, down: &Cuts, column: usize, row: usize) -> [f32; 4] {
    let (x, y) = (across[column], down[row]);
    [x, y, across[column + 1] - x, down[row + 1] - y]
}
