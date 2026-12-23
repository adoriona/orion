use taffy::{AvailableSpace, Size};

use crate::Ui;
use crate::dom::{Document, NodeKey, NodeKind};
use crate::focus::{self, attribute};
use crate::input::{EventKind, UiEvent};
use crate::layout::text_style;
use crate::text::{Fonts, TextStyle, WhiteSpace};

pub(crate) const INPUT_TAG: &str = "input";
pub(crate) const VALUE: &str = "value";
pub(crate) const PLACEHOLDER: &str = "placeholder";
/// Width of an `<input>` without a CSS width, like a browser's 20 characters.
const DEFAULT_WIDTH_EMS: f32 = 10.0;
pub(crate) const PLACEHOLDER_ALPHA: f32 = 0.5;
pub(crate) const CARET_WIDTH: f32 = 1.0;

/// Editing keys a host forwards while `Ui::text_input_rect` is `Some`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Enter,
}

const KEYS: &[(&str, Key)] = &[
    ("Backspace", Key::Backspace),
    ("Delete", Key::Delete),
    ("ArrowLeft", Key::Left),
    ("ArrowRight", Key::Right),
    ("Home", Key::Home),
    ("End", Key::End),
    ("Enter", Key::Enter),
];

impl Key {
    pub const EVERY: [Key; 7] = [
        Key::Backspace,
        Key::Delete,
        Key::Left,
        Key::Right,
        Key::Home,
        Key::End,
        Key::Enter,
    ];

    /// DOM `KeyboardEvent.key` names.
    pub fn name(self) -> &'static str {
        KEYS.iter().find(|(_, k)| *k == self).map_or("", |(n, _)| n)
    }

    pub fn parse(name: &str) -> Option<Self> {
        KEYS.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
    }
}

#[derive(Debug, Default)]
pub(crate) struct Caret {
    key: Option<NodeKey>,
    index: usize,
    edited: bool,
}

pub(crate) fn is_input(doc: &Document, key: NodeKey) -> bool {
    matches!(&doc.get(key).kind, NodeKind::Element(e) if e.tag == INPUT_TAG)
}

fn read<'a>(doc: &'a Document, key: NodeKey, name: &str) -> &'a str {
    match &doc.get(key).kind {
        NodeKind::Element(e) => attribute(e, name).unwrap_or_default(),
        NodeKind::Text(_) => "",
    }
}

pub(crate) fn value(doc: &Document, key: NodeKey) -> &str {
    read(doc, key, VALUE)
}

/// What the field shows: its value, or the placeholder (`true`) while empty.
pub(crate) fn shown(doc: &Document, key: NodeKey) -> (&str, bool) {
    match value(doc, key) {
        "" => (read(doc, key, PLACEHOLDER), true),
        text => (text, false),
    }
}

pub(crate) fn field_style(style: &crate::style::ComputedStyle) -> TextStyle {
    TextStyle {
        white_space: WhiteSpace::FIELD,
        ..text_style(style)
    }
}

pub(crate) fn input_size(
    doc: &Document,
    fonts: &mut Fonts,
    key: NodeKey,
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
) -> Size<f32> {
    let style = &doc.get(key).style;
    let line = fonts.layout("", &field_style(style), None).line_height;
    let width = known
        .width
        .and(available.width.into_option())
        .or(known.width);
    Size {
        width: width.unwrap_or(DEFAULT_WIDTH_EMS * style.font_size),
        height: known.height.unwrap_or(line),
    }
}

/// Width of the value up to byte `index`.
pub(crate) fn prefix_width(fonts: &mut Fonts, style: &TextStyle, text: &str, index: usize) -> f32 {
    fonts.layout(&text[..index], style, None).width
}

/// How far the text slides left so the caret stays inside the content box.
pub(crate) fn scroll(caret_x: f32, content_width: f32) -> f32 {
    (caret_x + CARET_WIDTH - content_width).max(0.0)
}

impl Caret {
    pub fn index(&self, doc: &Document, key: NodeKey) -> usize {
        let text = value(doc, key);
        match self.key == Some(key) && text.is_char_boundary(self.index) {
            true => self.index,
            false => text.len(),
        }
    }
}

fn focused_input(ui: &Ui) -> Option<NodeKey> {
    focus::current(ui).filter(|&k| is_input(&ui.doc, k) && !focus::is_disabled(&ui.doc, k))
}

fn event(ui: &Ui, key: NodeKey, kind: EventKind) -> UiEvent {
    UiEvent {
        value: Some(value(&ui.doc, key).to_owned()),
        ..focus::event_at(ui, key, kind)
    }
}

fn write(ui: &mut Ui, key: NodeKey, text: String, caret: usize) -> UiEvent {
    if let NodeKind::Element(e) = &mut ui.doc.get_mut(key).kind {
        e.attributes.retain(|(k, _)| k != VALUE);
        e.attributes.push((VALUE.to_owned(), text));
    }
    ui.doc.get_mut(key).flags.text = true;
    ui.caret = Caret {
        key: Some(key),
        index: caret,
        edited: true,
    };
    ui.dirty.layout = true;
    ui.dirty.paint = true;
    event(ui, key, EventKind::Input)
}

fn step(text: &str, index: usize, forward: bool) -> usize {
    match forward {
        true => text[index..]
            .chars()
            .next()
            .map_or(index, |c| index + c.len_utf8()),
        false => text[..index]
            .chars()
            .next_back()
            .map_or(index, |c| index - c.len_utf8()),
    }
}

/// Called when focus leaves `key`: an edited field reports `change`, like a browser.
pub(crate) fn blurred(ui: &mut Ui, key: NodeKey) -> Option<UiEvent> {
    let edited = ui.caret.key == Some(key) && ui.caret.edited;
    ui.caret = Caret::default();
    edited.then(|| event(ui, key, EventKind::Change))
}

/// Puts the caret of a just-pressed field under the pointer.
pub(crate) fn place_caret(ui: &mut Ui, key: NodeKey, point: [f32; 2]) {
    ui.ensure_layout();
    let content = ui.layout.content_box(&ui.doc, key);
    let from_root = ui.layout.to_root(&ui.doc, key).inverse();
    let [x, _] = from_root.map_or(point, |matrix| matrix.map(point));
    let style = field_style(&ui.doc.get(key).style);
    let text = value(&ui.doc, key).to_owned();
    let current = ui.caret.index(&ui.doc, key);
    let shift = scroll(
        prefix_width(&mut ui.fonts, &style, &text, current),
        content[2],
    );
    let local = x - content[0] + shift;
    let boundaries = text.char_indices().map(|(i, _)| i).chain([text.len()]);
    let index = boundaries
        .min_by(|&a, &b| {
            let da = (prefix_width(&mut ui.fonts, &style, &text, a) - local).abs();
            let db = (prefix_width(&mut ui.fonts, &style, &text, b) - local).abs();
            da.total_cmp(&db)
        })
        .unwrap_or_default();
    let edited = ui.caret.key == Some(key) && ui.caret.edited;
    ui.caret = Caret {
        key: Some(key),
        index,
        edited,
    };
    ui.dirty.paint = true;
}

impl Ui {
    /// Typed text for the focused `<input>` (from the keyboard, an IME or a soft keyboard).
    pub fn text_input(&mut self, typed: &str) -> Vec<UiEvent> {
        let typed: String = typed.chars().filter(|c| !c.is_control()).collect();
        let Some(key) = focused_input(self).filter(|_| !typed.is_empty()) else {
            return Vec::new();
        };
        let caret = self.caret.index(&self.doc, key);
        let mut text = value(&self.doc, key).to_owned();
        text.insert_str(caret, &typed);
        vec![write(self, key, text, caret + typed.len())]
    }

    pub fn key(&mut self, pressed: Key) -> Vec<UiEvent> {
        let Some(key) = focused_input(self) else {
            return Vec::new();
        };
        let caret = self.caret.index(&self.doc, key);
        let mut text = value(&self.doc, key).to_owned();
        let edited = self.caret.edited && self.caret.key == Some(key);
        let index = match pressed {
            Key::Backspace | Key::Delete => {
                let other = step(&text, caret, pressed == Key::Delete);
                let (from, to) = (caret.min(other), caret.max(other));
                if from == to {
                    return Vec::new();
                }
                text.replace_range(from..to, "");
                return vec![write(self, key, text, from)];
            }
            Key::Enter => {
                self.caret.edited = false;
                return match edited {
                    true => vec![event(self, key, EventKind::Change)],
                    false => Vec::new(),
                };
            }
            Key::Left | Key::Right => step(&text, caret, pressed == Key::Right),
            Key::Home => 0,
            Key::End => text.len(),
        };
        self.caret = Caret {
            key: Some(key),
            index,
            edited,
        };
        self.dirty.paint = true;
        Vec::new()
    }

    /// Box of the focused `<input>`: the host shows its soft keyboard or IME window there.
    pub fn text_input_rect(&mut self) -> Option<[f32; 4]> {
        let key = focused_input(self)?;
        self.ensure_layout();
        Some(self.layout.absolute_box(&self.doc, key))
    }
}
