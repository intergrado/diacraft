//! A picture's own size, by its header alone (item 4): its pixels at its own resolution, or at 96 dots an inch where it states none. No picture
//! is decoded.

mod raster;
mod svg;
mod tiff;

use diacraft_doc::standin::{is_svg, is_webp};

/// Micrometres in an inch, a centimeter and a meter.
pub(crate) const INCH: f64 = 25_400.0;
const CENTIMETRE: f64 = 10_000.0;
const METRE: f64 = 1_000_000.0;

/// A resolution: dots to a length of so many micrometres.
type Resolution = Option<(f64, f64)>;

/// The width and height of the picture `bytes` hold, in micrometres; `None` where the header does not read, the picture states no size, or its format is not one
/// whose header is read.
pub(crate) fn own_size(bytes: &[u8]) -> Option<[u32; 2]> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        raster::png(bytes)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        raster::jpeg(bytes)
    } else if bytes.starts_with(b"BM") {
        raster::bmp(bytes)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        raster::gif(bytes)
    } else if is_webp(bytes) {
        raster::webp(bytes)
    } else if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        tiff::size(bytes)
    } else if is_svg(bytes) {
        svg::size(bytes)
    } else {
        let [width, height] = diacraft_metafile::natural_size_inches(bytes)?;
        sized(width * INCH, height * INCH)
    }
}

/// The size in whole micrometres, `None` when a side comes to nothing or is no number.
fn sized(width: f64, height: f64) -> Option<[u32; 2]> {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "checked to lie from 1 to u32::MAX")]
    let whole = |side: f64| (1.0..=f64::from(u32::MAX)).contains(&side.round()).then(|| side.round() as u32);
    Some([whole(width)?, whole(height)?])
}

/// The micrometres that `pixels` take at `resolution`; at 96 dots an inch where there is none, or where it leaves the picture no size.
fn extent(pixels: u32, resolution: Resolution) -> f64 {
    let at = |(dots, length): (f64, f64)| f64::from(pixels) * length / dots;
    match resolution.filter(|(dots, _)| *dots > 0.0).map(at) {
        Some(extent) if extent.is_finite() && extent.round() >= 1.0 => extent,
        _ => at((96.0, INCH)),
    }
}

/// The size of a raster of `width` by `height` pixels at the two resolutions.
fn of_pixels(width: u32, height: u32, [across, down]: [Resolution; 2]) -> Option<[u32; 2]> {
    if width == 0 || height == 0 {
        return None;
    }
    sized(extent(width, across), extent(height, down))
}

/// The bytes at `at`, `N` of them.
fn array<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/picturetype/own_size/tests.rs"]
mod tests;
