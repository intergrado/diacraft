//! Moving or copying shapes to another page of the drawing (`shape.transfer_page`, `docs/commands/clipboard.md` "Moving shapes to another page"): a
//! copy and a paste that leave the clipboard alone and, for a move, the removal a cut makes, in one undo step. It takes what Copy and Cut take: a
//! container's members, a shape's callouts and data graphics, and a list of lanes' frame. A
//! move a lock refuses changes nothing. A command that builds a page of shapes (Create from Selection) moves them the same way, without the two
//! rules of a drop on a tab: its move locks and the arrival in containers.
//!
//! The paste ([`PasteRoute::Transfer`]) scales as a paste does beyond a ratio of eight (`paste_scale.rs`) and else keeps the shapes' place on paper
//! ([`scale_between`], [`on_paper`]), carries the layers ([`carry_layers`]), lets a picture go of the relationship of its page ([`free_picture`]), takes the embedded objects and
//! the links along (`held_objects.rs`) and moves a move's comments and pairs of references ([`bring_comments`]). The copies of a drop on a tab arrive in the page's containers and
//! lists as a paste's do; a connector left behind loses the end glued to a shape that went. A paste of this drawing's own copy on another page carries the layers, the pictures and
//! the objects the same way ([`pastes_across`]). What cannot leave its page is `page_ties.rs`'s to say.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Document, Shape, SheetRef};

use super::page_ties::shows_a_picture;
use super::{Contents, Copied, CopyScope, PasteRoute, Pasted, Placement, Problem, adopt, copy_inner, paste_shapes, take_off};
use crate::draw::connect::path_label;
use crate::draw::lift::Affine;
use crate::draw::move_lock::{MoveLock, held_one, held_refusal};
use crate::draw::protect::Deletable;
use crate::draw::read::Reader;
use crate::draw::{MAX_COORD, arrival_numbers, callouts, container, data_graphic, off_page, protect, require_page, scan, shapes, units_per_inch};

/// Two ratios this near, as a share, are one.
const SAME_RATIO: f64 = 1.0e-9;

/// The factor that takes a place in the drawing units of a page with `from` of them to the paper inch to the same place on paper in those of a page with `to`: a number above 0, or
/// none.
fn ratio(from: f64, to: f64) -> Option<f64> {
    let k = to / from;
    (k.is_finite() && k > 0.0).then_some(k)
}

/// How far the coordinate `v` moves to keep its place on paper on a page with `k` times as many drawing units to the paper inch: to `v` times `k`, which must be within
/// [`MAX_COORD`] of the page's corner; none when it is not.
fn shift_on_paper(v: f64, k: f64) -> Option<f64> {
    let there = v * k;
    (there.is_finite() && there.abs() <= MAX_COORD).then_some(there - v)
}

/// The factor that takes a place on page `from`, in its drawing units, to the same place on paper in the drawing units of page `to`: 1 when the copies do not come by a transfer.
pub(super) fn scale_between(doc: &Document, route: PasteRoute, from: u32, to: u32) -> Result<f64, Problem> {
    if !route.transfers() {
        return Ok(1.0);
    }
    ratio(units_per_inch(doc, from), units_per_inch(doc, to))
        .ok_or_else(|| Problem::failed("the ratio between the two drawing scales is outside the supported range"))
}

/// The middle of the numbers `values`: halfway between the least and the largest, the number itself when there is one.
fn middle(values: impl Iterator<Item = f64>) -> f64 {
    let (least, largest) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(least, largest), v| (least.min(v), largest.max(v)));
    least + (largest - least) / 2.0
}

/// The one move that keeps the copies whose pins are at `pins` at their place on paper on a page with `k` times as many drawing units to the paper inch as the page they came from: the
/// middle of the pins goes to `k` times where it was, and every copy goes with it, as big as it was in drawing units and as far from the others. A move by nothing when `k` is 1.
pub(super) fn on_paper(pins: &[(f64, f64)], k: f64) -> Result<Affine, Problem> {
    if k == 1.0 || pins.is_empty() {
        return Ok(Affine::translation(0.0, 0.0));
    }
    let shift = shift_on_paper(middle(pins.iter().map(|pin| pin.0)), k).zip(shift_on_paper(middle(pins.iter().map(|pin| pin.1)), k));
    match shift {
        Some((dx, dy)) if pins.iter().all(|(x, y)| (x + dx).abs() <= MAX_COORD && (y + dy).abs() <= MAX_COORD) => Ok(Affine::translation(dx, dy)),
        _ => Err(Problem::failed(format!("a shape would be more than {MAX_COORD} drawing units from the corner of the other page"))),
    }
}

/// The drawing units of the page pasted on to one of the page copied from that `carries` takes the places by: `k`, the ratio of the two pages, for a transfer that is not scaled, and 1 for
/// one that is, whose places the scaling gives (`paste_scale.rs`).
pub(super) fn carried_scale(k: f64, scaled: bool) -> f64 {
    if scaled { 1.0 } else { k }
}

/// How far the copies of a transfer that is scaled by `by` move beside the scaling: not at all where the pages' units say the same ratio `k`. Else the middle of the pins `pins` goes to
/// `k` times where it was, as a transfer that is not scaled puts it ([`on_paper`]), and the copies are scaled about it: a page of type 0 has no scale to the sizes and is drawn at one.
pub(super) fn beside_scaling(pins: &[(f64, f64)], k: f64, by: f64) -> Result<(f64, f64), Problem> {
    if pins.is_empty() || (k - by).abs() <= SAME_RATIO * by {
        return Ok((0.0, 0.0));
    }
    let (x, y) = (middle(pins.iter().map(|pin| pin.0)), middle(pins.iter().map(|pin| pin.1)));
    let shift = ((k - by) * x, (k - by) * y);
    if shift.0.is_finite() && shift.1.is_finite() && shift.0.abs() <= MAX_COORD && shift.1.abs() <= MAX_COORD {
        Ok(shift)
    } else {
        Err(Problem::failed(format!("a shape would be more than {MAX_COORD} drawing units from the corner of the other page")))
    }
}

/// Whether a paste by `route` of a copy of this drawing (`own`) from page `from` to page `to` goes to another page: its shapes then leave what ties them to their page, as a
/// move to a tab does. A copy from another drawing has nothing of a page of this one, and a duplicate stays on its page.
pub(super) fn pastes_across(route: PasteRoute, own: bool, from: u32, to: u32) -> bool {
    own && from != to && matches!(route, PasteRoute::Paste | PasteRoute::PasteAsHeld)
}

/// The copies of a transfer, or of a paste on another page (`across`), on the layers of page `page` that stand for their own; every other route leaves them as
/// they are. A layer of the page that is locked takes no new member: a transfer is refused saying so, a paste goes on and `notes` says so. A hidden layer takes the shapes,
/// and `notes` says that too.
pub(super) fn carry_layers(
    doc: &mut Document,
    (route, across): (PasteRoute, bool),
    page: u32,
    c: &Contents,
    copies: Vec<Arc<Shape>>,
    notes: &mut Vec<String>,
) -> Result<Vec<Arc<Shape>>, Problem> {
    if !(route.transfers() || across) {
        return Ok(copies);
    }
    let mut said = Vec::new();
    let (carried, hidden) = adopt::carry_layers(doc, page, &c.from, c.page, copies, &mut said)?;
    if route.transfers() && !said.is_empty() {
        return Err(Problem::failed(said.join("; ")));
    }
    notes.extend(said);
    notes.extend(hidden);
    Ok(carried)
}

/// Lets the picture of a copy that leaves its page go of the relationship it had there: the page it comes to gives it one of its own when the drawing is saved. A shape that keeps something of a
/// format's own keeps the `Id` too, by which a save finds that the page's row does not lead to this picture.
pub(super) fn free_picture(copy: &mut Shape) {
    let kept = copy.ext.get().is_some();
    if let Some(data) = copy.foreign.as_mut().filter(|data| data.rel_id.is_some() && shows_a_picture(data) && !kept && data.ext.get().is_none()) {
        Arc::make_mut(data).rel_id = None;
    }
    copy.tidy_rel_source();
}

/// What goes with the shapes of a move to page `page`: their comments, each to the copy of its shape (`ids` says which `ID` each shape has now), and the pairs of off-page references that keep
/// one text ([`off_page::moved`]). A copy takes neither.
pub(super) fn bring_comments(doc: &mut Document, page: u32, c: &Contents, ids: &HashMap<u32, u32>, moving: bool) {
    if moving {
        off_page::moved::go_along(doc, c.page, page, ids);
        doc.comments.transfer_shapes(c.page, page, ids);
    }
}

/// What a move takes off page `page`, refused in words when a lock keeps any of it: a move takes all of what it names or nothing (a cut would leave the locked shapes and take the rest).
/// With `by_tab` a move lock keeps a shape too.
fn plan_move(doc: &Document, page: u32, ids: &[u32], by_tab: bool) -> Result<Deletable, Problem> {
    let split = protect::deletable_for(doc, page, ids, "moved")?;
    if !split.passed.is_empty() {
        return Err(Problem::failed("a selected shape or one of its members is locked against removal"));
    }
    if by_tab {
        refuse_move_locked(doc, page, &split.taken())?;
    }
    container::check_delete(doc, page, &split, &[], "moved")?;
    Ok(split)
}

/// Refuses, in words that name them, the shapes of `taken` that a move lock holds: of those that leave page `page`, one inside another goes with it, so a locked member
/// does not keep its group.
fn refuse_move_locked(doc: &Document, page: u32, taken: &[u32]) -> Result<(), Problem> {
    let leaving = scan::outermost(scan::named(doc, page, taken)?.1);
    let reader = Reader::new(doc);
    let held: Vec<_> = leaving
        .iter()
        .filter_map(|(id, at)| {
            let lock = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
            lock.any().then(|| held_one(doc, at, *id, lock, true))
        })
        .collect();
    held_refusal(&held).map_or(Ok(()), |words| Err(Problem::failed(words)))
}

/// Refuses a copy that names an `ID` twice on its page: the copy and the delete would not agree on what they hold.
fn check_ids(doc: &Document, page: u32, copied: &Copied) -> Result<(), Problem> {
    if copied.gone.len() != copied.clipboard.contents.shapes || shapes::named_by(doc, page, &copied.paths, &copied.gone)? != copied.gone {
        return Err(Problem::failed("the selection contains an ambiguous shape ID on its page"));
    }
    Ok(())
}

/// Refuses a move that would take off the page a shape that the copy did not take: nothing but what is copied is deleted.
fn check_taken(doc: &Document, page: u32, split: &Deletable, copied: &Copied) -> Result<(), Problem> {
    let unselected = split.taken().iter().any(|id| !copied.gone.contains(id))
        || !data_graphic::delete_extra(doc, page, &copied.gone)?.paths.is_empty()
        || !callouts::delete_extra(doc, page, &copied.paths, &copied.gone)?.paths.is_empty()
        || !path_label::labels_of(doc, page, &copied.paths, &copied.gone, &BTreeSet::new())?.going.is_empty();
    if unselected {
        return Err(Problem::failed("moving these shapes would remove an unselected dependent shape; select it too"));
    }
    Ok(())
}

/// Moves the shapes `ids` of page `source` to page `target`, or copies them there when `copy` is set, as a person's drop on that page's tab does (`shape.transfer_page`): a move lock holds a
/// move, and the shapes arrive in the containers and lists of `target` as a paste's do. → as [`transfer_shapes`].
pub(crate) fn drop_on_page(doc: &mut Document, source: u32, target: u32, ids: &[u32], copy: bool, above: u32) -> Result<Pasted, Problem> {
    transfer(doc, source, target, ids, copy, above, true)
}

/// Moves the shapes `ids` of page `source` to page `target`, or copies them there when `copy` is set, at the same places on paper, with new `ID`s above `above` and every `ID` of
/// `target`, for a command that builds that page: no move lock is asked, and the shapes join nothing by their places. The clipboard is not touched. → the shapes made on `target`, as
/// a paste says them.
pub(crate) fn transfer_shapes(doc: &mut Document, source: u32, target: u32, ids: &[u32], copy: bool, above: u32) -> Result<Pasted, Problem> {
    transfer(doc, source, target, ids, copy, above, false)
}

/// [`transfer_shapes`], and with `by_tab` what a drop on a tab adds to it ([`drop_on_page`]).
fn transfer(doc: &mut Document, source: u32, target: u32, ids: &[u32], copy: bool, above: u32, by_tab: bool) -> Result<Pasted, Problem> {
    require_page(doc, target)?;
    let leaving = if copy { None } else { Some(plan_move(doc, source, ids, by_tab)?) };
    let frames: &[u32] = match &leaving {
        Some(split) => &split.frames,
        None => &[],
    };
    let named: Vec<u32> = ids.iter().chain(frames).copied().collect();
    let copied = copy_inner(doc, source, &named, CopyScope::Transfer)?;
    check_ids(doc, source, &copied)?;
    if let Some(split) = &leaving {
        check_taken(doc, source, split, &copied)?;
    }
    let Copied { clipboard, paths, gone } = copied;
    let route = PasteRoute::Transfer { move_comments: !copy, arrives: by_tab };
    let pasted = paste_shapes(doc, target, &clipboard, Placement::Offset(0.0, 0.0), above, route)?;
    if leaving.is_some() {
        // The originals go as a cut takes them, once their copies are on the other page.
        take_off(doc, source, ids, paths, &gone, "moved", None)?;
    }
    // A component's move has left its tag number free by now, and its copy takes the next. A UML kind's copy takes the page's next number, and a move keeps its name.
    arrival_numbers::arrive(doc, target, &pasted.ids, copy)?;
    Ok(pasted)
}

/// Copies the shapes `ids` of page `source` to page `target` and nothing with them: what a container among them holds, the callouts and the data graphics tied to them and their comments stay
/// where they are. The copies stand at the same places on paper, in front of all that the page holds and in the order of the drawing, with new `ID`s above `above` and every `ID` of `target`.
/// → each shape copied with the `ID` of its copy, in that order.
pub(crate) fn copy_parts(doc: &mut Document, source: u32, target: u32, ids: &[u32], above: u32) -> Result<Vec<(u32, u32)>, Problem> {
    require_page(doc, target)?;
    let copied = copy_inner(doc, source, ids, CopyScope::Parts)?;
    check_ids(doc, source, &copied)?;
    let clipboard = copied.clipboard;
    let route = PasteRoute::Transfer { move_comments: false, arrives: false };
    let pasted = paste_shapes(doc, target, &clipboard, Placement::Offset(0.0, 0.0), above, route)?;
    Ok(clipboard.contents.entries.iter().map(|entry| entry.shape.id).zip(pasted.ids).collect())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/transfer/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/copy/clipboard/transfer/kani_proofs.rs"]
mod kani_proofs;
