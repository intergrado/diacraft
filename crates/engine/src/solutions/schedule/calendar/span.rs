//! Where the days of a calendar stand on the page, and how a multi-day event stretches over them: a day cell is a member of a calendar that holds its date
//! (`User.CalDay`), and an event takes the width of the days it lasts, in the row of its first day. An event over the end of a week is drawn to the week's end.

use diacraft_doc::{CellName, Document, Owner, RowKey, SectionKey, ShapeRef};

use super::super::dates;
use super::super::parts::{self, Writes, prop};
use crate::draw::{self, Problem, Reader};

/// The most members of groups looked at for the day cells of calendars.
const MAX_CELLS: usize = 4_096;

/// A day cell of a calendar: its date's serial and its box on the page.
struct Day {
    serial: f64,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
}

/// The days an event is drawn over: the left edge of the first and the right edge of the last, their row's bottom and top, and the serials of the two.
struct Run {
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
    first: f64,
    last: f64,
}

/// The day cells among the members of the group `parent`, at most `left` of them counted.
fn days_of(doc: &Document, reader: &Reader<'_>, parent: &ShapeRef, left: &mut usize) -> Vec<Day> {
    let mut days = Vec::new();
    let Some(group) = doc.shape(parent) else { return days };
    for (k, member) in group.children.iter().enumerate() {
        let (Some(rest), Ok(k)) = (left.checked_sub(1), u32::try_from(k)) else { break };
        *left = rest;
        let serial = member
            .sheet
            .section(&SectionKey::new("User", None))
            .and_then(|sec| sec.row(&RowKey::name("CalDay"))?.cells.get(&CellName::new("Value"))?.value.as_ref()?.number());
        let Some(serial) = serial else { continue };
        let corners = reader.corners(&parent.child(k));
        let (x0, x1) = corners.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c.0), b.max(c.0)));
        let (y0, y1) = corners.iter().fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c.1), b.max(c.1)));
        days.push(Day { serial, x0, x1, y0, y1 });
    }
    days
}

/// The day of a calendar under the page point `at` (drawing units): the calendar's `ID`, the day's serial and the day cell's width; `None` where no day is.
pub(super) fn day_under(doc: &Document, page: u32, at: (f64, f64), not: u32) -> Option<(u32, f64, f64)> {
    calendar_under(doc, page, at, not).map(|(id, _, serial, width)| (id, serial, width))
}

/// [`day_under`], with the calendar's place too. The shape `not` is left out.
fn calendar_under(doc: &Document, page: u32, at: (f64, f64), not: u32) -> Option<(u32, ShapeRef, f64, f64)> {
    let p = doc.page(page)?;
    let reader = Reader::new(doc);
    let mut left = MAX_CELLS;
    for (i, shape) in p.shapes.iter().enumerate() {
        if shape.id == not || shape.children.is_empty() {
            continue;
        }
        let parent = ShapeRef::top(Owner::Page(page), u32::try_from(i).ok()?);
        let hit = days_of(doc, &reader, &parent, &mut left).into_iter().find(|d| (d.x0..=d.x1).contains(&at.0) && (d.y0..=d.y1).contains(&at.1));
        if let Some(day) = hit {
            return Some((shape.id, parent, day.serial, day.x1 - day.x0));
        }
    }
    None
}

/// The days of one week row from the first day of `from..=to` that `days` shows.
fn run_of(days: &[Day], from: f64, to: f64) -> Option<Run> {
    let first = days.iter().filter(|d| d.serial >= from - 0.5 && d.serial <= to + 0.5).min_by(|a, b| a.serial.total_cmp(&b.serial))?;
    let (height, width) = (first.y1 - first.y0, first.x1 - first.x0);
    let mut last = first;
    // Each step takes a later day, so the walk ends at the last day of the calendar at the latest.
    while last.serial < to - 0.5 {
        let next = days
            .iter()
            .find(|d| (d.serial - last.serial - 1.0).abs() < 0.5 && (d.y0 - first.y0).abs() < height / 2.0 && (d.x0 - last.x1).abs() < width / 2.0);
        let Some(next) = next else { break };
        last = next;
    }
    Some(Run { left: first.x0, right: last.x1, bottom: first.y0, top: first.y1, first: first.serial, last: last.serial })
}

/// Gives the multi-day event `id` the width of the days it lasts, in the row of its first day on the calendar it stands on. An event that stands on no calendar keeps its width.
/// → a note where the event is drawn over fewer days than it lasts.
pub(crate) fn fit_event(doc: &mut Document, page: u32, id: u32) -> Result<Option<String>, Problem> {
    let at = draw::require_shape(doc, page, id)?;
    let held = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0);
    let (Some(from), Some(to), 1) = (held("StartDate"), held("EndDate"), at.path.len()) else { return Ok(None) };
    let corners = Reader::new(doc).corners(&at);
    let (sum_x, sum_y) = corners.iter().fold((0.0, 0.0), |(x, y), c| (x + c.0, y + c.1));
    let count = f64::from(u32::try_from(corners.len()).unwrap_or(0));
    if count == 0.0 {
        return Ok(None);
    }
    let centre = (sum_x / count, sum_y / count);
    let Some((_, calendar, ..)) = calendar_under(doc, page, centre, id) else { return Ok(None) };
    let days = days_of(doc, &Reader::new(doc), &calendar, &mut { MAX_CELLS });
    let Some(run) = run_of(&days, from, to) else {
        return Ok(Some(crate::said!("the calendar under the event shows none of its days: its width is kept").to_owned()));
    };
    let number = |name: &str| parts::frame_number(doc, page, id, name);
    let (Some(pin_y), Some(old), Some(loc)) = (number("PinY"), number("Width"), number("LocPinX")) else { return Ok(None) };
    let width = run.right - run.left;
    let ratio = if old > 0.0 { loc / old } else { 0.5 };
    let lift = if (run.bottom..=run.top).contains(&centre.1) { 0.0 } else { (run.bottom + run.top) / 2.0 - centre.1 };
    let mut w = Writes::default();
    w.direct(id, "Width", parts::length(width));
    w.direct(id, "PinX", parts::length(run.left + width * ratio));
    w.direct(id, "PinY", parts::length(pin_y + lift));
    w.commit(doc, page)?;
    if run.first < from + 0.5 && run.last > to - 0.5 {
        return Ok(None);
    }
    let words = |serial: f64| dates::date_of(serial).map(dates::date_words);
    Ok(words(run.first).zip(words(run.last)).map(|(first, last)| {
        format!(
            crate::said!("the event is drawn from {first} to {last} only, the days of one week that the calendar shows: its dates are kept"),
            first = first,
            last = last
        )
    }))
}
