//! The edit's own refresh of the fields an edit reaches.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};

use super::{Env, MAX_AUTO_SHAPES, Scope, refresh, refresh_within_with, shows_fields};
use crate::draw::Problem;

/// The field rows of each shape whose own `Value` cell a commit changed, by field `IX`.
pub(super) type ChangedRows = HashMap<ShapeRef, HashSet<u32>>;

/// The edit's own refresh for the shapes whose cells an edit changed: at most [`MAX_AUTO_SHAPES`] of them, each looked at once, where it is (no search), with no clock and no
/// file name. A failure leaves the texts as they were. The shapes past them, and those that only the recalculation changed, are brought up to date when the edit ends ([`follow_edit`](super::follow_edit));
/// this refresh comes before the connectors are routed, which a shape sized to its text can move.
pub(crate) fn refresh_changed(doc: &mut Document, page: u32, changed: &[(SheetRef, CellAddr)]) {
    let mut refs: Vec<ShapeRef> = Vec::new();
    {
        let (res, mut seen) = (Resolver::new(doc), HashSet::<ShapeRef>::new());
        for (sheet, _) in changed {
            let SheetRef::Shape(at) = sheet else { continue };
            if at.owner != Owner::Page(page) || !seen.insert(at.clone()) {
                continue;
            }
            let Some(shape) = doc.shape(at) else { continue };
            // A field of its own text, or of its master's that it shows.
            if shows_fields(&res, at, shape) {
                refs.push(at.clone());
            }
            // The members of a group the edit changed show what the group is now, where their fields read it (a calendar's dates read its Month row): a
            // member's own cells are worked out by the commit, which names no member, so the members that show fields (their own or their master's) are refreshed with
            // the group, one level down.
            for (place, member) in shape.children.iter().enumerate() {
                if refs.len() >= MAX_AUTO_SHAPES {
                    break;
                }
                let child = at.child(u32::try_from(place).unwrap_or(u32::MAX));
                if shows_fields(&res, &child, member) && seen.insert(child.clone()) {
                    refs.push(child);
                }
            }
            if refs.len() >= MAX_AUTO_SHAPES {
                refs.truncate(MAX_AUTO_SHAPES);
                break;
            }
        }
    }
    if refs.is_empty() {
        return;
    }
    // A refresh that cannot be made leaves the text as it was; the row, which is right, is what a save writes.
    let _ = refresh(doc, Scope::Refs(page, &refs), &Env::none(), false);
}

/// The edit's own refresh of the fields of the shapes `refs` of a page, each looked at where it is, with no clock and no file name: what
/// `org_group::refresh_fields_after_edit` asks for the members whose fields read their position's data. A failure leaves the texts as they were.
pub(crate) fn refresh_shapes(doc: &mut Document, page: u32, refs: &[ShapeRef]) {
    if refs.is_empty() {
        return;
    }
    // A refresh that cannot be made leaves the text as it was; the row, which is right, is what a save writes.
    let _ = refresh(doc, Scope::Refs(page, refs), &Env::none(), false);
}

/// The edit's own refresh for every page (a page was added, renamed, taken away, copied or moved), with the clock and the file `env` gives: a failure leaves the texts as they were.
pub(crate) fn refresh_all_after_edit(doc: &mut Document, env: &Env) {
    // As above: a refresh that cannot be made leaves the texts as they were.
    let _ = refresh(doc, Scope::All, env, false);
}

/// [`refresh_changed`] for a page **a commit reached** (a cell of its shapes was worked out because it reads one of another page, so the text of a field that shows it is stale): the
/// shapes of it whose cells the commit changed, `cells`, are refreshed as those of the edited page are, within what the edit has left for all the pages it reached: `take` says how many of the shapes
/// asked for it may be refreshed (at most [`MAX_AUTO_SHAPES`] in all, whatever the pages and the commits one inside another), and `steps` is the evaluator's. Past either the fields are left as
/// they are, for the end of the edit ([`follow_edit`](super::follow_edit)). When `names_only` is set, only the fields whose own formula reads a page's name, or whose own `Value` cell `changed` names, are worked out:
/// a save that gave pages other names.
pub(in crate::draw) fn refresh_reached(
    doc: &mut Document,
    page: u32,
    changed: &[(SheetRef, CellAddr)],
    take: fn(usize) -> usize,
    steps: &mut u64,
    names_only: bool,
) -> Result<(), Problem> {
    let mut refs: Vec<ShapeRef> = Vec::new();
    let mut changed_rows: ChangedRows = HashMap::new();
    {
        let res = Resolver::new(doc);
        let mut seen: HashSet<&ShapeRef> = HashSet::new();
        for (sheet, addr) in changed {
            if refs.len() >= MAX_AUTO_SHAPES {
                break;
            }
            let SheetRef::Shape(at) = sheet else { continue };
            if at.owner != Owner::Page(page) {
                continue;
            }
            if names_only && let Some(ix) = field_value_ix(addr) {
                changed_rows.entry(at.clone()).or_default().insert(ix);
            }
            if !seen.insert(at) {
                continue;
            }
            // A field of its own text, or of its master's that it shows.
            if doc.shape(at).is_some_and(|s| shows_fields(&res, at, s)) {
                refs.push(at.clone());
            }
        }
    }
    if refs.is_empty() {
        return Ok(());
    }
    // **A budget that is spent refuses the call, in words, as the routing does** (what is left to refresh is not left as it is, with the call said to have worked).
    if *steps == 0 {
        return Err(Problem::past_steps());
    }
    refs.truncate(take(refs.len()));
    if refs.is_empty() {
        return Ok(());
    }
    // As for the edited page, a refresh that cannot be made for another reason leaves the text as it was, and the row, which is right, is what a save writes; a budget that runs out is refused.
    let changed_rows = names_only.then_some(&changed_rows);
    match refresh_within_with(doc, Scope::Refs(page, &refs), &Env::none(), false, Some(steps), names_only, changed_rows) {
        Err(problem) if problem.past_steps => Err(problem),
        _ => Ok(()),
    }
}

/// The `IX` of the field whose row's own `Value` cell `addr` is, when it is one.
fn field_value_ix(addr: &CellAddr) -> Option<u32> {
    let section = addr.section.as_ref()?;
    if section.name.as_str() != "Field" || section.ix.is_some() || addr.cell.as_str() != "Value" {
        return None;
    }
    match addr.row.as_ref()? {
        RowKey::Ix(ix) => Some(*ix),
        RowKey::Name(_) => None,
    }
}
