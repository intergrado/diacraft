//! Each pixel's entry of a list: the nearest colour, the error spread on to the next pixels, or an ordered pattern.

use super::nearest::Nearest;

/// How a colour that is not in the list is shown.
#[derive(Clone, Copy)]
pub(super) enum Method {
    /// The nearest entry.
    Nearest,
    /// The nearest entry, its error spread to the pixels to come (Floyd and Steinberg's parts).
    Diffusion,
    /// The nearest entry of the colour moved up or down by an 8 by 8 pattern, over about `step` levels: the spacing of the list.
    Ordered {
        /// The levels between entries.
        step: u16,
    },
}

/// The entry of each pixel of `source` in `list`, rows of `width`. A pixel `colour_of` has no colour for is see-through: it takes
/// entry 0, which the caller replaces, and takes and gives no error.
pub(super) fn entries(source: &[[u8; 4]], width: usize, list: &[[u8; 3]], method: Method, colour_of: impl Fn([u8; 4]) -> Option<[u8; 3]>) -> Vec<u8> {
    let mut nearest = Nearest::new(list);
    let width = width.max(1);
    let mut out = Vec::with_capacity(source.len());
    // The errors in 16ths of a level: the row being done and the one below, with a slot past each end.
    let mut current = vec![[0_i32; 3]; width + 2];
    let mut next = vec![[0_i32; 3]; width + 2];
    for (y, row) in source.chunks(width).enumerate() {
        for (x, &pixel) in row.iter().enumerate() {
            let Some(colour) = colour_of(pixel) else {
                out.push(0);
                continue;
            };
            let index = match method {
                Method::Nearest => nearest.index_of(colour),
                Method::Ordered { step } => nearest.index_of(patterned(colour, x, y, step)),
                Method::Diffusion => {
                    let carried = current.get(x + 1).copied().unwrap_or_default();
                    let wanted = colour.iter().zip(carried).map(|(&c, error)| (i32::from(c) * 16 + error).clamp(0, 255 * 16));
                    let wanted: [i32; 3] = three(wanted);
                    let index = nearest.index_of(wanted.map(|level| level_of((level + 8) / 16)));
                    let got = list.get(usize::from(index)).copied().unwrap_or_default();
                    let error = three(wanted.iter().zip(got).map(|(&w, g)| w - i32::from(g) * 16));
                    spread(&mut current, &mut next, x, error);
                    index
                }
            };
            out.push(index);
        }
        std::mem::swap(&mut current, &mut next);
        next.fill([0; 3]);
    }
    out
}

/// Gives the error of the pixel at `x` to its neighbours: 7 parts in 16 to the right, 3 below to the left, 5 below, the rest below to
/// the right, so that no part is lost to rounding.
fn spread(current: &mut [[i32; 3]], next: &mut [[i32; 3]], x: usize, error: [i32; 3]) {
    let right = error.map(|e| e * 7 / 16);
    let below_left = error.map(|e| e * 3 / 16);
    let below = error.map(|e| e * 5 / 16);
    let below_right = three((0..3).map(|at| part(error, at) - part(right, at) - part(below_left, at) - part(below, at)));
    add(current, x + 2, right);
    add(next, x, below_left);
    add(next, x + 1, below);
    add(next, x + 2, below_right);
}

fn add(row: &mut [[i32; 3]], at: usize, error: [i32; 3]) {
    if let Some(slot) = row.get_mut(at) {
        for (total, part) in slot.iter_mut().zip(error) {
            *total += part;
        }
    }
}

fn part(values: [i32; 3], at: usize) -> i32 {
    values.get(at).copied().unwrap_or(0)
}

/// The three values of an iterator of three.
fn three(mut values: impl Iterator<Item = i32>) -> [i32; 3] {
    [(); 3].map(|()| values.next().unwrap_or(0))
}

fn level_of(value: i32) -> u8 {
    u8::try_from(value.clamp(0, 255)).unwrap_or(0)
}

/// `colour` moved by the pattern's threshold at `x`, `y`: from half a step down to half a step up.
fn patterned(colour: [u8; 3], x: usize, y: usize, step: u16) -> [u8; 3] {
    let offset = (i32::from(bayer(x % 8, y % 8)) * 2 + 1 - 64) * i32::from(step) / 128;
    colour.map(|c| level_of(i32::from(c) + offset))
}

/// The threshold, 0 to 63, of the 8 by 8 ordered pattern at `x`, `y` (each below 8).
fn bayer(x: usize, y: usize) -> u8 {
    let mut value = 0;
    for bit in 0..3 {
        let (x_bit, y_bit) = ((x >> bit) & 1, (y >> bit) & 1);
        value |= (((x_bit ^ y_bit) << 1) | y_bit) << (2 * (2 - bit));
    }
    u8::try_from(value).unwrap_or(0)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/palette/dither/tests.rs"]
mod tests;
