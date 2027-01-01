//! A part of a master's shape that is copied alone (`docs/commands/clipboard.md` "A part of a master's shape"): a paste of it is one shape with no master. Its master gave it most of
//! its cells, so they are written on the copy first, as a drawing's shapes are made plain for a master (`local::unlink_trees`), and a formula that names a shape of its instance that is not copied
//! keeps the value it has. The drawing is not touched.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Member, Resolver, ShapeRef};

use crate::draw::local::{MAX_LOCALISED_WORK, below, unlink_trees};
use crate::draw::remap::freeze_refs;
use crate::draw::{Problem, shape_mut};

/// Whether the shape at `at` is a member that stands for a shape of its instance's master, which it takes its cells from.
pub(super) fn is_part(doc: &Document, at: &ShapeRef) -> bool {
    at.path.len() > 1 && doc.shape(at).is_some_and(|shape| shape.master.is_none() && shape.master_shape.is_some())
}

/// A copy of the drawing in which each shape at `parts`, none inside another, is a shape of its own, with all inside it. `copied` holds the `ID`s the copy takes.
pub(super) fn made_plain(doc: &Document, page: u32, parts: &[ShapeRef], copied: &HashSet<u32>) -> Result<Document, Problem> {
    refuse_omitted(doc, parts)?;
    let mut plain = doc.clone();
    let mut left = MAX_LOCALISED_WORK;
    unlink_trees(&mut plain, page, parts, Some(&mut left))?;
    // The shapes of each part's instance that are not copied, by the instance's place.
    let mut others: HashMap<Vec<u32>, HashSet<u32>> = HashMap::new();
    for part in parts {
        let instance = instance_above(doc, part);
        let gone = others.entry(instance.path.clone()).or_insert_with(|| {
            let ids = std::iter::once(instance.clone()).chain(below(doc, &instance)).filter_map(|at| doc.shape(&at).map(|shape| shape.id));
            ids.filter(|id| !copied.contains(id)).collect()
        });
        keep_values(&mut plain, page, part, gone)?;
    }
    Ok(plain)
}

/// The nearest shape above `part` that has a master: the instance the part is in.
fn instance_above(doc: &Document, part: &ShapeRef) -> ShapeRef {
    let owner = part.owner;
    let held = (1..part.path.len()).rev().map(|length| ShapeRef { owner, path: part.path.iter().take(length).copied().collect() });
    let mut found = held.filter(|at| doc.shape(at).is_some_and(|shape| shape.master.is_some()));
    found.next().unwrap_or_else(|| ShapeRef { owner, path: part.path.iter().take(1).copied().collect() })
}

/// Each formula of the part at `part`, and of what is in it, that names a shape of `gone` made the value it has (as a member of any group is copied).
fn keep_values(plain: &mut Document, page: u32, part: &ShapeRef, gone: &HashSet<u32>) -> Result<(), Problem> {
    let shapes: Vec<ShapeRef> = std::iter::once(part.clone()).chain(below(plain, part)).collect();
    for at in shapes {
        let shape = shape_mut(plain, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        shape.sheet = freeze_refs(&shape.sheet, gone);
    }
    Ok(())
}

/// Refuses a part that holds a group whose members its master alone holds (a file may leave them out): a copy would be without them.
fn refuse_omitted(doc: &Document, parts: &[ShapeRef]) -> Result<(), Problem> {
    let res = Resolver::new(doc);
    for part in parts {
        for at in std::iter::once(part.clone()).chain(below(doc, part)) {
            let omitted = res.effective_members(&at).is_some_and(|members| members.iter().any(|m| matches!(m, Member::Omitted(_))));
            if omitted && let Some(shape) = doc.shape(part) {
                return Err(Problem::failed(format!(
                    "shape {} is a member of a group made from a master and takes its cells from it: it is copied with its group",
                    shape.id
                )));
            }
        }
    }
    Ok(())
}
