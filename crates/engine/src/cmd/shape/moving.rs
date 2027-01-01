//! The phases of `shape.move`: its press and snap, the edit inside the undo step and the answer's locks.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{Held, add_notes, hold, moving_ids, note_move_locks, split_landed};
use crate::Session;
use crate::cmd::snap_params::{self, Ask};
use crate::draw;
use crate::error::{Result, bad};
use crate::snap::{Axis, Nudge, OwnFrame, Rect, SnapPage, Snapped, Subject, Use};

const ID: &str = "shape.move";

/// What the move knows before its edit: the page, the shapes, the distance and the snapped page.
pub(super) struct MoveEdit<'a> {
    pub(super) page: u32,
    pub(super) ids: &'a [u32],
    pub(super) delta: (f64, f64),
    pub(super) into_group: Option<u32>,
    pub(super) snapped: Option<Snapped>,
    pub(super) above: u32,
    pub(super) read_lists: bool,
    /// The screen's points to a paper inch at the release.
    pub(super) zoom: f64,
}

/// What the edit of a move made.
pub(super) struct MoveDone {
    pub(super) out: Value,
    pub(super) held: Option<Held>,
    pub(super) split: Option<(u32, u32)>,
    pub(super) was: Option<Vec<Vec<u32>>>,
    pub(super) changed: bool,
}

/// One press of an arrow key for `move_command`: its axis, its way and its tick.
pub(super) fn nudge_of(s: &Session, ask: Option<Ask>, read: Option<&SnapPage>, (dx, dy): (f64, f64), cmd: &str) -> Result<Option<Nudge>> {
    let (Some(tick), Some(_)) = (ask.and_then(|a| a.nudge), s.document()) else { return Ok(None) };
    let (axis, forward) = match (dx != 0.0, dy != 0.0) {
        (true, false) => (Axis::X, dx > 0.0),
        (false, true) => (Axis::Y, dy > 0.0),
        _ => return Err(bad(cmd, "`snap.nudge` takes one direction: one of `dx` and `dy` is 0, and the other's sign is the way")),
    };
    let zoom = ask.map_or(crate::snap::DEFAULT_ZOOM, |a| a.zoom);
    let tick = tick.unwrap_or_else(|| snap_params::ruler_tick(read, axis, zoom, ask.and_then(|a| a.scaling)));
    Ok(Some(Nudge { axis, forward, tick }))
}

/// The box of the shapes `ids` where the move would put it, snapped to the page's targets.
pub(super) fn snapped_move(
    doc: &Document,
    read: Option<&SnapPage>,
    page: u32,
    ids: &[u32],
    (dx, dy): (f64, f64),
    ask: Ask,
    nudge: bool,
) -> Option<Snapped> {
    // The box the shapes align by: round the paths of a turned shape, as the window's preview gets it.
    snap_params::bounds_of(doc, page, ids).map(|b| {
        let (sx, sy) = if nudge { (0.0, 0.0) } else { (dx, dy) };
        let r = b.rect;
        let moved = Rect { x0: r.x0 + sx, y0: r.y0 + sy, x1: r.x1 + sx, y1: r.y1 + sy };
        let own = snap_params::own_points(doc, page, ids, (sx, sy));
        // One turned shape lines up by its own sides as well as by the box round its paths: its frame moves with the box.
        let frame = snap_params::frame_of_shapes(doc, page, ids).map(|f| OwnFrame { centre: (f.centre.0 + sx, f.centre.1 + sy), ..f });
        let mut snapped = snap_params::run_with(doc, read, Subject::Box(moved), Use::Place, ids, &own, Ask { frame, ..ask });
        // The shapes that kept the box round their corners are counted in the result. What their boxes cost is `b.cost`, paid by the budget of that function.
        snapped.corner_boxes = b.by_corners;
        snapped
    })
}

/// The work a move does inside its edit, from the lists the shapes are in to the answer of the step.
pub(super) fn move_in_doc(doc: &mut Document, edit: MoveEdit<'_>) -> Result<MoveDone> {
    let MoveEdit { page, ids, delta: (dx, dy), into_group, snapped, above, read_lists, zoom } = edit;
    let before = doc.clone();
    // The lists the shapes are in before they move (a read that fails leaves the command's own name).
    let was = read_lists.then(|| draw::container::classifier_lists_held(doc, page, ids).ok()).flatten();
    // A shape dragged out of a locked container stays its member, and the move says so once: where the shapes stand is read now.
    let inside = draw::container::inside_locked(doc, page, ids);
    // A shape named goes no further than its move locks and guards let it: a lock is listed with words that say why, a guard with no words.
    let draw::ShapesMoved { moved, guarded, locked } = draw::move_shapes_held(doc, page, ids, dx, dy).map_err(|p| p.into_engine(ID))?;
    // A shape its guards held to nothing has not arrived anywhere either.
    let gone: std::collections::HashSet<u32> = moved.iter().copied().collect();
    let stuck: std::collections::HashSet<u32> = guarded.iter().map(|(id, _)| id).filter(|id| !gone.contains(id)).collect();
    let moved = moved.len();
    let mut passed = Vec::new();
    let mut split = None;
    let mut split_notes = Vec::new();
    let mut fitting = crate::stencil::hooks::Arrived::default();
    let mut joined = draw::group_drop::Joined::default();
    // A shape its locks left where it was has not arrived anywhere: it joins nothing and is hung on nothing, as a move of it alone changes nothing. It is
    // still one of the shapes the move names, for what they are to each other.
    let went: Vec<u32> = moving_ids(ids, &locked).into_iter().filter(|id| !stuck.contains(id)).collect();
    let stayed: std::collections::HashSet<u32> = locked.iter().filter(|h| h.stayed).map(|h| h.id).chain(stuck.iter().copied()).collect();
    if moved > 0 {
        // A duct moved with its point onto another duct's joins it.
        crate::stencil::hooks::ducts_arrive(doc, page, &went).map_err(|p| p.into_engine(ID))?;
        // A drain part moved with an end beside a free one joins it.
        fitting = crate::stencil::hooks::fittings_moved(doc, page, &went);
        draw::fit_page(doc, page, ids).map_err(|p| p.into_engine(ID))?;
        // The shapes let go over a group that accepts drops join it, as Add to Group adds them, and a container leaves them to the group.
        joined = super::group_drop::join_dropped(doc, page, into_group, &went).map_err(|p| p.into_engine(ID))?;
        let still: std::collections::HashSet<u32> = stayed.iter().copied().chain(joined.ids.iter().copied()).collect();
        // A shape moved into or out of a container joins or leaves it, and the containers are fitted; a container on a locked layer is
        // passed over, and noted.
        passed = draw::container::arrive_moved(doc, &before, page, ids, &still, zoom).map_err(|p| p.into_engine(ID))?.locked;
    }
    // The shapes whose own edge the snap put on a guide are held to it; the move broke any hold it did not renew. A shape its locks left
    // where it was did not land on a guide, and is not held to one.
    // Nor is a drain part that joined another, whose place is that one's.
    let went: Vec<u32> = went.into_iter().filter(|id| fitting.fitted.iter().all(|joined| joined.id != *id)).collect();
    let mut held = snapped.map(|sn| hold(doc, page, &went, sn)).transpose().map_err(|p| p.into_engine(ID))?;
    // One shape moved onto a connector splits it, in this same edit, where the hooks above left it; a move of several shapes splits nothing.
    if let ([id], true) = (ids, moved > 0 && joined.ids.is_empty() && fitting.fitted.is_empty()) {
        split = split_landed(doc, page, (*id, false), above, &mut split_notes);
    }
    // A member moved goes on following its group.
    draw::tie_again(doc, &before, page).map_err(|p| p.into_engine(ID))?;
    let changed = moved > 0 || held.as_ref().is_some_and(Held::wrote);
    // The move locks held it all and nothing changed: the move fails.
    crate::cmd::protect::held_whole(ID, changed, &locked)?;
    if let Some(h) = held.as_mut() {
        h.changed = changed;
    }
    let mut out = json!({ "page": page, "moved": moved });
    crate::cmd::container::note_locked(doc, page, &passed, &mut out).map_err(|p| p.into_engine(ID))?;
    note_kept(doc, page, &inside, &mut out).map_err(|p| p.into_engine(ID))?;
    note_move_locks(&locked, &mut out);
    crate::cmd::protect::note_guarded(&guarded, &mut out);
    add_notes(&mut out, split_notes);
    super::fitted::note_moved(&mut out, fitting);
    super::group_drop::note_joined(&mut out, &joined);
    Ok(MoveDone { out, held, split, was, changed })
}

/// Adds to the answer of a move or a placing `kept`, the shapes dragged out of a locked container that are its members still, and the words that say so among the answer's `notes`.
pub(super) fn note_kept(doc: &Document, page: u32, inside: &[(u32, u32)], out: &mut Value) -> std::result::Result<(), draw::Problem> {
    let (ids, words): (Vec<u32>, Vec<String>) = draw::container::left_outside(doc, page, inside)?.into_iter().unzip();
    if let Some(map) = out.as_object_mut()
        && !ids.is_empty()
    {
        map.insert("kept".to_owned(), json!(ids));
    }
    add_notes(out, words);
    Ok(())
}
