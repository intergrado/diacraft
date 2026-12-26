//! The side and the resolution of a JPG.

use ::jpeg_encoder::ImageBuffer as _;

use super::{Rows, dots, side};
use crate::{JpegColor, PictureError, Pixels};

/// A picture of `width` by `height` with colours that change from pixel to pixel.
fn picture(width: u32, height: u32) -> Pixels {
    let byte = |n: u32| u8::try_from(n % 256).unwrap();
    let rgba = (0..height).flat_map(|y| (0..width).flat_map(move |x| [byte(x * 7 + y), byte(x + y * 13), byte(x * y), 255])).collect();
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

#[test]
fn a_side_past_65_535_is_refused_in_words() {
    assert_eq!(side(65_535), Ok(65_535));
    let why = "a side of a JPG is at most 65,535 pixels, not 65536";
    assert_eq!(side(65_536), Err(PictureError::Refused(why.to_owned())));
}

#[test]
fn the_resolution_is_in_whole_pixels_to_the_inch() {
    assert_eq!(dots((72.5, 96.25)), (73, 96));
    assert_eq!(dots((1.0, 65_535.0)), (1, 65_535));
}

#[test]
fn the_encoder_is_given_one_row_of_the_picture_at_a_time() {
    let pixels = picture(33, 5);
    let cases = [(JpegColor::Rgb, [33, 33, 33, 0]), (JpegColor::Ycc, [33, 33, 33, 0]), (JpegColor::Gray, [33, 0, 0, 0]), (JpegColor::Cmyk, [33; 4])];
    for (color, lengths) in cases {
        let mut buffers = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        Rows { pixels: &pixels, color, width: 33, height: 5 }.fill_buffers(2, &mut buffers);
        assert_eq!(buffers.each_ref().map(Vec::len), lengths, "{color:?}");
    }
}
