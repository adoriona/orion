use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};

use orion_core::Ui;

use crate::log::{LogLevel, LogSink};
use crate::messages;

/// `<img src="host:name">` pictures come from the host (`Ui::set_image`), never from files.
pub const HOST_IMAGE_PREFIX: &str = "host:";
const PNG_EXTENSION: &str = "png";
/// What Vite inlines for `import icon from "./icon.png"` in a library build.
const DATA_PNG_PREFIX: &str = "data:image/png;base64,";
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const BASE64_PAD: u8 = b'=';
const ROOT: char = '/';
const MAX_DECODE_BYTES: usize = 32 * 1024 * 1024;
const RGBA: usize = 4;

#[derive(Default)]
pub(crate) struct ImageLoader {
    root: Option<PathBuf>,
    failed: HashSet<String>,
}

fn base64(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut bits, mut count) = (0u32, 0u32);
    for &byte in text.as_bytes().iter().filter(|&&b| b != BASE64_PAD) {
        let value = BASE64
            .iter()
            .position(|&c| c == byte)
            .ok_or(messages::BAD_DATA_URL)?;
        bits = (bits << 6) | value as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    Ok(out)
}

pub(crate) fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let limits = png::Limits {
        bytes: MAX_DECODE_BYTES,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(messages::bad_png)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| messages::bad_png(messages::PNG_TOO_BIG))?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(messages::bad_png)?;
    buffer.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => expand(&buffer, 3, |p| [p[0], p[1], p[2], u8::MAX]),
        png::ColorType::GrayscaleAlpha => expand(&buffer, 2, |p| [p[0], p[0], p[0], p[1]]),
        png::ColorType::Grayscale => expand(&buffer, 1, |p| [p[0], p[0], p[0], u8::MAX]),
        png::ColorType::Indexed => return Err(messages::bad_png(messages::PNG_INDEXED)),
    };
    Ok((info.width, info.height, rgba))
}

fn expand(pixels: &[u8], channels: usize, to_rgba: impl Fn(&[u8]) -> [u8; RGBA]) -> Vec<u8> {
    pixels.chunks_exact(channels).flat_map(to_rgba).collect()
}

impl ImageLoader {
    pub fn set_root(&mut self, root: &Path) {
        self.root = Some(root.to_owned());
        self.failed.clear();
    }

    /// Gives the core every bundle picture its `<img>` elements wait for; each bad file is
    /// reported once.
    pub fn load_missing(&mut self, ui: &mut Ui, log: &LogSink) {
        for src in ui.missing_images() {
            if src.starts_with(HOST_IMAGE_PREFIX) || self.failed.contains(&src) {
                continue;
            }
            let loaded = self.read(&src).and_then(|(width, height, rgba)| {
                ui.set_image(&src, width, height, Some(rgba))
                    .map_err(|e| e.to_string())
            });
            if let Err(message) = loaded {
                log(LogLevel::Warn, &messages::image_failed(&src, &message));
                self.failed.insert(src);
            }
        }
    }

    fn path(&self, src: &str) -> Result<PathBuf, String> {
        let root = self.root.as_ref().ok_or(messages::NO_IMAGE_FOLDER)?;
        let relative = Path::new(src.trim_start_matches(ROOT));
        let inside = relative
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
        if !inside {
            return Err(messages::IMAGE_OUTSIDE.into());
        }
        if relative.extension().and_then(|e| e.to_str()) != Some(PNG_EXTENSION) {
            return Err(messages::IMAGE_NOT_PNG.into());
        }
        Ok(root.join(relative))
    }

    fn read(&self, src: &str) -> Result<(u32, u32, Vec<u8>), String> {
        if let Some(data) = src.strip_prefix(DATA_PNG_PREFIX) {
            return decode_png(&base64(data)?);
        }
        let path = self.path(src)?;
        let bytes = std::fs::read(&path).map_err(|e| messages::unreadable(&path, e))?;
        decode_png(&bytes)
    }
}
