//! The master of a line end, as it is written into a drawing.
//!
//! A hidden master with `PatternFlags` 2 (a line end that turns with the line and is not scaled): a **group** whose alignment box is as high as [`BOX`] and as wide as the
//! distance from its tip to where the line stops behind its figures, never narrower than [`BOX`], with the pin at the middle of its right edge,
//! so that at Medium size the box is as tall as the line is heavy and one recipe pixel is half a weight. Each part of the design is a member of its own: a
//! filled figure, a stroke as thick as the line with `LineWeight` 0 (the box's height, the line's weight), or another stroke written as a filled band of the same
//! outline, caps, joins and colour. Its geometry is rows whose formulas follow the member's box (which follows the group's): a person can edit any of it, and any
//! program that follows draws the master. The top shape holds the `User` row [`diacraft_render::END_ROW`] with the design's id, which has
//! DiaCraft's renderer draw each member with its own width (0 is the box's height) and, for a member holding [`diacraft_render::END_PAINT_ROW`], its own colour;
//! another program draws the whole figure in the line's colour at the line's weight.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, DocError, Document, Links, Master, Row, RowKey, Section, Shape, ShapeList, ShapeType, Sheet, Value};
use diacraft_render::line_end_trim;

use super::designs::{Cap, EndDesign, Part, Shape as Figure, Step};
use crate::stencil::model::bands::{self, At, Drawing, Ends};
use crate::stencil::store::taken_names::TakenNames;
use crate::stencil::{Identity, Way, find_same_master, length, length_formula, number_text, plain, prefix_key, renewed, unique_id_for};

/// The side of the alignment box, in inches: its height, and its least width, the `h`.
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

/// The width of the alignment box of `design`, in inches: from its tip to where its figures stop the line, never less than [`BOX`].
fn box_width(design: &EndDesign) -> f64 {
    BOX * line_end_trim(design.id).unwrap_or(1.0).max(1.0)
}

/// The `X` cell of a point `px` recipe pixels from the tip: `Width` for the tip and `Width-Height*k` behind it, so that the point follows the box.
fn x_cell(px: f64, box_width: f64) -> Cell {
    let value = box_width + px * PIXEL;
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

/// The rows of a closed polygon through `points`, `IX` 1 up.
fn polygon_rows(points: &[At], box_width: f64) -> Vec<Arc<Row>> {
    let at = |(x, y): At| vec![("X", x_cell(x, box_width)), ("Y", y_cell(y))];
    let ix = |i: usize| u32::try_from(i + 1).unwrap_or(u32::MAX);
    let Some(first) = points.first().copied() else { return Vec::new() };
    points.iter().copied().chain([first]).enumerate().map(|(i, p)| row(ix(i), if i == 0 { "MoveTo" } else { "LineTo" }, at(p))).collect()
}

/// The row of a circle `ix` at (`x`, `y`) with radius `r`: the centre, a point to its right and a point above it.
fn circle_row(ix: u32, x: f64, y: f64, r: f64, box_width: f64) -> Arc<Row> {
    row(
        ix,
        "Ellipse",
        vec![
            ("X", x_cell(x, box_width)),
            ("Y", y_cell(y)),
            ("A", x_cell(x + r, box_width)),
            ("B", y_cell(y)),
            ("C", x_cell(x, box_width)),
            ("D", y_cell(y + r)),
        ],
    )
}

/// The rows of one figure, `IX` 1 up. A closed figure returns to where it began.
fn rows(figure: &Figure, box_width: f64) -> Vec<Arc<Row>> {
    let at = |(x, y): (f64, f64)| vec![("X", x_cell(x, box_width)), ("Y", y_cell(y))];
    let ix = |i: usize| u32::try_from(i + 1).unwrap_or(u32::MAX);
    match *figure {
        Figure::Polygon(points) => polygon_rows(points, box_width),
        Figure::Line(points) => points.iter().enumerate().map(|(i, p)| row(ix(i), if i == 0 { "MoveTo" } else { "LineTo" }, at(*p))).collect(),
        Figure::Circle { x, y, r } => vec![circle_row(1, x, y, r, box_width)],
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
                    vec![
                        ("X", x_cell(to.0, box_width)),
                        ("Y", y_cell(to.1)),
                        ("A", x_cell(via.0, box_width)),
                        ("B", y_cell(via.1)),
                        ("C", plain(0.0)),
                        ("D", plain(1.0)),
                    ],
                ),
            })
            .collect(),
    }
}

/// One `Geometry` section of a part: `NoFill` for a stroked part, `NoLine` for a filled one.
fn section_rows(ix: u32, filled: bool, rows: Vec<Arc<Row>>) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for (flag, on) in [("NoFill", !filled), ("NoLine", filled), ("NoShow", false), ("NoSnap", false), ("NoQuickDrag", false)] {
        put(&mut section.cells, flag, plain(if on { 1.0 } else { 0.0 }));
    }
    for row in rows {
        section.append_row(row);
    }
    section
}

/// One `Geometry` section of a part with one figure.
fn section(ix: u32, filled: bool, figure: &Figure, box_width: f64) -> Section {
    section_rows(ix, filled, rows(figure, box_width))
}

/// Whether a stroke `width` recipe pixels thick is as thick as the line: the box, two pixels.
fn as_thick_as_the_line(width: f64) -> bool {
    (width - 2.0).abs() <= 1.0e-9
}

/// The ring of a circle `r` in `width` pixels as two circles in one section, which the even-odd rule fills: a disc when the stroke covers the centre.
fn ring_rows(x: f64, y: f64, r: f64, width: f64, box_width: f64) -> Vec<Arc<Row>> {
    let half = width / 2.0;
    let inner = r - half;
    if inner > 0.0 {
        vec![circle_row(1, x, y, r + half, box_width), circle_row(2, x, y, inner, box_width)]
    } else {
        vec![circle_row(1, x, y, r + half, box_width)]
    }
}

/// The closed polygon of the band round one open run of `width` pixels with `cap`: a square cap lengthens the run by half a width at either end.
fn band_run(mut run: Vec<At>, width: f64, cap: Cap) -> Vec<At> {
    if cap == Cap::Square && run.len() >= 2 && run.first() != run.last() {
        let half = width / 2.0;
        let (Some(a), Some(b)) = (run.first().copied(), run.get(1).copied()) else { return run };
        let (d0, n0) = (b.0 - a.0, b.1 - a.1);
        let l0 = (d0 * d0 + n0 * n0).sqrt();
        if l0 > 1.0e-9
            && let Some(first) = run.first_mut()
        {
            *first = (a.0 - d0 / l0 * half, a.1 - n0 / l0 * half);
        }
        let n = run.len();
        let (Some(p), Some(q)) = (run.get(n.saturating_sub(2)).copied(), run.get(n.saturating_sub(1)).copied()) else { return run };
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let length = (dx * dx + dy * dy).sqrt();
        if length > 1.0e-9
            && let Some(last) = run.get_mut(n.saturating_sub(1))
        {
            *last = (q.0 + dx / length * half, q.1 + dy / length * half);
        }
    }
    run
}

/// The runs of a path's steps in recipe pixels, an arc through its three points as [`bands::arc`] places it.
fn path_runs(steps: &[Step]) -> Vec<Vec<At>> {
    let mut runs = Vec::new();
    let mut current: Vec<At> = Vec::new();
    let mut pen = (0.0, 0.0);
    for step in steps {
        match *step {
            Step::Move(x, y) => {
                if !current.is_empty() {
                    runs.push(std::mem::take(&mut current));
                }
                pen = (x, y);
                current.push(pen);
            }
            Step::Line(x, y) => {
                pen = (x, y);
                current.push(pen);
            }
            Step::Arc { via, to } => {
                current.extend(bands::arc(pen, via, to).into_iter().skip(1));
                pen = to;
            }
        }
    }
    if !current.is_empty() {
        runs.push(current);
    }
    runs
}

/// The runs of one figure as lines of [`Drawing`] in recipe pixels, a polygon closed back to its first point.
fn figure_runs(figure: &Figure, width: f64, cap: Cap) -> Vec<Vec<At>> {
    match *figure {
        Figure::Polygon(points) => {
            let mut run = points.to_vec();
            if let Some(first) = points.first().copied()
                && run.last() != Some(&first)
            {
                run.push(first);
            }
            vec![run]
        }
        Figure::Line(points) => vec![band_run(points.to_vec(), width, cap)],
        Figure::Path(steps) => path_runs(steps).into_iter().map(|run| band_run(run, width, cap)).collect(),
        Figure::Circle { x, y, r } => vec![bands::ellipse((x, y), (r, r))],
    }
}

/// The sections of a stroked part of a width that is not the line's: a filled band of the same outline, caps and joins, a circle as two circles in one section.
fn band_sections(part: &Part, width: f64, box_width: f64) -> Vec<Section> {
    let Some((_, cap)) = part.stroke else { return Vec::new() };
    if part.shapes.iter().all(|figure| matches!(*figure, Figure::Circle { .. })) {
        return part
            .shapes
            .iter()
            .enumerate()
            .filter_map(|(i, figure)| match *figure {
                Figure::Circle { x, y, r } => {
                    let ix = u32::try_from(i).unwrap_or(u32::MAX);
                    Some(section_rows(ix, true, ring_rows(x, y, r, width, box_width)))
                }
                _ => None,
            })
            .collect();
    }
    let mut drawing = Drawing::default();
    for figure in part.shapes {
        for run in figure_runs(figure, width, cap) {
            drawing.line(run);
        }
    }
    let ends = if cap == Cap::Round { Ends::Round } else { Ends::Flat };
    drawing.set_miter(cap != Cap::Round);
    drawing
        .outlines(width, ends)
        .iter()
        .filter(|run| run.len() > 1)
        .enumerate()
        .map(|(i, run)| section_rows(u32::try_from(i).unwrap_or(u32::MAX), true, polygon_rows(run, box_width)))
        .collect()
}

/// The `Geometry` sections of one part of a member.
fn part_sections(part: &Part, box_width: f64) -> Vec<Section> {
    match part.stroke {
        None => part.shapes.iter().enumerate().map(|(i, figure)| section(u32::try_from(i).unwrap_or(u32::MAX), true, figure, box_width)).collect(),
        Some((width, _)) if as_thick_as_the_line(width) => {
            part.shapes.iter().enumerate().map(|(i, figure)| section(u32::try_from(i).unwrap_or(u32::MAX), false, figure, box_width)).collect()
        }
        Some((width, _)) => band_sections(part, width, box_width),
    }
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

/// The member that draws part `place` of the design in a box `box_width` inches wide.
fn member(design: &EndDesign, place: usize, part: &Part, box_width: f64) -> Shape {
    let id = TOP_ID.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX));
    let mut sheet = sheet();
    let cells = &mut sheet.cells;
    let group = format!("Sheet.{TOP_ID}");
    put(cells, "PinX", length_formula(&format!("{group}!Width*0.5"), box_width * 0.5));
    put(cells, "PinY", length_formula(&format!("{group}!Height*0.5"), BOX * 0.5));
    put(cells, "Width", length_formula(&format!("{group}!Width"), box_width));
    put(cells, "Height", length_formula(&format!("{group}!Height"), BOX));
    put(cells, "LocPinX", length_formula("Width*0.5", box_width * 0.5));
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
        Some((width, cap)) if as_thick_as_the_line(width) => {
            put(cells, "FillPattern", plain(0.0));
            put(cells, "LinePattern", plain(1.0));
            put(cells, "LineColor", colour(rgb));
            put(cells, "LineWeight", length(0.0));
            put(cells, "LineCap", plain(f64::from(cap.number())));
        }
        Some(_) => {
            put(cells, "FillForegnd", colour(rgb));
            put(cells, "FillPattern", plain(1.0));
            put(cells, "LinePattern", plain(0.0));
        }
    }
    for section in part_sections(part, box_width) {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
    if part.paint.rgb().is_some() {
        sheet.insert_section(usize::MAX, Arc::new(user_section(diacraft_render::END_PAINT_ROW, diacraft_render::END_PAINT_OWN)));
    }
    let name: Arc<str> = Arc::from(format!("{} {}", design.name, place + 1).as_str());
    let mut shape = Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) };
    shape.fit_string_units();
    shape
}

/// The page sheet of a line-end master whose box is `box_width` inches wide.
fn page_sheet(box_width: f64) -> Sheet {
    let mut page_sheet = Sheet::default();
    for (name, value) in [("PageWidth", box_width), ("PageHeight", BOX)] {
        put(&mut page_sheet.cells, name, length(value));
    }
    for name in ["PageScale", "DrawingScale"] {
        put(&mut page_sheet.cells, name, length(1.0));
    }
    page_sheet
}

/// The top shape of a line-end master whose box is `box_width` inches wide: a group with the pin at the front edge and the design's `User` row.
fn top_shape(design: &EndDesign, box_width: f64) -> Shape {
    let mut top = sheet();
    let cells = &mut top.cells;
    put(cells, "PinX", length_formula("Width", box_width));
    put(cells, "PinY", length_formula("Height*0.5", BOX * 0.5));
    put(cells, "Width", length(box_width));
    put(cells, "Height", length(BOX));
    put(cells, "LocPinX", length_formula("Width", box_width));
    put(cells, "LocPinY", length_formula("Height*0.5", BOX * 0.5));
    pose(cells);
    top.insert_section(usize::MAX, Arc::new(user_section(diacraft_render::END_ROW, design.id)));
    Shape {
        id: TOP_ID,
        name: Some(Arc::from(design.name)),
        name_u: Some(Arc::from(design.name)),
        kind: ShapeType::Group,
        sheet: Arc::new(top),
        ..Shape::new(TOP_ID)
    }
}

/// The master of `design`, to be written under `id` with the universal name `name_u` and the unique id `unique`.
fn master(design: &EndDesign, id: u32, name_u: &str, unique: &str) -> Master {
    let width = box_width(design);
    let mut raw = diacraft_doc::RawAttrs::new();
    raw.push("BaseID", &guid(design));
    raw.push("Hidden", "1");
    let mut shape = top_shape(design, width);
    let members: Vec<Arc<Shape>> = design.parts.iter().enumerate().map(|(i, part)| Arc::new(member(design, i, part, width))).collect();
    shape.children = ShapeList::from_vec(members);
    shape.fit_string_units();
    let mut master = Master {
        id,
        name: Some(Arc::from(name_u)),
        name_u: Some(Arc::from(name_u)),
        unique_id: Some(Arc::from(unique)),
        pattern_flags: Some(2),
        sheet: Arc::new(page_sheet(width)),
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

/// Whether `master` is one of ours made by 0.3.0: its top group holds the design row and a member with no kind, as 0.3.0 wrote it and as another program
/// leaves it when it gives the member `Guide`.
fn needs_replacement(master: &Master, design: &EndDesign) -> bool {
    let Some(group) = master.shapes.get(0) else { return false };
    let is_group = group.kind == ShapeType::Group;
    let holds_end =
        group.sheet.sections.iter().any(|section| section.name.as_str() == "User" && section.row(&RowKey::name(diacraft_render::END_ROW)).is_some());
    let base = master.raw.get("BaseID").is_some_and(|base| base.eq_ignore_ascii_case(&guid(design)));
    let old_part = group.children.iter().any(|part| !part.del && matches!(&part.kind, ShapeType::Unspecified | ShapeType::Guide));
    is_group && holds_end && base && old_part
}

/// Replaces the shapes and the page sheet of an old line-end master by today's, in the same edit. It keeps its `ID`, its names and its `BaseID`, and takes today's
/// `UniqueID` when no other master holds its first three groups.
fn replace_old_master(doc: &mut Document, id: u32, design: &EndDesign) {
    let Some(at) = doc.masters.iter().position(|master| master.id == id) else { return };
    let Some(old) = doc.masters.get(at) else { return };
    if !needs_replacement(old, design) {
        return;
    }
    let old_unique = old.unique_id.clone();
    let wanted = unique_id(design);
    let held = doc
        .masters
        .iter()
        .filter(|master| master.id != id)
        .filter_map(|master| master.unique_id.as_deref())
        .any(|unique| prefix_key(unique) == prefix_key(&wanted));
    let today = master(design, id, "", &wanted);
    let Some(slot) = doc.masters.get_mut(at) else { return };
    let master = Arc::make_mut(slot);
    master.shapes = today.shapes.clone();
    master.sheet = today.sheet.clone();
    if held {
        master.unique_id = old_unique;
    } else {
        master.unique_id = Some(Arc::from(wanted.as_str()));
    }
}

/// The `ID` of the master of `design` in `doc`, copying it in when the document holds none of its identity (the same `UniqueID` or `BaseID`, as [`find_same_master`] says: a
/// drawing of 0.2.5 or before, whose master's `UniqueID` is its `BaseID`'s text, and one whose master a person changed are found by the `BaseID`).
pub(crate) fn ensure_master(doc: &mut Document, design: &EndDesign) -> Result<u32, DocError> {
    let wanted = unique_id(design);
    let mut probe = Master { unique_id: Some(Arc::from(wanted.as_str())), ..Master::default() };
    probe.raw.push("BaseID", &guid(design));
    if let Some(found) = find_same_master(doc, &probe, Identity { unique_is_unique: true, base_is_unique: true }, Way::ByIds) {
        replace_old_master(doc, found, design);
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
