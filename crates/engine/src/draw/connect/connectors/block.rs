//! The outline of a connector that is drawn as a wide arrow or a pair of lines ([`Block`]): made again whenever the rows of the route are
//! written, and its width as a handle and the Size & Position window change it.
//!
//! The route is the connector's first `Geometry` section, which is not drawn, and the outline the second, whose places are formulas of the route's rows. Formulas alone follow new places
//! of the same rows; a route with other bends has other rows, so [`follow_route`] makes the outline's rows, those of its `Scratch` section and the place of its handle for them.

use std::sync::Arc;

use diacraft_doc::connector_block::has_outline;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, RowKey, Rows, Section, SectionKey, Shape, ShapeRef, SheetRef, Value};
use diacraft_mxfile::block::{Block, Drawn, Now, OUTLINE_IX, WIDTH_ROW};

use super::put;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::{Problem, shape_mut, write_cells};
use crate::stencil::number_text;

/// A line of this many inches or less leaves the body as wide as its row says: one px.
const PX: f64 = 0.01;

/// The address of the `Value` of the `User` row `name`.
fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The block that the connector of `sheet` is drawn as; `None` for any other shape.
pub(crate) fn block_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<Block> {
    let SheetRef::Shape(at) = sheet else { return None };
    if !reader.doc().shape(at).is_some_and(|shape| has_outline(&shape.sheet)) {
        return None;
    }
    let text = |addr: &CellAddr| reader.resolver().resolve(sheet, addr).and_then(|found| reader.worked().text_of(sheet, addr, &found));
    let number = |addr: &CellAddr| reader.resolver().resolve(sheet, addr).and_then(|found| reader.worked().number_of(sheet, addr, &found));
    Block::from_cells(text, number)
}

/// Whether the `Geometry` section `ix` of the shape at `at` is the outline of a block, which follows the route and is not carried or turned by itself.
pub(in crate::draw) fn is_outline(reader: &Reader<'_>, at: &ShapeRef, ix: Option<u32>) -> bool {
    ix == Some(OUTLINE_IX) && block_of(reader, &SheetRef::Shape(at.clone())).is_some()
}

/// Which ends of the connector of `sheet` have an arrow, the begin's first.
pub(in crate::draw) fn arrows_of(reader: &Reader<'_>, sheet: &SheetRef) -> [bool; 2] {
    ["BeginArrow", "EndArrow"].map(|name| reader.number(sheet, name) != 0.0)
}

/// The weight of the line of `sheet` as a length of the drawing.
fn line_of(reader: &Reader<'_>, sheet: &SheetRef, page: u32) -> f64 {
    reader.number(sheet, "LineWeight") * reader.units_per_inch(page)
}

/// Makes the outline of the connector at `path` of page `page` again after the rows of its section `ix` were written: nothing for a section that is not the route, and for a connector that
/// is a line. A route that has no outline (one of too many points) is drawn as a plain line until it has another.
pub(super) fn follow_route(doc: &mut Document, page: u32, path: &[u32], ix: Option<u32>) -> Result<(), Problem> {
    let at = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
    if ix != Some(0) || !doc.shape(&at).is_some_and(|shape| has_outline(&shape.sheet)) {
        return Ok(());
    }
    let sheet = SheetRef::Shape(at.clone());
    let (block, drawn) = {
        let reader = Reader::new(doc);
        let Some(block) = block_of(&reader, &sheet) else { return Ok(()) };
        let route = doc.shape(&at).and_then(|shape| shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == ix));
        let rows: Vec<_> = route.map(|section| section.rows.iter().map(Arc::clone).collect()).unwrap_or_default();
        let hidden = reader.addr_number(&sheet, &CellAddr::in_section("Geometry", ix, "NoShow")) != 0.0;
        let now = Now { line: line_of(&reader, &sheet, page), arrows: arrows_of(&reader, &sheet), hidden };
        let drawn = block.drawn(&rows, now, |formula, value, unit| {
            let cell = Cell::with_formula(formula, Some(Value::number9(value)));
            Ok::<Cell, Problem>(if let Some(unit) = unit { cell.with_unit(unit) } else { cell })
        })?;
        (block, drawn)
    };
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("the connector went away"))?;
    write_outline(shape, &block, drawn)
}

/// Puts the rows of an outline into the shape.
fn write_outline(shape: &mut Shape, block: &Block, drawn: Option<Drawn>) -> Result<(), Problem> {
    let mut counted = shape.counted_sheet();
    let flag = |section: &mut Section, name: &str, on: bool| put(&mut section.cells, name, Cell::number(if on { 1.0 } else { 0.0 }));
    flag(counted.section_mut(&SectionKey::new("Geometry", Some(0)))?, "NoLine", drawn.is_some());
    let outline = counted.section_mut(&SectionKey::new("Geometry", Some(OUTLINE_IX)))?;
    flag(outline, "NoFill", !block.kind.is_closed());
    let Some(Drawn { scratch, outline: rows, no_show, handle: place }) = drawn else {
        flag(outline, "NoShow", true);
        return Ok(());
    };
    put(&mut outline.cells, "NoShow", no_show);
    outline.replace_rows(Rows::from(rows));
    counted.section_mut(&SectionKey::new("Scratch", None))?.replace_rows(Rows::from(scratch));
    // A handle that a person took away stays away.
    let handle = RowKey::name(WIDTH_ROW);
    let controls = SectionKey::new("Control", None);
    if counted.sheet.section(&controls).is_some_and(|section| section.row(&handle).is_some()) {
        for (name, cell) in place {
            counted.set_cell(&CellAddr::in_row("Control", None, handle.clone(), name), cell)?;
        }
    }
    Ok(())
}

/// Writes the width of the block of `sheet`, a length of the drawing that is 0 at the least. The caller settles.
pub(in crate::draw) fn write_width(doc: &mut Document, sheet: SheetRef, width: f64) -> Result<(), Problem> {
    write_cells(doc, vec![(sheet, user(WIDTH_ROW), CellEdit::Value(Value::from_text(&number_text(width.max(0.0)))))])
}

/// The width a block has when the handle `label` of the shape at `at` is let go at `to`, a place of the shape's own frame: twice as far as the place is from the line of the first leg, less
/// what the body grows by for its line. `None` for a handle that is not the one of a block's width.
pub(in crate::draw) fn width_at(reader: &Reader<'_>, at: &ShapeRef, label: &str, to: P) -> Option<f64> {
    let sheet = SheetRef::Shape(at.clone());
    if !label.eq_ignore_ascii_case(WIDTH_ROW) || block_of(reader, &sheet).is_none() {
        return None;
    }
    let route = |ix: u32, name: &str| reader.addr_number(&sheet, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), name));
    let scratch = |ix: u32, name: &str| reader.addr_number(&sheet, &CellAddr::in_row("Scratch", None, RowKey::Ix(ix), name));
    // Row 3 of the outline's `Scratch` section has the way to the left of the first leg, and row 1 the weight of the line.
    let across = (to.0 - route(1, "X")) * scratch(2, "B") + (to.1 - route(1, "Y")) * scratch(2, "C");
    let width = 2.0 * across.abs() - (scratch(0, "D") - PX).max(0.0);
    width.is_finite().then_some(width.max(0.0))
}
