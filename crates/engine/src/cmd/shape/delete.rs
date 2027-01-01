//! `shape.delete`: the shapes a person or a program deletes, with what goes with them.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::deletable;
use super::protect::{note_deletion, note_selected, refused_whole};
use crate::Session;
use crate::cmd::params::{optional_bool, required_ids, target_page};
use crate::draw::protect::Deletable;
use crate::draw::{self, Problem};
use crate::error::Result;
use crate::history::Selected;

/// Deletes shapes → `{page, deleted, connectors_deleted, locked?, says?, selected?}`: `deleted` counts every shape that went (the shapes named, what the containers among them held, and the
/// connectors taken along), `connectors_deleted` the `ID`s of those taken along. **A connector glued to a shape that goes goes with it** (the Delete of the specifications
/// removes the connectors attached to the selection), except one on a locked layer or on hidden ones only, which stays with a free end as in the window; `connectors: false` leaves
/// every connector with that end a plain point where it was. The shapes the locks keep are passed over and listed; when the locks keep every shape named,
/// nothing is deleted, no undo step is made and the delete fails in the words that say why (a Cut of the same shapes answers, since it copies: `edit.cut`).
/// `selected` is the one shape to select after, when a container round a classifier list left one locked item (`draw::protect::Deletable::select_after`).
pub(super) fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.delete";
    let ids = required_ids(p, "ids", ID)?;
    let with_connectors = optional_bool(p, "connectors", ID)?.unwrap_or(true);
    let page = target_page(s, p, &ids, ID)?;
    let split = deletable(s, page, &ids, ID, "deleted")?;
    if split.taken().is_empty() {
        refused_whole(ID, false, &split.passed, "deleted")?;
        return Ok(json!({ "page": page, "deleted": 0, "connectors_deleted": [] }));
    }
    // The step keeps what the command was given, for its Undo to select again.
    let selected = Selected::of(page, &ids);
    s.edit_selected("Delete", selected, |doc| take_off(doc, page, &split, with_connectors).map_err(|problem| problem.into_engine(ID)))
}

/// Takes off `page` the shapes that `split` says go, with what goes with them, and with the connectors glued to them when `with_connectors` → what `shape.delete` answers.
pub(in crate::cmd) fn take_off(doc: &mut Document, page: u32, split: &Deletable, with_connectors: bool) -> std::result::Result<Value, Problem> {
    let mut all = split.taken();
    // A member of a locked container is not deleted, also one that a container which goes holds; a locked container that goes takes what it holds, and a
    // container takes its free members with it. The containers that held what is deleted are fitted after. The shapes that go are
    // `split`'s, and the container module is not asked for them again: it would take a locked member along.
    draw::container::check_delete(doc, page, split, &[], "deleted")?;
    // A member on a locked layer is not deleted with its container. A locked member that stays is no follower: its layer refuses nothing.
    if !split.held.is_empty()
        && let Some((id, layer)) = draw::layers::first_locked(doc, page, &split.held)?
    {
        return Err(draw::Problem::bad(draw::layers::follower_words(id, &layer, "deleted")));
    }
    // A group that holds a shape on a locked layer is not deleted, named or held by a container deleted.
    draw::layers::refuse_locked_in_group(doc, page, &all, "deleted")?;
    // The connectors glued to what goes go too: the shapes and what they hold are known, and a connector that is a member of a locked container is refused as one named.
    // **A connector with its own `LockDelete` stays** (meeting, observed): its glue to what goes is
    // dropped with it, so its end keeps its place as a free end. It is listed under `locked` with the shapes named that the locks kept, as is a label that its own lock keeps.
    let (connectors, mut kept) =
        if with_connectors { draw::protect::split_along(doc, page, &draw::glued_connectors(doc, page, &all)?)? } else { (Vec::new(), Vec::new()) };
    // The shape between two others goes and one connector leads on; a connector with words stays where a shape of it stays.
    let joins = draw::heal::plan(doc, page, &all, &connectors)?;
    let connectors = draw::heal::taken_along(doc, page, &all, connectors, &joins)?;
    kept.extend(draw::protect::labels_kept(doc, page, &connectors)?);
    if !connectors.is_empty() {
        all.extend(connectors.iter().copied());
        draw::container::check_delete(doc, page, split, &connectors, "deleted")?;
    }
    let holders = draw::container::holding(doc, page, &all)?;
    let deleted = draw::heal::leading_on(doc, page, &joins, |doc, since| draw::delete_shapes_since(doc, page, &all, since))?;
    let fitted = draw::container::fit_after(doc, page, &holders)?;
    let mut out = json!({ "page": page, "deleted": deleted, "connectors_deleted": connectors });
    crate::cmd::container::note_locked(doc, page, &fitted.locked, &mut out)?;
    // A locked connector that is a member of a container deleted is listed once.
    let listed: std::collections::HashSet<u32> = split.passed.iter().map(|p| p.id).collect();
    let locked: Vec<draw::protect::Passed> = split.passed.iter().cloned().chain(kept.into_iter().filter(|p| !listed.contains(&p.id))).collect();
    note_joined(&joins, &mut out);
    note_deletion(&locked, "deleted", &mut out);
    note_selected(&split.select_after, &mut out);
    Ok(out)
}

/// Lists under the answer's `joined` each pair of connectors joined, the one that stays and the one that went.
pub(in crate::cmd) fn note_joined(joins: &[draw::heal::Join], out: &mut Value) {
    if let Some(map) = out.as_object_mut().filter(|_| !joins.is_empty()) {
        map.insert("joined".to_owned(), joins.iter().map(|join| json!({"kept": join.kept, "gone": join.gone})).collect());
    }
}
