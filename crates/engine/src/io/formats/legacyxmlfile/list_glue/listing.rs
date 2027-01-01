//! A page's list of connections as it is read, row by row: what each row is, and what is to be written for one that glues an end.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::cell_address;
use diacraft_doc::{Cell, CellAddr, Connect, Document, FormulaSlot, RowKey, SectionKey, ShapeRef, ShapeType, SheetRef};
use diacraft_vdx::report;

use super::point_rows::{PointRows, number_of, row_keys};
use super::tally::Tally;
use super::{Glued, Left, Plan};
use crate::draw::connector_split::is_connector;
use crate::draw::{self, EndGlue, GluedPoints, Reader, Which, walkglue};

/// The `ToPart` of a connection point is 100 plus the row of the point.
const POINT_PARTS: u32 = 100;

/// What a row of the list is.
pub(super) enum Row {
    /// No row of an end of a one-dimensional shape: as the file has it.
    Other,
    /// The row of an end that a formula glues, or that names a guide: as the file has it, with both halves.
    Kept(Connect),
    /// The list glues the end.
    Glues(Which, EndGlue),
    /// No glue.
    Loose(Which),
}

/// A page as it is read: the shapes its list names, and the points and the names of the points of those asked for so far.
pub(super) struct Listing<'a> {
    pub(super) doc: &'a Document,
    pub(super) reader: Reader<'a>,
    pub(super) shapes: HashMap<u32, ShapeRef>,
    pub(super) points: GluedPoints,
    pub(super) rows: HashMap<u32, PointRows>,
}

impl Listing<'_> {
    /// What the row `row` is.
    pub(super) fn read(&mut self, row: &Connect) -> Row {
        let Some(which) = end_of(row) else { return Row::Other };
        let Some(from) = self.shapes.get(&row.from_sheet) else { return Row::Other };
        let sheet = SheetRef::Shape(from.clone());
        if !self.reader.is_one_d(&sheet) {
            return Row::Other;
        }
        if self.formula_glued(&sheet, which) || self.to_guide(row) {
            return Row::Kept(self.filled(row, which));
        }
        match self.target(row, &sheet) {
            Some(glue) => Row::Glues(which, glue),
            None => Row::Loose(which),
        }
    }

    /// Whether the end `which` of the shape at `sheet` holds a formula that glues it, its own or its master's.
    fn formula_glued(&self, sheet: &SheetRef, which: Which) -> bool {
        let resolver = self.reader.resolver();
        cells_of(which)
            .into_iter()
            .any(|name| resolver.resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell).is_some_and(glues))
    }

    /// Whether the row names a guide: by its shape, or by its part number where it names no cell.
    fn to_guide(&self, row: &Connect) -> bool {
        let shape = self.shapes.get(&row.to_sheet).and_then(|at| self.doc.shape(at));
        shape.is_some_and(|shape| shape.kind == ShapeType::Guide) || (row.to_cell.is_none() && matches!(row.to_part, Some(1 | 2 | 4)))
    }

    /// What the list glues the end of the row to. A whole shape is named by its cell `PinX`, and only a connector is glued to it; a part number 3 alone names
    /// nothing.
    fn target(&mut self, row: &Connect, sheet: &SheetRef) -> Option<EndGlue> {
        let shape = row.to_sheet;
        if shape == row.from_sheet {
            return None;
        }
        let at = self.shapes.get(&shape)?.clone();
        if self.doc.shape(&at)?.del {
            return None;
        }
        // The part number of a point says it, whatever cell stands beside it.
        if let Some(number) = row.to_part.and_then(|part| part.checked_sub(POINT_PARTS)) {
            return self.numbered(shape, number).map(|index| EndGlue::Point { shape, index });
        }
        let cell = row.to_cell.as_deref()?;
        if cell == "PinX" {
            let whole = is_connector(&self.reader, sheet) && !self.reader.is_one_d(&SheetRef::Shape(at));
            return whole.then_some(EndGlue::Whole { shape });
        }
        self.named(shape, cell).map(|index| EndGlue::Point { shape, index })
    }

    /// The index of the point of shape `shape` with the number `number`, a part number less 100: of the row with that number.
    fn numbered(&mut self, shape: u32, number: u32) -> Option<u32> {
        self.point_rows(shape)?.by_number.get(&number).copied()
    }

    /// The index of the point of shape `shape` whose cell is `cell`: `Connections.X<n>` is the n-th of the rows the shape has, in their order,
    /// `Connections.Row_<n>.X` the row with the number n, and another name that row's.
    fn named(&mut self, shape: u32, cell: &str) -> Option<u32> {
        let addr = cell_address(cell).ok()?;
        if addr.section.as_ref().is_none_or(|section| section.name.as_str() != "Connection") {
            return None;
        }
        match addr.row? {
            // The rows are counted in the order of their numbers, in whatever order the file writes them.
            RowKey::Ix(place) => self.point_rows(shape)?.in_order.get(usize::try_from(place).ok()?).copied(),
            key @ RowKey::Name(_) if number_of(&key).is_some() => self.numbered(shape, number_of(&key)?),
            RowKey::Name(name) => self.point_rows(shape)?.by_name.get(&name).copied(),
        }
    }

    /// The points of shape `shape` by what names them, read once: a row of the list costs a look, whatever the shape holds.
    fn point_rows(&mut self, shape: u32) -> Option<&PointRows> {
        let at = self.shapes.get(&shape)?;
        // The rows are read only of a shape whose points fit in what may be read.
        let points = self.points.points(&self.reader, shape, at);
        if points.is_empty() {
            return None;
        }
        let reader = &self.reader;
        Some(self.rows.entry(shape).or_insert_with(|| PointRows::of(&row_keys(reader, at), points)))
    }

    /// The row with the cell and the part number of each side that has one of the two only.
    fn filled(&mut self, row: &Connect, which: Which) -> Connect {
        let mut full = row.clone();
        full.from_cell.get_or_insert_with(|| {
            Arc::from(match full.from_part {
                Some(8) => "BeginY",
                Some(11) => "EndY",
                _ => cells_of(which)[0],
            })
        });
        full.from_part.get_or_insert(match which {
            Which::Begin => 9,
            Which::End => 12,
        });
        match (full.to_cell.clone(), full.to_part) {
            (None, Some(1 | 4)) => full.to_cell = Some(Arc::from("PinX")),
            (None, Some(2)) => full.to_cell = Some(Arc::from("PinY")),
            (None, Some(part)) => {
                let number = part.checked_sub(POINT_PARTS);
                if let Some(index) = number.and_then(|number| self.numbered(full.to_sheet, number)) {
                    full.to_cell = Some(Arc::from(format!("Connections.X{}", u64::from(index) + 1)));
                    full.to_part = Some(POINT_PARTS.saturating_add(index));
                }
            }
            (Some(cell), None) if &*cell == "PinX" => full.to_part = Some(3),
            (Some(cell), None) => {
                full.to_part = self.named(full.to_sheet, &cell).map(|index| POINT_PARTS.saturating_add(index));
            }
            (Some(_), Some(_)) | (None, None) => {}
        }
        full
    }

    /// Puts into `plan` the glue `glue` of the end `which` that `row` names.
    pub(super) fn put(&self, plan: &mut Plan, left: &mut Left, (number, row): (u32, &Connect), which: Which, glue: EndGlue) {
        let Some(at) = self.shapes.get(&row.from_sheet) else { return };
        let sheet = SheetRef::Shape(at.clone());
        let [x, y] = cells_of(which).map(|name| self.reader.number(&sheet, name));
        let (ends, made) = glue.on_end(row.from_sheet, which, (x, y));
        let mut cells = ends.to_vec();
        if let EndGlue::Whole { shape } = glue {
            cells.push((walkglue::trigger_name(which), walkglue::trigger_cell(shape)));
        }
        plan.connects.push(Connect { raw: row.raw.clone(), ext: row.ext.clone(), ..made });
        if plan.by_id.insert(row.from_sheet) {
            // Only a connector's path is made to follow its ends: a line that is no connector keeps the rows of the file.
            let path = if is_connector(&self.reader, &sheet) { self.path_of(at, left) } else { None };
            plan.glued.push(Glued { page: number, at: at.clone(), path });
        }
        plan.cells.push((at.clone(), cells));
    }

    /// The path of the shape at `at` when it runs from its begin to its end, while there are rows of paths left to read.
    fn path_of(&self, at: &ShapeRef, left: &mut Left) -> Option<Vec<(f64, f64)>> {
        let sheet = SheetRef::Shape(at.clone());
        let rows = self.reader.resolver().rows_held(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap_or(0);
        left.path_rows = left.path_rows.checked_sub(rows)?;
        draw::path_between_ends(&self.reader, at)
    }

    /// Counts the ends of a page: `ends` those that the list glues, in the order of its rows, `glued` the same as a set, and `loose` those of rows that glue
    /// nothing.
    pub(super) fn count(&self, tally: &mut Tally, glued: &HashSet<(u32, Which)>, ends: Vec<(u32, Which)>, loose: Vec<(u32, Which)>) {
        for end in ends {
            tally.glued = tally.glued.saturating_add(1);
            tally.counted = tally.counted.saturating_add(u64::from(self.reader_counted(end)));
            self.name(end.0, &mut tally.glued_cases);
        }
        let mut seen: HashSet<(u32, Which)> = HashSet::new();
        for end in loose {
            if glued.contains(&end) || !seen.insert(end) {
                continue;
            }
            tally.uncounted = tally.uncounted.saturating_add(u64::from(!self.reader_counted(end)));
            self.name(end.0, &mut tally.loose_cases);
        }
    }

    /// Adds to `cases` what a person knows the shape `id` by, while there is room for another.
    fn name(&self, id: u32, cases: &mut Vec<String>) {
        if cases.len() >= report::MAX_CASES {
            return;
        }
        if let Some(shape) = self.shapes.get(&id).and_then(|at| self.doc.shape(at)) {
            let name = shape.name_u.as_deref().or(shape.name.as_deref());
            let case: String = name.map_or_else(|| shape.id.to_string(), |name| name.chars().take(60).collect());
            if !cases.contains(&case) {
                cases.push(case);
            }
        }
    }

    /// Whether the reader counted this end: its shape holds neither a formula that glues it nor one it takes from its master.
    fn reader_counted(&self, (id, which): (u32, Which)) -> bool {
        let Some(shape) = self.shapes.get(&id).and_then(|at| self.doc.shape(at)) else { return false };
        !cells_of(which)
            .into_iter()
            .any(|name| shape.sheet.cell(name).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Inherit) || glues(cell)))
    }
}

/// The end of a one-dimensional shape that a row is from: by the cell it names, else by its part number.
fn end_of(row: &Connect) -> Option<Which> {
    match row.from_cell.as_deref() {
        Some("BeginX" | "BeginY") => Some(Which::Begin),
        Some("EndX" | "EndY") => Some(Which::End),
        Some(_) => None,
        None => match row.from_part? {
            7..=9 => Some(Which::Begin),
            10..=12 => Some(Which::End),
            _ => None,
        },
    }
}

/// The two cells of an end.
fn cells_of(which: Which) -> [&'static str; 2] {
    match which {
        Which::Begin => ["BeginX", "BeginY"],
        Which::End => ["EndX", "EndY"],
    }
}

/// Whether a cell holds a formula that glues.
fn glues(cell: &Cell) -> bool {
    cell.formula.text().is_some_and(|formula| {
        let formula = formula.to_ascii_uppercase();
        formula.contains("PAR(") || formula.contains("GLUE(")
    })
}
