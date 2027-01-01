//! The members of the page's groups as snap targets: the dynamic grid, the snap targets and glue see a member when every group above it reads
//! `IsSnapTarget` 1, and a group that reads 0 is one box.
//!
//! A cell that no sheet on the way holds reads 1, as the Behavior tab shows it. The members are read once with the index, **within the index's cap** ([`super::index::MAX_INDEXED`]):
//! the top-level shapes come first, and the members take what the cap leaves, in the order of the page, so that a page of groups of thousands of members costs no more than a page of
//! as many shapes does. A member nested deep costs more, as its cells are found by walking its path: the work of the walk is capped too. A connector and a guide among them are no
//! targets, as at the top level.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};

use super::index::{Item, item_at};
use crate::draw::Reader;

/// The units of work a shape of the cap is allowed: a member whose path is `d` shapes long costs `d * d` of them (each cell of it is found by walking the path), a shape of the top
/// level costs one. The page of 10,000 members of groups nested four deep is paid for in full.
const UNITS_PER_SHAPE: usize = 16;

/// What reading the members found, besides their items.
#[derive(Debug, Default)]
pub(super) struct Members {
    /// The group each member read is in, by `ID`.
    pub parents: HashMap<u32, u32>,
    /// How many members were read.
    pub count: usize,
    /// Whether the cap stopped the reading before every member of the groups that count was read.
    pub cut: bool,
}

/// A group to read the members of: where it is, its `ID` and what it holds.
struct Open<'a> {
    list: &'a ShapeList,
    base: Vec<u32>,
    id: u32,
}

/// Whether the shape holds members.
fn holds_members(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group || !shape.children.is_empty()
}

/// Whether the members of the group at `at` are targets: its `IsSnapTarget` reads 1, which a cell nothing holds does.
fn reads_on(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    !reader.is_set(&sheet, &CellAddr::direct("IsSnapTarget")) || reader.number(&sheet, "IsSnapTarget") != 0.0
}

/// Reads the members of the groups among the first `read` shapes of `shapes`, the top level of the page or the members of the group at the path `base`, that read `IsSnapTarget` 1, and of
/// the groups in them that do, into `found`: at most `limit` shapes in all, `found` holding those of the list already. `k` is the drawing units to a paper inch.
pub(super) fn read(
    reader: &Reader<'_>,
    on: (u32, &[u32]),
    shapes: &ShapeList,
    (read, k, limit): (usize, f64, usize),
    found: &mut Vec<Item>,
) -> Members {
    walk(reader, on, shapes, (read, found.len(), limit), &mut |id, at| {
        let item = if reader.is_one_d(&SheetRef::Shape(at.clone())) { None } else { item_at(reader, id, at, k) };
        let is_taken = item.is_some();
        found.extend(item);
        is_taken
    })
}

/// Walks the members that [`read`] reads and gives each, by its `ID` and where it is, to `take`, which says whether it took it. `taken` are the shapes of the list that were taken already.
pub(super) fn walk(
    reader: &Reader<'_>,
    (page, base): (u32, &[u32]),
    shapes: &ShapeList,
    (read, taken, limit): (usize, usize, usize),
    take: &mut dyn FnMut(u32, ShapeRef) -> bool,
) -> Members {
    let mut out = Members::default();
    let mut open: Vec<Open<'_>> = Vec::new();
    for (i, shape) in shapes.iter().enumerate().take(read) {
        let Some(at) = crate::draw::inside::place(page, base, i) else { break };
        if shape.del || !holds_members(shape) {
            continue;
        }
        if reads_on(reader, &at) {
            open.push(Open { list: &shape.children, base: at.path, id: shape.id });
        }
    }
    // The groups in the order of the page, the members of each in their order. **Every member looked at counts against the cap**, the connectors, the guides and the deleted among
    // them: a group of thousands of lines is as long a walk as one of boxes.
    let mut looked_at = read;
    let (mut work, allowed) = (read, limit.saturating_mul(UNITS_PER_SHAPE));
    open.reverse();
    while let Some(group) = open.pop() {
        let depth = group.base.len().saturating_add(1);
        for (i, child) in group.list.iter().enumerate() {
            if taken.saturating_add(out.count) >= limit || looked_at >= limit || work >= allowed {
                out.cut = true;
                return out;
            }
            looked_at += 1;
            work = work.saturating_add(depth.saturating_mul(depth));
            let Ok(place) = u32::try_from(i) else { break };
            if child.del || child.kind == ShapeType::Guide {
                continue;
            }
            let mut path = group.base.clone();
            path.push(place);
            let at = ShapeRef { owner: Owner::Page(page), path };
            if holds_members(child) && at.path.len() <= MAX_SHAPE_DEPTH && reads_on(reader, &at) {
                open.push(Open { list: &child.children, base: at.path.clone(), id: child.id });
            }
            if take(child.id, at) {
                out.parents.entry(child.id).or_insert(group.id);
                out.count += 1;
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/members/tests.rs"]
mod tests;
