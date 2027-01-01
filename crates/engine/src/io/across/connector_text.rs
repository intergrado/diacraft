//! Portable text on DiaCraft's glued bends. See N5.
//! A reader can reroute the bend into a level frame with a signed height. Keep a displaced, chord-aligned
//! label's direction in the parent while leaving its pin and live route alone. The size of its block is the file's to say (`line_words.rs`).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, OdfShape, RowKey, SectionKey, Shape, route_row};

use super::hold::{put_on_page, rewrite_list};
use super::{MAX_STEPS, TOO_BIG};

/// The largest angle of a chord, in radians, that is level: the arithmetic of the ends leaves such a remainder, as a half turn of the shape an end is glued to
/// does (6.1e-16), and an `.odg` file, which keeps a hundredth of a millimetre, reads such a chord back at 0.
const LEVEL: f64 = 1.0e-9;

/// Whether a chord whose angle is `shape_angle` is level, or level but for the rounding of its ends.
fn is_level(shape_angle: f64) -> bool {
    shape_angle.abs() <= LEVEL
}

/// Only a numeric local angle of zero on a tilted chord belongs to this representation. Other turns are authored local rotations.
fn chord_heading(shape_angle: f64, text_angle: f64) -> Option<f64> {
    (text_angle == 0.0 && shape_angle != 0.0 && shape_angle.abs() <= std::f64::consts::PI).then_some(shape_angle)
}

/// A missing lookup is an unusable cell. A present numeric cell can itself have no formula.
fn has_native_text_cells<'a>(formula_at: impl Fn(&str) -> Option<Option<&'a str>>) -> bool {
    [
        ("Angle", Some("ATAN2(EndY-BeginY,EndX-BeginX)")),
        ("TxtWidth", Some("Width*1")),
        ("TxtHeight", Some("Height*1")),
        ("TxtLocPinX", Some("TxtWidth*0.5")),
        ("TxtLocPinY", Some("TxtHeight*0.5")),
        ("TxtPinX", None),
        ("TxtPinY", None),
        ("TxtAngle", None),
    ]
    .into_iter()
    .all(|(name, formula)| formula_at(name) == Some(formula))
}

/// Whether the cell `found` is the mark of a route, of either place of the words ([`route_row`]).
fn is_routed(found: Lookup<'_>) -> bool {
    let value = match found {
        Lookup::Found(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number),
        _ => None,
    };
    value == Some(1.0) || value == Some(route_row::WORDS_IN_BOX)
}

fn fit_bend(shape: &Shape, marker: &CellAddr) -> Option<Shape> {
    let sheet = &shape.sheet;
    if shape.del
        || shape.master.is_some()
        || shape.master_shape.is_some()
        || shape.text.as_ref()?.parts.is_empty()
        || shape.ext.get().is_some_and(|ext| ext.odf != OdfShape::default())
        || !is_routed(sheet.lookup(marker))
        || sheet.cell("FlipX").is_some()
        || sheet.cell("FlipY").is_some()
    {
        return None;
    }
    let geometry = sheet.section(&SectionKey::new("Geometry", Some(0)))?;
    if geometry.del || geometry.rows.len() < 3 || !geometry.rows.iter().skip(1).all(|row| row.row_type.as_deref() == Some("LineTo")) {
        return None;
    }
    // Match the native connector defaults exactly. A guarded, inherited or edited formula is the author's to keep.
    let numeric_cell = |name: &str| {
        let cell = sheet.cell(name)?;
        cell.error.is_none().then_some(())?;
        let value = cell.value.as_ref()?.number().filter(|v| v.is_finite())?;
        Some((cell, value))
    };
    if !has_native_text_cells(|name| numeric_cell(name).map(|(cell, _)| cell.formula.text())) {
        return None;
    }
    let number = |name| numeric_cell(name).map(|(_, value)| value);
    if number("Height")? != 0.0 || number("TxtHeight")? != 0.0 || number("TxtWidth")? != number("Width")? {
        return None;
    }
    if number("TxtPinX")? == number("LocPinX")? && number("TxtPinY")? == number("LocPinY")? {
        return None;
    }
    // A chord level within the rounding of its ends is level: its label needs nothing turned back, as on a chord at 0 exactly.
    let angle = number("Angle").filter(|angle| !is_level(*angle))?;
    let heading = chord_heading(angle, number("TxtAngle")?)?;
    let mut copy = shape.clone();
    let cells = &mut Arc::make_mut(&mut copy.sheet).cells;
    cells.get_mut("TxtAngle")?.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&format!("({heading} rad)-Angle"))));
    Some(copy)
}

/// Fit only shapes with both native endpoint links. Page and shape IDs remain local to each page.
pub(crate) fn for_vsdx(doc: &Document, rewrite_pages: bool) -> Result<Option<Document>, &'static str> {
    if !rewrite_pages {
        return Ok(None);
    }
    let marker = CellAddr::in_row("User", None, RowKey::name("DiaCraftRoute"), "Value");
    let mut out: Option<Document> = None;
    let mut steps = 0u64;
    for (at, page) in doc.pages.iter().enumerate() {
        steps = steps.saturating_add(page.connects.len() as u64);
        if steps > MAX_STEPS {
            return Err(TOO_BIG);
        }
        let mut ends = HashMap::<u32, u8>::new();
        for link in page.connects.iter() {
            let end = match link.from_cell.as_deref() {
                Some("BeginX") => 1,
                Some("EndX") => 2,
                _ => continue,
            };
            *ends.entry(link.from_sheet).or_default() |= end;
        }
        if ends.is_empty() {
            continue;
        }
        let mut fit = |shape: &Shape| {
            if ends.get(&shape.id) != Some(&3) {
                return None;
            }
            fit_bend(shape, &marker)
        };
        if let Some(shapes) = rewrite_list(&page.shapes, &mut fit, &mut steps)? {
            put_on_page(doc, &mut out, at, shapes);
        }
    }
    Ok(out)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/io/across/connector_text/kani_proofs.rs"]
mod kani_proofs;
