//! The connectors of a page that have a glued end or are asked about, read into plain values: what each end of them is on.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{Document, Owner, ShapeRef, ShapeType, SheetRef};

use crate::draw::scan::Named;
use crate::draw::{Problem, Reader, Which};

/// What an end of a connector is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum On {
    Nothing,
    /// The shape of the page itself with this `ID` that is no connector: the outermost group of the shape the end is glued to.
    Shape(u32),
    /// The connector at this place of the list.
    Line(usize),
}

/// A connector and what its begin and its end are on.
#[derive(Clone, Debug)]
pub(super) struct LineRead {
    pub id: u32,
    /// The outermost group that holds it; `None` for a connector of the page itself.
    pub inside: Option<u32>,
    pub ends: [On; 2],
}

/// Whether the shape at `at` counts as a connector: a one-dimensional shape or a guide.
pub(super) fn is_line(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    reader.doc().shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide) || reader.is_one_d(&SheetRef::Shape(at.clone()))
}

/// The connectors of page `page` that have a glued end or that an end is glued to, and those of `also`, in drawing order. An end glued to a shape that the page does not hold is on nothing.
pub(super) fn read_lines(doc: &Document, page: u32, reader: &Reader<'_>, also: &HashSet<u32>) -> Result<Vec<LineRead>, Problem> {
    let Some(on) = doc.page(page) else { return Ok(Vec::new()) };
    // The first row of each end is the one that counts.
    let mut glue: HashMap<(u32, Which), u32> = HashMap::new();
    for row in on.connects.iter() {
        if let Some(which) = Which::of_cell(row.from_cell.as_deref()) {
            glue.entry((row.from_sheet, which)).or_insert(row.to_sheet);
        }
    }
    let ids: HashSet<u32> = glue.iter().flat_map(|((from, _), to)| [*from, *to]).chain(also.iter().copied()).collect();
    let named = Named::of(doc, page, ids.iter().copied())?;
    let top = |at: &ShapeRef| Some(ShapeRef { owner: Owner::Page(page), path: at.path.get(..1)?.to_vec() });
    // The connectors by their place in the drawing, and the shapes of the page that are no connectors, each asked once.
    let mut lines: BTreeMap<Vec<u32>, u32> = BTreeMap::new();
    let mut others: HashSet<u32> = HashSet::new();
    for id in ids {
        let Some(at) = named.get(id) else { continue };
        if is_line(reader, at) {
            lines.insert(at.path.clone(), id);
        } else if at.path.len() == 1 {
            others.insert(id);
        }
    }
    let places: HashMap<u32, usize> =
        lines.iter().enumerate().filter(|(_, (path, _))| path.len() == 1).map(|(place, (_, id))| (*id, place)).collect();
    let end_on = |line: u32, which: Which| {
        let Some(to) = glue.get(&(line, which)) else { return On::Nothing };
        if let Some(place) = places.get(to) {
            return On::Line(*place);
        }
        if others.contains(to) {
            return On::Shape(*to);
        }
        let group = named.get(*to).and_then(&top).and_then(|at| doc.shape(&at));
        group.map_or(On::Nothing, |group| On::Shape(group.id))
    };
    let read = |(path, id): (&Vec<u32>, &u32)| {
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        let inside = if path.len() == 1 { None } else { top(&at).and_then(|at| doc.shape(&at)).map(|group| group.id) };
        LineRead { id: *id, inside, ends: [end_on(*id, Which::Begin), end_on(*id, Which::End)] }
    };
    Ok(lines.iter().map(read).collect())
}
