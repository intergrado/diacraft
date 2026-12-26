//! The rows that a turn or a flip of a list takes along (`docs/commands/containers.md`, "A list turns with its rows"): a list and its rows are one body. A list's rows are top-level
//! shapes of the page, so the command that turns or flips the list writes them too, about the same point, by the same angle and across the same line. Rows named with their list go as
//! the list goes, not as shapes of their own.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, SheetRef};

use super::{Target, Turn, Write, plan_line_turn, plan_shape_turn, targets};
use crate::draw::container::rows_that_turn;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::ties::{LIST_MEMBERS, Ties};
use crate::draw::{Problem, layers};

/// Takes out of `roots` the rows of the lists among them and → those rows, by the `ID` of the list in `roots` whose body each is ([`rows_that_turn`]). A row whose place or turn is held by
/// `GUARD` (the cells `held`) stays where it is.
pub(super) fn carried(
    doc: &Document,
    reader: &Reader<'_>,
    page: u32,
    roots: &mut Vec<Target>,
    held: &[&str],
) -> Result<BTreeMap<u32, Vec<Target>>, Problem> {
    let lists: Vec<u32> = roots.iter().filter(|t| !t.one_d && is_list(reader, &t.sheet)).map(|t| t.id).collect();
    let mut out = BTreeMap::new();
    if lists.is_empty() {
        return Ok(out);
    }
    let found = rows_that_turn(doc, page, &lists)?;
    let rows: BTreeSet<u32> = found.values().flatten().copied().collect();
    roots.retain(|t| !rows.contains(&t.id));
    for (list, ids) in found {
        let mut free = targets(doc, reader, page, &ids)?;
        free.retain(|t| !held_by_guard(reader, &t.sheet, held));
        out.insert(list, free);
    }
    Ok(out)
}

/// The writes that turn the rows of a list as the list's turn does: by the same angle, their pins about the point its pin turns about.
pub(super) fn plan_turn(
    doc: &Document,
    page: u32,
    reader: &Reader<'_>,
    (list, turn, about_set): (&Target, Turn, Option<P>),
    rows: &[Target],
    writes: &mut Vec<Write>,
) {
    let pose = reader.pose(&list.sheet);
    let by = match turn {
        Turn::To(a) => a - pose.angle,
        Turn::By(d) => d,
    };
    let about = about_set.unwrap_or_else(|| reader.parent_to_page(&list.at, pose.pin));
    for row in rows {
        if row.one_d {
            plan_line_turn(doc, page, reader, row, Turn::By(by), Some(about), writes);
        } else {
            plan_shape_turn(reader, row, Turn::By(by), Some(about), writes);
        }
    }
}

/// Refuses in words a turn or a flip that would move or turn a row on a locked layer.
pub(super) fn refuse_locked<'a>(doc: &Document, page: u32, rows: impl IntoIterator<Item = &'a Target>, done: &str) -> Result<(), Problem> {
    let shapes = rows.into_iter().filter_map(|t| doc.shape(&t.at).map(|shape| (t.id, t.at.clone(), &**shape)));
    layers::refuse_locked_followers(doc, page, shapes, done)
}

fn is_list(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let cell = reader.resolver().resolve(sheet, &CellAddr::direct("Relationships")).and_then(|f| f.formula.cell);
    Ties::of_cell(cell).has_code(LIST_MEMBERS)
}

fn held_by_guard(reader: &Reader<'_>, sheet: &SheetRef, names: &[&str]) -> bool {
    names.iter().any(|name| reader.resolver().resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some_and(|c| c.is_guarded())))
}
