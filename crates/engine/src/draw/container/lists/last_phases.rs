//! The phases that a delete leaves so that a flowchart keeps one: the only phase of a flowchart is not deleted.

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::Document;

use super::super::page::Page;
use super::{Role, Structure, role, structure_of};
use crate::draw::protect::{Lock, is_on};
use crate::draw::{Problem, page_index};

/// The phases among the shapes `ids` that a delete of `ids` leaves: every one of a list whose phases would all go, while the list, its frame and the list of lanes stay. A phase that is locked against
/// deletion stays by itself, so the others may go, and a list that is locked so stays though it is named. A page that holds no container is not read, and the reads of one that does are charged.
pub(crate) fn last_phases(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    if ids.is_empty() || !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(Vec::new());
    }
    let p = Page::read(doc, page)?;
    let named: HashSet<u32> = ids.iter().copied().collect();
    // By the list, each once; the shapes named are few beside the page.
    let mut lists: BTreeMap<u32, Structure> = BTreeMap::new();
    for id in ids {
        if p.typed(*id) != Some("Container") || role(&p, *id)? != Role::Phase {
            continue;
        }
        if let Some(s) = structure_of(&p, *id)?
            && let Some(list) = s.phases
        {
            lists.insert(list, s);
        }
    }
    let locked = |id: u32| p.sheet(id).is_some_and(|sheet| is_on(&p.reader, &sheet, Lock::Delete));
    let mut out = Vec::new();
    for (list, s) in lists {
        // A frame that is named takes its lists along, whatever its own lock keeps.
        let goes = s.frame.is_some_and(|frame| named.contains(&frame)) || [list, s.lanes].iter().any(|part| named.contains(part) && !locked(*part));
        let phases = p.list_members_of(list)?;
        if !goes && phases.iter().all(|phase| named.contains(phase) && !locked(*phase)) {
            out.extend(phases);
        }
    }
    Ok(out)
}
