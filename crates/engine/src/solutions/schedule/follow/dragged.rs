//! The dates that a milestone or an interval takes when an edit moves it along its timeline.

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef};

use super::lie::Lie;
use super::mark::dates_of;
use super::stand::{Stand, apart};
use super::step::takes_a_number;
use super::words::Worded;
use super::{Led, NEAR, place_of};
use crate::draw::{self, Problem, Reader, page_index};
use crate::schedule::parts::{self, held_number, id_of, prop, user};
use crate::schedule::{dates, timeline};

/// How far past an end of its line, as a share of it, a shape still stands on it.
const PAST: f64 = 0.001;

/// How far from the place of its date, in days, a shape stands at it: half a day, and what the last digits of a place make of it.
const HALF_A_DAY: f64 = 0.5 + 1e-6;

/// Where an edit moved a shape on its timeline, in days: serials with the part of a day.
#[derive(Clone, Copy, Debug)]
struct Drag {
    /// Its first and its last end, the same place twice for a milestone.
    ends: [f64; 2],
    /// Whether each end is in another place than before.
    has_moved: [bool; 2],
    /// Whether it is as long as before, so that it was moved whole.
    is_whole: bool,
}

impl Drag {
    /// How the edit moved the shape `led`, a shape of a length when it `is_stretch`; `None` for one that stands where it stood, that is no longer on the bar, that follows another one, or whose timeline
    /// the edit moved, which takes its shapes to their dates.
    fn read(was: &Reader<'_>, is: &Reader<'_>, page: u32, led: &Led<Worded>, is_stretch: bool) -> Option<Drag> {
        let near = NEAR * is.units_per_inch(page);
        let (stood, stands) = (Stand::read(was, &led.was), Stand::read(is, &led.is));
        let is_whole = !is_stretch || !apart((stood.size.0, 0.0), (stands.size.0, 0.0), near);
        if is_whole && !apart(stood.pin, stands.pin, near) {
            return None;
        }
        let sheets = (SheetRef::Shape(led.was.clone()), SheetRef::Shape(led.is.clone()));
        let named = held_number(is, &sheets.1, &user("Timeline")).and_then(id_of)?;
        let is_tied_anew = held_number(was, &sheets.0, &user("Timeline")).and_then(id_of) != Some(named);
        if is_tied_anew || held_number(is, &sheets.1, &user("Follows")).is_some_and(|id| id != 0.0) {
            return None;
        }
        let at = page_index::find_shape(is.doc(), page, named)?;
        let holder = |path: &[u32]| path.split_last().map(|(_, up)| up.to_vec()).unwrap_or_default();
        // A shape in another group than its timeline is left to itself.
        if led.is.path.len() > 1 && holder(&led.is.path) != holder(&at.path) {
            return None;
        }
        let line = Lie::read(is, &at)?;
        if !Lie::read(was, &place_of(was.doc(), page, named, &at)?)?.is_same(&line, near) {
            return None;
        }
        let (start, finish) = dates_of(is, &SheetRef::Shape(at))?;
        let (share, far) = line.place_of(stands.pin);
        if !(-PAST..=1.0 + PAST).contains(&share) || far.abs() > timeline::NEAR * is.units_per_inch(page) {
            return None;
        }
        let shares = |stand: &Stand| {
            let half = if is_stretch { stand.size.0 / line.length() / 2.0 } else { 0.0 };
            let share = line.place_of(stand.pin).0;
            [share - half, share + half]
        };
        let ([a, b], [c, d]) = (shares(&stood), shares(&stands));
        let has_moved = [(a, c), (b, d)].map(|(from, to)| (to - from).abs() * line.length() > near);
        Some(Drag { ends: [c, d].map(|share| start + share * (finish - start)), has_moved, is_whole })
    }

    /// The date of a milestone that held `date`.
    fn date(&self, date: Option<f64>) -> f64 {
        taken(date, self.ends[0])
    }

    /// The dates of an interval that held `dates`, each of which is locked where `locked` says so. One that is moved whole keeps its length in days, and so both its dates where one of them is locked.
    /// Of one that is drawn out, each end that moved takes the date of its place, and the finish is never before the start.
    fn dates(&self, dates: [Option<f64>; 2], locked: [bool; 2]) -> [Option<f64>; 2] {
        if let ([Some(start), Some(finish)], true) = (dates, self.is_whole) {
            let to = if locked.contains(&true) { start } else { taken(Some(start), self.ends[0]) };
            return [Some(to), Some(to + (finish - start))];
        }
        let end = |held, is_locked: bool, has_moved: bool, day| if has_moved && !is_locked { Some(taken(held, day)) } else { held };
        let first = end(dates[0], locked[0], self.has_moved[0], self.ends[0]);
        match [first, end(dates[1], locked[1], self.has_moved[1], self.ends[1])] {
            [Some(start), Some(finish)] if finish < start && locked[1] => [Some(finish), Some(finish)],
            [Some(start), Some(finish)] if finish < start => [Some(start), Some(start)],
            both => both,
        }
    }
}

/// The date of an end that stands at `day`: the one that it holds where that is the date of the place, else the nearest day.
fn taken(held: Option<f64>, day: f64) -> f64 {
    held.filter(|held| (held - day).abs() <= HALF_A_DAY).unwrap_or_else(|| day.round())
}

/// Gives the milestones and the intervals among `changed` that the edit moved along their timelines, or drew out, the dates of their places. A date that is held by a formula which reads a cell or that is
/// in `GUARD` is locked and stays.
pub(super) fn follow(after: &mut Document, before: &Document, page: u32, changed: &[Led<Worded>]) -> Result<(), Problem> {
    let (mut writes, mut ids): (Vec<(SheetRef, CellAddr, CellEdit)>, Vec<u32>) = (Vec::new(), Vec::new());
    {
        let (was, is) = (Reader::new(before), Reader::new(after));
        for led in changed {
            let Worded::Rider(role) = led.leader else { continue };
            let Some(drag) = Drag::read(&was, &is, page, led, role.is_interval()) else { continue };
            let sheet = SheetRef::Shape(led.is.clone());
            let rows = ["Start", "Finish"].map(prop);
            let held = rows.each_ref().map(|row| held_number(&is, &sheet, row).filter(|day| *day > 1.0));
            let locked = rows.each_ref().map(|row| !takes_a_number(&is, &sheet, row));
            let takes =
                if role.is_interval() { drag.dates(held, locked) } else { [if locked[0] { held[0] } else { Some(drag.date(held[0])) }, held[1]] };
            let count = writes.len();
            for ((row, held), day) in rows.into_iter().zip(held).zip(takes) {
                if let Some(day) = day.filter(|day| Some(*day) != held && *day > 1.0 && dates::date_of(*day).is_some()) {
                    writes.push((sheet.clone(), row, CellEdit::Cell(parts::date(day))));
                }
            }
            if writes.len() > count {
                ids.push(led.id);
            }
        }
    }
    write(after, page, writes, ids)
}

/// Makes the writes on the shapes `ids` of `page` and works out what reads them.
pub(super) fn write(doc: &mut Document, page: u32, writes: Vec<(SheetRef, CellAddr, CellEdit)>, mut ids: Vec<u32>) -> Result<(), Problem> {
    if writes.is_empty() {
        return Ok(());
    }
    let unwritten = doc.clone();
    draw::write_cells(doc, writes)?;
    ids.sort_unstable();
    ids.dedup();
    draw::settle(doc, &unwritten, page, &ids, &[])
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/schedule/follow/dragged/tests.rs"]
mod tests;
