//! The numbers a file gives the connectors of a drawing, beside the cells that stand for them (M-OUT-BACK).
//!
//! A `.drawio` file that DiaCraft wrote holds a route in hundredths of a px and an end in ten-thousandths of its shape. The cells hold the places that those numbers come to,
//! and measuring the places again gives other last digits. So the reader keeps the numbers, and a save writes them for each connector whose route is as the open left it.
//! The cells win: a line whose route an edit changed is given to nobody. They say nothing of the drawing: two documents are equal whatever they hold, and no format stores them.

use std::collections::HashMap;
use std::sync::Arc;

use crate::parts::document::Document;
use crate::parts::shape::Shape;
use crate::sheet::{Section, Sheet};

/// The cells of a connector that say where its ends are, what they are glued to and how its route runs, beside its `Geometry` rows.
const ROUTE_CELLS: [&str; 18] = [
    "BeginX",
    "BeginY",
    "EndX",
    "EndY",
    "BegTrigger",
    "EndTrigger",
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FlipX",
    "FlipY",
    "ConFixedCode",
    "ConLineRouteExt",
    "ShapeRouteStyle",
];

/// The lines of a drawing's file, by the page and the shape each is of.
#[derive(Clone, Debug, Default)]
pub struct FileLines(Option<Arc<HashMap<(u32, u32), Line>>>);

/// What a file gives one connector: its places in px, y down, from the top left corner of the cell it is in.
#[derive(Clone, Debug, PartialEq)]
pub struct FileLine {
    pub begin: (f64, f64),
    pub end: (f64, f64),
    /// The waypoints, in order.
    pub points: Vec<(f64, f64)>,
    /// The shares of its shape's box that the begin and the end are fixed at; `None` for an end that floats, and for one on no shape.
    pub fixed: [Option<(f64, f64)>; 2],
    /// Whether the file has the connector drawn at right angles.
    pub right_angles: bool,
    /// Where the places (0, 0), (100, 0) and (0, 100) of the file are in the frame that the connector's ends are measured in, in inches.
    pub frame: [(f64, f64); 3],
}

/// A line and the connector's cells as the open left them.
#[derive(Clone, Debug)]
struct Line {
    of_file: Arc<FileLine>,
    opened: Arc<Sheet>,
}

impl FileLines {
    /// The lines `lines` of the drawing `doc` as it is now, each with the place of its page, from 0, and the `ID` of its connector. One whose connector is not there is left out.
    pub fn of(doc: &Document, lines: impl IntoIterator<Item = (u32, u32, Arc<FileLine>)>) -> FileLines {
        let mut waiting: HashMap<(u32, u32), Arc<FileLine>> = lines.into_iter().map(|(page, id, line)| ((page, id), line)).collect();
        if waiting.is_empty() {
            return FileLines::default();
        }
        let mut held = HashMap::with_capacity(waiting.len());
        for (place, page) in (0u32..).zip(doc.pages.iter()) {
            let mut shapes: Vec<&Arc<Shape>> = page.shapes.iter().collect();
            while let Some(shape) = shapes.pop().filter(|_| !waiting.is_empty()) {
                shapes.extend(shape.children.iter());
                if let Some(of_file) = waiting.remove(&(place, shape.id)) {
                    held.insert((page.id, shape.id), Line { of_file, opened: shape.sheet.clone() });
                }
            }
        }
        FileLines((!held.is_empty()).then(|| Arc::new(held)))
    }

    /// What the file gives the connector `shape` of the page `page`: `None` for one it gives nothing, and for one whose ends or route are not as the open left them.
    pub fn line(&self, page: u32, shape: &Shape) -> Option<&FileLine> {
        let line = self.0.as_ref()?.get(&(page, shape.id))?;
        same_route(&line.opened, &shape.sheet).then(|| &*line.of_file)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }
}

/// The lines say how a file is written and nothing of the drawing: every two are equal.
impl PartialEq for FileLines {
    fn eq(&self, _: &FileLines) -> bool {
        true
    }
}

impl Eq for FileLines {}

/// Whether two states of a connector have the same ends and the same route.
fn same_route(was: &Arc<Sheet>, now: &Arc<Sheet>) -> bool {
    let same_rows = |(was, now): (&Arc<Section>, &Arc<Section>)| was.ix == now.ix && was.del == now.del && was.rows == now.rows;
    Arc::ptr_eq(was, now)
        || ROUTE_CELLS.iter().all(|name| was.cell(name) == now.cell(name))
            && geometry(was).count() == geometry(now).count()
            && geometry(was).zip(geometry(now)).all(same_rows)
}

fn geometry(sheet: &Sheet) -> impl Iterator<Item = &Arc<Section>> {
    sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/held/file_lines/tests.rs"]
mod tests;
