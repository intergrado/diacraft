//! The marks by which other programs know the parts of a flowchart with lanes (`docs/commands/containers.md`
//!): rows and cells of the frame, the lists, the lanes and the phases, and a `UniqueID` on each. The document's own are `document_marks`.
//!
//! * [`mark`] gives the parts of a structure that was just made their marks, and [`follow`] keeps the marks of a structure in step with an edit, in the
//!   undo step of the edit.
//! * [`complete`] gives the parts that an older drawing holds the marks they lack, when it is saved in a format that knows them. It moves no shape,
//!   changes no look, and finds nothing more to do in a drawing it has been through.
//! * A part another program made keeps what it says, but for the frame's count of its lanes.

mod changed;
mod facts;
mod part_marks;
mod unique_ids;
mod write;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::draw::container::lists::{MAX_LIST_MEMBERS, Role, Structure, own_role, structure_of};
use crate::draw::container::page::{EditWork, Page};
use crate::stencil::Units;
use changed::Changed;
use facts::Facts;
use unique_ids::UniqueIds;
use write::Write;

/// Gives the parts of the structure that the shape `id` of page `page` is a part of their marks.
pub(in crate::draw::container) fn mark(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let writes = {
        let p = Page::read(doc, page)?;
        let parts = with_structures(&p, &[id])?;
        let made: Vec<u32> = parts.iter().map(|(part, _)| *part).collect();
        writes_of(&p, &parts, Some(&Changed::of_new(&made)), &mut UniqueIds::of(doc))?
    };
    write::apply(doc, page, writes)
}

/// The step of an edit that keeps the marks of the structures it changed: `before` is the drawing as the edit found it. A structure is asked about when one of its parts was made, or when the rows
/// of one, or the members of one of its lists, are others than they were.
pub(crate) fn follow(doc: &mut Document, before: &Document) {
    for (page, changed) in changed::pages(doc, before) {
        // (A page that is more than a budget of work keeps the marks it has: they say nothing of the picture, and the next save completes them.)
        let _ = EditWork::apart(|| follow_page(doc, page, &changed));
    }
}

fn follow_page(doc: &mut Document, page: u32, changed: &Changed) -> Result<(), Problem> {
    let writes = {
        let p = Page::read(doc, page)?;
        let parts = with_structures(&p, &changed.parts)?;
        if parts.is_empty() {
            return Ok(());
        }
        writes_of(&p, &parts, Some(changed), &mut UniqueIds::of(doc))?
    };
    write::apply(doc, page, writes)
}

/// The drawing with the marks that the parts of its flowcharts with lanes lack; `None` when it has no such part, and when nothing is lacked.
pub(crate) fn complete(doc: &Document) -> Option<Document> {
    let mut out: Option<Document> = None;
    let mut ids: Option<UniqueIds> = None;
    let masters = changed::masters_of_parts(doc);
    for page in doc.pages.iter().filter(|page| page.shapes.iter().any(|shape| changed::is_part(shape, &masters))) {
        // The `UniqueID`s are the drawing's: no two of its parts have one between them, on whatever pages they are.
        let ids = ids.get_or_insert_with(|| UniqueIds::of(doc));
        // (A page whose structures are too much work to read keeps the marks it has.)
        let Ok(writes) = Page::read(doc, page.id).and_then(|p| {
            let own: Vec<u32> = p.containers.iter().copied().filter(|id| own_role(&p, *id).is_ok_and(|role| role.is_some())).collect();
            let parts = with_structures(&p, &own)?;
            writes_of(&p, &parts, None, ids)
        }) else {
            // What was made for the page is made for no other.
            ids.take_made();
            continue;
        };
        if writes.is_empty() {
            continue;
        }
        let mut next = out.clone().unwrap_or_else(|| doc.clone());
        if write::apply(&mut next, page.id, writes).is_ok() {
            out = Some(next);
        }
    }
    out
}

/// The shapes `ids` that are parts and every part of the structures they are parts of, each once and with its structure; a part that stands alone has none. A structure of more lanes or phases than
/// are laid out is left out: its marks are as the drawing has them.
fn with_structures(p: &Page<'_>, ids: &[u32]) -> Result<Vec<(u32, Option<Structure>)>, Problem> {
    let mut out: Vec<(u32, Option<Structure>)> = Vec::new();
    // The shapes and the lists met: a structure is read once, by its list, however many of its parts are asked about.
    let mut met: HashSet<u32> = HashSet::new();
    for id in ids {
        let list = match own_role(p, *id)? {
            Some(Role::Lane | Role::Phase) => p.list_of(*id)?,
            _ => None,
        };
        let asked = list.unwrap_or(*id);
        if !met.insert(asked) {
            continue;
        }
        let Some(s) = structure_of(p, asked)? else {
            if own_role(p, *id)?.is_some() {
                out.push((*id, None));
            }
            continue;
        };
        let lists = [Some(s.lanes), s.phases];
        let members = lists.into_iter().flatten().map(|list| p.list_members_of(list)).collect::<Result<Vec<Vec<u32>>, Problem>>()?;
        let known = met.contains(&s.lanes) && asked != s.lanes;
        met.extend(s.frame.into_iter().chain(lists.into_iter().flatten()));
        if known || members.iter().any(|members| members.len() > MAX_LIST_MEMBERS) {
            continue;
        }
        let parts = s.frame.into_iter().chain(lists.into_iter().flatten()).chain(members.into_iter().flatten());
        out.extend(parts.map(|part| (part, Some(s))));
    }
    Ok(out)
}

/// What the parts `parts` of the page lack of their marks. `changed` is what an edit changed, and `None` for a drawing that is completed at a save.
fn writes_of(p: &Page<'_>, parts: &[(u32, Option<Structure>)], changed: Option<&Changed>, ids: &mut UniqueIds) -> Result<Vec<Write>, Problem> {
    let units = Units::of_page(p.doc, p.id);
    // What each structure is, by its list of lanes: read once for all its parts.
    let mut known: HashMap<u32, Facts> = HashMap::new();
    let mut out = Vec::new();
    for (id, structure) in parts {
        let role = own_role(p, *id)?;
        let facts = match *structure {
            None => None,
            Some(s) => Some(&*match known.entry(s.lanes) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(place) => place.insert(Facts::read(p, s, changed)?),
            }),
        };
        let made = match (role, facts) {
            (Some(Role::Other), _) | (None, None) => continue,
            (Some(role), facts) => part_marks::of_ours(p, *id, role, facts, units, changed, ids)?,
            (None, Some(facts)) => part_marks::of_another(p, *id, facts)?,
        };
        out.extend(made);
    }
    out.extend(ids.take_made().into_iter().filter_map(|(id, unique)| Some(Write { at: p.at(id)?, cells: Vec::new(), unique_id: Some(unique) })));
    Ok(out)
}
