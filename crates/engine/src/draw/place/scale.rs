//! Resizing shapes as one, and a group by its box (`docs/commands/shapes.md`).
//!
//! `shape.resize` with `ids` makes the joint box of the shapes named the box it is given, and **every place is carried by the stretch that takes the
//! old box to the new one** (along each page axis about the old box's corner), so the shapes keep their order and their gaps in proportion. A shape
//! is sized along its own axes by the lengths the stretch gives them and keeps its angle and flips, its pin following as
//! [`crate::draw::shapes::resize_shape`] works it out; a connector carries its free ends, and what is glued is routed again by
//! [`crate::draw::settle::settle`]. A group's members follow by their ties, a member held as numbers is carried by the stretch of the
//! group's frame ([`scale_members`]), keeping its size where its `ResizeMode` asks, and then fits the group to them.
//! A shape the size locks hold is sized along its free axis, or left alone and listed, as a line with a locked end is. A member of a turned or
//! flipped group counts with its angle on the page.
//!
//! **The box may be turned** ([`resize_shapes_turned`]): the joint box, the stretch and the lengths of each shape's axes are then worked out in the axes of
//! the box ([`box_axes`]), and every shape keeps its own angle.

mod box_axes;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, ShapeRef, SheetRef};

use self::box_axes::BoxAxes;
use crate::draw::arrange::{Rect, SAME_PLACE, Target, Write, apply, outermost, own_axis_on_page, page_points, plan_line, targets};
use crate::draw::behavior_tab::Resize;
use crate::draw::group::MAX_GROUP_DEPTH;
use crate::draw::guard_hold::{Guarded, held_sizes, hold_writes};
use crate::draw::pen::oned::write_planned;
use crate::draw::protect::{self, Lock};
use crate::draw::read::{Pose, Reader};
use crate::draw::refit::given;
use crate::draw::route::P;
use crate::draw::settle::settle;
use crate::draw::shapes::bound;
use crate::draw::shapes::evaluate_number;
use crate::draw::{Problem, checked, write_length};

/// A joint box with less than this (drawing units) along an axis has no length to stretch along it.
const MIN_EXTENT: f64 = 1.0e-9;

/// The most members of groups one resize carries by their numbers: a group of more is refused in words and the document is as it was.
pub(crate) const MAX_SCALED_MEMBERS: usize = 20_000;

/// What a resize of several shapes did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scaled {
    /// How many shapes changed: those sized, and the connectors with an end moved.
    pub resized: usize,
    /// The shapes left alone by their locks (both size locks, one with `LockAspect`, either on a connector, or a locked end of a line), in the order they were named. A shape sized along one axis only
    /// because the other is locked is not one of them.
    pub locked: Vec<u32>,
    /// The same shapes with the lock that passed each over, for the words of the answer.
    pub passed: Vec<crate::draw::protect::Passed>,
    /// How many shapes count in the set: those named that are not inside another one named.
    pub named: usize,
    /// The cells a `GUARD` kept from the stretch: the rest of the stretch was made.
    pub guarded: Guarded,
}

/// What a shape's size locks leave of the stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sizing {
    /// Sized along both of its own axes.
    Both,
    /// `LockWidth`: the width is kept and the height is sized.
    KeepsWidth,
    /// `LockHeight`: the height is kept and the width is sized.
    KeepsHeight,
    /// `LockAspect`: sized by one factor on both axes.
    Proportional,
    /// Neither sized nor moved: both locks, one of them with `LockAspect`, or either lock on a one-dimensional shape.
    Alone,
}

/// A shape of the set that is sized: where it is and what it comes to.
struct Sized {
    id: u32,
    at: ShapeRef,
    sheet: SheetRef,
    pose: Pose,
    old: (f64, f64),
    new: (f64, f64),
    /// The axes whose size a lock or a guard keeps (width, height): the cell is not written, so a formula it holds stays, and what it works out to is read once the others are written.
    kept: (bool, bool),
    /// Those a `GUARD` keeps.
    guard: (bool, bool),
    /// Where the middle of the box goes, on the page.
    centre: P,
    group: bool,
}

/// A member that is a group, to be carried once the numbers round it are written.
struct Inner {
    at: ShapeRef,
    was: (f64, f64),
    keeps: bool,
}

/// What a stretch makes of one member.
struct Member {
    one_d: bool,
    keeps: bool,
    /// Its size is a number that the stretch would have changed and `ResizeMode` keeps.
    holds_back: bool,
}

/// The factor that takes a length of `old` to `new`: `None` when `old` is too short to stretch (under a billionth) or either is not a number.
pub(crate) fn factor(old: f64, new: f64) -> Option<f64> {
    if !(old.is_finite() && new.is_finite() && old.abs() >= MIN_EXTENT) {
        return None;
    }
    // Taken only here: two lengths of 0 have no quotient.
    Some(new / old)
}

/// The factors by which a shape turned by `angle` radians has its width and its height scaled when the page is stretched by `sx` along x and `sy` along y: the lengths the
/// stretch gives the shape's own two axes. With `sx == sy` both are that factor, whatever the angle.
pub(crate) fn size_factors(angle: f64, sx: f64, sy: f64) -> (f64, f64) {
    let (s, c) = angle.sin_cos();
    (((sx * c).powi(2) + (sy * s).powi(2)).sqrt(), ((sx * s).powi(2) + (sy * c).powi(2)).sqrt())
}

/// Whether a member of a group keeps its size when the group is resized: the member's own `ResizeMode`, `mode`, says alone. 1 (Reposition only)
/// keeps it. 0 (the group's setting), 2 (Scale with group) and any other number scale it: the `ResizeMode` of a group says nothing of its members.
pub fn keeps_size(mode: f64) -> bool {
    Resize::from_number(mode) == Resize::Reposition
}

/// The factors by which a two-dimensional member's own width and height are scaled when its group is stretched by (`sx`, `sy`): 1 on both for one that
/// keeps its size ([`keeps_size`]), else the lengths the stretch gives its two axes, turned by `angle` radians. Its pin goes by the stretch whatever this is.
pub fn member_factors(keeps: bool, angle: f64, (sx, sy): (f64, f64)) -> (f64, f64) {
    if keeps { (1.0, 1.0) } else { size_factors(angle, sx, sy) }
}

/// Whether a member's cell `name` holds a formula, its own or its master's: a stretch of its group does not write it, and it follows the group only if the formula does.
pub fn holds_formula(resolver: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    resolver
        .resolve(sheet, &CellAddr::direct(name))
        .and_then(|found| found.formula.cell)
        .is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

/// The place a coordinate `v` goes to when the stretch takes the old low edge `old_low` to `new_low` and scales by `scale` (the map of one page axis).
pub(crate) fn carry(v: f64, old_low: f64, new_low: f64, scale: f64) -> f64 {
    new_low + (v - old_low) * scale
}

/// What the locks of a shape make of a stretch: `width`, `height` and `aspect` are whether `LockWidth`, `LockHeight` and `LockAspect` are on. A one-dimensional shape has no
/// width and height of its own to size apart, so either lock leaves it alone and `LockAspect` is not read.
fn sizing(one_d: bool, width: bool, height: bool, aspect: bool) -> Sizing {
    match (one_d, width, height, aspect) {
        (true, false, false, _) | (false, false, false, false) => Sizing::Both,
        (true, ..) | (false, true, true, _) | (false, true, false, true) | (false, false, true, true) => Sizing::Alone,
        (false, true, false, false) => Sizing::KeepsWidth,
        (false, false, true, false) => Sizing::KeepsHeight,
        (false, false, false, true) => Sizing::Proportional,
    }
}

/// The factors by which a shape's own width and height are scaled, given the lengths `(fx, fy)` the stretch gives its two axes and what its locks leave: a kept axis
/// has the factor 1, and a shape that keeps its proportions has the geometric mean of the two on both.
fn held_factors(sizing: Sizing, (fx, fy): (f64, f64)) -> (f64, f64) {
    match sizing {
        Sizing::KeepsWidth => (1.0, fy),
        Sizing::KeepsHeight => (fx, 1.0),
        Sizing::Proportional => {
            let same = (fx * fy).sqrt();
            (same, same)
        }
        Sizing::Both | Sizing::Alone => (fx, fy),
    }
}

/// What a stretch does to the own width and height of one shape of a set: the factors they are scaled by, for a shape whose size locks are
/// `locks` and which is turned by `angle` radians (`one_d`: a one-dimensional shape), when the page is stretched by `sx` along x and `sy` along y. `None` when its locks leave the
/// shape alone, neither sized nor moved. The rule of [`resize_shapes`], for a window that shows the stretch as the release leaves it. A kept axis has the factor 1 and a shape locked
/// in proportion the geometric mean of the two; the shape's middle goes where the stretch puts it whatever the factors.
pub fn set_factors(one_d: bool, locks: crate::draw::protect::SizeLocks, angle: f64, (sx, sy): (f64, f64)) -> Option<(f64, f64)> {
    match sizing(one_d, locks.width, locks.height, locks.aspect) {
        Sizing::Alone => None,
        how => Some(held_factors(how, size_factors(angle, sx, sy))),
    }
}

/// Whether the locks of a shape leave it alone in any stretch of a set: both size locks, or one with `LockAspect`, or either on a one-dimensional shape.
pub fn left_alone(one_d: bool, locks: crate::draw::protect::SizeLocks) -> bool {
    sizing(one_d, locks.width, locks.height, locks.aspect) == Sizing::Alone
}

/// Makes the joint box of the shapes `ids` the box `to` (`x`, `y`, `width`, `height`, drawing units on the page). → what changed; when nothing
/// does, the document is not touched.
pub fn resize_shapes(doc: &mut Document, page: u32, ids: &[u32], to: (f64, f64, f64, f64)) -> Result<Scaled, Problem> {
    resize_shapes_turned(doc, page, ids, to, 0.0)
}

/// [`resize_shapes`] by a box turned by `angle` radians: `to` is the page point of the box's lower-left corner, then its width and height along its sides.
pub fn resize_shapes_turned(doc: &mut Document, page: u32, ids: &[u32], to: (f64, f64, f64, f64), angle: f64) -> Result<Scaled, Problem> {
    let axes = BoxAxes::turned(angle);
    let before = doc.clone();
    let (x, y) = (checked("x", to.0)?, checked("y", to.1)?);
    let (width, height) = (checked("width", to.2)?, checked("height", to.3)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(Problem::bad("`width` and `height` must be more than 0"));
    }
    let (x, y) = axes.to_box((x, y));
    let to = Rect { x0: x, y0: y, x1: checked("x + width", x + width)?, y1: checked("y + height", y + height)? };
    let mut sized: Vec<Sized> = Vec::new();
    let mut line_writes: Vec<Write> = Vec::new();
    let mut locked: Vec<u32> = Vec::new();
    let mut passed: Vec<crate::draw::protect::Passed> = Vec::new();
    let mut guarded = Guarded::default();
    let mut lines = 0_usize;
    let mut touched: Vec<u32> = Vec::new();
    let named_count;
    {
        let reader = Reader::new(doc);
        let targets = outermost(targets(doc, &reader, page, ids)?);
        // A group's members follow its size: one on a locked layer is not resized through it.
        let named: Vec<u32> = targets.iter().map(|t| t.id).collect();
        named_count = named.len();
        crate::draw::layers::refuse_locked_member(doc, page, &named, "resized")?;
        let old = box_of_targets(&reader, &targets, axes)?;
        let (sx, sy) = (stretch(old.x1 - old.x0, width, "width")?, stretch(old.y1 - old.y0, height, "height")?);
        // A resize to the box the shapes have is no resize.
        let same =
            (sx - 1.0).abs() < 1.0e-12 && (sy - 1.0).abs() < 1.0e-12 && (to.x0 - old.x0).abs() < SAME_PLACE && (to.y0 - old.y0).abs() < SAME_PLACE;
        if same {
            return Ok(Scaled { named: named_count, ..Scaled::default() });
        }
        let map = |p: P| {
            let p = axes.to_box(p);
            axes.to_page((carry(p.0, old.x0, to.x0, sx), carry(p.1, old.y0, to.y0, sy)))
        };
        for t in &targets {
            let is_on = |lock: &str| reader.number(&t.sheet, lock) != 0.0;
            let how = sizing(t.one_d, is_on("LockWidth"), is_on("LockHeight"), is_on("LockAspect"));
            // A line whose end a lock holds is left alone as well: a stretch would move the end.
            let end_lock = [Lock::Begin, Lock::End].into_iter().find(|lock| t.one_d && protect::is_on(&reader, &t.sheet, *lock));
            if how == Sizing::Alone || end_lock.is_some() {
                locked.push(t.id);
                let locks = crate::draw::protect::SizeLocks { width: is_on("LockWidth"), height: is_on("LockHeight"), aspect: is_on("LockAspect") };
                let why = crate::draw::protect::Why::Own(end_lock.filter(|_| how != Sizing::Alone).unwrap_or_else(|| locks.named()));
                passed.push(crate::draw::protect::Passed { id: t.id, name: crate::draw::protect::name_of(doc, &t.at, t.id), why });
                continue;
            }
            touched.push(t.id);
            if t.one_d {
                let planned = line_writes.len();
                plan_line(doc, page, &reader, t, &map, &mut line_writes);
                hold_writes(&reader, &mut line_writes, planned, &mut guarded);
                lines = lines.saturating_add(usize::from(line_writes.len() > planned));
                continue;
            }
            sized.push(planned(&reader, t, how, (sx, sy, axes.angle()), &map, &mut guarded)?);
        }
        if !targets.is_empty() && locked.len() == targets.len() {
            let by_an_end = passed.iter().any(|p| matches!(p.why, protect::Why::Own(Lock::Begin | Lock::End)));
            return Err(if by_an_end { protect::refusal(&passed, "sized") } else { locked_problem(&locked) });
        }
    }
    let member_lines = write_set(doc, page, &mut sized, line_writes, (named_count == 1, &mut guarded))?;
    let count = sized.len().saturating_add(lines);
    // A stretch that the guards held to nothing changes nothing and is no step.
    if count == 0 || (!guarded.is_empty() && *doc == before) {
        return Ok(Scaled { resized: 0, locked, passed, named: named_count, guarded });
    }
    settle(doc, &before, page, &touched, &member_lines)?;
    Ok(Scaled { resized: count, locked, passed, named: named_count, guarded })
}

/// What the stretch `(sx, sy)` of a box of the set, turned by `turn` radians, makes of the shape `t`: its size by what its locks and guards leave, and where its middle goes.
fn planned(
    reader: &Reader<'_>,
    t: &Target,
    how: Sizing,
    (sx, sy, turn): (f64, f64, f64),
    map: &dyn Fn(P) -> P,
    guarded: &mut Guarded,
) -> Result<Sized, Problem> {
    let corners = reader.corners(&t.at);
    let (w, h) = (reader.number(&t.sheet, "Width"), reader.number(&t.sheet, "Height"));
    let (fx, fy) = held_factors(how, size_factors(own_axis_on_page(reader, &t.at) - turn, sx, sy));
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    let wanted = (checked("width", w * fx)?, checked("height", h * fy)?);
    // A size a `GUARD` keeps is left as it is, and said only where the stretch would have changed it; with `LockAspect` one holds both.
    let guard = held_sizes(reader, &t.sheet, t.id, ((w, h), wanted, how == Sizing::Proportional), guarded);
    Ok(Sized {
        id: t.id,
        at: t.at.clone(),
        sheet: t.sheet.clone(),
        pose: reader.pose(&t.sheet),
        old: (w, h),
        new: (if guard.0 { w } else { wanted.0 }, if guard.1 { h } else { wanted.1 }),
        kept: (how == Sizing::KeepsWidth || guard.0, how == Sizing::KeepsHeight || guard.1),
        guard,
        centre: map(middle),
        group: reader.doc().shape(&t.at).is_some_and(|shape| !shape.children.is_empty()),
    })
}

/// The joint box of the targets in the axes of the box.
fn box_of_targets(reader: &Reader<'_>, targets: &[Target], axes: BoxAxes) -> Result<Rect, Problem> {
    Rect::of(targets.iter().flat_map(|t| page_points(reader, t)).map(|p| axes.to_box(p)))
}

/// Writes what the stretch of a set plans: the sizes, the pins, the numbers of group members and the ends of lines. → the lines among the members. A set of one shape is `alone`.
fn write_set(
    doc: &mut Document,
    page: u32,
    sized: &mut [Sized],
    line_writes: Vec<Write>,
    (alone, guarded): (bool, &mut Guarded),
) -> Result<Vec<u32>, Problem> {
    write_sizes(doc, page, sized)?;
    evaluate_kept_sizes(doc, sized);
    write_pins(doc, sized, alone, guarded)?;
    let member_lines = carry_group_members(doc, sized)?;
    apply(doc, line_writes)?;
    Ok(member_lines)
}

/// The sizes first: the local pin of each shape is worked out for its new size, and what a group's members hold as formulas of its size follows.
fn write_sizes(doc: &mut Document, page: u32, sized: &mut [Sized]) -> Result<(), Problem> {
    // A size that a window's rounded numbers leave as it was is not written, for a `BOUND` would take it for one a person gave: it is read as a kept one is.
    let near = bound::near(&Reader::new(doc), page);
    for s in sized {
        for (name, now, was, kept) in [("Width", s.new.0, s.old.0, &mut s.kept.0), ("Height", s.new.1, s.old.1, &mut s.kept.1)] {
            if (now - was).abs() > near {
                write_length(doc, &s.sheet, name, now)?;
            } else {
                *kept = true;
            }
        }
    }
    Ok(())
}

/// A kept size is not written, so a formula in its cell stays (a group whose height follows its text keeps that formula): what the cell works out to once every size is written
/// is the size the shape has, and its pin and its members go by that.
fn evaluate_kept_sizes(doc: &Document, sized: &mut [Sized]) {
    for s in sized {
        if s.kept.0 {
            s.new.0 = evaluate_number(doc, &s.sheet, "Width").unwrap_or(s.new.0);
        }
        if s.kept.1 {
            s.new.1 = evaluate_number(doc, &s.sheet, "Height").unwrap_or(s.new.1);
        }
    }
}

/// The pins, in one reading of the document: the middle of each box where the map put it, and the pin from the middle by the shape's own turn and flips. A shape sized `alone`
/// that keeps a size for its guard keeps its pin along that side too, as a resize of it by `id` does; a pin a guard keeps is not written.
fn write_pins(doc: &mut Document, sized: &[Sized], alone: bool, guarded: &mut Guarded) -> Result<(), Problem> {
    let mut pins: Vec<(SheetRef, &'static str, f64, f64)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for s in sized {
            let loc = (
                evaluate_number(doc, &s.sheet, "LocPinX").unwrap_or_else(|| reader.number(&s.sheet, "LocPinX")),
                evaluate_number(doc, &s.sheet, "LocPinY").unwrap_or_else(|| reader.number(&s.sheet, "LocPinY")),
            );
            let middle = reader.point_from_page(&s.at, s.centre);
            let by = s.pose.up_vector((loc.0 - s.new.0 / 2.0, loc.1 - s.new.1 / 2.0));
            let mut pin = (middle.0 + by.0, middle.1 + by.1);
            if alone && (s.guard.0 || s.guard.1) {
                pin = bound::held_pin(&s.pose, pin, s.guard);
            }
            for (name, value, held) in [("PinX", pin.0, s.pose.pin.0), ("PinY", pin.1, s.pose.pin.1)] {
                if (value - held).abs() > SAME_PLACE && !guarded.keeps(&reader, &s.sheet, s.id, name) {
                    pins.push((s.sheet.clone(), name, value, held));
                }
            }
        }
    }
    for (sheet, name, value, held) in pins {
        if (value - held).abs() > SAME_PLACE {
            write_length(doc, &sheet, name, checked(name, value)?)?;
        }
    }
    Ok(())
}

/// A group's members that hold their place and size as numbers go with the group's frame, and the lines among them are routed again.
fn carry_group_members(doc: &mut Document, sized: &[Sized]) -> Result<Vec<u32>, Problem> {
    let mut left = MAX_SCALED_MEMBERS;
    let mut member_lines: Vec<u32> = Vec::new();
    for s in sized.iter().filter(|s| s.group) {
        scale_members_of(doc, &s.at, s.old, s.new, &mut left, &mut member_lines)?;
    }
    Ok(member_lines)
}

/// The words that refuse a resize of shapes that are all locked against sizing.
fn locked_problem(locked: &[u32]) -> Problem {
    let named: Vec<String> = locked.iter().map(u32::to_string).collect();
    let shape = named.join(", ");
    Problem::failed(if locked.len() == 1 {
        format!(
            crate::said!(
                "the shape is locked against sizing (`LockWidth` with `LockHeight`, or either with `LockAspect`, or either on a connector): shape {shape}; clear a lock to size it"
            ),
            shape = shape
        )
    } else {
        format!(
            crate::said!(
                "the shapes are locked against sizing (`LockWidth` with `LockHeight`, or either with `LockAspect`, or either on a connector): shape {shape}; clear a lock to size them"
            ),
            shape = shape
        )
    })
}

/// The factor of one page axis: the new length over the old, or the words that say the shapes have none along it.
fn stretch(old: f64, new: f64, what: &str) -> Result<f64, Problem> {
    factor(old, new).ok_or_else(|| {
        Problem::failed(format!(
            // i18n: what = width | height
            "the shapes' joint box has no {what} to stretch: it is a line along the other axis"
        ))
    })
}

/// Carries the members of the group at `group`, whose size goes from `old` to `new` (`Width`, `Height`), by the stretch of its own frame, within
/// `left` members for the whole command. A group with no size along an axis has nothing to stretch along it.
pub(crate) fn scale_members_of(
    doc: &mut Document,
    group: &ShapeRef,
    old: (f64, f64),
    new: (f64, f64),
    left: &mut usize,
    lines: &mut Vec<u32>,
) -> Result<(), Problem> {
    match (factor(old.0, new.0), factor(old.1, new.1)) {
        (Some(sx), Some(sy)) => scale_members(doc, group, (sx, sy), left, lines, 0).map(|_| ()),
        _ => Ok(()),
    }
}

/// Writes the numbers the members of `group` hold, stretched by (`sx`, `sy`): a member's `PinX`, `PinY`, `Width`, `Height`, a local
/// pin held as a number and the ends of a line, while a cell that holds a tie follows by its formula and one that holds any other formula is data and
/// is left as it is. A member that keeps its size ([`keeps_size`]) has its pin written alone. Members that are groups are carried by the factors their own
/// size comes to, once the numbers of this level are written (a tie to this group follows its new size). → whether a member at any depth kept a size the
/// stretch would have changed: the group then has the size the person gave ([`given`]).
fn scale_members(
    doc: &mut Document,
    group: &ShapeRef,
    (sx, sy): (f64, f64),
    left: &mut usize,
    lines: &mut Vec<u32>,
    depth: usize,
) -> Result<bool, Problem> {
    if depth > MAX_GROUP_DEPTH {
        return Err(Problem::failed("a group inside this many groups is not resized"));
    }
    let mut writes: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut inner: Vec<Inner> = Vec::new();
    let mut kept = false;
    {
        let reader = Reader::new(doc);
        let Some(shape) = doc.shape(group) else { return Ok(false) };
        for (index, child) in shape.children.iter().enumerate() {
            if child.del {
                continue;
            }
            *left = left
                .checked_sub(1)
                .ok_or_else(|| Problem::failed(format!("a group of more than {MAX_SCALED_MEMBERS} members is not resized in one step")))?;
            let Ok(step) = u32::try_from(index) else { continue };
            let mut path = group.path.clone();
            path.push(step);
            let at = ShapeRef { owner: group.owner, path };
            let sheet = SheetRef::Shape(at.clone());
            let member = plan_member(&reader, &sheet, (sx, sy), &mut writes);
            kept |= member.holds_back;
            if member.one_d {
                // A line carried by the stretch has its route made again with the rest of the edit.
                lines.push(child.id);
            } else if !child.children.is_empty() {
                let was = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
                inner.push(Inner { at, was, keeps: member.keeps });
            }
        }
    }
    write_planned(doc, writes)?;
    for Inner { at, was: (w, h), keeps } in inner {
        let sheet = SheetRef::Shape(at.clone());
        let (w2, h2) = (evaluate_number(doc, &sheet, "Width").unwrap_or(w), evaluate_number(doc, &sheet, "Height").unwrap_or(h));
        // A group that kept its size, and whose size no formula changed, has members that stand as they did.
        if keeps && (w - w2).abs() <= SAME_PLACE && (h - h2).abs() <= SAME_PLACE {
            continue;
        }
        if let (Some(fx), Some(fy)) = (factor(w, w2), factor(h, h2)) {
            kept |= scale_members(doc, &at, (fx, fy), left, lines, depth + 1)?;
        }
    }
    if kept && let (Owner::Page(page), Some(shape)) = (group.owner, doc.shape(group)) {
        given::note(page, shape.id);
    }
    Ok(kept)
}

/// Plans in `writes` the numbers of the member at `sheet` that a stretch by (`sx`, `sy`) writes. A line's ends are carried whatever its mode says, and a number a cell
/// holds only when it holds no formula of its own: a formula is data.
fn plan_member(reader: &Reader<'_>, sheet: &SheetRef, (sx, sy): (f64, f64), writes: &mut Vec<(SheetRef, &'static str, f64)>) -> Member {
    let constant = |name: &str| -> Option<f64> {
        if holds_formula(reader.resolver(), sheet, name) {
            return None;
        }
        let found = reader.resolver().resolve(sheet, &CellAddr::direct(name))?;
        found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).filter(|n| n.is_finite())
    };
    let one_d = reader.is_one_d(sheet);
    let keeps = !one_d && keeps_size(reader.number(sheet, "ResizeMode"));
    let mut holds_back = false;
    let factors: Vec<(&'static str, f64)> = if one_d {
        vec![("BeginX", sx), ("BeginY", sy), ("EndX", sx), ("EndY", sy), ("PinX", sx), ("PinY", sy)]
    } else {
        let angle = reader.number(sheet, "Angle");
        if keeps {
            let (lx, ly) = size_factors(angle, sx, sy);
            holds_back = [("Width", lx), ("Height", ly)].into_iter().any(|(name, by)| (by - 1.0).abs() > 1.0e-12 && constant(name).is_some());
            vec![("PinX", sx), ("PinY", sy)]
        } else {
            let (lx, ly) = member_factors(keeps, angle, (sx, sy));
            vec![("PinX", sx), ("PinY", sy), ("Width", lx), ("Height", ly), ("LocPinX", lx), ("LocPinY", ly)]
        }
    };
    for (name, by) in factors {
        if let Some(value) = constant(name) {
            writes.push((sheet.clone(), name, value * by));
        }
    }
    Member { one_d, keeps, holds_back }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/scale/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/place/scale/kani_proofs.rs"]
mod kani_proofs;
