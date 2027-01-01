//! When a group holds `ObjType` 8, which makes its members ones that routes go round (item 1): at least one direct member is placeable as routing reads it (it holds 1 without
//! 4, or it holds none of 1, 2 and 4 and a connector is glued to it), or holds 8. Every command that makes a group or changes its members asks here, and so does a glue that makes a member placeable,
//! for the group that holds it and the groups above that. A reader that makes groups asks once, when its drawing is built.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, Shape, ShapeRef, ShapeType, SheetRef, Value, WriteOrigin, WriteOutcome};

use crate::draw::obstacle::{MEMBERS, PLACEABLE, flags_of, glued_to, obj_kind};
use crate::draw::read::Reader;
use crate::draw::{Problem, below};

/// Whether a member with `flags` gives the group that holds it the 8: it is placeable, or a group of members that are. `glued_box` says that a connector is glued to it and that it is no line and no
/// guide, which makes it placeable where its flags say nothing.
pub(crate) fn gives_members(flags: u8, glued_box: bool) -> bool {
    let kind = obj_kind(flags);
    kind.placeable || kind.members || (kind.undecided && glued_box)
}

/// Writes 8 on each group that holds one of the shapes at `members` and has a member that gives it, and on the groups above a group that was written. A group that a connector is glued to and that holds
/// no flag for it takes 1 with the 8, so it stays one obstacle. A group that holds 8 already is not written, and a cell a `GUARD` protects is kept. The edit is the caller's: one undo step
/// with what made the members.
pub(crate) fn mark_groups_of(doc: &mut Document, members: &[ShapeRef]) -> Result<(), Problem> {
    mark(doc, members, |_| true)
}

/// The same rule, asked once for a drawing that a reader built: each of its groups that holds no `ObjType` of its own.
pub(crate) fn mark_built(doc: &mut Document) -> Result<(), Problem> {
    let tops: Vec<ShapeRef> = doc
        .pages
        .iter()
        .flat_map(|page| {
            let owner = Owner::Page(page.id);
            (0_u32..).zip(page.shapes.iter()).map(move |(place, _)| ShapeRef { owner, path: vec![place] })
        })
        .collect();
    let members: Vec<ShapeRef> = tops.iter().flat_map(|top| below(doc, top)).collect();
    mark(doc, &members, |group| group.sheet.cell("ObjType").is_none())
}

/// [`mark_groups_of`] for the groups that `wanted` takes.
fn mark(doc: &mut Document, members: &[ShapeRef], wanted: fn(&Shape) -> bool) -> Result<(), Problem> {
    let mut level = holders(members);
    // The glue is not changed here, so each page is read once.
    let mut glued: HashMap<u32, HashSet<u32>> = HashMap::new();
    while !level.is_empty() {
        let (groups, writes): (Vec<ShapeRef>, Vec<(SheetRef, CellWrite)>) = {
            let reader = Reader::new(doc);
            level
                .into_iter()
                .filter_map(|at| {
                    let Owner::Page(page) = at.owner else { return None };
                    reader.doc().shape(&at).filter(|group| wanted(group))?;
                    let glued = glued.entry(page).or_insert_with(|| glued_to(reader.doc(), page));
                    write_of(&reader, &at, glued).map(|write| (at.clone(), (SheetRef::Shape(at), write)))
                })
                .unzip()
        };
        if writes.is_empty() {
            break;
        }
        let written = doc.write_batch(writes)?;
        let marked: Vec<ShapeRef> =
            groups.into_iter().zip(written).filter(|(_, outcome)| *outcome == WriteOutcome::Written).map(|(at, _)| at).collect();
        level = holders(&marked);
    }
    Ok(())
}

/// The groups that hold the shapes at `members`, each once.
fn holders(members: &[ShapeRef]) -> Vec<ShapeRef> {
    let mut seen: HashSet<ShapeRef> = HashSet::new();
    members.iter().filter_map(ShapeRef::parent).filter(|group| seen.insert(group.clone())).collect()
}

/// The write that the group at `at` wants, when it does not hold 8 and one of its members gives it.
fn write_of(reader: &Reader<'_>, at: &ShapeRef, glued: &HashSet<u32>) -> Option<CellWrite> {
    let flags = flags_of(reader.number(&SheetRef::Shape(at.clone()), "ObjType"));
    if obj_kind(flags).members {
        return None;
    }
    let group = reader.doc().shape(at)?;
    let given = (0_u32..).zip(group.children.iter()).any(|(place, member)| {
        let sheet = SheetRef::Shape(at.child(place));
        let glued_box = glued.contains(&member.id) && member.kind != ShapeType::Guide && !reader.is_one_d(&sheet);
        !member.del && gives_members(flags_of(reader.number(&sheet, "ObjType")), glued_box)
    });
    given.then(|| {
        let of_glue = if obj_kind(flags).undecided && glued.contains(&group.id) { PLACEABLE } else { 0 };
        let edit = CellEdit::Value(Value::from_text(&(flags | MEMBERS | of_glue).to_string()));
        CellWrite { addr: CellAddr::direct("ObjType"), edit, origin: WriteOrigin::Drawing }
    })
}
