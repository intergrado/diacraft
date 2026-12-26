//! The stage of a picture: the background, the flips and the turn, then the see-through colour.

use crate::{Common, Pixels, Rotation};

/// `pixels` as `common` asks: laid on the background, flipped, turned, then the see-through colour made see-through.
///
/// A turn swaps the sides and the two resolutions. Every pixel of the see-through colour turns see-through, a white fill among
/// them.
pub fn stage(mut pixels: Pixels, common: &Common) -> Pixels {
    lay_on(&mut pixels.rgba, common.background);
    if common.flip_horizontal {
        mirror(&mut pixels.rgba, pixels.width);
    }
    if common.flip_vertical {
        upend(&mut pixels.rgba, pixels.width);
    }
    if common.rotation != Rotation::None {
        turn(&mut pixels, common.rotation == Rotation::Right);
    }
    if let Some(color) = common.transparent_color {
        clear(&mut pixels.rgba, color);
    }
    pixels
}

/// Puts `background` under the see-through parts; every pixel is opaque after it.
fn lay_on(rgba: &mut [u8], background: [u8; 3]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let [red, green, blue, alpha] = *pixel;
        if alpha < 255 {
            let [r, g, b] = [(red, background[0]), (green, background[1]), (blue, background[2])].map(|(over, under)| mix(over, under, alpha));
            *pixel = [r, g, b, 255];
        }
    }
}

/// `over` at `alpha` on `under`, to the nearest level.
fn mix(over: u8, under: u8, alpha: u8) -> u8 {
    let alpha = u32::from(alpha);
    let level = (u32::from(over) * alpha + u32::from(under) * (255 - alpha) + 127) / 255;
    u8::try_from(level).unwrap_or(u8::MAX)
}

/// Mirrors the rows left to right.
fn mirror(rgba: &mut [u8], width: u32) {
    for row in rgba.as_chunks_mut::<4>().0.chunks_exact_mut(row_length(width)) {
        row.reverse();
    }
}

/// Mirrors the picture top to bottom.
fn upend(rgba: &mut [u8], width: u32) {
    let mut rows = rgba.as_chunks_mut::<4>().0.chunks_exact_mut(row_length(width));
    while let (Some(top), Some(bottom)) = (rows.next(), rows.next_back()) {
        top.swap_with_slice(bottom);
    }
}

/// The pixels of a row: never 0, which `chunks_exact_mut` refuses.
fn row_length(width: u32) -> usize {
    usize::try_from(width).unwrap_or(usize::MAX).max(1)
}

/// A quarter turn, clockwise or not: the one working copy of the picture the stage makes.
fn turn(pixels: &mut Pixels, clockwise: bool) {
    let (width, height) = (row_length(pixels.width), row_length(pixels.height));
    let (from, _) = pixels.rgba.as_chunks::<4>();
    let mut turned = Vec::with_capacity(pixels.rgba.len());
    for row in 0..width {
        for column in 0..height {
            // Counterclockwise the right side goes to the top; clockwise the left side does.
            let (x, y) = if clockwise { (row, height - 1 - column) } else { (width - 1 - row, column) };
            turned.extend(from.get(y * width + x).copied().unwrap_or_default());
        }
    }
    pixels.rgba = turned;
    (pixels.width, pixels.height) = (pixels.height, pixels.width);
    pixels.ppi = (pixels.ppi.1, pixels.ppi.0);
}

/// Makes every pixel of `color` see-through.
fn clear(rgba: &mut [u8], color: [u8; 3]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        if pixel.first_chunk::<3>() == Some(&color) {
            *pixel = [color[0], color[1], color[2], 0];
        }
    }
}
