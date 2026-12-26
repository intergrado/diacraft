//! A row of characters drawn as glyph outlines, one to a cell, for a grid that shows what a face holds.

use diacraft_fonts::Face;
use kurbo::{Affine, BezPath, Shape as _};
use vello_cpu::peniko::Color;
use vello_cpu::{Pixmap, RenderContext, RenderSettings, Resources};

use crate::frames::limits::{MAX_VIEW_PIXELS, MAX_VIEW_SIDE};
use crate::frames::rendered::Rendered;

/// The most cells of one sheet.
pub const MAX_SHEET_CELLS: usize = 64;
/// How far below the middle of a cell the base line lies, as a share of the letter's size: the middle of a capital and a descender.
const BASE_BELOW_MIDDLE: f64 = 0.3;

/// The characters of `cells`, each in its face, drawn side by side in square cells `side` pixels across, at `size` pixels to the em.
///
/// Every outline stands in the middle of its cell, all on one base line, black on nothing; one wider than its cell is made to fit it. A
/// character the face has no glyph for, and a glyph that is blank or cannot be read, leave their cell empty. Nothing is laid out or
/// shaped. A sheet of more than [`MAX_SHEET_CELLS`] cells, or past the limits of a view, is refused.
pub fn glyph_sheet(cells: &[(char, Face)], side: u32, size: f64) -> Rendered {
    let width = match sheet_width(cells.len(), side, size) {
        Ok(width) => width,
        Err(why) => return Rendered::refused(why),
    };
    let (Ok(wide), Ok(high)) = (u16::try_from(width), u16::try_from(side)) else {
        return Rendered::refused(format!("a sheet of {width} by {side} pixels"));
    };
    let mut ctx = RenderContext::new_with(wide, high, RenderSettings { num_threads: 0, ..RenderSettings::default() });
    ctx.set_paint(Color::from_rgba8(0, 0, 0, 255));
    let base = f64::from(side) / 2.0 + BASE_BELOW_MIDDLE * size;
    for (index, (c, face)) in cells.iter().enumerate() {
        let Some(path) = outline_of(face, *c) else { continue };
        let middle = f64::from(side) * (index as f64 + 0.5);
        ctx.set_transform(placed(&path, size / face.units_per_em().max(1.0), f64::from(side), middle, base));
        ctx.fill_path(&path);
    }
    let mut target = Pixmap::new(wide, high);
    ctx.flush();
    ctx.render(&mut target, &mut Resources::new());
    Rendered { rgba_premul: target.data_as_u8_slice().to_vec(), width, height: side, skipped: Vec::new() }
}

/// The width of a sheet of `count` cells, or why there is no such sheet.
fn sheet_width(count: usize, side: u32, size: f64) -> Result<u32, String> {
    if count == 0 || count > MAX_SHEET_CELLS {
        return Err(format!("a sheet holds 1 to {MAX_SHEET_CELLS} characters, not {count}"));
    }
    if !(size.is_finite() && size > 0.0 && size <= f64::from(MAX_VIEW_SIDE)) {
        return Err(format!("a letter of {size} pixels"));
    }
    let width = u32::try_from(count).ok().and_then(|n| n.checked_mul(side)).filter(|w| *w <= MAX_VIEW_SIDE && side > 0);
    let width = width.ok_or_else(|| format!("{count} cells of {side} pixels are wider than a view"))?;
    if u64::from(width) * u64::from(side) > MAX_VIEW_PIXELS {
        return Err(format!("a sheet of {width} by {side} pixels holds more than a view"));
    }
    Ok(width)
}

/// The outline of the glyph the face has for `c`, in font units, y up. `None` for a character with no glyph, a blank and a broken one.
fn outline_of(face: &Face, c: char) -> Option<BezPath> {
    let glyph = face.glyph_for(c);
    if glyph == 0 { None } else { face.outline(glyph) }
}

/// Puts `path`, in font units, at `scale` in the cell `side` pixels across whose middle is at `middle`, on the base line `base`.
fn placed(path: &BezPath, scale: f64, side: f64, middle: f64, base: f64) -> Affine {
    let bounds = path.bounding_box();
    let scale = if bounds.width() * scale > side { side / bounds.width() } else { scale };
    Affine::new([scale, 0.0, 0.0, -scale, middle - (bounds.x0 + bounds.x1) / 2.0 * scale, base])
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/render/src/lettering/glyph_sheet/tests.rs"]
mod tests;
