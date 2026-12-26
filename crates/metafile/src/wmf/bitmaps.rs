//! The bitmap records of a WMF (MS-WMF 2.3.1): each takes a rectangle of its bitmap to a rectangle of the picture.

use std::sync::Arc;

use super::{bitmap16, rect, yx};
use crate::bytes::Bytes;
use crate::canvas::Canvas;
use crate::dib::{self, Blend, Decoded, Refusal, SRCCOPY};
use crate::gdi::Gdi;
use crate::model::{BitmapItem, Detail, Drawn, Image};
use crate::raster;

/// Plays a record that copies from a bitmap; false for any other.
pub(super) fn record(g: &mut Gdi, cv: &mut Canvas, func: u16, r: Bytes) -> bool {
    match func {
        0x0940 => device_copy(g, cv, r, func, "META_DIBBITBLT"),
        0x0B41 => device_copy(g, cv, r, func, "META_DIBSTRETCHBLT"),
        0x0922 => device_copy(g, cv, r, func, "META_BITBLT"),
        0x0B23 => device_copy(g, cv, r, func, "META_STRETCHBLT"),
        0x0F43 => stretch_dib(g, cv, r),
        0x0D33 => set_dib_to_device(g, cv, r),
        _ => return false,
    }
    true
}

/// `META_BITBLT`, `META_STRETCHBLT`, `META_DIBBITBLT` and `META_DIBSTRETCHBLT`, whose source is a device that holds the bitmap: a raster
/// operation, the source and destination, then a `Bitmap16` or a packed bitmap. The form with no bitmap is told by its size, the function's
/// high byte plus 3 words, and fills its destination by the raster operation. The source's rows count from the picture's top.
fn device_copy(g: &mut Gdi, cv: &mut Canvas, r: Bytes, func: u16, name: &str) {
    let Some(rop) = r.u32(6) else { return };
    if r.len() == (usize::from(func >> 8) + 3) * 2 {
        if let Some([x, y, width, height]) = rect(r, r.len() - 8) {
            raster::fill_by_rop(g, cv, [x, y, x + width, y + height], rop);
        }
        return;
    }
    let stretch = matches!(func, 0x0B41 | 0x0B23);
    let Some((src, dst)) = rectangles(r, 10, stretch) else { return };
    let at = if stretch { 26 } else { 22 };
    let img = if matches!(func, 0x0922 | 0x0B23) {
        // A bitmap of a device holds no colours: it takes the text and background colours of the moment.
        let bytes = Bytes(r.0.get(at..).unwrap_or(&[]));
        let decoded = bitmap16::decode(bytes, [g.dc.text_color, g.dc.bk_color], cv.budget);
        taken(cv, name, decoded)
    } else {
        packed(cv, r, at, name).and_then(|(info, bits)| {
            let decoded = dib::decode(info, bits, false, cv.budget);
            taken(cv, name, decoded)
        })
    };
    if let Some(img) = img {
        draw(g, cv, img, name, rop, src, dst);
    }
}

/// `META_STRETCHDIB`: a raster operation, the colour usage, the source and destination, then a packed bitmap. The source is the bitmap itself,
/// whose rows count from its own origin: up from the lower-left corner of a bottom-up one.
fn stretch_dib(g: &mut Gdi, cv: &mut Canvas, r: Bytes) {
    const NAME: &str = "META_STRETCHDIB";
    let (Some(rop), Some(usage)) = (r.u32(6), r.u16(10)) else { return };
    let Some((src, dst)) = rectangles(r, 12, true) else { return };
    if !direct_colours(cv, NAME, usage) {
        return;
    }
    let Some((info, bits)) = packed(cv, r, 28, NAME) else { return };
    let decoded = dib::decode(info, bits, false, cv.budget);
    let Some(img) = taken(cv, NAME, decoded) else { return };
    let [x, y, width, height] = src;
    let flip = img.bottom_up && width > 0.0 && height > 0.0;
    let y = if flip { f64::from(img.height) - y - height } else { y };
    draw(g, cv, img, NAME, rop, [x, y, width, height], dst);
}

/// `META_SETDIBTODEV`: the colour usage, the count and the first of the rows the record holds, the source, the size and the destination, then a
/// packed bitmap with those rows. A copy of pixels to as many units: only the rows of the source that the record holds are drawn, each where
/// the whole bitmap would have it.
fn set_dib_to_device(g: &mut Gdi, cv: &mut Canvas, r: Bytes) {
    const NAME: &str = "META_SETDIBTODEV";
    let (Some(usage), Some(count), Some(start)) = (r.u16(6), r.u16(8), r.u16(10)) else { return };
    let Some(([x, y, width, height], [dx, dy, ..])) = rectangles(r, 12, false) else { return };
    if !direct_colours(cv, NAME, usage) || width <= 0.0 {
        return;
    }
    let Some((info, bits)) = packed(cv, r, 24, NAME) else { return };
    let band = dib::decode_band(info, bits, u32::from(start), u32::from(count), cv.budget);
    let Some(Some(img)) = taken(cv, NAME, band) else { return };
    // The rows as the bitmap stores them: those of the source rectangle that the record holds.
    let start = f64::from(start);
    let end = start + f64::from(img.height);
    let (first, last) = (y.max(start), (y + height).min(end));
    if first >= last {
        return;
    }
    // A bottom-up bitmap's last stored row is the top of what the record holds, and of the source rectangle.
    let (row, down) = if img.bottom_up { (end - last, y + height - last) } else { (first - start, first - y) };
    let rows = last - first;
    draw(g, cv, img, NAME, SRCCOPY, [x, row, width, rows], [dx, dy + down, width, rows]);
}

/// The source and destination `[x, y, width, height]` of a copy whose fields start at `at`. A stretching record gives the source's size and
/// corner, then the destination's; the others give the source's corner, then one size and the destination's corner.
fn rectangles(r: Bytes, at: usize, stretch: bool) -> Option<([f64; 4], [f64; 4])> {
    if stretch {
        return Some((rect(r, at)?, rect(r, at + 8)?));
    }
    let [x, y] = yx(r, at)?;
    let dst @ [_, _, width, height] = rect(r, at + 4)?;
    Some(([x, y, width, height], dst))
}

/// Whether the record's colour table holds colours. `DIB_PAL_COLORS` and its like name entries of a palette, and no palette of a WMF is kept.
fn direct_colours(cv: &mut Canvas, name: &str, usage: u16) -> bool {
    if usage != 0 {
        cv.note(Detail::BitmapUndecodable, || format!("{name}: a bitmap whose colours are indexes of a palette, which is not kept"));
    }
    usage == 0
}

/// The info (header, masks, colour table) and the pixels of the packed bitmap at `at`.
fn packed<'a>(cv: &mut Canvas, r: Bytes<'a>, at: usize, name: &str) -> Option<(&'a [u8], &'a [u8])> {
    let Some(dib) = r.0.get(at..).filter(|d| d.len() > 40) else {
        cv.note(Detail::BitmapUndecodable, || format!("{name}: a bitmap that is cut short"));
        return None;
    };
    let Some(info_len) = dib::packed_info_len(dib) else {
        cv.note(Detail::BitmapUndecodable, || format!("{name}: a bitmap whose header does not read"));
        return None;
    };
    Some(dib.split_at(dib::rows_start(dib, info_len).min(dib.len())))
}

/// What was decoded, or nothing and the reason in the report.
fn taken<T>(cv: &mut Canvas, name: &str, decoded: Result<T, Refusal>) -> Option<T> {
    match decoded {
        Ok(v) => Some(v),
        Err(Refusal::TooBig) => {
            cv.budget.note_cap("bitmap size");
            None
        }
        Err(Refusal::Undecodable) => {
            cv.note(Detail::BitmapUndecodable, || format!("{name}: a bitmap that does not decode"));
            None
        }
    }
}

/// Draws the rectangle `src` of `img`, its rows counted from the top, to `dst`, both `[x, y, width, height]`, by the raster operation `rop`. A
/// source with no size is the whole bitmap.
fn draw(g: &mut Gdi, cv: &mut Canvas, mut img: Decoded, name: &str, rop: u32, src: [f64; 4], dst: [f64; 4]) {
    if !dib::prepare(&mut img, Blend::Rop(rop)) {
        cv.note(Detail::RecordSkipped, || format!("{name}: a bitmap by a raster operation this crate does not draw"));
        return;
    }
    let whole = [0.0, 0.0, f64::from(img.width), f64::from(img.height)];
    let src = if src[2] > 0.0 && src[3] > 0.0 { src } else { whole };
    let xf = g.to_frame();
    let quad = [xf.apply([dst[0], dst[1]]), xf.apply([dst[0] + dst[2], dst[1]]), xf.apply([dst[0], dst[1] + dst[3]])];
    let item = BitmapItem { image: Image::Rgba { width: img.width, height: img.height, data: Arc::new(img.rgba) }, src: Some(src), quad };
    cv.emit(&g.dc.effective.clone(), Drawn::Bitmap(Box::new(item)), 0);
}
