mod access;
mod animate;
mod directional;
mod dom;
mod error;
mod focus;
mod geometry;
mod images;
mod input;
mod layout;
mod messages;
mod ops;
mod paint;
mod query;
mod stacking;
mod style;
mod text;
mod text_input;
mod touch;

pub use access::AccessNode;
pub use dom::NodeId;
pub use error::Error;
pub use focus::Action;
pub use geometry::Matrix;
pub use images::{ImageId, ImageUpload, premultiplied};
pub use input::{EventKind, UiEvent};
pub use paint::{DisplayList, DrawItem, GlyphKey, GlyphUpload, Turn};
pub use style::{CSS_CONTRACT, StyleSheet};
pub use text_input::Key;

use dom::Document;
use layout::Layout;
use stacking::Walk;
use text::Fonts;

pub const ROOT_ID: NodeId = 0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}

#[derive(Debug, Default, Clone, Copy)]
struct Dirty {
    style: bool,
    layout: bool,
    paint: bool,
}

impl Dirty {
    fn all() -> Self {
        Self {
            style: true,
            layout: true,
            paint: true,
        }
    }

    fn any(&self) -> bool {
        self.style || self.layout || self.paint
    }
}

pub struct Ui {
    doc: Document,
    sheets: Vec<(String, StyleSheet)>,
    layout: Layout,
    fonts: Fonts,
    viewport: Viewport,
    dirty: Dirty,
    display: DisplayList,
    input: input::InputState,
    pending: Vec<UiEvent>,
    touch: touch::TouchState,
    motion: animate::Motion,
    images: images::Images,
    caret: text_input::Caret,
    text_scale: f32,
    layout_passes: u64,
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        let mut doc = Document::new();
        let mut layout = Layout::new();
        let root = doc.root();
        layout.attach(&mut doc, root);
        Self {
            doc,
            sheets: Vec::new(),
            layout,
            fonts: Fonts::default(),
            viewport: Viewport {
                width: 0.0,
                height: 0.0,
                scale: 1.0,
            },
            dirty: Dirty::all(),
            display: DisplayList::default(),
            input: input::InputState::default(),
            pending: Vec::new(),
            touch: touch::TouchState::default(),
            motion: animate::Motion::default(),
            images: images::Images::default(),
            caret: text_input::Caret::default(),
            text_scale: 1.0,
            layout_passes: 0,
        }
    }

    /// A font without a family name, at weight 400; see `add_font_face`.
    pub fn add_font(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.add_font_face(bytes, "", text::NORMAL_WEIGHT)
    }

    /// The first family added is the default one. A character that the fonts a style asks for do
    /// not cover comes from the others, in the order they were added.
    pub fn add_font_face(&mut self, bytes: &[u8], family: &str, weight: u16) -> Result<(), Error> {
        self.fonts.add(bytes, family, weight)?;
        self.doc.mark_all();
        self.dirty = Dirty::all();
        Ok(())
    }

    pub fn set_viewport(&mut self, width: f32, height: f32, scale: f32) {
        let viewport = Viewport {
            width,
            height,
            scale,
        };
        if viewport != self.viewport {
            self.viewport = viewport;
            self.dirty.layout = true;
            self.dirty.paint = true;
        }
    }

    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    pub fn apply_ops(&mut self, json: &str) -> Result<(), Error> {
        ops::apply(self, json)
    }

    pub fn set_style_sheet(&mut self, key: &str, sheet: StyleSheet) {
        match self.sheets.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = sheet,
            None => self.sheets.push((key.to_owned(), sheet)),
        }
        let root = self.doc.root();
        self.doc.mark_subtree(root);
        self.dirty = Dirty::all();
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) -> Vec<UiEvent> {
        input::pointer_move(self, x, y)
    }

    /// Says where the pointer is without a movement of it: only the styles follow.
    pub fn pointer_rest(&mut self, x: f32, y: f32) {
        input::pointer_rest(self, x, y);
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) -> Vec<UiEvent> {
        input::pointer_down(self, x, y)
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) -> Vec<UiEvent> {
        input::pointer_up(self, x, y)
    }

    pub fn action(&mut self, action: Action) -> Vec<UiEvent> {
        focus::action(self, action)
    }

    pub fn take_events(&mut self) -> Vec<UiEvent> {
        std::mem::take(&mut self.pending)
    }

    pub fn focused(&self) -> Option<NodeId> {
        focus::current(self).map(|k| self.doc.get(k).js_id)
    }

    pub fn touch_start(&mut self, id: u64, x: f32, y: f32) -> Vec<UiEvent> {
        touch::start(self, id, x, y)
    }

    pub fn touch_move(&mut self, id: u64, x: f32, y: f32) -> Vec<UiEvent> {
        touch::update(self, id, x, y)
    }

    pub fn touch_end(&mut self, id: u64, x: f32, y: f32) -> Vec<UiEvent> {
        touch::end(self, id, x, y)
    }

    pub fn touch_cancel(&mut self, id: u64) {
        touch::cancel(self, id);
    }

    /// Moves time-based work (kinetic scrolling, transitions) forward by `dt_ms`.
    pub fn advance(&mut self, dt_ms: f32) {
        touch::advance(self, dt_ms);
        animate::advance(self, dt_ms);
    }

    /// Reduced motion: transitions jump straight to their end value.
    pub fn set_reduced_motion(&mut self, reduced: bool) {
        animate::set_reduced(self, reduced);
    }

    /// True while something keeps changing without input; hosts that only redraw on input keep
    /// calling `advance` and `update` until it turns false.
    pub fn animating(&self) -> bool {
        touch::animating(self) || self.motion.active()
    }

    pub fn element_at(&mut self, x: f32, y: f32) -> Option<NodeId> {
        input::hit(self, x, y).map(|k| self.doc.get(k).js_id)
    }

    pub fn scroll_by(&mut self, x: f32, y: f32, dx: f32, dy: f32) -> bool {
        input::scroll_by(self, x, y, dx, dy)
    }

    pub fn update(&mut self) -> bool {
        if !self.dirty.any() {
            return false;
        }
        self.ensure_layout();
        input::refresh_hover(self);
        self.ensure_layout();
        if self.dirty.paint {
            let field = paint::Field::of(self);
            paint::build(
                Walk {
                    doc: &self.doc,
                    layout: &self.layout,
                },
                &self.images,
                &mut self.fonts,
                field,
                self.viewport,
                &mut self.display,
            );
        }
        self.dirty = Dirty::default();
        true
    }

    fn walk(&self) -> Walk<'_> {
        Walk {
            doc: &self.doc,
            layout: &self.layout,
        }
    }

    fn ensure_style(&mut self) {
        if !self.dirty.style {
            return;
        }
        let layout_changed = style::restyle(
            &mut self.doc,
            &self.sheets,
            &self.input,
            &mut self.motion,
            self.text_scale,
        );
        self.dirty.style = false;
        self.dirty.layout |= layout_changed;
        self.dirty.paint = true;
    }

    fn ensure_layout(&mut self) {
        self.ensure_style();
        let mut moved = std::mem::take(&mut self.doc.transforms_changed);
        if self.dirty.layout {
            moved = true;
            self.layout
                .compute(&mut self.doc, &mut self.fonts, &self.images, self.viewport);
            self.dirty.layout = false;
            self.layout_passes += 1;
            self.dirty.paint = true;
        }
        if moved {
            self.layout.measure_reach(&self.doc);
        }
    }

    pub fn display_list(&self) -> &DisplayList {
        &self.display
    }

    pub fn take_glyph_uploads(&mut self) -> Vec<GlyphUpload> {
        self.fonts.take_uploads()
    }
}
