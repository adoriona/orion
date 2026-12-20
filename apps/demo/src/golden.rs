use std::path::{Path, PathBuf};

use crate::messages;

const CHANNEL_TOLERANCE: u8 = 16;
const MAX_DIFF_RATIO: f64 = 0.002;
const DIFF_DIR: &str = "target/golden-diff";
const DIFF_MARK: [u8; 4] = [255, 0, 255, 255];

pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn write_png(path: &Path, image: &Image) {
    let file = std::fs::File::create(path).expect(messages::NO_PNG);
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(&image.rgba))
        .expect(messages::NO_PNG);
}

fn read_png(path: &Path) -> Option<Image> {
    let file = std::fs::File::open(path).ok()?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut rgba).ok()?;
    rgba.truncate(info.buffer_size());
    Some(Image {
        width: info.width,
        height: info.height,
        rgba,
    })
}

fn differs(a: &[u8], b: &[u8]) -> bool {
    a.iter()
        .zip(b)
        .any(|(x, y)| x.abs_diff(*y) > CHANNEL_TOLERANCE)
}

fn diff_paths(golden: &Path) -> (PathBuf, PathBuf) {
    let stem = golden.file_stem().unwrap_or_default().to_string_lossy();
    let dir = Path::new(DIFF_DIR);
    std::fs::create_dir_all(dir).expect(messages::NO_RECORD_DIR);
    (
        dir.join(format!("{stem}-actual.png")),
        dir.join(format!("{stem}-diff.png")),
    )
}

pub fn update(golden: &Path, actual: &Image) {
    write_png(golden, actual);
    eprintln!("{}", messages::wrote(golden));
}

pub fn check(golden: &Path, actual: &Image) -> bool {
    let Some(expected) = read_png(golden) else {
        eprintln!("{}", messages::no_golden(golden));
        return false;
    };
    if (expected.width, expected.height) != (actual.width, actual.height) {
        eprintln!(
            "{}",
            messages::golden_size(golden, expected.width, expected.height)
        );
        return false;
    }
    let mut diff = actual.rgba.clone();
    let mut count = 0usize;
    for (out, (a, e)) in diff
        .chunks_mut(4)
        .zip(actual.rgba.chunks(4).zip(expected.rgba.chunks(4)))
    {
        if differs(a, e) {
            out.copy_from_slice(&DIFF_MARK);
            count += 1;
        }
    }
    let ratio = count as f64 / (actual.width * actual.height) as f64;
    if ratio <= MAX_DIFF_RATIO {
        eprintln!("{}", messages::golden_met(golden, count));
        return true;
    }
    let (actual_path, diff_path) = diff_paths(golden);
    write_png(&actual_path, actual);
    write_png(
        &diff_path,
        &Image {
            rgba: diff,
            ..*actual
        },
    );
    eprintln!("{}", messages::golden_failed(golden, count, &diff_path));
    false
}
