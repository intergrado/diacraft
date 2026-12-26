//! The master of a line end, as it is written into a drawing.
//!
//! A hidden master with `PatternFlags` 2 (a line end that turns with the line and is not scaled): a **group** whose square alignment box `h` ([`BOX`]) holds the pin at the middle of its right
//! edge, so that at Medium size the box is as tall as the line is heavy and one recipe pixel is half a weight. Each part of the design is a member of its own, with
//! the part's fill or stroke, colour, width and cap as ordinary cells, and its geometry as rows whose formulas follow the member's box (which follows the group's): a person can edit any of it,
//! and any program that follows draws the master. The top shape holds the `User` row [`diacraft_render::END_ROW`] with the design's id, which has DiaCraft's renderer draw each
//! member with its own width and, for a member holding [`diacraft_render::END_PAINT_ROW`], its own colour; another program draws the whole figure in the line's colour at the line's weight.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, DocError, Document, Links, Master, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use super::designs::{EndDesign, Part, Shape as Figure, Step};
use crate::stencil::store::taken_names::TakenNames;
use crate::stencil::{Identity, find_same_master, length, length_formula, number_text, plain, prefix_key, renewed, unique_id_for};

/// The side of the alignment box, in inches: its `Width` and its `Height`, the `h`.
pub(crate) const BOX: f64 = 0.05;

/// One recipe pixel in the master's inches: the box is as tall as the shaft's 2 pixels.
pub(crate) const PIXEL: f64 = BOX / 2.0;

/// The `ID` of the master's top shape; the members follow it.
const TOP_ID: u32 = 5;

/// The series of the line-end masters in their GUIDs: 22 (`D1AC0016-...`), as the filled diamond's.
const SERIES: u16 = 22;

/// The `BaseID` of the master of design `design`: series [`SERIES`] and the design's own fixed ordinal. It names the design across drawings and builds.
pub(crate) fn guid(design: &EndDesign) -> String {
    format!("{{D1AC0016-0000-4000-8000-{:012X}}}", design.ordinal)
}

/// The `UniqueID` of the master of design `design`: a GUID of the version 4 form of the design's identity and of what the master holds, the same in every drawing
/// and different from every other master's in its first three groups.
fn unique_id(design: &EndDesign) -> String {
    unique_id_for(SERIES, design.ordinal, &master(design, 1, design.name, ""))
}

/// A text a cell holds.
fn text(value: &str) -> Cell {
    Cell::constant(Value::from_text(value)).with_unit("STR")
}

/// A colour: the formula `RGB(r,g,b)` and its lower-case hex.
fn colour((r, g, b): (u8, u8, u8)) -> Cell {
    Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
}

fn put(cells: &mut BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// The `X` cell of a point `px` recipe pixels from the tip: `Width` for the tip and `Width-Height*k` behind it, so that the point follows the box.
fn x_cell(px: f64) -> Cell {
    let value = BOX + px * PIXEL;
    let shares = px / 2.0;
    if shares == 0.0 {
        length_formula("Width", value)
    } else {
        let sign = if shares < 0.0 { '-' } else { '+' };
        length_formula(&format!("Width{sign}Height*{}", number_text(shares.abs())), value)
    }
}

/// The `Y` cell of a point `px` recipe pixels above the shaft, which runs along the middle of the box.
fn y_cell(px: f64) -> Cell {
    let share = 0.5 + px / 2.0;
    let value = share * BOX;
    if share == 0.0 {
        length(0.0)
    } else if share == 1.0 {
        length_formula("Height", value)
    } else {
        let sign = if share < 0.0 { "-" } else { "" };
        length_formula(&format!("{sign}Height*{}", number_text(share.abs())), value)
    }
}

/// A row of a geometry section.
fn row(ix: u32, row_type: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), ..Row::default() };
    for (name, cell) in cells {
        put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

/// The rows of one figure, `IX` 1 up. A closed figure returns to where it began.
fn rows(figure: &Figure) -> Vec<Arc<Row>> {
    let at = |(x, y): (f64, f64)| vec![("X", x_cell(x)), ("Y", y_cell(y))];
    let ix = |i: usize| u32::try_from(i + 1).unwrap_or(u32::MAX);
    match *figure {
        Figure::Polygon(points) => {
            let closing = points.first().copied();
            points.iter().copied().chain(closing).enumerate().map(|(i, p)| row(ix(i), if i == 0 { "MoveTo" } else { "LineTo" }, at(p))).collect()
        }
        Figure::Line(points) => points.iter().enumerate().map(|(i, p)| row(ix(i), if i == 0 { "MoveTo" } else { "LineTo" }, at(*p))).collect(),
        // The centre, a point to the right of it and a point above it. A radius is a length of recipe pixels in both directions.
        Figure::Circle { x, y, r } => vec![row(
            1,
            "Ellipse",
            vec![("X", x_cell(x)), ("Y", y_cell(y)), ("A", x_cell(x + r)), ("B", y_cell(y)), ("C", x_cell(x)), ("D", y_cell(y + r))],
        )],
        Figure::Path(steps) => steps
            .iter()
            .enumerate()
            .map(|(i, step)| match *step {
                Step::Move(x, y) => row(ix(i), "MoveTo", at((x, y))),
                Step::Line(x, y) => row(ix(i), "LineTo", at((x, y))),
                // A circle through three points: the axis angle 0 and the ratio 1.
                Step::Arc { via, to } => row(
                    ix(i),
                    "EllipticalArcTo",
                    vec![("X", x_cell(to.0)), ("Y", y_cell(to.1)), ("A", x_cell(via.0)), ("B", y_cell(via.1)), ("C", plain(0.0)), ("D", plain(1.0))],
                ),
            })
            .collect(),
    }
}

/// One `Geometry` section of a part: `NoFill` for a stroked part, `NoLine` for a filled one.
fn section(ix: u32, filled: bool, figure: &Figure) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for (flag, on) in [("NoFill", !filled), ("NoLine", filled), ("NoShow", false), ("NoSnap", false), ("NoQuickDrag", false)] {
        put(&mut section.cells, flag, plain(if on { 1.0 } else { 0.0 }));
    }
    for r in rows(figure) {
        section.append_row(r);
    }
    section
}

/// A `User` row of one `Value`.
fn user_section(name: &str, value: &str) -> Section {
    let mut section = Section::new("User", None);
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    put(&mut row.cells, "Value", text(value));
    section.append_row(Arc::new(row));
    section
}

/// The cells every shape of the master holds for its pose.
fn pose(cells: &mut BTreeMap<CellName, Cell>) {
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
}

/// A sheet linked to the root style, as the shapes of real files are, so that the look it leaves out is read from it.
fn sheet() -> Sheet {
    Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() }
}

/// The member that draws part `place` of the design.
fn member(design: &EndDesign, place: usize, part: &Part) -> Shape {
    let id = TOP_ID.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX));
    let mut sheet = sheet();
    let cells = &mut sheet.cells;
    let group = format!("Sheet.{TOP_ID}");
    put(cells, "PinX", length_formula(&format!("{group}!Width*0.5"), BOX * 0.5));
    put(cells, "PinY", length_formula(&format!("{group}!Height*0.5"), BOX * 0.5));
    put(cells, "Width", length_formula(&format!("{group}!Width"), BOX));
    put(cells, "Height", length_formula(&format!("{group}!Height"), BOX));
    put(cells, "LocPinX", length_formula("Width*0.5", BOX * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", BOX * 0.5));
    pose(cells);
    // A theme with rounded corners must not round the figure.
    put(cells, "Rounding", length(0.0));
    let rgb = part.paint.rgb().unwrap_or((0, 0, 0));
    match part.stroke {
        None => {
            put(cells, "FillForegnd", colour(rgb));
            put(cells, "FillPattern", plain(1.0));
            put(cells, "LinePattern", plain(0.0));
        }
        Some((width, cap)) => {
            put(cells, "FillPattern", plain(0.0));
            put(cells, "LinePattern", plain(1.0));
            put(cells, "LineColor", colour(rgb));
            put(cells, "LineWeight", length(width * PIXEL));
            put(cells, "LineCap", plain(f64::from(cap.number())));
        }
    }
    for (i, figure) in part.shapes.iter().enumerate() {
        sheet.insert_section(usize::MAX, Arc::new(section(u32::try_from(i).unwrap_or(u32::MAX), part.stroke.is_none(), figure)));
    }
    if part.paint.rgb().is_some() {
        sheet.insert_section(usize::MAX, Arc::new(user_section(diacraft_render::END_PAINT_ROW, diacraft_render::END_PAINT_OWN)));
    }
    let name: Arc<str> = Arc::from(format!("{} {}", design.name, place + 1).as_str());
    let mut shape = Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), sheet: Arc::new(sheet), ..Shape::new(id) };
    shape.fit_string_units();
    shape
}

/// The master of `design`, to be written under `id` with the universal name `name_u` and the unique id `unique`.
fn master(design: &EndDesign, id: u32, name_u: &str, unique: &str) -> Master {
    let mut page_sheet = Sheet::default();
    for (name, value) in [("PageWidth", BOX), ("PageHeight", BOX)] {
        put(&mut page_sheet.cells, name, length(value));
    }
    for name in ["PageScale", "DrawingScale"] {
        put(&mut page_sheet.cells, name, length(1.0));
    }
    let mut raw = diacraft_doc::RawAttrs::new();
    raw.push("BaseID", &guid(design));
    raw.push("Hidden", "1");
    let mut top = sheet();
    let cells = &mut top.cells;
    // The pin on the tip, the middle of the box's right edge.
    put(cells, "PinX", length_formula("Width", BOX));
    put(cells, "PinY", length_formula("Height*0.5", BOX * 0.5));
    put(cells, "Width", length(BOX));
    put(cells, "Height", length(BOX));
    put(cells, "LocPinX", length_formula("Width", BOX));
    put(cells, "LocPinY", length_formula("Height*0.5", BOX * 0.5));
    pose(cells);
    top.insert_section(usize::MAX, Arc::new(user_section(diacraft_render::END_ROW, design.id)));
    let members: Vec<Arc<Shape>> = design.parts.iter().enumerate().map(|(i, part)| Arc::new(member(design, i, part))).collect();
    let mut shape = Shape {
        id: TOP_ID,
        name: Some(Arc::from(design.name)),
        name_u: Some(Arc::from(design.name)),
        kind: ShapeType::Group,
        sheet: Arc::new(top),
        children: ShapeList::from_vec(members),
        ..Shape::new(TOP_ID)
    };
    shape.fit_string_units();
    let mut master = Master {
        id,
        name: Some(Arc::from(name_u)),
        name_u: Some(Arc::from(name_u)),
        unique_id: Some(Arc::from(unique)),
        pattern_flags: Some(2),
        sheet: Arc::new(page_sheet),
        raw,
        ..Master::default()
    };
    master.push_shape(Arc::new(shape));
    master
}

/// A unique id no master of `doc` has in its first three groups: the design's, else a hashed one of ours.
fn free_unique_id(doc: &Document, wanted: &str) -> String {
    let held: std::collections::HashSet<String> = doc.masters.iter().filter_map(|m| m.unique_id.as_deref()).map(prefix_key).collect();
    if !held.contains(&prefix_key(wanted)) {
        return wanted.to_owned();
    }
    // At most one try for each master held, and one more.
    let tries = u64::try_from(held.len()).unwrap_or(u64::MAX).saturating_add(1);
    (1..=tries).map(|n| renewed(wanted, n)).find(|g| !held.contains(&prefix_key(g))).unwrap_or_else(|| wanted.to_owned())
}

/// The `ID` of the master of `design` in `doc`, copying it in when the document holds none of its identity (the same `UniqueID` or `BaseID`, as [`find_same_master`] says: a
/// drawing of 0.2.5 or before, whose master's `UniqueID` is its `BaseID`'s text, is found by the `BaseID`).
pub(crate) fn ensure_master(doc: &mut Document, design: &EndDesign) -> Result<u32, DocError> {
    let wanted = unique_id(design);
    let mut probe = Master { unique_id: Some(Arc::from(wanted.as_str())), ..Master::default() };
    probe.raw.push("BaseID", &guid(design));
    if let Some(found) = find_same_master(doc, &probe, Identity { unique_is_unique: true, base_is_unique: true }) {
        return Ok(found);
    }
    let id = doc.masters.iter().map(|m| m.id).max().map_or(Some(1), |highest| highest.checked_add(1)).ok_or(DocError::IdsExhausted)?;
    let name = TakenNames::of(doc).apart(design.name);
    let unique = free_unique_id(doc, &wanted);
    doc.add_master(master(design, id, &name, &unique))?;
    Ok(id)
}

/// The formula that names master `id` as a line end: `USE("<NameU>")` when that name finds this master first (as the renderer and the formula engine look it up), else
/// `USE(<UniqueID>)`. `None` when the master has neither.
pub(crate) fn use_formula(doc: &Document, id: u32) -> Option<String> {
    let found = doc.masters.iter().find(|m| m.id == id)?;
    if let Some(name) = found.name_u.as_deref()
        && doc.master_by_use(name).is_some_and(|first| first.id == id)
        && !name.contains('"')
    {
        return Some(format!("USE(\"{name}\")"));
    }
    found.unique_id.as_deref().map(|guid| format!("USE({guid})"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/line_styles/build/tests.rs"]
mod tests;
