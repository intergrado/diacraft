//! The rows of a strip.

use std::io::{self, Write};

use super::{rows_per_strip, strip};
use crate::write::tiff::samples::samples;
use crate::{ColorFormat, Pixels, Reduction, TiffCompression};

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
fn a_strip_holds_8_kib_of_rows_and_one_row_at_least() {
    assert_eq!(rows_per_strip(50, 4_000), 163);
    assert_eq!(rows_per_strip(49_152, 100), 1);
    assert_eq!(rows_per_strip(50, 3), 3);
}

#[test]
fn a_strip_is_handed_to_the_file_a_row_or_less_at_a_time() {
    let pixels = picture(2_000, 100);
    let colours = samples(&pixels, ColorFormat::True24, Reduction::None);
    // Uncompressed the row itself; PackBits a header more for each 128 bytes at most; LZW through its buffer of 4 KiB; the fax
    // codes a byte at a time.
    let black_and_white = samples(&pixels, ColorFormat::Bilevel, Reduction::None);
    let cases = [
        (&colours, TiffCompression::None, 6_000),
        (&colours, TiffCompression::Packbits, 6_000 + 47),
        (&colours, TiffCompression::Lzw, 4 * 1024),
        (&black_and_white, TiffCompression::ModifiedHuffman, 1),
        (&black_and_white, TiffCompression::Group3, 1),
        (&black_and_white, TiffCompression::Group4, 1),
    ];
    for (samples, compression, piece) in cases {
        let mut handed = Pieces::default();
        strip(samples, compression, 0..100, &mut handed).unwrap();
        assert!(handed.largest <= piece, "{compression:?}: {} bytes at once, not {piece}", handed.largest);
        assert!(handed.total > 100, "{compression:?}: {}", handed.total);
    }
}
