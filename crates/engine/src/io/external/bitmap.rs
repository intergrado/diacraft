//! Pasted pictures (ours). PNG, JPEG, BMP, GIF, EMF and WMF are kept as they are, judged by their bytes as Insert, Pictures judges them
//! (a size past the most is refused from the header, before anything is decoded). A metafile is also read whole by the
//! metafile reader, so that a broken one is refused here and not shown as a placeholder. A device-independent bitmap and a TIFF are decoded to straight RGBA
//! (a TIFF by the renderer's reader, `diacraft_render::tiff_pixels`, which the page draws with) and kept as a PNG; a TIFF of a form that reader does not draw
//! is kept as it is (it is drawn as a placeholder). A device-independent bitmap's
//! alpha is its alpha mask's; one whose alpha is nothing anywhere is opaque (many programs leave that byte clear). A BMP file is no such bitmap:
//! its fourth byte is alpha, and a paste of one whose every pixel is see-through says that it has no visible pixels. A TIFF that is kept as it
//! is says that it shows as a placeholder, as an insertion of it does.

use crate::said;
use std::sync::Arc;

use super::{Content, Kind, Picture, Read, content};
use crate::draw::pictures::{self, Format, Info, MAX_PICTURE_BYTES};

// What the reader of a packed bitmap says of one it does not take (`diacraft_metafile::packed_dib`), as `dib` words it: two sentences a person reads.
const _: &str = said!("the bitmap is broken, or of a kind that is not read (a header under 40 bytes, or run-length, JPEG or PNG data)");
const _: &str = said!("the bitmap is larger than the 40 megapixels a bitmap may have");

/// A picture kept as its bytes are.
pub(super) fn as_is(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    // i18n: word = EMF picture | WMF picture | PNG picture | BMP picture | TIFF picture | JPEG picture | GIF picture
    let info = pictures::inspect(bytes).map_err(|problem| format!("the {} cannot be pasted: {}", kind.word(), problem.message))?;
    if matches!(info.format, Format::Emf | Format::Wmf) {
        let whole = (info.format != Format::Emf || emf_is_whole(bytes))
            && diacraft_metafile::parse(bytes).is_ok_and(|picture| picture.report.count(diacraft_metafile::Detail::CutShort) == 0);
        if !whole {
            // i18n: word = EMF picture | WMF picture
            return Err(format!("the {} is broken", kind.word()));
        }
    }
    let no_visible = info.format == Format::Bmp && pictures::has_no_visible_pixels(bytes);
    let placeholder = (!info.format.drawn(bytes)).then(|| info.format.undrawn_note().to_owned());
    // A bitmap on the clipboard is no file: it comes at 96 pixels to the inch, whatever resolution it states.
    let info = Info { width: info.at_96.0, height: info.at_96.1, ..info };
    let Read::Content(mut external) = content(Content::Picture(Picture { bytes: Arc::from(bytes), info })) else { return Ok(Read::Nothing(None)) };
    external.notes.extend(placeholder);
    // A BMP file whose every pixel is see-through is kept as it is and shows nothing, and the paste says so.
    if no_visible {
        external.notes.push(pictures::NO_VISIBLE_PIXELS_NOTE.to_owned());
    }
    Ok(Read::Content(external))
}

/// Whether an EMF's header record, and as many bytes as the header says the file has, are there: the reader draws what it can of one cut short.
fn emf_is_whole(bytes: &[u8]) -> bool {
    let word = |at: usize| bytes.get(at..at.checked_add(4)?).and_then(|b| <[u8; 4]>::try_from(b).ok()).map(u32::from_le_bytes);
    let (Some(record), Some(total)) = (word(4), word(48)) else { return false };
    record >= 88 && record <= total && usize::try_from(total).is_ok_and(|total| total <= bytes.len())
}

/// A packed device-independent bitmap (`CF_DIB`, `CF_DIBV5`).
pub(super) fn dib(bytes: &[u8]) -> Result<Read, String> {
    let bitmap = diacraft_metafile::packed_dib(bytes).map_err(|why| format!("the bitmap {why}"))?;
    let mut rgba = bitmap.rgba;
    if rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel[3] = 255;
        }
    }
    png_of(bitmap.width, bitmap.height, &rgba)
}

/// A TIFF's first picture.
pub(super) fn tiff(bytes: &[u8]) -> Result<Read, String> {
    // The size is asked of the header first, as an inserted file's is.
    pictures::inspect(bytes).map_err(|problem| problem.message)?;
    match diacraft_render::tiff_pixels(bytes, None) {
        Some(diacraft_render::Raw { width, height, rgba }) => png_of(width, height, &rgba),
        None => as_is(Kind::Tiff, bytes),
    }
}

/// A PNG of `rgba`, within the most bytes of a picture.
fn png_of(width: u32, height: u32, rgba: &[u8]) -> Result<Read, String> {
    as_is(Kind::Png, &png_bytes(width, height, rgba)?)
}

/// The file of a PNG of `rgba` (straight RGBA, rows from the top).
///
/// # Errors
/// In words, for pixels that do not fill the size, and a file past the most bytes of a picture.
pub(crate) fn png_bytes(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let failed = || "the picture could not be made a PNG".to_owned();
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().map_err(|_| failed())?;
        writer.write_image_data(rgba).map_err(|_| failed())?;
        writer.finish().map_err(|_| failed())?;
    }
    if out.len() as u64 > MAX_PICTURE_BYTES {
        return Err(format!("the picture is larger than the {} MiB a picture may be", MAX_PICTURE_BYTES / (1024 * 1024)));
    }
    Ok(out)
}
