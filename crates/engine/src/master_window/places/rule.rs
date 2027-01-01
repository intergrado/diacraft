//! What the cells of an instance's shapes become when its master moves or sizes a shape: each shape that stands for a shape of the master takes the place and the size that a
//! drop of the changed master gives, times the factor that the instance was made larger by, and the pin of the group stays where it is on the page.

use super::axis_rule::{NEAR, near, scale_of};
use super::{CELLS, Held, Member};

/// The factor that an instance was made larger by along one axis: the length of its largest member over the length that the drop gave that member. `members` gives, for each, the drop's length
/// and the instance's; `otherwise` is the factor where no member has a length on the axis. A group that was fitted anew round a member that was moved out is not larger by this.
pub(super) fn factor(members: impl Iterator<Item = (f64, f64)>, otherwise: f64) -> f64 {
    let largest = members.filter(|(dropped, now)| *dropped > NEAR && now.is_finite()).max_by(|a, b| a.0.total_cmp(&b.0));
    largest.map_or(otherwise, |(dropped, now)| scale_of(now, dropped))
}

/// The shift of a group that was fitted anew, along one axis: each member gives its place less the place of the old drop times the factor, with the
/// length of that member; the shift is the number most members share (two within `NEAR` are the same number), and where two numbers are as frequent it
/// is that of the longest member. No member gives no shift.
pub(super) fn shift(members: impl Iterator<Item = (f64, f64)>) -> f64 {
    let mut seen: Vec<(f64, usize, f64)> = Vec::new();
    for (place, run) in members {
        if !place.is_finite() {
            continue;
        }
        let run = if run.is_finite() { run.abs() } else { 0.0 };
        if let Some(entry) = seen.iter_mut().find(|entry| near(entry.0, place)) {
            entry.1 = entry.1.saturating_add(1);
            if run > entry.2 {
                entry.2 = run;
            }
        } else {
            seen.push((place, 1, run));
        }
    }
    let mut best: Option<usize> = None;
    for (at, entry) in seen.iter().enumerate() {
        let take = match best.and_then(|best| seen.get(best)) {
            None => true,
            Some(best) => entry.1 > best.1 || (entry.1 == best.1 && entry.2 > best.2),
        };
        if take {
            best = Some(at);
        }
    }
    best.and_then(|at| seen.get(at)).map_or(0.0, |entry| entry.0)
}

/// A member of a group that keeps a box of its own: `new`, what the drop of the changed master gives it, times `factors` (across and up), with a
/// formula or a guard of a person's own kept. A turn is no cell of these, so it stays too.
pub(super) fn scaled(now: &Member, new: &Member, factors: (f64, f64)) -> Member {
    let mut out = Member::default();
    for (at, (_, axis, _)) in CELLS.iter().enumerate() {
        let by = if *axis == 0 { factors.0 } else { factors.1 };
        let cell = match (now.cell(at), new.cell(at)) {
            (Some(Held::Formula(own, number)), _) => Some(Held::Formula(own.clone(), *number)),
            (_, Some(Held::Formula(cell, number))) => Some(Held::Formula(cell.clone(), *number)),
            (_, Some(held)) => Some(held.with_number(by * held.number())),
            (_, None) => None,
        };
        if let Some(slot) = out.cells.get_mut(at) {
            *slot = cell;
        }
    }
    out
}

/// What a member that stands for a shape of the master becomes. `new` is what the drop of the changed master gives, times `factors` (across and up);
/// `old` is what the drop of the master before gave; `shifts` is the shift of a fitted group; `changed` says which cells the master changed on its own
/// page. A changed place takes the new drop's place times the factor plus the shift; an unchanged place keeps what the member has and gains what the box
/// gained; a changed length takes the new drop's length times the factor and an unchanged one stays. A formula or a guard of a person's own stays.
pub(super) fn placed(
    now: &Member,
    old: Option<&Member>,
    new: &Member,
    factors: (f64, f64),
    shifts: (f64, f64),
    changed: Option<&[bool; CELLS.len()]>,
) -> Member {
    let mut out = Member::default();
    for (at, (_, axis, is_length)) in CELLS.iter().enumerate() {
        let by = if *axis == 0 { factors.0 } else { factors.1 };
        let shift = if *axis == 0 { shifts.0 } else { shifts.1 };
        let was_changed = changed.and_then(|flags| flags.get(at)).copied().unwrap_or(true);
        let cell = match (now.cell(at), new.cell(at)) {
            (Some(Held::Formula(own, number)), _) => Some(Held::Formula(own.clone(), *number)),
            (_, Some(Held::Formula(cell, number))) => Some(Held::Formula(cell.clone(), *number)),
            (_, None) => None,
            (now_cell, Some(new_cell)) => {
                if *is_length {
                    if was_changed { Some(new_cell.with_number(by * new_cell.number())) } else { now_cell.cloned() }
                } else if was_changed {
                    Some(new_cell.with_number(by * new_cell.number() + shift))
                } else {
                    match (now_cell, old.and_then(|was| was.number(at))) {
                        (Some(held), Some(was)) => Some(held.with_number(held.number() + by * (new_cell.number() - was))),
                        (Some(held), None) => Some(held.with_number(by * new_cell.number() + shift)),
                        (None, _) => Some(new_cell.with_number(by * new_cell.number() + shift)),
                    }
                }
            }
        };
        if let Some(slot) = out.cells.get_mut(at) {
            *slot = cell;
        }
    }
    out
}

/// A shape of the group that stands for no shape of the master (a person put it in by hand): its place moves by `moved` with the frame of the group, so that it stays where it is on the page.
pub(super) fn carried(now: &Member, moved: (f64, f64)) -> Member {
    let mut out = now.clone();
    for (at, (_, axis, is_length)) in CELLS.iter().enumerate() {
        let by = if *axis == 0 { moved.0 } else { moved.1 };
        if let Some(Some(held)) = out.cells.get(at).filter(|_| !is_length)
            && !matches!(held, Held::Formula(..))
        {
            let shifted = held.with_number(held.number() + by);
            if let Some(slot) = out.cells.get_mut(at) {
                *slot = Some(shifted);
            }
        }
    }
    out
}

/// The local pin along one axis that a group whose size goes from `size` to `new_size` is given, for a local pin that is a plain number `was`: the middle stays the middle. Any other number,
/// and every formula, stays as it is; the pin of the group on the page is never written, so it keeps its place.
pub(super) fn local_pin(was: f64, size: f64, new_size: f64) -> Option<f64> {
    near(was, size / 2.0).then_some(new_size / 2.0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/master_window/places/rule/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/master_window/places/rule/kani_proofs.rs"]
mod kani_proofs;
