use std::collections::{HashMap, HashSet};

use crate::Ui;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::error::Error;
use crate::focus::attribute;
use crate::layout::is_hidden;
use crate::messages;

pub(crate) const IMG_TAG: &str = "img";
pub(crate) const SRC: &str = "src";
const BYTES_PER_PIXEL: usize = 4;

pub type ImageId = u32;

/// Pixels for the renderer: RGBA8, premultiplied alpha, rows top to bottom.
#[derive(Debug, Clone)]
pub struct ImageUpload {
    pub id: ImageId,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

#[derive(Debug)]
struct Entry {
    size: [u32; 2],
}

#[derive(Debug, Default)]
pub(crate) struct Images {
    ids: HashMap<String, ImageId>,
    entries: Vec<Entry>,
    uploads: Vec<ImageUpload>,
}

/// Straight RGBA8 pixels as the renderer wants them.
pub fn premultiplied(mut data: Vec<u8>) -> Vec<u8> {
    for pixel in data.as_chunks_mut::<BYTES_PER_PIXEL>().0 {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    data
}

impl Images {
    pub fn set(
        &mut self,
        src: &str,
        width: u32,
        height: u32,
        pixels: Option<Vec<u8>>,
    ) -> Result<ImageId, Error> {
        let expected = width as usize * height as usize * BYTES_PER_PIXEL;
        if let Some(data) = &pixels
            && data.len() != expected
        {
            return Err(Error::new(messages::image_size(src, data.len(), expected)));
        }
        let id = match self.ids.get(src) {
            Some(&id) => {
                self.entries[id as usize].size = [width, height];
                id
            }
            None => {
                let id = self.entries.len() as ImageId;
                self.entries.push(Entry {
                    size: [width, height],
                });
                self.ids.insert(src.to_owned(), id);
                id
            }
        };
        if let Some(data) = pixels {
            self.uploads.push(ImageUpload {
                id,
                width,
                height,
                data,
            });
        }
        Ok(id)
    }

    pub fn id(&self, src: &str) -> Option<ImageId> {
        self.ids.get(src).copied()
    }

    pub fn size(&self, src: &str) -> Option<[f32; 2]> {
        let entry = &self.entries[self.id(src)? as usize];
        Some(entry.size.map(|v| v as f32))
    }

    pub fn take_uploads(&mut self) -> Vec<ImageUpload> {
        std::mem::take(&mut self.uploads)
    }
}

pub(crate) fn src(doc: &Document, key: NodeKey) -> Option<&str> {
    match &doc.get(key).kind {
        NodeKind::Element(e) if e.tag == IMG_TAG => attribute(e, SRC),
        _ => None,
    }
}

pub(crate) fn is_image(doc: &Document, key: NodeKey) -> bool {
    matches!(&doc.get(key).kind, NodeKind::Element(e) if e.tag == IMG_TAG)
}

/// The piece of the picture an `<img>` shows, in pixels of the picture.
pub(crate) fn source(doc: &Document, images: &Images, key: NodeKey) -> Option<[f32; 4]> {
    let size = images.size(src(doc, key)?)?;
    let Some(view) = doc.get(key).style.view_box else {
        return Some([0.0, 0.0, size[0], size[1]]);
    };
    let [x, y] = [0, 1].map(|axis| view.origin[axis].of(size[axis]));
    let [width, height] = [0, 1].map(|axis| view.size[axis].of(size[axis]).max(0.0));
    Some([x, y, width, height])
}

/// The elements that are not in a `display: none`, in order.
fn displayed(doc: &Document) -> Vec<NodeKey> {
    let mut out = Vec::new();
    let mut hidden = HashSet::new();
    for key in doc.preorder() {
        let inside = doc.get(key).parent.is_some_and(|p| hidden.contains(&p));
        if inside || is_hidden(doc, key) {
            hidden.insert(key);
        } else {
            out.push(key);
        }
    }
    out
}

fn drawn(doc: &Document, key: NodeKey) -> impl Iterator<Item = &str> {
    let frame = doc.get(key).style.border_image.as_deref();
    src(doc, key)
        .into_iter()
        .chain(frame.and_then(|image| image.source.as_deref()))
}

fn missing(ui: &Ui) -> Vec<String> {
    let (doc, images) = (&ui.doc, &ui.images);
    let in_sheets = ui.sheets.iter().flat_map(|(_, sheet)| &sheet.pictures);
    let mut out: Vec<String> = doc
        .preorder()
        .into_iter()
        .filter_map(|key| src(doc, key))
        .chain(in_sheets.map(|picture| &**picture))
        .filter(|src| images.id(src).is_none())
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}

pub(crate) fn mark_users(doc: &mut Document, src: &str) {
    let users: Vec<NodeKey> = doc
        .preorder()
        .into_iter()
        .filter(|&key| self::src(doc, key) == Some(src))
        .collect();
    for key in users {
        doc.get_mut(key).flags.layout_style = true;
    }
}

impl Ui {
    /// Registers the picture behind an `<img src>`. `pixels` are RGBA8 rows (straight alpha);
    /// `None` keeps only the size, for a texture the host draws itself (`host:` names).
    pub fn set_image(
        &mut self,
        src: &str,
        width: u32,
        height: u32,
        pixels: Option<Vec<u8>>,
    ) -> Result<ImageId, Error> {
        self.give(src, width, height, pixels.map(premultiplied))
    }

    /// The same for pixels that went through `premultiplied` already, on another thread.
    pub fn set_premultiplied_image(
        &mut self,
        src: &str,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<ImageId, Error> {
        self.give(src, width, height, Some(pixels))
    }

    fn give(
        &mut self,
        src: &str,
        width: u32,
        height: u32,
        pixels: Option<Vec<u8>>,
    ) -> Result<ImageId, Error> {
        let id = self.images.set(src, width, height, pixels)?;
        mark_users(&mut self.doc, src);
        self.dirty.layout = true;
        self.dirty.paint = true;
        Ok(id)
    }

    /// Pictures that `<img>` elements and style sheets name and nobody gave yet; the runtime
    /// loads them.
    pub fn missing_images(&self) -> Vec<String> {
        missing(self)
    }

    /// Those of the missing pictures that the next frame draws. The others are only named: by an
    /// element inside a `display: none`, or by a rule that no element uses.
    pub fn missing_images_in_view(&mut self) -> HashSet<String> {
        self.ensure_style();
        displayed(&self.doc)
            .into_iter()
            .flat_map(|key| drawn(&self.doc, key))
            .filter(|src| self.images.id(src).is_none())
            .map(str::to_owned)
            .collect()
    }

    pub fn take_image_uploads(&mut self) -> Vec<ImageUpload> {
        self.images.take_uploads()
    }
}
