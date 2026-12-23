use std::ops::Range;

use icu_segmenter::LineSegmenter;
use icu_segmenter::options::LineBreakOptions;
use unicode_bidi::{BidiInfo, Level, ParagraphInfo};

use super::itemize::{self, Run};
use super::shape::{ShapePlans, ShapedGlyph, shape_run};
use super::{FontFace, PlacedGlyph, TextLayout, TextLine, TextStyle, WhiteSpace};

const FIT_SLACK: f32 = 0.01;
/// CSS moves to the next multiple of eight; here a tab is always as wide.
const TAB: &str = "        ";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum Direction {
    #[default]
    Ltr,
    Rtl,
}

impl From<Direction> for taffy::Direction {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Ltr => taffy::Direction::Ltr,
            Direction::Rtl => taffy::Direction::Rtl,
        }
    }
}

struct Shaped<'a> {
    text: &'a str,
    runs: Vec<Run>,
    glyphs: Vec<Vec<ShapedGlyph>>,
}

pub(super) fn layout(
    faces: &[FontFace],
    chain: &[u16],
    plans: &mut ShapePlans,
    text: &str,
    style: &TextStyle,
    max_width: Option<f32>,
) -> TextLayout {
    let Some(primary) = chain.first().and_then(|&first| faces.get(first as usize)) else {
        return TextLayout::default();
    };
    let line_box = style.size * style.line_height;
    let baseline = match primary.raster.horizontal_line_metrics(style.size) {
        Some(m) => (line_box - (m.ascent - m.descent)) / 2.0 + m.ascent,
        None => style.size,
    };
    let mut layout = TextLayout {
        line_height: line_box,
        baseline,
        ..Default::default()
    };
    let paragraphs: Vec<&str> = match style.white_space.keeps_lines {
        true => text.lines().collect(),
        false => vec![text],
    };
    for text in paragraphs {
        let text = spaced(text, style.white_space);
        if !text.is_empty() {
            paragraph(faces, chain, plans, &text, style, max_width, &mut layout);
        } else if style.white_space.keeps_lines {
            layout.lines.push(TextLine::default());
        }
    }
    layout.width = layout.lines.iter().map(|l| l.width).fold(0.0, f32::max);
    layout
}

fn spaced(text: &str, white_space: WhiteSpace) -> String {
    match white_space.keeps_spaces {
        true => text.replace('\t', TAB),
        false => text.split_whitespace().collect::<Vec<_>>().join(" "),
    }
}

fn paragraph(
    faces: &[FontFace],
    chain: &[u16],
    plans: &mut ShapePlans,
    text: &str,
    style: &TextStyle,
    max_width: Option<f32>,
    layout: &mut TextLayout,
) {
    let base = match style.direction {
        Direction::Ltr => Level::ltr(),
        Direction::Rtl => Level::rtl(),
    };
    let bidi = BidiInfo::new(text, Some(base));
    let runs = itemize::runs(faces, chain, text, &bidi.levels);
    let glyphs = runs
        .iter()
        .map(|run| shape_run(faces, plans, text, run, style.size))
        .collect();
    let shaped = Shaped { text, runs, glyphs };
    let prefix = advance_prefix(&shaped);
    let para = &bidi.paragraphs[0];
    let points = break_points(text);
    layout.breakable |= style.white_space.wraps && points.len() > 1;
    for range in break_lines(text, &points, &prefix, max_width) {
        let fits = max_width.is_none_or(|max| prefix[range.end] - prefix[range.start] <= max);
        let keeps_end = style.white_space.keeps_spaces && range.end == text.len() && fits;
        let range = match keeps_end {
            true => range,
            false => trim_end(text, range),
        };
        layout.lines.push(place_line(&bidi, para, &shaped, range));
    }
}

fn advance_prefix(shaped: &Shaped) -> Vec<f32> {
    let mut advances = vec![0.0; shaped.text.len() + 1];
    for glyph in shaped.glyphs.iter().flatten() {
        advances[glyph.cluster] += glyph.advance;
    }
    let mut prefix = Vec::with_capacity(advances.len() + 1);
    prefix.push(0.0);
    let mut sum = 0.0;
    for advance in advances {
        sum += advance;
        prefix.push(sum);
    }
    prefix
}

fn trim_end(text: &str, range: Range<usize>) -> Range<usize> {
    let trimmed = text[range.clone()].trim_end();
    range.start..range.start + trimmed.len()
}

fn break_points(text: &str) -> Vec<usize> {
    let segmenter = LineSegmenter::new_auto(LineBreakOptions::default());
    segmenter.segment_str(text).filter(|&i| i > 0).collect()
}

fn break_lines(
    text: &str,
    points: &[usize],
    prefix: &[f32],
    max_width: Option<f32>,
) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut last_fit = None;
    for &point in points {
        let end = trim_end(text, start..point).end;
        let overflows = max_width.is_some_and(|max| prefix[end] - prefix[start] > max + FIT_SLACK);
        if let Some(fit) = last_fit.filter(|_| overflows) {
            lines.push(start..fit);
            start = fit;
        }
        last_fit = Some(point);
    }
    if start < text.len() {
        lines.push(start..text.len());
    }
    lines
}

fn place_line(
    bidi: &BidiInfo,
    para: &ParagraphInfo,
    shaped: &Shaped,
    range: Range<usize>,
) -> TextLine {
    let mut line = TextLine::default();
    if range.is_empty() {
        return line;
    }
    let (levels, visual_runs) = bidi.visual_runs(para, range);
    for visual in visual_runs {
        let order: Vec<usize> = if levels[visual.start].is_rtl() {
            (0..shaped.runs.len()).rev().collect()
        } else {
            (0..shaped.runs.len()).collect()
        };
        for index in order {
            let run = &shaped.runs[index].range;
            if run.end <= visual.start || run.start >= visual.end {
                continue;
            }
            for glyph in shaped.glyphs[index]
                .iter()
                .filter(|g| visual.contains(&g.cluster))
            {
                line.glyphs.push(PlacedGlyph {
                    font: glyph.font,
                    glyph: glyph.glyph,
                    x: line.width + glyph.x_offset,
                    y: -glyph.y_offset,
                });
                line.width += glyph.advance;
            }
        }
    }
    line
}
