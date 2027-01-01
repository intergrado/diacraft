//! Samples packed into bytes.

use super::{Source, packed, samples};
use crate::{ColorFormat, Pixels, Reduction};

/// A picture of `width` by `height` with colours that change from pixel to pixel.
fn picture(width: u32, height: u32) -> Pixels {
    let byte = |n: u32| u8::try_from(n % 256).unwrap();
    let rgba = (0..height).flat_map(|y| (0..width).flat_map(move |x| [byte(x * 7 + y), byte(x + y * 13), byte(x * y), 255])).collect();
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

#[test]
fn samples_pack_from_the_highest_bits_and_each_row_starts_a_byte() {
    // Two rows of three 4-bit samples.
    assert_eq!(packed(&[1, 2, 3, 4, 5, 6], 3, 4), [0x12, 0x30, 0x45, 0x60]);
    // Two rows of nine 1-bit samples.
    let bits = [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0];
    assert_eq!(packed(&bits, 9, 1), [0xaa, 0x80, 0x7f, 0x00]);
}

#[test]
fn no_copy_of_the_picture_is_held_but_the_levels_of_its_grays() {
    let pixels = picture(40, 30);
    let colours = samples(&pixels, ColorFormat::True24, Reduction::None);
    assert!(matches!(colours.source, Source::Colours(_)), "a second copy of the picture is held");
    for color in [ColorFormat::Bilevel, ColorFormat::Gray16, ColorFormat::Gray256] {
        let grays = samples(&pixels, color, Reduction::None);
        assert!(matches!(&grays.source, Source::Levels(levels) if levels.len() == 40 * 30), "{color:?}");
    }
}
