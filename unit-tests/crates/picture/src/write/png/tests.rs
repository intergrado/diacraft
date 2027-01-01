//! Packing, filtering and the resolution of the PNG writer.

use std::borrow::Cow;
use std::io::{self, Write};

use super::{filtered, indexed, pack, paeth, pixels_per_metre, scanlines, true_color};
use crate::{ColorFormat, Pixels, Reduction, reduce};

/// Notes what is handed on at once: the largest piece, and the bytes in all.
#[derive(Default)]
struct Pieces {
    largest: usize,
    total: usize,
}

impl Write for Pieces {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.largest = self.largest.max(bytes.len());
        self.total += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A picture of `width` by `height` with colours that change from pixel to pixel.
fn picture(width: u32, height: u32) -> Pixels {
    let byte = |n: u32| u8::try_from(n % 256).unwrap();
    let rgba = (0..height).flat_map(|y| (0..width).flat_map(move |x| [byte(x * 7 + y), byte(x + y * 13), byte(x * y), 255])).collect();
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

#[test]
fn palette_numbers_pack_from_the_high_bits_and_the_row_ends_on_a_whole_byte() {
    let packed = |row: &[u8], depth| {
        let mut out = Vec::new();
        pack(row, depth, &mut out);
        out
    };
    assert_eq!(packed(&[1, 0, 1, 1, 0, 0, 0, 1, 1], 1), [0b1011_0001, 0b1000_0000]);
    assert_eq!(packed(&[1, 2, 3], 4), [0x12, 0x30]);
    assert_eq!(packed(&[200, 7], 8), [200, 7]);
}

#[test]
fn the_resolution_rounds_to_the_nearest_pixel_to_the_metre() {
    let ppi = [1.0, 72.0, 96.0, 300.0, 65_535.0];
    assert_eq!(ppi.map(pixels_per_metre), [39, 2_835, 3_780, 11_811, 2_580_118]);
}

#[test]
fn the_paeth_predictor_takes_the_nearest_of_left_above_and_corner() {
    assert_eq!(paeth(10, 20, 10), 20);
    assert_eq!(paeth(20, 10, 10), 20);
    assert_eq!(paeth(10, 30, 20), 20);
    assert_eq!(paeth(255, 255, 0), 255);
}

#[test]
fn each_row_takes_the_filter_that_leaves_the_smallest_differences() {
    let row: [u8; 6] = [10, 20, 30, 10, 20, 30];
    let (mut out, mut second) = (Vec::new(), Vec::new());
    filtered(&row, &[0; 6], 3, &mut out);
    filtered(&row, &row, 3, &mut second);
    out.append(&mut second);
    // The first row has nothing above, so the pixel to the left says the most (filter 1). The second equals the one above (filter 2).
    assert_eq!(out, [1, 10, 20, 30, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn an_opaque_picture_of_24_bit_color_is_not_copied() {
    let pixels = picture(16, 16);
    let image = true_color(&pixels);
    assert!(matches!(image.samples, Cow::Borrowed(_)), "a second copy of the picture is held");
    assert_eq!(image.channels, 3);
}

#[test]
fn the_compressor_is_handed_one_row_at_a_time() {
    let (width, height) = (300, 200);
    let pixels = picture(width, height);
    let palette = reduce(&pixels, ColorFormat::Color16, Reduction::Adaptive);
    for interlace in [false, true] {
        // Behind the byte of its filter a row of 24-bit color takes three bytes a pixel, and one of a palette of 4 bits half a byte.
        for (image, row, least) in [(true_color(&pixels), 1 + 900, 180_000), (indexed(palette.clone(), 4), 1 + 150, 30_000)] {
            let mut handed = Pieces::default();
            scanlines(&image, interlace, &mut handed).unwrap();
            assert!(handed.largest <= row, "{} bytes at once, where a row is {row}", handed.largest);
            assert!(handed.total >= least, "{}", handed.total);
        }
    }
}
