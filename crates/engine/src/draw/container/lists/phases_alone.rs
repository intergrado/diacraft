//! The phases that a move names without the flowchart they are in: a phase is not moved by itself.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::super::page::Page;
use super::{Role, role, structure_of};
use crate::draw::{Problem, page_index};

/// The phases among the shapes `ids` whose list and whose frame are not among them. A page that holds no container is not read, and the reads of one that does are charged.
pub(crate) fn phases_alone(doc: &Document, page: u32, ids: &[u32]) -> Result<HashSet<u32>, Problem> {
    let mut out = HashSet::new();
    if ids.is_empty() || !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(out);
    }
    let p = Page::read(doc, page)?;
    let named: HashSet<u32> = ids.iter().copied().collect();
    for id in ids {
        if p.typed(*id) != Some("Container") || role(&p, *id)? != Role::Phase {
            continue;
        }
        let Some(s) = structure_of(&p, *id)? else { continue };
        if !s.phases.iter().chain(&s.frame).any(|holder| named.contains(holder)) {
            out.insert(*id);
        }
    }
    Ok(out)
}
