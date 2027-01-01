//! The one container a person would name for a shape that holds several ties (`docs/commands/containers.md`): its lane, its sub-process or its plain container, and never
//! the list of lanes or a phase.

use crate::draw::Problem;
use crate::draw::container::lists::Role;
use crate::draw::container::page::Page;

/// The one of `holders` that is named as the shape's container: the innermost, which is the smallest box, and of two of one size the one drawn later. The list of lanes, the list of phases and a
/// phase lay shapes out, and are never named. `None` when no holder is left.
pub(in crate::draw::container) fn named_holder(page: &Page<'_>, holders: &[u32]) -> Result<Option<u32>, Problem> {
    let mut best: Option<(f64, usize, u32)> = None;
    for holder in holders {
        let cand = page.candidate(*holder)?;
        if matches!(cand.role, Role::Lanes | Role::Phases | Role::Phase) {
            continue;
        }
        let area = cand.rect.map_or(f64::INFINITY, |b| b.area());
        let at = page.at(*holder).unwrap_or_default();
        if best.is_none_or(|(smallest, last, _)| area.total_cmp(&smallest).then(last.cmp(&at)).is_lt()) {
            best = Some((area, at, *holder));
        }
    }
    Ok(best.map(|(.., holder)| holder))
}
