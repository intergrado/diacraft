//! A member dragged out of a locked container stays its member, and the move says so once, when the shape leaves the container's box (`docs/commands/containers.md`,
//! "The lock").

use diacraft_doc::Document;

use super::named::named_holder;
use crate::draw::Problem;
use crate::draw::container::page::Page;
use crate::draw::container::{heading_of, lock_holds};
use crate::draw::page_index::{self, find_shape};

/// The most characters of a container's heading a note says.
const MAX_NAMED: usize = 64;

/// Each shape of `ids` that stands in a locked container it is a member of, with that container. It is read before a move; nothing where the page holds no container or no shape of `ids` names one.
/// A read that fails gives nothing: the move goes on, and says nothing.
pub(crate) fn inside_locked(doc: &Document, page: u32, ids: &[u32]) -> Vec<(u32, u32)> {
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) || !ids.iter().any(|id| names_a_container(doc, page, *id)) {
        return Vec::new();
    }
    let Ok(p) = Page::read(doc, page) else { return Vec::new() };
    ids.iter().filter_map(|id| locked_about(&p, *id).ok().flatten().map(|container| (*id, container))).collect()
}

/// For each of `were` that the move took out of its container's box, the shape and the words that say it is a member still.
pub(crate) fn left_outside(doc: &Document, page: u32, were: &[(u32, u32)]) -> Result<Vec<(u32, String)>, Problem> {
    if were.is_empty() {
        return Ok(Vec::new());
    }
    let p = Page::read(doc, page)?;
    let mut out = Vec::new();
    for (id, container) in were {
        if !p.has(*id) || !p.containers_of(*id)?.contains(container) || stands_in(&p, *id, *container)? {
            continue;
        }
        let (heading, _) = heading_of(&p, *container)?;
        let name = heading
            .lines()
            .next()
            .map(str::trim)
            .filter(|words| !words.is_empty())
            .map_or_else(|| container.to_string(), |words| crate::text::shown(words, MAX_NAMED));
        out.push((*id, format!(crate::said!("shape {id} moved, and stays a member of the locked container {name}"), id = id, name = name)));
    }
    Ok(out)
}

fn names_a_container(doc: &Document, page: u32, id: u32) -> bool {
    find_shape(doc, page, id).and_then(|at| doc.shape(&at)).is_some_and(|shape| shape.sheet.cell("Relationships").is_some())
}

/// The locked container a person would name among those that hold the shape `id` and whose box it stands in.
fn locked_about(p: &Page<'_>, id: u32) -> Result<Option<u32>, Problem> {
    if !p.has(id) {
        return Ok(None);
    }
    let mut locked = Vec::new();
    for container in p.containers_of(id)? {
        if lock_holds(p, container, id)? && stands_in(p, id, container)? {
            locked.push(container);
        }
    }
    named_holder(p, &locked)
}

/// Whether the middle of the shape `id` is in the box of `container`.
fn stands_in(p: &Page<'_>, id: u32, container: u32) -> Result<bool, Problem> {
    Ok(match (p.bounds(id)?, p.candidate(container)?.rect) {
        (Some(me), Some(b)) => b.contains(me.centre()),
        _ => false,
    })
}
