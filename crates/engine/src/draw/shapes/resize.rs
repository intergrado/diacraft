//! Resize of one shape: the frame asked for, who asks, and the cells written.

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, SheetRef};

use super::{bound, evaluate_number};
use crate::draw::arrange::SAME_PLACE;
use crate::draw::guard_hold::{self, Guarded};
use crate::draw::protect::{self, Passed, SizeLocks, Sizes, Why};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::settle::settle;
use crate::draw::{Problem, checked, layers, require_shape, scale, write_length};

/// A shape's frame in its parent's frame: the corner at (`x`, `y`) and the size.
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Who asks for a resize: a person, whose size locks and guards hold, or a layout, which reads a lock only for a formula.
#[derive(Clone, Copy)]
enum Asker {
    Person,
    Layout,
}

/// What a person's resize of one shape did.
pub(crate) struct Sizing {
    /// The shape, when a size lock changed the size from the one asked for.
    pub(crate) held: Option<Passed>,
    /// The cells a `GUARD` kept.
    pub(crate) guarded: Guarded,
    /// Whether anything was written: a resize that the guards hold whole writes nothing.
    pub(crate) wrote: bool,
}

/// What [`resize_cells`] wrote: where the shape is, whether it is a group (its members are then not scaled: that is for [`resize_shape`]), its old size, and which sizes it keeps
/// (width, height).
pub(in crate::draw) struct Resized {
    at: ShapeRef,
    group: bool,
    old_size: (f64, f64),
    kept: (bool, bool),
    /// For a person's resize: the size locks, when they changed the size from the one asked for.
    held: Option<SizeLocks>,
    /// The size the shape was given, the locks' if they changed it (a kept axis is read from `old_size`).
    size: (f64, f64),
    guarded: Guarded,
    wrote: bool,
}

/// What a resize reads before it writes.
struct Plan {
    at: ShapeRef,
    group: bool,
    old_size: (f64, f64),
    kept: (bool, bool),
    held: Option<SizeLocks>,
    size: (f64, f64),
    /// Where the corner at (0, 0) is asked to be, in the frame of the shape's parent.
    corner: P,
    pose: Pose,
    /// Whether the height cell is left alone for a `BOUND`.
    stays: bool,
    /// Whether a `GUARD` keeps `PinX` and `PinY` from a person's resize.
    pin_guard: (bool, bool),
    guarded: Guarded,
}

/// Sets a shape's frame: its box is `width` by `height` with the corner at (0, 0) of its own frame at (`x`, `y`) on the page (
/// ours). For a shape that is not turned or flipped that corner is the lower-left one. For one that is,
/// `width` and `height` are along the shape's own axes and the box keeps its turn and its flips: the pin follows so that the
/// corner lands there (the local pin is worked out again for the new size, so a pin at the middle stays at the middle, and the pin is carried
/// from the corner by the shape's turn and flips). A connector is refused, and a group is sized as a shape and its members follow (`draw/place/scale.rs`). (`x`, `y`) is a point
/// of the page; the pin of a member of a group is in the group's frame, so the point is carried into the frame of the shape's parent first. A member of a turned or
/// flipped group is sized along its own axes in the same way.
///
/// **A person's resize honours the size locks** (`draw/protect.rs` [`SizeLocks::size`]): a locked axis keeps
/// its length (its cell is not written) and the pin is held along it; `LockAspect` alone sizes both axes by one factor, the side or corner the box was pulled from staying where
/// the box asked it to be; both size locks, or either with `LockAspect`, refuse a size that differs, in words.
///
/// **A `GUARD` holds its cell** and nothing is said: a guarded size stays and the pin is held along it, so it follows only in the direction in which the size
/// changes; a guarded pin cell stays; with `LockAspect` one guarded size holds both.
pub(crate) fn resize_shape(doc: &mut Document, page: u32, id: u32, x: f64, y: f64, width: f64, height: f64) -> Result<Sizing, Problem> {
    let before = doc.clone();
    let Resized { at, group, old_size, kept, held, size: (width, height), guarded, wrote } =
        resize_cells_with(doc, page, id, Rect { x, y, width, height }, Asker::Person)?;
    if !wrote {
        return Ok(Sizing { held: None, guarded, wrote });
    }
    // A group is one shape: its members follow its frame, by the formulas that tie them to it and, where they hold numbers, by the stretch of the frame. A size the shape keeps
    // is not stretched.
    let mut member_lines: Vec<u32> = Vec::new();
    if group {
        let mut left = scale::MAX_SCALED_MEMBERS;
        let new_size = (if kept.0 { old_size.0 } else { width }, if kept.1 { old_size.1 } else { bound::made(doc, &at, height) });
        scale::scale_members_of(doc, &at, old_size, new_size, &mut left, &mut member_lines)?;
    }
    settle(doc, &before, page, &[id], &member_lines)?;
    let held = held.map(|locks| Passed { id, name: protect::name_of(doc, &at, id), why: Why::Own(locks.named()) });
    Ok(Sizing { held, guarded, wrote })
}

/// What a person's resize of the shape `id` to the box `asked` (where the corner at (0, 0) of its frame goes on the page, then width and height, paper inches) leaves of that box
/// where a `GUARD` keeps a part of it, for a window that shows it before the release. `None` for a shape with no guard on its size or its pin, and for a resize
/// that is refused.
pub fn guarded_resize(doc: &Document, page: u32, id: u32, asked: (f64, f64, f64, f64)) -> Option<(f64, f64, f64, f64)> {
    let at = require_shape(doc, page, id).ok()?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if !["Width", "Height", "PinX", "PinY"].iter().any(|name| guard_hold::keeps(&reader, &sheet, name)) {
        return None;
    }
    let k = reader.units_per_inch(page);
    let rect = Rect { x: asked.0 * k, y: asked.1 * k, width: asked.2 * k, height: asked.3 * k };
    let plan = plan_resize(doc, page, id, rect, Asker::Person).ok()?;
    let width = if plan.kept.0 { plan.old_size.0 } else { plan.size.0 };
    let height = if plan.kept.1 { plan.old_size.1 } else { plan.size.1 };
    // The local pin keeps its share of the sizes.
    let share =
        |name: &str, new: f64, old: f64| if old.abs() > SAME_PLACE { reader.number(&sheet, name) * new / old } else { reader.number(&sheet, name) };
    let to_pin = plan.pose.up_vector((share("LocPinX", width, plan.old_size.0), share("LocPinY", height, plan.old_size.1)));
    let held = bound::held_pin(&plan.pose, (plan.corner.0 + to_pin.0, plan.corner.1 + to_pin.1), plan.kept);
    let pin_x = if plan.pin_guard.0 { plan.pose.pin.0 } else { held.0 };
    let pin_y = if plan.pin_guard.1 { plan.pose.pin.1 } else { held.1 };
    let corner = reader.parent_to_page(&at, (pin_x - to_pin.0, pin_y - to_pin.1));
    Some((corner.0 / k, corner.1 / k, width / k, height / k))
}

/// The writes of [`resize_shape`] and no recalculation after them: the cells of the frame (`Width`, `Height` and the pin, which is placed with the local pin the new size gives), for a caller that sizes many shapes and settles once (a fit of containers, `draw/container/fit.rs`).
/// A layout's resize (a container's fit, a list, a swimlane) reads a lock only for a size that is a formula, and a guard refuses its write.
pub(in crate::draw) fn resize_cells(doc: &mut Document, page: u32, id: u32, x: f64, y: f64, width: f64, height: f64) -> Result<Resized, Problem> {
    resize_cells_with(doc, page, id, Rect { x, y, width, height }, Asker::Layout)
}

/// [`resize_cells`], and with `Asker::Person` the size locks and the guards of a person's resize ([`resize_shape`]).
fn resize_cells_with(doc: &mut Document, page: u32, id: u32, asked: Rect, asker: Asker) -> Result<Resized, Problem> {
    let mut plan = plan_resize(doc, page, id, asked, asker)?;
    let sheet = SheetRef::Shape(plan.at.clone());
    let wrote = !held_whole(&Reader::new(doc), &sheet, id, &mut plan);
    if wrote {
        write_frame(doc, page, id, &sheet, &mut plan)?;
    }
    let Plan { at, group, old_size, kept, held, size, guarded, .. } = plan;
    Ok(Resized { at, group, old_size, kept, held, size, guarded, wrote })
}

/// What the resize of the shape `id` to `asked` comes to: the size the locks and the guards leave, and where the corner goes.
fn plan_resize(doc: &Document, page: u32, id: u32, Rect { x, y, width, height }: Rect, asker: Asker) -> Result<Plan, Problem> {
    let (x, y, mut width, mut height) = (checked("x", x)?, checked("y", y)?, checked("width", width)?, checked("height", height)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(Problem::bad("`width` and `height` must be more than 0"));
    }
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if reader.is_one_d(&sheet) {
        return Err(Problem::failed("a connector is resized by moving its ends"));
    }
    let group = doc.shape(&at).is_some_and(|s| !s.children.is_empty());
    let old_size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let mut kept = kept_sizes(&reader, &sheet);
    let mut corner = reader.point_from_page(&at, (x, y));
    let pose = reader.pose(&sheet);
    let (mut held, mut guarded, mut pin_guard) = (None, Guarded::default(), (false, false));
    if matches!(asker, Asker::Person) {
        let locks = SizeLocks::of(&reader, &sheet);
        if locks.any() {
            match locks.size(old_size, (Some(width), Some(height))) {
                Sizes::Refused => return Err(protect::size_refusal(&protect::name_of(doc, &at, id), locks)),
                Sizes::Kept => return Err(protect::kept_refusal(doc, &at, id, locks)),
                Sizes::To { width: w, height: h, held: changed } => {
                    if changed {
                        held = Some(locks);
                    }
                    kept = (kept.0 || locks.width, kept.1 || locks.height);
                    if locks.aspect && !(locks.width || locks.height) {
                        let loc = (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY"));
                        corner = proportional_corner(&pose, loc, old_size, corner, (width, height), (w, h));
                    }
                    (width, height) = (w, h);
                }
            }
        }
        let stands = guard_hold::held_sizes(&reader, &sheet, id, (old_size, (width, height), locks.aspect), &mut guarded);
        if stands.0 {
            (width, kept.0) = (old_size.0, true);
        }
        if stands.1 {
            (height, kept.1) = (old_size.1, true);
        }
        if locks.aspect && (stands.0 || stands.1) {
            held = None;
        }
        pin_guard = (guard_hold::keeps(&reader, &sheet, "PinX"), guard_hold::keeps(&reader, &sheet, "PinY"));
    }
    let stays = bound::stays(&reader, &sheet, page, old_size.1, height);
    Ok(Plan { at, group, old_size, kept, held, size: (width, height), corner, pose, stays, pin_guard, guarded })
}

/// Whether the guards hold the whole of the resize: no size changes and the pin, but for the cells a guard keeps, stays where it is. Nothing is then written.
fn held_whole(reader: &Reader<'_>, sheet: &SheetRef, id: u32, plan: &mut Plan) -> bool {
    let Plan { old_size, kept, size, corner, ref pose, stays, pin_guard, ref mut guarded, .. } = *plan;
    if guarded.is_empty() && pin_guard == (false, false) {
        return false;
    }
    let same = |a: f64, b: f64| (a - b).abs() <= SAME_PLACE;
    if !(kept.0 || same(size.0, old_size.0)) || !(kept.1 || stays || same(size.1, old_size.1)) {
        return false;
    }
    let to_pin = pose.up_vector((reader.number(sheet, "LocPinX"), reader.number(sheet, "LocPinY")));
    let pin = bound::held_pin(pose, (corner.0 + to_pin.0, corner.1 + to_pin.1), kept);
    let moves = (!same(pin.0, pose.pin.0), !same(pin.1, pose.pin.1));
    for (name, moves, guard) in [("PinX", moves.0, pin_guard.0), ("PinY", moves.1, pin_guard.1)] {
        if moves && guard {
            guarded.add(id, name);
        }
    }
    !(moves.0 && !pin_guard.0 || moves.1 && !pin_guard.1)
}

/// Writes the cells of the frame `plan` names: the sizes not kept, and the pin, held along the sizes kept and passed over where a guard keeps it.
fn write_frame(doc: &mut Document, page: u32, id: u32, sheet: &SheetRef, plan: &mut Plan) -> Result<(), Problem> {
    let Plan { group, old_size, kept, size: (width, height), corner: (mut x, mut y), ref pose, stays, pin_guard, ref mut guarded, .. } = *plan;
    // A group's members follow its size: one on a locked layer is not resized through it.
    if group {
        layers::refuse_locked_member(doc, page, &[id], "resized")?;
    }
    if !kept.0 {
        write_length(doc, sheet, "Width", width)?;
    }
    if !kept.1 && !stays {
        write_length(doc, sheet, "Height", height)?;
        (x, y) = bound::corner(doc, sheet, page, pose, old_size, (x, y), (width, height));
    }
    // The local pin for the new size, worked out on its own: the pin is placed with it, and the page is recalculated once.
    let loc_x = evaluate_number(doc, sheet, "LocPinX").unwrap_or_else(|| Reader::new(doc).number(sheet, "LocPinX"));
    let loc_y = evaluate_number(doc, sheet, "LocPinY").unwrap_or_else(|| Reader::new(doc).number(sheet, "LocPinY"));
    // The pin is the local pin carried from the corner by the turn and the flips (nothing for a shape that has neither).
    let (to_pin_x, to_pin_y) = pose.up_vector((loc_x, loc_y));
    let pin = (x + to_pin_x, y + to_pin_y);
    let (pin_x, pin_y) = if kept.0 || kept.1 { bound::held_pin(pose, pin, kept) } else { pin };
    for (name, axis, value, was, guard) in [("PinX", "x", pin_x, pose.pin.0, pin_guard.0), ("PinY", "y", pin_y, pose.pin.1, pin_guard.1)] {
        if !guard {
            write_length(doc, sheet, name, checked(axis, value)?)?;
        } else if (value - was).abs() > SAME_PLACE {
            guarded.add(id, name);
        }
    }
    Ok(())
}

/// Where the corner at (0, 0) of a shape's own frame goes when `LockAspect` makes the box `asked` (width, height, its corner at `corner` in the parent's frame) the box `sized`:
/// along each of the shape's own axes, an edge of the old box the asked box keeps stays, so the side or the corner pulled is the one that moves;
/// an axis the asked box does not change grows about its middle; and one whose two edges both move grows about the middle asked for. `pose` and `loc` (the local pin) are the
/// shape's before the resize, `old` its size.
pub(super) fn proportional_corner(pose: &Pose, loc: P, old: (f64, f64), corner: P, asked: (f64, f64), sized: (f64, f64)) -> P {
    // The corner asked for, in the shape's own frame as it is now (its box from (0, 0) to its size).
    let (lx, ly) = {
        let (dx, dy) = pose.down_vector((corner.0 - pose.pin.0, corner.1 - pose.pin.1));
        (dx + loc.0, dy + loc.1)
    };
    let own = (protect::proportional_low(lx, asked.0, old.0, sized.0), protect::proportional_low(ly, asked.1, old.1, sized.1));
    let (ux, uy) = pose.up_vector((own.0 - loc.0, own.1 - loc.1));
    (pose.pin.0 + ux, pose.pin.1 + uy)
}

/// Which sizes of a shape a resize of it leaves alone for a lock: `(width, height)`, each by [`kept_for_lock`].
pub(in crate::draw) fn kept_sizes(reader: &Reader<'_>, sheet: &SheetRef) -> (bool, bool) {
    (kept_for_lock(reader, sheet, "LockWidth", "Width"), kept_for_lock(reader, sheet, "LockHeight", "Height"))
}

/// Whether a resize of one shape leaves its `name` size cell (`Width` or `Height`) alone: its lock (`LockWidth`, `LockHeight`) is set **and the cell holds a
/// formula**, which is what a group made of compartments has for its height (the sum of theirs), and which a write would replace or a `GUARD` would refuse. A locked size that is a number is
/// written: `shape.resize` with one `id` and the window's handles do not read the locks otherwise (those with `ids` do, `draw/place/scale.rs`).
fn kept_for_lock(reader: &Reader<'_>, sheet: &SheetRef, lock: &str, name: &str) -> bool {
    reader.number(sheet, lock) != 0.0
        && reader
            .resolver()
            .resolve(sheet, &CellAddr::direct(name))
            .is_some_and(|found| found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)))
}
