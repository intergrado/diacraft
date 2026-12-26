//! The pixels of a sheet: premultiplied RGBA that the tiles and the names are laid over.

use diacraft_color::Rgba;
use diacraft_render::{Rendered, Skipped};

/// The pixels of a sheet.
pub(super) struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Canvas {
    /// A sheet of `width` by `height` pixels of `paper`, or of nothing. The caller has held the size to the limits of a picture.
    pub(super) fn new(width: u32, height: u32, paper: Option<Rgba>) -> Canvas {
        let count = (width as usize).saturating_mul(height as usize);
        let color = paper.map_or([0; 4], premultiplied);
        Canvas { width, height, pixels: color.repeat(count) }
    }

    /// Lays `frame` (premultiplied, rows of `width` pixels) over the sheet, its upper left corner at (`x`, `y`). What falls outside is left out.
    pub(super) fn place(&mut self, frame: &[u8], width: u32, x: u32, y: u32) {
        let row_bytes = (width as usize).saturating_mul(4);
        if row_bytes == 0 {
            return;
        }
        for (row, pixels) in frame.chunks_exact(row_bytes).enumerate() {
            let Ok(row) = u32::try_from(row) else { return };
            let Some(line) = y.checked_add(row).and_then(|line| self.row_from(x, line)) else { return };
            for (under, over) in line.as_chunks_mut::<4>().0.iter_mut().zip(pixels.as_chunks::<4>().0) {
                lay(under, *over);
            }
        }
    }

    /// The outline of the square of side `side` at (`x`, `y`), `inset` pixels inside it and `thick` pixels wide, in `color`.
    pub(super) fn outline(&mut self, (x, y, side): (u32, u32, u32), inset: u32, thick: u32, color: Rgba) {
        let color = premultiplied(color);
        let inner = side.saturating_sub(inset.saturating_mul(2));
        for row in 0..inner {
            let Some(line) = y.checked_add(inset).and_then(|top| top.checked_add(row)).and_then(|line| self.row_from(x.saturating_add(inset), line))
            else {
                return;
            };
            let edge_row = row < thick || row >= inner.saturating_sub(thick);
            for (column, under) in line.as_chunks_mut::<4>().0.iter_mut().take(inner as usize).enumerate() {
                let column = u32::try_from(column).unwrap_or(u32::MAX);
                if edge_row || column < thick || column >= inner.saturating_sub(thick) {
                    lay(under, color);
                }
            }
        }
    }

    /// The finished sheet, with what its frames left out.
    pub(super) fn into_rendered(self, skipped: Vec<Skipped>) -> Rendered {
        Rendered { rgba_premul: self.pixels, width: self.width, height: self.height, skipped }
    }

    /// The bytes of the row `line` from the pixel `x` to the right edge; `None` outside the sheet.
    fn row_from(&mut self, x: u32, line: u32) -> Option<&mut [u8]> {
        if x >= self.width || line >= self.height {
            return None;
        }
        let start = (line as usize).checked_mul(self.width as usize)?;
        let from = start.checked_add(x as usize)?.checked_mul(4)?;
        let to = start.checked_add(self.width as usize)?.checked_mul(4)?;
        self.pixels.get_mut(from..to)
    }
}

/// A straight colour as the premultiplied pixel.
fn premultiplied(color: Rgba) -> [u8; 4] {
    let times = |c: u8| u8::try_from((u32::from(c) * u32::from(color.a) + 127) / 255).unwrap_or(u8::MAX);
    [times(color.r), times(color.g), times(color.b), color.a]
}

/// `over` laid on `under`, both premultiplied.
fn lay(under: &mut [u8; 4], over: [u8; 4]) {
    let clear = 255 - u32::from(over[3]);
    for (below, above) in under.iter_mut().zip(over) {
        let kept = (u32::from(*below) * clear + 127) / 255;
        *below = u8::try_from(u32::from(above) + kept).unwrap_or(u8::MAX);
    }
}
