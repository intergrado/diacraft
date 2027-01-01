//! The data of a BMP stored as run lengths (`BI_RLE8`, `BI_RLE4`), made into rows as an uncompressed BMP holds them.
//!
//! A command is two bytes. A count above 0 is a run of that many pixels. A count of 0 is followed by an end of line, the end of the
//! picture, a move to the right and up, or a number of pixels as they are. The first row of the data is the bottom row. A pixel that no
//! command writes stays at 0, the first color of the table. **Hostile bytes:** no command moves back, so each pixel is written at most
//! once; what lies past the end of a row or past the last row is passed over.

use super::cut_short;

/// The rows being written, and the place of the next pixel.
struct Canvas {
    rows: Vec<u8>,
    /// Whether a pixel is 4 bits, else 8.
    four: bool,
    width: usize,
    height: usize,
    stride: usize,
    x: usize,
    y: usize,
}

impl Canvas {
    /// Writes the next pixel of the row, if the row and the picture still have room for it.
    fn put(&mut self, number: u8) {
        if self.x >= self.width || self.y >= self.height {
            return;
        }
        let in_row = if self.four { self.x / 2 } else { self.x };
        if let Some(byte) = self.rows.get_mut(self.y * self.stride + in_row) {
            *byte |= if self.four && self.x.is_multiple_of(2) { number << 4 } else { number };
        }
        self.x += 1;
    }

    /// The `count` pixels as they are at the start of `data`, and the data after them: they are filled to a whole 16-bit word.
    fn literal<'a>(&mut self, data: &'a [u8], count: u8) -> Result<&'a [u8], String> {
        let length = if self.four { usize::from(count).div_ceil(2) } else { usize::from(count) };
        let pixels = data.get(..length).ok_or_else(cut_short)?;
        for i in 0..usize::from(count) {
            let byte = pixels.get(if self.four { i / 2 } else { i }).copied().unwrap_or_default();
            self.put(if self.four { half(byte, i) } else { byte });
        }
        Ok(data.get(length.next_multiple_of(2)..).unwrap_or_default())
    }

    /// Whether every row has been passed, or the last one is full: data may end there without its end mark.
    fn complete(&self) -> bool {
        self.y >= self.height || (self.y + 1 == self.height && self.x >= self.width)
    }
}

/// The number of pixel `i` of the two that one byte of 4-bit pixels holds in turn, the high half first.
fn half(byte: u8, i: usize) -> u8 {
    if i.is_multiple_of(2) { byte >> 4 } else { byte & 15 }
}

/// The rows of `data`, bottom row first, each of `stride` bytes: `four` bits to a pixel, or eight.
pub(super) fn rows(data: &[u8], four: bool, (width, height): (usize, usize), stride: usize) -> Result<Vec<u8>, String> {
    let mut canvas = Canvas { rows: vec![0; stride * height], four, width, height, stride, x: 0, y: 0 };
    let mut rest = data;
    while canvas.y < height {
        let Some((&[count, value], after)) = rest.split_first_chunk() else { break };
        rest = after;
        match (count, value) {
            (0, 0) => (canvas.x, canvas.y) = (0, canvas.y + 1),
            (0, 1) => return Ok(canvas.rows),
            (0, 2) => {
                let (&[right, up], after) = rest.split_first_chunk().ok_or_else(cut_short)?;
                rest = after;
                (canvas.x, canvas.y) = ((canvas.x + usize::from(right)).min(width), canvas.y.saturating_add(usize::from(up)));
            }
            (0, pixels) => rest = canvas.literal(rest, pixels)?,
            (count, value) => (0..usize::from(count)).for_each(|i| canvas.put(if four { half(value, i) } else { value })),
        }
    }
    if canvas.complete() { Ok(canvas.rows) } else { Err(cut_short()) }
}
