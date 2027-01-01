//! What stands round a shape: the containers that its place is in, and the whole flowchart or pool where it is in one. A shape that is put beside it goes into them, and they are in the way of none
//! (`docs/commands/connectors.md`).

use std::collections::HashSet;

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::draw::container::lists::structure_of;
use crate::draw::container::page::Page;
use crate::draw::page_index;

/// The containers of page `page` whose box has the middle of the shape `id`, and with a part of a flowchart or a pool its frame, its lists, its lanes and its phases. A list of another kind, a UML
/// class say, is not among them. None for a shape inside a group.
pub(crate) fn around(doc: &Document, page: u32, id: u32) -> Result<HashSet<u32>, Problem> {
    let mut out = HashSet::new();
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(out);
    }
    let p = Page::read(doc, page)?;
    let Some(middle) = p.bounds(id)?.map(|b| b.centre()) else { return Ok(out) };
    for container in p.containers.iter().copied().filter(|container| *container != id && p.typed(*container) == Some("Container")) {
        if out.contains(&container) || !p.candidate(container)?.rect.is_some_and(|b| b.contains(middle)) {
            continue;
        }
        out.insert(container);
        let Some(structure) = structure_of(&p, container)? else { continue };
        out.extend(structure.frame);
        for list in [Some(structure.lanes), structure.phases].into_iter().flatten() {
            out.insert(list);
            out.extend(p.list_members_of(list)?);
        }
    }
    Ok(out)
}
