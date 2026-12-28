use std::collections::HashMap;

use harfrust::{Buffer, Direction, Script, ShapeOptions, ShapePlan, ShaperFont};

use super::itemize::Run;
use super::{FontFace, TextStyle};

pub(crate) type ShapePlans = HashMap<(u16, bool, Option<Script>), ShapePlan>;

#[derive(Debug, Clone, Copy)]
pub(super) struct ShapedGlyph {
    pub font: u16,
    pub glyph: u16,
    pub cluster: usize,
    pub advance: f32,
    pub x_offset: f32,
    pub y_offset: f32,
}

pub(super) fn shape_run(
    faces: &[FontFace],
    plans: &mut ShapePlans,
    text: &str,
    run: &Run,
    style: &TextStyle,
) -> Vec<ShapedGlyph> {
    let Some(face) = faces.get(run.font as usize) else {
        return Vec::new();
    };
    let font = ShaperFont::new(&face.shaping);
    let mut buffer = Buffer::new();
    buffer.push_str(&text[run.range.clone()]);
    let direction = if run.rtl {
        Direction::RightToLeft
    } else {
        Direction::LeftToRight
    };
    buffer.set_direction(direction);
    buffer.guess_segment_properties();
    let script = buffer.script();
    let spacing = match script {
        Some(Script::ARABIC) => 0.0,
        _ => style.letter_spacing,
    };
    let plan = plans
        .entry((run.font, run.rtl, script))
        .or_insert_with(|| ShapePlan::new(&face.shaping, direction, script, None, &[]));
    if harfrust::shape(&font, &mut buffer, ShapeOptions::new().plan(Some(plan))).is_err() {
        return Vec::new();
    }
    let scale = style.size / f32::from(face.shaping.units_per_em());
    let infos = buffer.glyph_infos();
    let ends_cluster = |i: usize| {
        infos
            .get(i + 1)
            .is_none_or(|n| n.cluster != infos[i].cluster)
    };
    infos
        .iter()
        .zip(buffer.glyph_positions())
        .enumerate()
        .map(|(i, (info, pos))| ShapedGlyph {
            font: run.font,
            glyph: info.glyph_id as u16,
            cluster: run.range.start + info.cluster as usize,
            advance: pos.x_advance as f32 * scale + if ends_cluster(i) { spacing } else { 0.0 },
            x_offset: pos.x_offset as f32 * scale,
            y_offset: pos.y_offset as f32 * scale,
        })
        .collect()
}
