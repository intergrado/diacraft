//! A GIF's first frame, laid at its place on a clear canvas of the file's logical screen. What the frame
//! puts past the screen is cut off, its transparent index is clear, and the screen's background colour is not drawn. An interlaced frame comes
//! out with its rows in order. The frames after the first are not read.

use std::io::{Cursor, Read as _};
use std::num::NonZeroU64;

use ::gif::{ColorOutput, DecodeOptions, DecodingError, MemoryLimit};

use super::{Raw, agree, check_size, header_size};

/// The refusal of a file that ends before any frame.
const NO_FRAME: &str = "a GIF with no frame";

/// The pixels of the first frame of the GIF `bytes`, `expect` being the size a caller counted for it from the header ([`agree`]).
///
/// The screen's size is checked before any buffer is made. A frame that has more pixels than the screen, one with none, and a file that ends
/// before its frame's last row are refused.
///
/// # Errors
/// In words, for a file that does not read or decode within those limits.
pub(crate) fn decode_gif(bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Raw, String> {
    let (width, height) = header_size(bytes).ok_or_else(|| "a GIF cut short".to_owned())?;
    check_size(width, height)?;
    agree(width, height, expect)?;
    let pixels = u64::from(width) * u64::from(height);
    // The decoder holds a frame and the data of the file's extensions under this limit, so it is what the screen takes, or the file's length.
    let limit = NonZeroU64::new((pixels * 4).max(bytes.len() as u64)).ok_or_else(|| "an image of no size".to_owned())?;
    let unread = |e: DecodingError| if ends_before_a_frame(bytes, limit) { NO_FRAME.to_owned() } else { format!("a GIF that does not read: {e}") };
    let mut decoder = reader(limit).read_info(Cursor::new(bytes)).map_err(unread)?;
    let frame = decoder.next_frame_info().map_err(unread)?.ok_or_else(|| NO_FRAME.to_owned())?;
    let (left, top) = (usize::from(frame.left), usize::from(frame.top));
    let (frame_width, frame_height) = (usize::from(frame.width), usize::from(frame.height));
    let frame_pixels = frame_width as u64 * frame_height as u64;
    if frame_pixels == 0 || frame_pixels > pixels {
        return Err(format!("a GIF frame of {frame_width} by {frame_height} pixels on a screen of {width} by {height}"));
    }
    let mut frame_rgba = vec![0u8; usize::try_from(frame_pixels * 4).map_err(|_| "a GIF too large to hold".to_owned())?];
    decoder.read_into_buffer(&mut frame_rgba).map_err(|e| format!("a GIF that does not decode: {e}"))?;
    let rgba = on_canvas((width as usize, height as usize), (left, top), frame_width, &frame_rgba);
    Ok(Raw { width, height, rgba })
}

/// What the decoder is asked for: RGBA pixels, with no more than `limit` bytes held.
fn reader(limit: NonZeroU64) -> DecodeOptions {
    let mut options = DecodeOptions::new();
    options.set_color_output(ColorOutput::RGBA);
    options.set_memory_limit(MemoryLimit::Bytes(limit));
    options
}

/// Whether the file's end mark stands before any frame. The decoder reads a block by the byte after its first, so it takes a mark that is the file's last byte, as it is in every whole
/// file, for a file cut short. One byte more lets it read the mark.
fn ends_before_a_frame(bytes: &[u8], limit: NonZeroU64) -> bool {
    let longer = Cursor::new(bytes).chain(&[0u8][..]);
    reader(limit).read_info(longer).is_ok_and(|mut decoder| matches!(decoder.next_frame_info(), Ok(None)))
}

/// A clear canvas of `screen` pixels with the frame's rows, each `frame_width` pixels wide, laid from `place`; what lies past the canvas is lost.
fn on_canvas(screen: (usize, usize), place: (usize, usize), frame_width: usize, frame: &[u8]) -> Vec<u8> {
    let mut canvas = vec![0u8; screen.0 * screen.1 * 4];
    let shown = frame_width.min(screen.0.saturating_sub(place.0)) * 4;
    for (row, line) in frame.chunks_exact(frame_width * 4).enumerate().take(screen.1.saturating_sub(place.1)) {
        let start = ((place.1 + row) * screen.0 + place.0) * 4;
        if let (Some(to), Some(from)) = (canvas.get_mut(start..start + shown), line.get(..shown)) {
            to.copy_from_slice(from);
        }
    }
    canvas
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/gif/tests.rs"]
mod tests;
