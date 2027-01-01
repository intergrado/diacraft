//! The lengths the headers hold, and the levels of 16-bit colour.

use std::io::{self, Write};

use super::{Rows, high_color, indexed, lengths, level, pixel_rows, true_color};
use crate::{BmpChoices, ColorFormat, PictureError, Pixels, Reduction};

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
fn a_file_of_4_gib_or_more_is_refused_in_words() {
    let most = usize::try_from(u32::MAX).unwrap() - 54;
    assert_eq!(lengths(0, most).map(|found| found.file), Ok(u32::MAX));
    let refused = PictureError::Refused("a BMP file holds less than 4 GiB: lower the resolution or the size".to_owned());
    for (table, data) in [(0, most + 1), (1, most), (0, usize::MAX), (usize::MAX, 0)] {
        assert_eq!(lengths(table, data).map(|found| found.file), Err(refused.clone()), "{table} and {data}");
    }
}

#[test]
fn the_lengths_count_the_headers_the_table_and_the_pixels() {
    let found = lengths(12, 100).unwrap();
    assert_eq!((found.file, found.pixels_at, found.data), (166, 66, 100));
}

#[test]
fn a_channel_takes_the_nearest_level_and_every_level_comes_back() {
    assert_eq!([0, 4, 5, 131, 255].map(|channel| level(channel, 31)), [0, 0, 1, 16, 31]);
    for most in [31, 63] {
        for n in 0..=most {
            // What a reader makes of level `n`.
            let channel = u8::try_from(n * 255 / most).unwrap();
            assert_eq!(level(channel, most), n, "{n} of {most}");
        }
    }
}

#[test]
fn the_rows_go_into_the_file_one_at_a_time() {
    let pixels = picture(301, 40);
    let palette = |color, run_lengths| indexed(&pixels, &BmpChoices { run_lengths, color, reduction: Reduction::Adaptive }).unwrap();
    // A row of 301 pixels padded to 4 bytes; as run lengths at most two bytes a pixel and the two that end the row.
    let cases = [
        (true_color(&pixels), 904),
        (high_color(&pixels), 604),
        (palette(ColorFormat::Color256, false), 304),
        (palette(ColorFormat::Color16, false), 152),
        (palette(ColorFormat::Color256, true), 2 * 301 + 2),
    ];
    for (bitmap, row) in cases {
        let mut handed = Pieces::default();
        pixel_rows(301, &bitmap.rows, &mut handed).unwrap();
        assert!(handed.largest <= row, "{} bytes at once, where a row is {row}", handed.largest);
        assert!(handed.total >= 40 * 2, "{}", handed.total);
    }
}

#[test]
fn a_picture_of_24_or_16_bit_color_is_not_copied() {
    let pixels = picture(8, 8);
    assert!(matches!(true_color(&pixels).rows, Rows::Bgr(_)));
    assert!(matches!(high_color(&pixels).rows, Rows::High(_)));
}
