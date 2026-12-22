use std::rc::Rc;

use super::FontFace;

pub(crate) const NORMAL_WEIGHT: u16 = 400;
const MEDIUM_WEIGHT: u16 = 500;
const SEPARATOR: &str = "\n";

/// Family names as styles carry them: one text, compared without case like in CSS.
pub(crate) fn families<'a>(names: impl Iterator<Item = &'a str>) -> Rc<str> {
    let names: Vec<String> = names.map(str::to_lowercase).collect();
    names.join(SEPARATOR).into()
}

/// The faces to try for a character, in order: the families asked for, then the bundle's others,
/// each with its closest weight.
pub(super) fn chain(faces: &[FontFace], wanted: &str, weight: u16) -> Rc<[u16]> {
    let mut order: Vec<&str> = Vec::new();
    let declared = faces.iter().map(|face| &*face.family);
    let known = |name: &&str| faces.iter().any(|face| &*face.family == *name);
    for name in wanted.split(SEPARATOR).filter(known).chain(declared) {
        if !order.contains(&name) {
            order.push(name);
        }
    }
    order
        .into_iter()
        .flat_map(|name| family_faces(faces, name, weight))
        .collect()
}

fn family_faces(faces: &[FontFace], name: &str, weight: u16) -> Vec<u16> {
    let members = || faces.iter().enumerate().filter(|(_, f)| &*f.family == name);
    let closest = members()
        .map(|(_, face)| face.weight)
        .min_by_key(|&found| distance(weight, found));
    members()
        .filter(|(_, face)| Some(face.weight) == closest)
        .map(|(index, _)| index as u16)
        .collect()
}

/// CSS font matching: the side tried first depends on the weight asked for.
fn distance(wanted: u16, found: u16) -> (u8, u16) {
    let above = found > wanted;
    let side = if found == wanted {
        0
    } else if (NORMAL_WEIGHT..=MEDIUM_WEIGHT).contains(&wanted) {
        match above {
            true if found <= MEDIUM_WEIGHT => 1,
            false => 2,
            true => 3,
        }
    } else if above == (wanted > MEDIUM_WEIGHT) {
        1
    } else {
        2
    };
    (side, found.abs_diff(wanted))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn closest(wanted: u16, found: &[u16]) -> u16 {
        *found
            .iter()
            .min_by_key(|&&weight| distance(wanted, weight))
            .unwrap()
    }

    #[test]
    fn weights_match_like_in_css() {
        assert_eq!(closest(400, &[300, 500, 700]), 500);
        assert_eq!(closest(400, &[200, 300, 700]), 300);
        assert_eq!(closest(500, &[400, 600]), 400);
        assert_eq!(closest(450, &[400, 500]), 500);
        assert_eq!(closest(400, &[600, 700]), 600);
        assert_eq!(closest(700, &[400, 600, 800, 900]), 800);
        assert_eq!(closest(700, &[400, 600]), 600);
        assert_eq!(closest(300, &[100, 200, 400]), 200);
        assert_eq!(closest(300, &[400, 700]), 400);
        assert_eq!(closest(700, &[400, 700]), 700);
    }
}
