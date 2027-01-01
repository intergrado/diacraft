//! A picture of pixels made smaller by area average, so that one shown smaller than its pixels keeps its thin lines and stays sharp.
//!
//! The sampler of the raster mixes the 2 by 2 pixels nearest to a point, so past 2 to 1 some pixels of a picture are never read, and a picture made
//! smaller than it is shown is enlarged again and blurred. So its sizes go down by the square root of two: each way by itself, a picture takes the most
//! steps that leave at least one of its pixels to each pixel of the target, and less than the square root of two to one is left to the sampler. Two
//! steps are a halving. An odd step is one more average, by the square root of two, made last, from the halved picture. A side of `n` pixels goes to `n`
//! over two, or over the square root of two, rounded up, and each of its pixels is the average of the part of the side it stands for: no row is dropped
//! and nothing shifts.

use kurbo::Affine;
use vello_cpu::Pixmap;

/// The most halvings of a side: more than any picture the renderer keeps has.
const MOST_HALVINGS: u8 = 16;

/// The pixels of a side that make each pixel of the same side made shorter, or each pixel itself when it is not: where they begin, how many there are (at
/// most 3), and what each weighs, the weights adding to `total`.
struct Side {
    taps: Vec<(usize, usize, [u64; 3])>,
    total: u64,
}

impl Side {
    /// A side of `n` pixels made `m` long, `n` at most twice `m`.
    fn new(n: usize, m: usize) -> Side {
        // A side that is left is its own pixels, and each pixel of an even side halved is two whole pixels. Any other weighs parts.
        if m >= n {
            return Side { taps: (0..n).map(|k| (k, 1, [1, 0, 0])).collect(), total: 1 };
        }
        if n == 2 * m {
            return Side { taps: (0..m).map(|k| (2 * k, 2, [1, 1, 0])).collect(), total: 2 };
        }
        // In units of 1/m: pixel `k` of the shorter side covers [k n, (k + 1) n), pixel `i` of the whole one [i m, (i + 1) m).
        let taps = (0..m)
            .map(|k| {
                let (from, to) = (k * n, (k + 1) * n);
                let (first, end) = (from / m, to.div_ceil(m));
                let mut weights = [0u64; 3];
                for (slot, i) in weights.iter_mut().zip(first..end) {
                    *slot = (((i + 1) * m).min(to) - (i * m).max(from)) as u64;
                }
                (first, end - first, weights)
            })
            .collect();
        Side { taps, total: n as u64 }
    }
}

/// How many steps of the square root of two a picture of `width` by `height` pixels goes down each way, painted through `to_target` (its pixels to the
/// target's).
pub(super) fn steps(to_target: Affine, width: u16, height: u16) -> (u8, u8) {
    let [a, b, c, d, ..] = to_target.as_coeffs();
    (count(a.hypot(b), width), count(c.hypot(d), height))
}

/// The steps of a side of `side` pixels, one pixel step along it covering `step` pixels of the target: the most that leave a pixel of it to each of the
/// target, and never past one pixel.
fn count(step: f64, side: u16) -> u8 {
    let ratio = 1.0 / step;
    if !(ratio.is_finite() && ratio > 1.0) {
        return 0;
    }
    // A ratio that is a whole step but for its last bits is that step. At most twice `MOST_HALVINGS`, so the cast keeps it.
    let whole = (2.0 * ratio.log2() + 1.0e-6).floor().clamp(0.0, f64::from(2 * MOST_HALVINGS)) as u8;
    whole.min(2 * most(side))
}

/// The halvings that bring a side of `side` pixels down to one.
fn most(side: u16) -> u8 {
    let past = u32::from(side.max(1)) - 1;
    // At most 16.
    (u32::BITS - past.leading_zeros()) as u8
}

/// A side of `n` pixels made shorter by the square root of two, rounded up: the least `m` with `2 m m` not below `n n`.
fn by_root_two(n: u16) -> u16 {
    let half = (u64::from(n) * u64::from(n)).div_ceil(2);
    let root = half.isqrt();
    // At most `n`, so the cast keeps it.
    (root + u64::from(root * root < half)) as u16
}

/// How many halvings are made on the way to a picture gone down `to` steps each way: the halvings of both ways go together until one way has had its own.
fn levels(to: (u8, u8)) -> u8 {
    to.0.max(to.1) / 2
}

/// The width and height after halving number `level` (from 0) of a picture of `width` by `height` on the way to `to` steps each way.
fn halved_size(width: u16, height: u16, level: u8, to: (u8, u8)) -> (u16, u16) {
    let half = |side: u16, steps: u8| if level < steps / 2 { side.div_ceil(2) } else { side };
    (half(width, to.0), half(height, to.1))
}

/// Whether `to` has an odd step either way.
fn has_odd_step(to: (u8, u8)) -> bool {
    to.0 % 2 == 1 || to.1 % 2 == 1
}

/// The pixels read to make a picture of `width` by `height`, gone down `at` steps each way already, go down until it is `to` steps each way: what the work
/// of it is counted by.
pub(super) fn pixels_read(width: u16, height: u16, at: (u8, u8), to: (u8, u8)) -> u64 {
    if at == to {
        return 0;
    }
    let (mut w, mut h) = (width, height);
    let mut read = 0u64;
    for level in levels(at)..levels(to) {
        read = read.saturating_add(u64::from(w) * u64::from(h));
        (w, h) = halved_size(w, h, level, to);
    }
    if has_odd_step(to) {
        read = read.saturating_add(u64::from(w) * u64::from(h));
    }
    read
}

/// Whether a picture gone down `at` steps each way is on the way to one gone down `to`: it is that one, or it is only halved, both ways together until one
/// way has had its halvings. An odd step is made last, so a picture with one is on the way to no other.
pub(super) fn on_the_way(at: (u8, u8), to: (u8, u8)) -> bool {
    let level = levels(at);
    at == to || (!has_odd_step(at) && (at.0 / 2, at.1 / 2) == (level.min(to.0 / 2), level.min(to.1 / 2)))
}

/// `image`, gone down `at` steps each way already (on the way to `to`, and not `to`), gone on down until it is `to` steps each way; `None` if there is no
/// step to make.
pub(super) fn shrunk_from(image: &Pixmap, at: (u8, u8), to: (u8, u8)) -> Option<Pixmap> {
    let mut made: Option<Pixmap> = None;
    for level in levels(at)..levels(to) {
        let from = made.as_ref().unwrap_or(image);
        let (wide, high) = halved_size(from.width(), from.height(), level, to);
        made = Some(average(from, wide, high));
    }
    if has_odd_step(to) {
        let from = made.as_ref().unwrap_or(image);
        let wide = if to.0 % 2 == 1 { by_root_two(from.width()) } else { from.width() };
        let high = if to.1 % 2 == 1 { by_root_two(from.height()) } else { from.height() };
        made = Some(average(from, wide, high));
    }
    made
}

/// `image` made `wide` by `high`, neither side under half of its own: each pixel the average, to the nearest, of the premultiplied pixels it stands for, so
/// a clear pixel adds no colour.
fn average(image: &Pixmap, wide: u16, high: u16) -> Pixmap {
    let (width, height) = (usize::from(image.width()), usize::from(image.height()));
    let (across, down) = (Side::new(width, usize::from(wide)), Side::new(height, usize::from(high)));
    let mut out = Pixmap::new(wide, high);
    let source = image.data_as_u8_slice().as_chunks::<4>().0;
    let total = across.total * down.total;
    let mut slots = out.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut();
    for &(top, rows, down_weights) in &down.taps {
        for &(left, columns, across_weights) in &across.taps {
            let mut sum = [0u64; 4];
            for (&wy, y) in down_weights.iter().zip(top..top + rows) {
                let Some(line) = source.get(y * width + left..y * width + left + columns) else { continue };
                for (pixel, &wx) in line.iter().zip(&across_weights) {
                    let weight = wx * wy;
                    for (channel, value) in sum.iter_mut().zip(pixel) {
                        *channel += u64::from(*value) * weight;
                    }
                }
            }
            if let Some(slot) = slots.next() {
                // A whole number of 8-bit channels averaged is one.
                *slot = sum.map(|channel| nearest(channel, total) as u8);
            }
        }
    }
    out
}

/// `sum` over `total`, to the nearest; by a shift where the total is a power of two, which every side of an even length gives.
fn nearest(sum: u64, total: u64) -> u64 {
    let half = sum + total / 2;
    if total.is_power_of_two() { half >> total.trailing_zeros() } else { half / total }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/halving/tests.rs"]
mod tests;
