//! **The glue that a page's list of connections names and no formula of a shape makes** (`docs/commands/file.md`, "Connections").
//! A row of the list names an end of a one-dimensional shape, and a shape or a connection point of one. Where the end holds no formula that glues it,
//! the row is the glue: the end gets the cells of an end glued in DiaCraft and its row names both cells and both part numbers. An end glued to a point goes to
//! it; one glued to a whole shape stays where the file has it until a shape moves. A row that makes no glue is not in the drawing, and the open counts its end.
//! **Opening is no edit**: the glue is part of the drawing as it is read.
//!
//! [`glue`] runs before the pages are worked out, so that the working out puts each end on its point. [`Listed::finish`] runs after it: a path that ran from
//! end to end does so still.
//!
//! **Cost**: one walk of the shapes of each page that has a list, and one read of the connection points of each shape that the list names, of at most
//! [`draw::MAX_CROSSING_POINT_ROWS`] rows in all; a shape past them has no point to glue to. As many rows of paths are read in all, and a path past them is not
//! followed.

mod listing;
mod point_rows;
mod tally;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, ShapeRef};
use diacraft_vdx::{Error, Report};

use self::listing::{Listing, Row};
use self::tally::Tally;
use crate::draw::{self, GluedPoints, Reader, Which};
use crate::drawiofile::room::Room;

/// The ends the list glued, by connector, to be finished when the pages are worked out.
pub(super) struct Listed(Vec<Glued>);

/// A connector with an end that the list glued.
struct Glued {
    page: u32,
    at: ShapeRef,
    /// Its path before the glue, when that ran from its begin to its end.
    path: Option<Vec<(f64, f64)>>,
}

/// The rows that are left to read, of the connection points and of the paths of the whole drawing.
struct Left {
    point_rows: usize,
    path_rows: usize,
}

/// What is to be written on a page: its list, and the cells of the ends by shape.
#[derive(Default)]
struct Plan {
    connects: Vec<Connect>,
    cells: Vec<(ShapeRef, Vec<(&'static str, Cell)>)>,
    glued: Vec<Glued>,
    /// The connectors in `glued`, by `ID`.
    by_id: HashSet<u32>,
}

impl Listed {
    /// Lets each path that ran between the ends of its shape do so still, within the `memory` of the read.
    pub(super) fn finish(self, doc: &mut Document, memory: u64) -> Result<(), Error> {
        if self.0.is_empty() {
            return Ok(());
        }
        let room = Room::new(doc, memory).ok_or(Error::NoRoom)?;
        room.enter(|| {
            for of_page in self.0.chunk_by(|a, b| a.page == b.page) {
                let Some(page) = of_page.first().map(|one| one.page) else { continue };
                let paths: Vec<draw::NewPath> = {
                    let reader = Reader::new(doc);
                    of_page.iter().filter_map(|one| draw::follow_path(&reader, &one.at, one.path.as_deref()?)).collect()
                };
                for path in paths {
                    path.write(doc, page);
                }
            }
        });
        Room::new(doc, memory).map(|_| ()).ok_or(Error::NoRoom)
    }
}

/// Glues the ends that the lists of the pages glue, and puts `report` right about the ends with no formula.
pub(super) fn glue(doc: &mut Document, report: &mut Report) -> Listed {
    let numbers: Vec<u32> = doc.pages.iter().filter(|page| page.connects.iter().next().is_some()).map(|page| page.id).collect();
    let mut listed = Vec::new();
    let mut tally = Tally::default();
    let mut left = Left { point_rows: draw::MAX_CROSSING_POINT_ROWS, path_rows: draw::MAX_CROSSING_POINT_ROWS };
    for number in numbers {
        if let Some(plan) = plan(doc, number, &mut tally, &mut left) {
            apply(doc, number, plan.connects, plan.cells);
            listed.extend(plan.glued);
        }
    }
    tally.tell(report);
    Listed(listed)
}

/// What the list of page `number` makes: nothing is written.
fn plan(doc: &Document, number: u32, tally: &mut Tally, left: &mut Left) -> Option<Plan> {
    let connects = &doc.page(number)?.connects;
    let wanted: HashSet<u32> = connects.iter().flat_map(|row| [row.from_sheet, row.to_sheet]).collect();
    let shapes = draw::find_named(doc, number, &wanted).ok()?;
    let points = GluedPoints::new(left.point_rows);
    let mut listing = Listing { doc, reader: Reader::new(doc), shapes, points, rows: HashMap::new() };
    let mut plan = Plan::default();
    let mut glued: HashSet<(u32, Which)> = HashSet::new();
    let mut ends: Vec<(u32, Which)> = Vec::new();
    let mut loose: Vec<(u32, Which)> = Vec::new();
    for row in connects.iter() {
        match listing.read(row) {
            Row::Other => plan.connects.push(row.clone()),
            Row::Kept(full) => plan.connects.push(full),
            // A later row of an end that is glued already says nothing more.
            Row::Glues(which, glue) => {
                if glued.insert((row.from_sheet, which)) {
                    ends.push((row.from_sheet, which));
                    listing.put(&mut plan, left, (number, row), which, glue);
                }
            }
            Row::Loose(which) => loose.push((row.from_sheet, which)),
        }
    }
    listing.count(tally, &glued, ends, loose);
    left.point_rows = listing.points.rows_left();
    Some(plan)
}

/// Writes the cells of the glued ends and the list of page `number`.
fn apply(doc: &mut Document, number: u32, rows: Vec<Connect>, cells: Vec<(ShapeRef, Vec<(&'static str, Cell)>)>) {
    for (at, cells) in cells {
        let Some(shape) = draw::shape_mut(doc, number, &at.path) else { continue };
        let mut counted = shape.counted_sheet();
        for (name, cell) in cells {
            // A sheet at the most cells it may hold keeps the cells it has.
            let _ = counted.set_cell(&CellAddr::direct(name), cell);
        }
    }
    if let Some(page) = draw::page_mut(doc, number)
        && page.connects.iter().ne(rows.iter())
    {
        page.connects = Connects::from_vec(rows);
    }
}
