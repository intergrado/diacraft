//! The connectors of no length, whose two ends stand at one place, through a carry of the whole page.
//!
//! The frame of a connector lies along the line from its begin to its end. Ends at one place give it no direction: its `Angle` is the direction between
//! the last digits of two numbers, and another one, half a turn away as well as not, as soon as both are written somewhere else. The route is rows in
//! that frame, so a carry that turns the frame would turn the loop the connector draws. What the frame held is carried to the frame it has then
//! ([`crate::draw::lift::along`]), and the loop is drawn where the shapes it is glued to went.

use std::collections::HashSet;

use diacraft_calc::Changes;
use diacraft_doc::{Document, SheetRef};

use crate::draw::Problem;
use crate::draw::lift::along::{Along, carry_one, read_drawn};
use crate::draw::lift::{Affine, MAX_CARRIED_ROWS};
use crate::draw::read::Reader;
use crate::draw::reroute::glued_connectors;
use crate::draw::route::P;
use crate::draw::scan::find_named;
use crate::draw::settle::recalculate_sections;

/// Two ends nearer than this many drawing units give a frame no direction to hold a route by: a place is written to nine digits after the point, and the
/// last one turns a line of this length by a millionth.
const NO_LENGTH: f64 = 1.0e-3;

/// The connectors of a page that have no length, as they are before the page is carried.
pub(super) struct NoLength(Vec<Along>);

impl NoLength {
    /// Reads the connectors of `page` that have a glued end and no length, for a carry by `by`. One whose ends are both free is written the same digits
    /// at both, and keeps its direction.
    pub(super) fn read(doc: &Document, page: u32, by: P) -> Result<NoLength, Problem> {
        let glued: HashSet<u32> = glued_connectors(doc, page).into_iter().collect();
        let reader = Reader::new(doc);
        let mut rows = MAX_CARRIED_ROWS;
        let mut found: Vec<_> = find_named(doc, page, &glued)?.into_iter().collect();
        found.sort_unstable_by_key(|(id, _)| *id);
        let read = found.into_iter().filter_map(|(_, at)| {
            let sheet = SheetRef::Shape(at.clone());
            if !reader.is_one_d(&sheet) {
                return None;
            }
            let run = |begin: &str, end: &str| reader.number(&sheet, end) - reader.number(&sheet, begin);
            if run("BeginX", "EndX").hypot(run("BeginY", "EndY")) >= NO_LENGTH {
                return None;
            }
            // A connector inside a group stays where it is in the group's frame, which is carried.
            let by = if at.path.len() == 1 { by } else { (0.0, 0.0) };
            read_drawn(&reader, &at, &reader.pose(&sheet), &Affine::translation(by.0, by.1), &mut rows)
        });
        Ok(NoLength(read.collect()))
    }

    /// Has each connector draw, in the frame the carry gave it, what it drew, and works out again what reads that.
    pub(super) fn keep(&self, doc: &mut Document, page: u32) -> Result<(), Problem> {
        let mut all = Changes::default();
        for connector in &self.0 {
            let written = carry_one(doc, connector)?;
            all.sections.extend(written.sections);
            all.cells.extend(written.cells);
        }
        if all.sections.is_empty() && all.cells.is_empty() {
            return Ok(());
        }
        recalculate_sections(doc, page, all.sections, all.cells)
    }
}
