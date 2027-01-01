//! `sheet.add_row` and `sheet.delete_row` on the connection points of a shape: the points stay numbered 0, 1, 2 with no gap (`conn_points::numbers`), and the instances
//! and their pages follow a master's own.

use diacraft_doc::{Document, Owner, Row, RowKey, SectionKey, ShapeRef, SheetRef};

use super::{At, DeletePlan, Insert, RowRef, resolve_row};
use crate::draw::conn_points::numbers::{Numbering, lay_out, take_moved};
use crate::draw::conn_points::{Followers, named_point};
use crate::draw::conn_refs::ScanWork;
use crate::draw::{Problem, Reader};

/// The connection points of a shape, of a page or of a master, that a call adds a row to or takes one from.
pub(super) struct Points {
    at: ShapeRef,
    numbering: Numbering,
    moves: Vec<(u32, u32)>,
    gone: Option<u32>,
}

impl Points {
    /// The points of `sheet`, when `key` is their section, a shape holds it and its rows are numbered.
    fn of(doc: &Document, sheet: &SheetRef, key: &SectionKey) -> Option<Points> {
        let SheetRef::Shape(at) = sheet else { return None };
        if key.name.as_str() != "Connection" {
            return None;
        }
        let numbering = Numbering::of(&Reader::new(doc), at)?;
        Some(Points { at: at.clone(), numbering, moves: Vec::new(), gone: None })
    }

    /// Writes the rows that move as rows of the shape's own, before what names them follows.
    pub(super) fn take_moved(&self, doc: &mut Document) -> Result<(), Problem> {
        take_moved(doc, &self.at, &self.moves)
    }

    /// Puts every row at its number, and `added` with them, and makes the instances and pages follow a master's own shape.
    pub(super) fn lay_out(&self, doc: &mut Document, added: Option<Row>) -> Result<(), Problem> {
        // What the instances hold of the points says what they do, and is read while the master still has the old ones.
        let master = match self.at.owner {
            Owner::Master(master) => doc.shape(&self.at).map(|shape| (master, shape.id)),
            _ => None,
        };
        let followers = master.map(|(master, shape)| Followers::of(doc, master, shape, &mut 0)).transpose()?;
        lay_out(doc, &self.at, &self.numbering, self.gone.as_slice(), added)?;
        followers.map_or(Ok(()), |followers| self.follow(doc, &followers))
    }

    /// The rows that take another number, as (before, after).
    pub(super) fn moves(&self) -> Vec<(u32, u32)> {
        self.moves.clone()
    }

    /// Makes the instances and pages follow the numbers of a master's own shape.
    fn follow(&self, doc: &mut Document, followers: &Followers) -> Result<(), Problem> {
        let map = self.numbering.row_map(self.gone.as_slice())?;
        followers.follow(doc, &map, self.gone.as_slice(), &mut ScanWork::new()).map_err(deleting)?;
        Ok(())
    }
}

/// The points that the deletion `plan` numbers again, whose rows move as the plan is then told.
pub(super) fn taken(doc: &Document, sheet: &SheetRef, plan: &mut DeletePlan) -> Option<Points> {
    let RowKey::Ix(ix) = plan.row_key else { return None };
    let mut points = Points::of(doc, sheet, &plan.key)?;
    points.numbering = points.numbering.without(&[ix]);
    (points.moves, points.gone) = (points.numbering.moves(), Some(ix));
    (plan.shifts, plan.follows) = (points.moves(), true);
    Some(points)
}

/// The points that a new row comes to, where `at` says, and the number it takes.
pub(super) fn added(doc: &Document, sheet: &SheetRef, key: &SectionKey, at: &At, ctx: &Insert<'_>) -> Result<Option<(Points, u32)>, Problem> {
    let Some(mut points) = Points::of(doc, sheet, key) else { return Ok(None) };
    let anchor = |given: &RowRef, what: &str| match resolve_row(&ctx.effective, &ctx.layers, true, false, given, what, &ctx.spelled)? {
        RowKey::Ix(ix) => points.numbering.place_of(ix).ok_or_else(|| Problem::bad(format!("`{what}`: not a numbered row"))),
        RowKey::Name(_) => Err(Problem::bad(format!("`{what}`: not a numbered row"))),
    };
    let place = match at {
        At::End => usize::MAX,
        At::After(given) => anchor(given, "after")?.saturating_add(1),
        At::Before(given) => anchor(given, "before")?,
    };
    points.numbering = points.numbering.with_new(place);
    points.moves = points.numbering.moves();
    Ok(points.numbering.new_number().map(|number| (points, number)))
}

/// A refusal of the renumbering in the words of a deletion: a formula names a point of an instance that the deletion takes away.
fn deleting(problem: Problem) -> Problem {
    match named_point(&problem.message) {
        Some((shape, named_by)) => Problem::failed(format!(
            "{named_by} names the connection point of shape {shape} that would go with the master's: nothing was changed. Change that formula first."
        )),
        None => problem,
    }
}
