//! The resize command: the frame of one shape, or the joint box of several shapes resized as one.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::super::params::{page_scale, required_ids, required_number, target_page};
use super::super::snap_params::{self, Ask};
use super::{Held, add_snap, bands, hold};
use crate::Session;
use crate::cmd::required_u32;
use crate::draw::{self, Problem};
use crate::error::{Result, bad};
use crate::snap::Axis;
use crate::undo_label;

/// The resize of one shape: its box to be, in drawing units, the snap of the edges it moves, and the guides it was held to.
struct SizeEdit {
    page: u32,
    id: u32,
    to: (f64, f64, f64, f64),
    snapped: Option<crate::snap::Snapped>,
    kept: Vec<crate::snap::Hold>,
}

/// What the edit of one shape gives its undo step: the answer, what the snap holds, whether the shape is a lane or a phase, and whether
/// anything changed.
type Resized = ((Value, Option<Held>), bool);

/// What the edit of a set gives its undo step: the answer and what the snap holds, with how many shapes count.
type SetResized = ((Value, Option<Held>), usize);

/// Sets the frame of a shape → `{page, id}`, or with `ids` makes the joint box of several shapes a new box → `{page, resized, locked?}`.
pub(super) fn resize(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.resize";
    let named = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    if named("angle") && !named("ids") {
        return Err(bad(ID, "`angle` goes with `ids`: a shape sized by `id` is sized along its own sides"));
    }
    match (named("id"), named("ids")) {
        (true, true) => Err(bad(ID, "give `id` (one shape, by its own frame) or `ids` (shapes resized as one, by their joint box), not both")),
        (false, true) => resize_set(s, p),
        _ => resize_one(s, p),
    }
}

/// Makes the joint box of the shapes `ids` the box `x`, `y`, `width`, `height` (paper inches on the page, turned by `angle` degrees) → `{page, resized, locked?, says?}`: how many shapes changed, and the
/// shapes their locks left alone, with the words that say why. A resize to the box the shapes have is no undo step; one the locks leave
/// with nothing to change fails in those words.
pub(super) fn resize_set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.resize";
    let ids = required_ids(p, "ids", ID)?;
    let (x, y) = (required_number(p, "x", ID)?, required_number(p, "y", ID)?);
    let (width, height) = (required_number(p, "width", ID)?, required_number(p, "height", ID)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(bad(ID, "`width` and `height` must be more than 0"));
    }
    let page = target_page(s, p, &ids, ID)?;
    let ask = snap_params::parse(p, ID, snap_params::Words::RESIZE)?;
    let turned = box_angle(p, ID)?;
    // The snap works on the page's own lines, which a turned box has no side along.
    if ask.is_some() && turned != 0.0 {
        return Err(bad(ID, "`snap` takes a box square to the page: leave `snap` out, or `angle`"));
    }
    if ask.is_some() && ids.len() > snap_params::MAX_SNAPPED_SHAPES {
        return Err(bad(ID, format!("`snap` takes at most {} shapes", snap_params::MAX_SNAPPED_SHAPES)));
    }
    // The snap: the edges of the joint box the resize moves, against the page's targets, the shapes that are resized never one.
    let snapped = match (ask, s.document()) {
        (Some(ask), Some(doc)) if width > 0.0 && height > 0.0 => {
            let read = snap_params::read_for(s, page);
            crate::snap::snap_resize_set(doc, page, read.as_deref(), &ids, (x, y, width, height), ask.zoom, ask.extras())
        }
        _ => None,
    };
    let (x, y, width, height) = snapped.as_ref().map_or((x, y, width, height), |(_, sized)| *sized);
    if snapped.as_ref().is_some_and(|(sn, _)| sn.landed.is_some()) {
        let limit = draw::MAX_COORD / page_scale(s, page);
        if ![x, y, x + width, y + height, width, height].iter().all(|v| v.abs() <= limit) {
            return Err(bad(
                ID,
                format!(
                    "`snap.keep` keeps the proportions of the shapes' joint box, and for these shapes they come to a box of {width} by {height} inches, past the {limit} the page allows: leave `keep` out"
                ),
            ));
        }
    }
    let k = page_scale(s, page);
    let to = (x * k, y * k, width * k, height * k);
    // Several shapes sized as one have a name of their own, which is known once they are counted.
    let name = |_: &Document, done: &SetResized| (done.1 > 1).then_some(undo_label::SIZE_OBJECTS);
    let edit = |doc: &mut Document| size_set_in_doc(doc, page, &ids, (to, turned), snapped.map(|(sn, _)| sn));
    let ((mut out, held), _) = s.edit_named(undo_label::SIZE_OBJECT, edit, name)?;
    add_snap(&mut out, held.as_ref());
    Ok(out)
}

/// The edit of [`resize_set`]: the joint box of `ids` made the box `to`, turned by `turned` radians, with what the snap holds. → the answer, and whether anything changed.
fn size_set_in_doc(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    (to, turned): ((f64, f64, f64, f64), f64),
    snapped: Option<crate::snap::Snapped>,
) -> Result<(SetResized, bool)> {
    const ID: &str = "shape.resize";
    let before = doc.clone();
    let scaled = draw::resize_shapes_turned(doc, page, ids, to, turned).map_err(|p| p.into_engine(ID))?;
    let mut changed = scaled.resized > 0;
    let mut passed = Vec::new();
    if changed {
        // A container on a locked layer is passed over, and noted.
        let followed = bands::resized(doc, &before, page, ids).map_err(|p| p.into_engine(ID))?;
        (passed, changed) = (followed.passed, followed.changed);
    }
    // The shapes whose own edge the snap put on a guide are held to it, as a move holds them.
    let mut held = snapped.map(|sn| hold(doc, page, ids, sn)).transpose().map_err(|p| p.into_engine(ID))?;
    // The members among them go on following their group.
    draw::tie_again(doc, &before, page).map_err(|p| p.into_engine(ID))?;
    let changed = changed || held.as_ref().is_some_and(Held::wrote);
    super::protect::refused_whole(ID, changed, &scaled.passed, "sized")?;
    if let Some(h) = held.as_mut() {
        h.changed = changed;
    }
    let mut out = json!({ "page": page, "resized": scaled.resized });
    super::protect::note(&scaled.passed, "sized", &mut out);
    super::protect::note_guarded(&scaled.guarded, &mut out);
    super::super::container::note_locked(doc, page, &passed, &mut out).map_err(|p| p.into_engine(ID))?;
    Ok((((out, held), scaled.named), changed))
}

/// The `angle` of a resize of several shapes, in radians: 0 when it is left out, and for whole turns.
fn box_angle(p: &Value, cmd: &str) -> Result<f64> {
    let turns = super::arrange::degrees(p, "angle", cmd)?.unwrap_or(0.0).rem_euclid(360.0);
    Ok(if turns < 1.0e-9 || 360.0 - turns < 1.0e-9 { 0.0 } else { turns.to_radians() })
}

/// Sets the frame of one shape → `{page, id}`.
pub(super) fn resize_one(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.resize";
    let id = required_u32(p, "id", ID)?;
    let (x, y) = (required_number(p, "x", ID)?, required_number(p, "y", ID)?);
    let (width, height) = (required_number(p, "width", ID)?, required_number(p, "height", ID)?);
    let page = target_page(s, p, &[id], ID)?;
    // The snap: the edges the resize moves, against the page's targets. A shape that is turned or flipped is snapped along its own axes; one whose corners on the page are
    // no rectangle is not snapped.
    let ask = snap_params::parse(p, ID, snap_params::Words::RESIZE)?;
    let (snapped, kept) = match (ask, s.document()) {
        (Some(ask), Some(doc))
            if width > 0.0 && height > 0.0 && (snap_params::is_square(doc, page, id) || snap_params::snaps_in_its_own_axes(doc, page, id)) =>
        {
            // The page as the session kept it (the window's reader made its index of the shapes and its targets there), else read by the snap, as before.
            let read = snap_params::read_for(s, page);
            (snap_resize(doc, read.as_deref(), page, id, (x, y, width, height), ask), crate::snap::hold::holds_of(doc, page, id))
        }
        _ => (None, Vec::new()),
    };
    let (x, y, width, height) = snapped.as_ref().map_or((x, y, width, height), |(_, sized)| *sized);
    // The proportions of a shape that is very thin or very flat are a ratio of millions, and the box they ask for is past the page's reach (a shape 1e-12 inch wide was
    // refused for a `y` it never was given): the refusal says what asked for it, when the snap gave a box that keeps them (`landed`).
    if snapped.as_ref().is_some_and(|(sn, _)| sn.landed.is_some() || (sn.frame.is_some() && ask.is_some_and(|a| a.keep))) {
        let limit = draw::MAX_COORD / page_scale(s, page);
        if ![x, y, x + width, y + height, width, height].iter().all(|v| v.abs() <= limit) {
            return Err(bad(
                ID,
                format!(
                    "`snap.keep` keeps the shape's own proportions, and for this shape they come to a box of {width} by {height} inches, past the {limit} the page allows: leave `keep` out"
                ),
            ));
        }
    }
    let k = page_scale(s, page);
    let edit = SizeEdit { page, id, to: (x * k, y * k, width * k, height * k), snapped: snapped.map(|(sn, _)| sn), kept };
    let (mut out, held) = s.edit_if(undo_label::SIZE_OBJECT, |doc| size_in_doc(doc, edit).map_err(|p| p.into_engine(ID)))?;
    add_snap(&mut out, held.as_ref());
    Ok(out)
}

/// The edit of [`resize_one`]. → the answer and what the snap holds; and whether anything changed.
fn size_in_doc(doc: &mut Document, edit: SizeEdit) -> std::result::Result<Resized, Problem> {
    let SizeEdit { page, id, to: (x, y, width, height), mut snapped, kept } = edit;
    let before = doc.clone();
    // The size locks: a kept axis, the proportions, or a refusal in words. A guard holds its cell and says nothing.
    let draw::Sizing { held, guarded, wrote } = draw::resize_shape(doc, page, id, x, y, width, height)?;
    // A container on a locked layer that holds it is passed over, and noted. A resize that wrote nothing has no container to fit.
    let bands::Followed { passed, changed } =
        if wrote { bands::resized(doc, &before, page, &[id])? } else { bands::Followed { passed: Vec::new(), changed: false } };
    // Held to the guides the moved edges were pulled to, and on an axis none pulled, to those it was held to where the part of its box held is still on
    // the guide after the resize (`hold_shapes` holds a shape only where its edge or middle is on the line, so an edge the resize does not
    // move stays held, and one it moves off is not).
    let mut holds: Vec<crate::snap::Hold> = snapped.as_ref().map(|sn| sn.holds.clone()).unwrap_or_default();
    let pulled: Vec<Axis> = holds.iter().map(|h| h.axis).collect();
    holds.extend(kept.into_iter().filter(|h| !pulled.contains(&h.axis)));
    let holding = crate::snap::hold::hold_shapes(doc, page, &[id], &holds)?;
    // A member goes on following its group.
    draw::tie_again(doc, &before, page)?;
    if let Some(sn) = snapped.as_mut() {
        sn.holds = holds;
    }
    let mut out = json!({ "page": page, "id": id });
    super::super::container::note_locked(doc, page, &passed, &mut out)?;
    super::protect::note(held.as_slice(), "sized as asked", &mut out);
    super::protect::note_guarded(&guarded, &mut out);
    Ok(((out, snapped.map(|snapped| Held { snapped, holding, changed })), changed))
}

/// The snap of a resize: the box `(x, y, width, height)` paper inches, against the page's targets, by the edges that differ from the shape's box now
/// (`snap::snap_resize`, which a window's preview calls too). → the snap, and the box it comes to; `None` when no edge moves.
fn snap_resize(
    doc: &Document,
    read: Option<&crate::snap::SnapPage>,
    page: u32,
    id: u32,
    sized: (f64, f64, f64, f64),
    ask: Ask,
) -> Option<(crate::snap::Snapped, (f64, f64, f64, f64))> {
    crate::snap::snap_resize_ext(doc, page, read, id, sized, ask.zoom, ask.extras())
}
