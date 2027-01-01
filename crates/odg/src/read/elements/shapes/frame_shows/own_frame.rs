//! The place of a group in the group round it, and of a group that nothing in the markup places: a `draw:g` with nothing in it, whose frame its entry in DiaCraft's document file holds in the frame of
//! the group round it, or of the page.

use diacraft_doc::Sheet;

use super::{Bounds, Built, FaceMark, GroupKey, GroupPlace, PageShapes, Reader, group_place, number_of, put};
use crate::error::OdgError;
use crate::ext::docfile::GroupEntry;
use crate::read::values::cells;

/// The cells of a frame, each with whether it is a length.
const FRAME: [(&str, bool); 9] = [
    ("Width", true),
    ("Height", true),
    ("LocPinX", true),
    ("LocPinY", true),
    ("PinX", true),
    ("PinY", true),
    ("Angle", false),
    ("FlipX", false),
    ("FlipY", false),
];

/// The place of a group ([`group_place`]), and whether nothing in the markup says it: the group then stands in the frame its entry holds. **A member that nothing places is no part of the box of the group round it**, and
/// its frame is in that group's already, so it is put aside while the group is measured.
pub(super) fn place(
    r: &mut Reader,
    (groups, bound, shape, styled): GroupKey<'_>,
    (sheet, members, index, ordinal): (&mut Sheet, &mut Vec<Built>, &mut PageShapes, u32),
    face: Option<(Built, FaceMark)>,
) -> Result<(GroupPlace, bool), OdgError> {
    let apart = set_aside(members);
    let entry = bound.get(groups, shape.name_u.as_deref().unwrap_or_default());
    let is_turn_kept = entry.and_then(|entry| entry.frame).or(styled).is_some_and(|kept| kept.turn.is_some());
    let placed = match entry.filter(|entry| entry.holds_the_frame()) {
        Some(entry) if members.is_empty() && face.is_none() => (stand_in_the_frame(r, sheet, entry)?, true),
        _ => (group_place(r, (groups, bound, shape, styled), (sheet, members, index, ordinal), face)?, false),
    };
    put_back(members, apart);
    // A group that is read without the turn kept for it (`turned::place` left it out) has no points of a turned place, and its members keep the page's turn and flips, not what the data holds in its axes.
    if is_turn_kept && placed.0.4.is_none() {
        for turn in members.iter_mut().flat_map(|member| member.carried.masters_turns.iter_mut().flatten()) {
            turn.is_markups = true;
        }
    }
    Ok(placed)
}

/// Puts the numbers of the frame that `entry` holds on `sheet`. Its formulas go over them with the rest of the entry.
fn stand_in_the_frame(r: &mut Reader, sheet: &mut Sheet, entry: &GroupEntry) -> Result<GroupPlace, OdgError> {
    for (name, length) in FRAME {
        let Some(cell) = entry.cells.get(name) else { continue };
        let value = cell.value.as_ref().and_then(diacraft_doc::Value::number).filter(|value| value.is_finite()).unwrap_or(0.0);
        let unit = cell.unit.as_deref();
        put(r, sheet, name, if length { cells::length(value, unit) } else { diacraft_doc::Cell { unit: cell.unit.clone(), ..cells::plain(value) } })?;
    }
    let side = |name: &str| number_of(sheet, name).unwrap_or(0.0);
    Ok((side("Width"), side("Height"), Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 }, None, None))
}

/// Takes the members that nothing places out of `members`, each with its place among them.
fn set_aside(members: &mut Vec<Built>) -> Vec<(usize, Built)> {
    let mut apart = Vec::new();
    if members.iter().all(|member| !member.nowhere) {
        return apart;
    }
    for (at, member) in std::mem::take(members).into_iter().enumerate() {
        if member.nowhere {
            apart.push((at, member));
        } else {
            members.push(member);
        }
    }
    apart
}

/// Puts the members of `apart` back among `members`, each at its place.
fn put_back(members: &mut Vec<Built>, apart: Vec<(usize, Built)>) {
    if apart.is_empty() {
        return;
    }
    let mut placed = std::mem::take(members).into_iter();
    for (at, member) in apart {
        while members.len() < at
            && let Some(next) = placed.next()
        {
            members.push(next);
        }
        members.push(member);
    }
    members.extend(placed);
}
