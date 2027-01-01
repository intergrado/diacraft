//! Whether an edit left a structure of lanes and phases where it was: a line dragged to where the layout puts it back is no step.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::super::page::Page;
use super::{MAX_LIST_MEMBERS, screen_of, structure_of};
use crate::draw::Problem;

/// Whether each structure that one of the shapes `ids` is a part of has, in `doc`, the frame, the lists, the lanes and the phases that it has in `before`, each with the box it had. `false` when none
/// of them is a part of one. The reads are charged.
pub(crate) fn stays(doc: &Document, before: &Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    let (now, was) = (Page::read(doc, page)?, Page::read(before, page)?);
    let mut seen: HashSet<u32> = HashSet::new();
    for id in ids {
        let Some(s) = structure_of(&now, *id)? else { continue };
        if !seen.insert(s.lanes) {
            continue;
        }
        if structure_of(&was, *id)? != Some(s) {
            return Ok(false);
        }
        let mut parts: Vec<u32> = s.frame.into_iter().chain([s.lanes]).chain(s.phases).collect();
        for list in std::iter::once(s.lanes).chain(s.phases) {
            let members = now.list_members_of(list)?;
            if members != was.list_members_of(list)? {
                return Ok(false);
            }
            parts.extend(members.into_iter().take(MAX_LIST_MEMBERS));
        }
        for part in parts {
            match (screen_of(&now, part)?, screen_of(&was, part)?) {
                (Some(a), Some(b)) if !a.differs(b) => {}
                _ => return Ok(false),
            }
        }
    }
    Ok(!seen.is_empty())
}
