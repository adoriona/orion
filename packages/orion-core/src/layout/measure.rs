use slotmap::SecondaryMap;
use taffy::prelude::*;

use super::{Leaf, text_style};
use crate::dom::{Document, NodeKey};
use crate::images::{self, Images};
use crate::text::Fonts;
use crate::text_input::input_size;

const ASKED_LIMIT: usize = 16;

type Known = Size<Option<f32>>;

struct Asked {
    known: Known,
    max_width: Option<f32>,
    size: Size<f32>,
}

/// The sizes the layout got for each text, to tell whether a new text would change any of them.
#[derive(Default)]
pub(super) struct TextSizes(SecondaryMap<NodeKey, Vec<Asked>>);

impl TextSizes {
    pub fn forget(&mut self, key: NodeKey) {
        self.0.remove(key);
    }

    pub fn changed(&self, doc: &Document, fonts: &mut Fonts, key: NodeKey) -> bool {
        let Some(asked) = self.0.get(key).filter(|asked| asked.len() < ASKED_LIMIT) else {
            return true;
        };
        let text = doc.text_content(key);
        asked
            .iter()
            .any(|a| text_size(doc, fonts, key, &text, a.known, a.max_width) != a.size)
    }

    fn remember(&mut self, key: NodeKey, known: Known, max_width: Option<f32>, size: Size<f32>) {
        let Some(entry) = self.0.entry(key) else {
            return;
        };
        let asked = entry.or_default();
        let is_new = |a: &Asked| a.known != known || a.max_width != max_width;
        if asked.len() < ASKED_LIMIT && asked.iter().all(is_new) {
            asked.push(Asked {
                known,
                max_width,
                size,
            });
        }
    }
}

pub(super) struct Measure<'a> {
    pub doc: &'a Document,
    pub fonts: &'a mut Fonts,
    pub images: &'a Images,
    pub sizes: &'a mut TextSizes,
}

impl Measure<'_> {
    pub fn size(&mut self, leaf: Leaf, known: Known, available: Size<AvailableSpace>) -> Size<f32> {
        let key = match leaf {
            Leaf::Text(key) => key,
            Leaf::Image(key) => return image_size(self.doc, self.images, key, known, available),
            Leaf::Input(key) => return input_size(self.doc, self.fonts, key, known, available),
        };
        let max_width = known.width.or(match available.width {
            AvailableSpace::Definite(w) => Some(w),
            AvailableSpace::MinContent => Some(0.0),
            AvailableSpace::MaxContent => None,
        });
        let text = self.doc.text_content(key);
        let size = text_size(self.doc, self.fonts, key, &text, known, max_width);
        self.sizes.remember(key, known, max_width, size);
        size
    }
}

fn text_size(
    doc: &Document,
    fonts: &mut Fonts,
    key: NodeKey,
    text: &str,
    known: Known,
    max_width: Option<f32>,
) -> Size<f32> {
    let layout = fonts.layout(text, &text_style(&doc.get(key).style), max_width);
    Size {
        width: known.width.unwrap_or(layout.width.ceil()),
        height: known.height.unwrap_or(layout.height()),
    }
}

// `known` is the border box; when it is set, `available` holds the matching content size.
fn image_size(
    doc: &Document,
    images: &Images,
    key: NodeKey,
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
) -> Size<f32> {
    let [width, height] = images::source(doc, images, key)
        .map(|[_, _, width, height]| [width, height])
        .unwrap_or([0.0, 0.0]);
    let ratio = if width > 0.0 { height / width } else { 0.0 };
    let content = |known: Option<f32>, available: AvailableSpace| {
        known.and(available.into_option()).or(known)
    };
    match (
        content(known.width, available.width),
        content(known.height, available.height),
    ) {
        (Some(w), Some(h)) => Size {
            width: w,
            height: h,
        },
        (Some(w), None) => Size {
            width: w,
            height: w * ratio,
        },
        (None, Some(h)) if ratio > 0.0 => Size {
            width: h / ratio,
            height: h,
        },
        _ => Size { width, height },
    }
}
