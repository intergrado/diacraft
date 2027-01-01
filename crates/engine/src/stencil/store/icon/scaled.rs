//! A master's stored icon as the 32 by 32 pixels that the icon commands speak.

use diacraft_render::icon_image::{self, Pixels};

/// The side of the picture, in pixels.
const SIDE: usize = 32;

/// The picture the icon text `text` holds, scaled to 32 by 32: red, green, blue and straight alpha, the rows from the top. `None` for a text that is no icon, for a kind of picture that is not
/// read and for a picture that cannot be read.
pub(crate) fn picture_of(text: &str) -> Option<Vec<u8>> {
    let (format, bytes) = super::decode(text).ok()?;
    scaled(&icon_image::decode(format.word(), &bytes)?)
}

/// `pixels` at 32 by 32, each pixel of the result from the one under its middle.
fn scaled(pixels: &Pixels) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        let from_y = (2 * y + 1) * pixels.height / (2 * SIDE);
        for x in 0..SIDE {
            let from_x = (2 * x + 1) * pixels.width / (2 * SIDE);
            let at = (from_y * pixels.width + from_x) * 4;
            out.extend_from_slice(pixels.rgba.get(at..at + 4)?);
        }
    }
    Some(out)
}
