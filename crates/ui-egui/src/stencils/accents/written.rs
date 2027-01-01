//! The marks that stand for words a tile has no room for, where the shape has nothing else to be known by: the days of a calendar, the lines of a list.

use super::super::Figure;
use super::super::drawing::{Drawing, Slot};
use super::super::said::Said;
use crate::edit::geom::{P, bounds_of, union};

/// The most outlines of a drawing whose words are its picture: a frame, and a bar in it.
const FRAMES: usize = 4;
/// The least words of a calendar, the most letters each has, and the most lines beside them: the name of the month.
const DAYS: usize = 24;
const LETTERS: usize = 2;
const TITLES: usize = 2;
/// The columns and the lines a calendar may have, and the most lines of it that are drawn.
const COLUMNS: std::ops::RangeInclusive<usize> = 5..=12;
const LINES: std::ops::RangeInclusive<usize> = 4..=12;
const DRAWN: usize = 4;
/// The least share of the drawing's box, each way, that every frame of a list takes, for the list to be all there is in it.
const WHOLE: f64 = 0.8;
/// How far from the upper left corner of its box a list begins at most, and how much of its height is free under the words it has, in shares of the box.
const CORNER: f64 = 0.12;
const FREE: f64 = 0.5;
/// The lines drawn for a list, the share of its height from the first to the last, and where each begins and how long it is, of its width.
const LIST_LINES: u8 = 5;
const LIST_HIGH: f64 = 0.62;
const LIST_LEFT: f64 = 0.18;
const LIST_WIDE: f64 = 0.5;

/// A grid of marks, as many in each line as `columns`, in the units of its figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Written {
    /// The middle of them all.
    pub middle: P,
    /// From one mark to the next, along a line and from line to line.
    pub step: P,
    /// How long a mark is; 0 for a dot.
    pub long: f64,
    pub columns: u8,
    pub lines: u8,
}

/// The marks for the words of `drawing`, where they are all that tells its shape from an empty frame.
pub(super) fn written(drawing: &Drawing<'_>, figure: &Figure) -> Option<Written> {
    let is_framed = drawing.seen().all(|part| matches!(part.slot, Slot::Area(_)));
    if !is_framed || figure.areas.is_empty() || figure.areas.len() > FRAMES {
        return None;
    }
    list(drawing, figure).or_else(|| days(drawing))
}

/// The lines of a sheet that is written on from its upper left corner down, and is empty but for that.
fn list(drawing: &Drawing<'_>, figure: &Figure) -> Option<Written> {
    if drawing.speakers.len() != 1 {
        return None;
    }
    let (w, h) = figure.aspect;
    let is_whole = |ring: &[P]| bounds_of(ring).is_some_and(|(lo, hi)| hi.0 - lo.0 >= WHOLE * w && hi.1 - lo.1 >= WHOLE * h);
    let (lo, hi) = drawing.said().iter().map(|said| (said.lo, said.hi)).reduce(union)?;
    let ((left, bottom), (_, top)) = (drawing.fitted(lo), drawing.fitted(hi));
    let is_begun = left <= CORNER * w && h - top <= CORNER * h && bottom >= FREE * h;
    let step = LIST_HIGH * h / f64::from(LIST_LINES.saturating_sub(1));
    (is_begun && figure.areas.iter().all(|(ring, _)| is_whole(ring))).then_some(Written {
        middle: ((LIST_LEFT + LIST_WIDE / 2.0) * w, h / 2.0),
        step: (0.0, step),
        long: LIST_WIDE * w,
        columns: 1,
        lines: LIST_LINES,
    })
}

/// The days of a month: many numbers and short names in columns and lines, under a title.
fn days(drawing: &Drawing<'_>) -> Option<Written> {
    let is_short = |said: &&Said| said.text.chars().count() <= LETTERS;
    let short: Vec<&Said> = drawing.said().iter().filter(is_short).collect();
    if short.len() < DAYS || drawing.said().len().saturating_sub(short.len()) > TITLES {
        return None;
    }
    let size = short.first()?.size;
    let places = |of: fn(&Said) -> f64| {
        let mut all: Vec<f64> = short.iter().map(|said| of(said)).collect();
        all.sort_by(f64::total_cmp);
        all.dedup_by(|next, kept| *next - *kept < size / 2.0);
        all
    };
    let (columns, lines) = (places(|said| (said.lo.0 + said.hi.0) / 2.0), places(|said| (said.lo.1 + said.hi.1) / 2.0));
    if !COLUMNS.contains(&columns.len()) || !LINES.contains(&lines.len()) {
        return None;
    }
    let (from, to) = (drawing.fitted((*columns.first()?, *lines.first()?)), drawing.fitted((*columns.last()?, *lines.last()?)));
    let (across, down) = (u8::try_from(columns.len()).ok()?, u8::try_from(lines.len().min(DRAWN)).ok()?);
    // The lines that are drawn share the height of all of them, so that the last stands clear of the frame under it.
    let high = (to.1 - from.1) * lines.len() as f64 / lines.len().saturating_sub(1) as f64;
    Some(Written {
        middle: ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0),
        step: ((to.0 - from.0) / f64::from(across.saturating_sub(1)), high / f64::from(down)),
        long: 0.0,
        columns: across,
        lines: down,
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/written/tests.rs"]
mod tests;
