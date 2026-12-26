//! Where a mark, a milestone or an interval stands on a timeline whose ends an edit changed.

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{ShapeRef, SheetRef};

use super::lie::Lie;
use super::stand::{Goal, SAME_WAY, Stand, apart, same_way, turn};
use super::tied::built_in;
use crate::draw::Reader;
use crate::schedule::parts::{held_number, prop, user};
use crate::schedule::timeline::Role;

/// What a shape on a timeline is to it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Mark {
    /// Whether it covers a stretch of the line, so that its width is that stretch.
    pub(super) is_stretch: bool,
    /// The shares of the line that its dates stand at, one share twice for a single date; `None` for a shape with no date, which keeps the share of the line that it stood at.
    pub(super) shares: Option<(f64, f64)>,
}

impl Mark {
    /// What the shape at `at` is to a timeline of the dates `dates`.
    pub(super) fn read(reader: &Reader<'_>, at: &ShapeRef, dates: Option<(f64, f64)>) -> Mark {
        let Some(role) = built_in(reader, at).and_then(Role::of) else { return Mark::default() };
        let sheet = SheetRef::Shape(at.clone());
        let date = |addr| held_number(reader, &sheet, &addr).filter(|day| *day > 1.0);
        let days = if role.is_interval() {
            date(prop("Start")).zip(date(prop("Finish")))
        } else if role.is_milestone() || role == Role::Today {
            date(prop("Start")).or_else(|| date(user("Date"))).map(|day| (day, day))
        } else {
            None
        };
        let shares = days.zip(dates).map(|((from, to), (start, finish))| ((from - start) / (finish - start), (to - start) / (finish - start)));
        Mark { is_stretch: role.is_interval() || role == Role::Elapsed, shares }
    }

    /// Where the mark belongs once its timeline lies as `is` and no longer as `was`. It stands at the share of its date and as far from the line as before. A mark that the edit moved or sized itself is
    /// as far as the edit put it, and one that the edit turned keeps that turn. `grew` says that the page grew, which carries the marks that the edit has nothing else to do with.
    pub(super) fn goal(self, (was, is): (&Lie, &Lie), (stood, stands): (&Stand, &Stand), grew: bool, near: f64) -> Goal {
        let (share, far) = was.place_of(stood.pin);
        let (share, stretch) = match self.shares {
            Some((from, to)) => ((from + to) / 2.0, (to - from).abs() * is.length()),
            None => (share, stood.size.0 * is.length() / was.length()),
        };
        let is_put = apart(stood.size, stands.size, near) || (!grew && apart(stood.pin, stands.pin, near));
        let far = if is_put { is.place_of(stands.pin).1 } else { far };
        let way = if same_way(stood.way, stands.way) {
            let carried = is.carried(was, stood.way);
            // A mirror has no turn of its own: the mark lies along the line as before, turned by the less of the two turns that do that.
            let is_back = is.is_mirrored(was) && turn(stood.way, carried).abs() > FRAC_PI_2 + SAME_WAY;
            if is_back { (-carried.0, -carried.1) } else { carried }
        } else {
            stands.way
        };
        Goal { pin: is.point(share, far), way, width: self.is_stretch.then_some(stretch) }
    }
}

/// The first and the last day of the timeline `sheet`, as serials; `None` for one that holds no dates.
pub(super) fn dates_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(f64, f64)> {
    let start = held_number(reader, sheet, &user("BeginDate")).filter(|day| *day > 1.0)?;
    let finish = held_number(reader, sheet, &user("EndDate")).filter(|day| *day > start)?;
    Some((start, finish))
}
