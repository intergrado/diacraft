//! The outline and the heading of a container made again: after its box changes, when its heading moves to another side, and when it takes another look of the gallery.

pub(crate) mod calls;
mod geometry;
pub(super) mod phase_line;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Section, Sheet, Value};

use super::settings::{number_cell, put as put_row, text_cell};
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::{Frame, GRADIENT, HEADING_ROW, STYLE_ROW, Side, StyleSpec, look};
use crate::stencil::plain;

/// Puts `sections` in place of the `Geometry` sections of the shape at `at` of the page's list: an outline that the layout of a flowchart draws itself, which no lane of a pool is.
pub(super) fn put_sections(doc: &mut Document, page: u32, at: usize, sections: Vec<Section>) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    geometry::put(doc, (page, &[index]), sections, (Side::Top, 0.0), (0.0, 0.0))
}

/// Makes the outline of the container at `at` again for its size (the strip's divider and the brackets are shares of the box worked out for a size): its `Geometry` and
/// nothing else, so that the look and the settings the person gave stay (`look` says why the outline is shares).
pub(super) fn regeometry(
    doc: &mut Document,
    page: u32,
    at: usize,
    style: &StyleSpec,
    side: Side,
    size: (f64, f64),
    band: f64,
) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let new = look(style, side, size, band);
    mend_phase_line(doc, page, index, style)?;
    geometry::put(doc, (page, &[index]), new.geometry, (side, band), size)
}

/// Makes the line of a phase of an older version solid before its outline is made again ([`phase_line`]).
fn mend_phase_line(doc: &mut Document, page: u32, index: u32, style: &StyleSpec) -> Result<(), Problem> {
    if style.frame != Frame::Edge {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    phase_line::mend_dashed_line(&mut shape.counted_sheet())
}

/// Puts the heading of the container at `at`, which wears `style`, on `side`: the outline, whose strip and divider lie on that side, the text block of the heading, and the row that names the side.
/// **Nothing else of the look**: the line, the fill and the format of the words are the style's from the day it was put on, or what a person or a flowchart's style gave the shape since. **Words
/// turned a quarter** (Rotate Lane Label) are turned on the new side too.
pub(super) fn turn_heading(
    doc: &mut Document,
    page: u32,
    at: usize,
    style: &StyleSpec,
    side: Side,
    size: (f64, f64),
    band: f64,
) -> Result<(), Problem> {
    let turned = doc.page(page).and_then(|p| p.shapes.get(at)).is_some_and(|shape| words_are_turned(&shape.sheet));
    write_words(doc, page, at, style, (side, turned), size, band)
}

/// [`turn_heading`] with the words turned as `turned` says.
pub(super) fn write_words(
    doc: &mut Document,
    page: u32,
    at: usize,
    style: &StyleSpec,
    (side, turned): (Side, bool),
    size: (f64, f64),
    band: f64,
) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    mend_phase_line(doc, page, index, style)?;
    draw_heading(doc, (page, &[index]), style, (side, turned), size, band)?;
    put_row(doc, page, at, HEADING_ROW, number_cell(f64::from(side.number())))
}

/// Draws the outline of `style` and puts the words in the strip on `side`, on the shape at a place of a page.
fn draw_heading(
    doc: &mut Document,
    (page, path): (u32, &[u32]),
    style: &StyleSpec,
    (side, turned): (Side, bool),
    size: (f64, f64),
    band: f64,
) -> Result<(), Problem> {
    let mut new = look(style, side, size, band);
    if turned {
        turn_quarter(&mut new.cells, side);
    }
    {
        let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("a shape went away"))?;
        let mut counted = shape.counted_sheet();
        for (name, cell) in new.cells.into_iter().filter(|(name, _)| is_text_block(name)) {
            counted.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    geometry::put(doc, (page, path), new.geometry, (side, band), size)
}

/// The angle of the words of a heading on `side` that are not turned: along the side, and down the other way on the right.
fn usual_angle(side: Side) -> f64 {
    match side {
        Side::Left => std::f64::consts::FRAC_PI_2,
        Side::Right => -std::f64::consts::FRAC_PI_2,
        Side::Top | Side::Bottom => 0.0,
    }
}

/// Whether the words of the shape whose sheet this is are turned a quarter from the angle of the side its heading is on: the state is the shape's own `TxtAngle`.
pub(super) fn words_are_turned(sheet: &Sheet) -> bool {
    let number = |cell: Option<&Cell>| cell.and_then(|c| c.value.as_ref()).and_then(Value::number);
    let Some(angle) = number(sheet.cell("TxtAngle")) else { return false };
    let side = sheet
        .sections
        .iter()
        .find(|s| s.name.as_str() == "User")
        .and_then(|s| s.rows.iter().find(|r| r.name.as_deref() == Some(HEADING_ROW)))
        .and_then(|row| number(row.cells.get("Value")))
        .map_or(Side::Top, Side::from_number);
    let off = (angle - usual_angle(side)).rem_euclid(std::f64::consts::PI);
    (off - std::f64::consts::FRAC_PI_2).abs() < 1.0e-6
}

/// Turns the words of the text block of `cells`, on a heading on `side`, a quarter from the angle of the side: the block's width and height change places, so that the words run along
/// the strip's thickness, and its pins with them.
fn turn_quarter(cells: &mut [(&'static str, Cell)], side: Side) {
    let held = |name: &str| cells.iter().find(|(n, _)| *n == name).map(|(_, cell)| cell.clone());
    let (width, height, pin_x, pin_y) = (held("TxtWidth"), held("TxtHeight"), held("TxtLocPinX"), held("TxtLocPinY"));
    for (name, cell) in cells {
        match *name {
            "TxtWidth" => height.iter().for_each(|h| *cell = h.clone()),
            "TxtHeight" => width.iter().for_each(|w| *cell = w.clone()),
            // The pins' formulas name their own length, so only their values change places.
            "TxtLocPinX" => cell.value = pin_y.as_ref().and_then(|c| c.value.clone()),
            "TxtLocPinY" => cell.value = pin_x.as_ref().and_then(|c| c.value.clone()),
            "TxtAngle" => *cell = plain(if side.is_vertical() { 0.0 } else { std::f64::consts::FRAC_PI_2 }),
            _ => {}
        }
    }
}

/// Whether a cell of a look is one of the text block, which lies along the heading's side.
fn is_text_block(name: &str) -> bool {
    name.starts_with("Txt")
}

/// Puts the look of `style` with the heading on `side` on the container at `at`, keeping its size, its text, its ties and its settings.
pub(super) fn restyle(doc: &mut Document, page: u32, at: usize, style: &StyleSpec, side: Side, size: (f64, f64), band: f64) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let new = look(style, side, size, band);
    {
        let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
        // The numbers are told by the look the part had.
        calls::number(shape);
        let mut counted = shape.counted_sheet();
        for (name, cell) in new.cells.into_iter().filter(|(name, _)| !is_text_block(name)) {
            counted.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        // The 0 that kept a theme's gradient off a tinted body is no part of a look without one.
        let is_kept_off = counted.sheet.cell(GRADIENT).is_some_and(|cell| *cell == plain(0.0));
        if !style.tint && is_kept_off {
            counted.remove_cell(&CellAddr::direct(GRADIENT));
        }
        // The heading's alignment is the style's; the other cells of its paragraph and characters are the person's.
        for section in new.text_sections.into_iter().filter(|s| s.name.as_str() == "Paragraph") {
            if let Some(row) = section.rows.first() {
                for (name, cell) in row.cells.iter() {
                    let addr = CellAddr::in_row("Paragraph", None, RowKey::Ix(0), name.as_str());
                    counted.set_cell(&addr, cell.clone()).map_err(|e| Problem::failed(e.to_string()))?;
                }
            }
        }
    }
    put_row(doc, page, at, STYLE_ROW, text_cell(style.id))?;
    turn_heading(doc, page, at, style, side, size, band)
}
