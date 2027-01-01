//! A bitmap of a metafile: a Windows bitmap with its file header, whose rows may stand in a zlib stream, and a mask.

mod inflate;
mod rle;

use crate::dib::{self, Refusal};
use crate::limits::{Budget, MAX_BITMAP_PIXELS, MAX_BITMAP_SIDE};

use super::bounds;
use super::color::old_color;
use super::cursor::Cursor;

/// The compression that says a zlib stream follows.
const ZLIB: u32 = 0x0100_4453;
/// The compressions of rows: none, run lengths of 8 and of 4 bits, bit fields.
const NONE: u32 = 0;
const RUNS_OF_8: u32 = 1;
const RUNS_OF_4: u32 = 2;
const BIT_FIELDS: u32 = 3;
/// The two numbers that say a mask follows.
const MASKED: [u32; 2] = [0x2509_1962, 0xACB2_0201];
/// The bytes of the file header.
const FILE_HEADER: usize = 14;

/// Decoded pixels: straight RGBA, rows from the top.
pub(super) struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What the info header of a bitmap says.
struct Info {
    width: u32,
    height: u32,
    bits: u16,
    compression: u32,
    image_bytes: usize,
    colors_used: u32,
}

/// The pieces a bitmap is put together from once its rows are unpacked.
struct Parts {
    bits: u16,
    compression: u32,
    masks: Vec<u8>,
    table: Vec<u8>,
    rows: Vec<u8>,
}

impl Info {
    fn read(header: &[u8]) -> Option<Info> {
        let mut c = Cursor::new(header);
        c.u32()?;
        let (width, height) = (c.i32()?, c.i32()?);
        c.u16()?;
        let bits = c.u16()?;
        let compression = c.u32()?;
        let image_bytes = usize::try_from(c.u32()?).ok()?;
        // The pixels per metre.
        c.take(8)?;
        let colors_used = c.u32()?;
        let drawn = width > 0 && height != 0 && matches!(bits, 1 | 4 | 8 | 16 | 24 | 32);
        drawn.then(|| Info { width: width.unsigned_abs(), height: height.unsigned_abs(), bits, compression, image_bytes, colors_used })
    }

    /// The bytes of the colour table.
    fn table_bytes(&self) -> Option<usize> {
        if self.bits > 8 && self.colors_used > 256 {
            return None;
        }
        bounds::table_entries(self.bits, self.colors_used).checked_mul(4)
    }
}

/// Reads a bitmap and leaves `c` after it.
pub(super) fn read(c: &mut Cursor, budget: &mut Budget) -> Result<Bitmap, Refusal> {
    let broken = || Refusal::Undecodable;
    if c.take(FILE_HEADER).is_none_or(|h| !h.starts_with(b"BM")) {
        return Err(broken());
    }
    let size = usize::try_from(Cursor::new(c.rest()).u32().ok_or_else(broken)?).map_err(|_| broken())?;
    let header = c.take(size).filter(|h| h.len() >= 40).ok_or_else(broken)?;
    let info = Info::read(header).ok_or_else(broken)?;
    if info.width > MAX_BITMAP_SIDE || info.height > MAX_BITMAP_SIDE || u64::from(info.width) * u64::from(info.height) > MAX_BITMAP_PIXELS {
        budget.note_cap("bitmap size");
        return Err(Refusal::TooBig);
    }
    if !budget.has_pixels(u64::from(info.width) * u64::from(info.height)) {
        return Err(Refusal::TooBig);
    }
    let parts = if info.compression == ZLIB { packed(c, &info, budget)? } else { plain(c, &info, size)? };
    // The header as the rows are now stored, followed by the masks and the colour table.
    let mut head = header.to_vec();
    head.get_mut(14..16).ok_or_else(broken)?.copy_from_slice(&parts.bits.to_le_bytes());
    head.get_mut(16..20).ok_or_else(broken)?.copy_from_slice(&parts.compression.to_le_bytes());
    let entries = u32::try_from(parts.table.len() / 4).map_err(|_| broken())?;
    head.get_mut(32..36).ok_or_else(broken)?.copy_from_slice(&entries.to_le_bytes());
    head.extend_from_slice(&parts.masks);
    head.extend_from_slice(&parts.table);
    let decoded = dib::decode(&head, &parts.rows, false, budget)?;
    Ok(Bitmap { width: decoded.width, height: decoded.height, rgba: decoded.rgba })
}

/// Reads a bitmap and, when the two numbers of a mask follow it, what makes parts of it transparent.
pub(super) fn masked(c: &mut Cursor, budget: &mut Budget) -> Result<Bitmap, Refusal> {
    let mut bitmap = read(c, budget)?;
    let mut probe = *c;
    if [probe.u32(), probe.u32()] != MASKED.map(Some) {
        return Ok(bitmap);
    }
    *c = probe;
    match c.u8() {
        Some(0) => {}
        Some(1) => clear(&mut bitmap, old_color(c).ok_or(Refusal::Undecodable)?),
        Some(2) => {
            let mask = read(c, budget)?;
            apply(&mut bitmap, &mask);
        }
        _ => return Err(Refusal::Undecodable),
    }
    Ok(bitmap)
}

/// The parts of a bitmap stored as in a `.bmp` file.
fn plain(c: &mut Cursor, info: &Info, header_size: usize) -> Result<Parts, Refusal> {
    let broken = || Refusal::Undecodable;
    let masks = if info.compression == BIT_FIELDS && header_size == 40 { 12 } else { 0 };
    let masks = c.take(masks).ok_or_else(broken)?.to_vec();
    let table = c.take(info.table_bytes().ok_or_else(broken)?).ok_or_else(broken)?.to_vec();
    let rows = bounds::rows_bytes(info.width, info.height, info.bits).ok_or(Refusal::TooBig)?;
    let held = c.take(if info.image_bytes == 0 { rows } else { info.image_bytes }).ok_or_else(broken)?;
    match info.compression {
        NONE | BIT_FIELDS => Ok(Parts { bits: info.bits, compression: info.compression, masks, table, rows: held.to_vec() }),
        RUNS_OF_8 | RUNS_OF_4 => unpacked(info, info.compression, table, held),
        _ => Err(broken()),
    }
}

/// The parts of a bitmap whose colour table and rows stand in a zlib stream.
fn packed(c: &mut Cursor, info: &Info, budget: &mut Budget) -> Result<Parts, Refusal> {
    let broken = || Refusal::Undecodable;
    let coded = usize::try_from(c.u32().ok_or_else(broken)?).map_err(|_| broken())?;
    let plain = usize::try_from(c.u32().ok_or_else(broken)?).map_err(|_| broken())?;
    let inner = c.u32().ok_or_else(broken)?;
    let coded = c.take(coded).ok_or_else(broken)?;
    let table = info.table_bytes().ok_or_else(broken)?;
    // What the size, the bits and the colour table need, and not more.
    let held = plain.checked_sub(table).ok_or_else(broken)?;
    let fits = match inner {
        NONE => bounds::rows_bytes(info.width, info.height, info.bits) == Some(held),
        RUNS_OF_8 | RUNS_OF_4 => bounds::run_length_bytes(info.width, info.height).is_some_and(|most| held <= most),
        _ => false,
    };
    if !fits || !budget.work(plain as u64 / 4 + 1) {
        return Err(broken());
    }
    let mut table_and_rows = inflate::exactly(coded, plain).ok_or_else(broken)?;
    let rows = table_and_rows.split_off(table);
    if inner == NONE {
        return Ok(Parts { bits: info.bits, compression: NONE, masks: Vec::new(), table: table_and_rows, rows });
    }
    unpacked(info, inner, table_and_rows, &rows)
}

/// The parts of a bitmap of run lengths, unpacked to 8 bits a pixel.
fn unpacked(info: &Info, compression: u32, table: Vec<u8>, data: &[u8]) -> Result<Parts, Refusal> {
    let four = compression == RUNS_OF_4;
    if info.bits != if four { 4 } else { 8 } {
        return Err(Refusal::Undecodable);
    }
    let rows = rle::unpack(data, info.width, info.height, four).ok_or(Refusal::Undecodable)?;
    Ok(Parts { bits: 8, compression: NONE, masks: Vec::new(), table, rows })
}

/// Makes the pixels of one colour transparent.
fn clear(bitmap: &mut Bitmap, color: [u8; 3]) {
    for pixel in bitmap.rgba.as_chunks_mut::<4>().0 {
        if pixel[..3] == color {
            pixel[3] = 0;
        }
    }
}

/// Lays a mask on the bitmap: black is opaque, white is transparent, a gray lies between. A mask of another size is stretched
/// onto the bitmap.
fn apply(bitmap: &mut Bitmap, mask: &Bitmap) {
    let (width, height) = (u64::from(bitmap.width), u64::from(bitmap.height));
    for (i, pixel) in (0u64..).zip(bitmap.rgba.as_chunks_mut::<4>().0) {
        let (x, y) = (i % width.max(1), i / width.max(1));
        let (mx, my) = (x * u64::from(mask.width) / width.max(1), y * u64::from(mask.height) / height.max(1));
        let at = usize::try_from((my * u64::from(mask.width) + mx) * 4).ok();
        let Some(&[r, g, b]) = at.and_then(|at| mask.rgba.get(at..at.checked_add(3)?)) else { continue };
        let gray = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
        let alpha = u32::from(pixel[3]) * (255 - gray) / 255;
        pixel[3] = u8::try_from(alpha).unwrap_or(pixel[3]);
    }
}
