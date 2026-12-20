use std::ops::Range;

use unicode_bidi::Level;

use super::FontFace;

const INHERITING: &[(char, char)] = &[
    ('\u{0300}', '\u{036F}'),
    ('\u{0610}', '\u{061A}'),
    ('\u{064B}', '\u{065F}'),
    ('\u{0670}', '\u{0670}'),
    ('\u{06D6}', '\u{06ED}'),
    ('\u{0E31}', '\u{0E31}'),
    ('\u{0E34}', '\u{0E3A}'),
    ('\u{0E47}', '\u{0E4E}'),
    ('\u{1AB0}', '\u{1AFF}'),
    ('\u{200C}', '\u{200D}'),
    ('\u{20D0}', '\u{20FF}'),
    ('\u{FE00}', '\u{FE0F}'),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Run {
    pub range: Range<usize>,
    pub font: u16,
    pub rtl: bool,
}

fn inherits_font(c: char) -> bool {
    c.is_whitespace() || INHERITING.iter().any(|&(lo, hi)| (lo..=hi).contains(&c))
}

fn covering_font(faces: &[FontFace], c: char) -> Option<u16> {
    faces
        .iter()
        .position(|face| face.shaping.charmap().map_unicode(c).is_some())
        .map(|i| i as u16)
}

pub(super) fn runs(faces: &[FontFace], text: &str, levels: &[Level]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (start, c) in text.char_indices() {
        let end = start + c.len_utf8();
        let rtl = levels[start].is_rtl();
        let current = runs.last().filter(|run| run.rtl == rtl).map(|run| run.font);
        let font = match current {
            Some(font) if inherits_font(c) => font,
            _ => covering_font(faces, c).or(current).unwrap_or(0),
        };
        match runs.last_mut() {
            Some(run) if run.font == font && run.rtl == rtl => run.range.end = end,
            _ => runs.push(Run {
                range: start..end,
                font,
                rtl,
            }),
        }
    }
    runs
}
