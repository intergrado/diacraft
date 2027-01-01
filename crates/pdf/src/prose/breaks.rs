//! Which sheet each line of a report stands on, worked out from heights alone.
//!
//! A height is a whole number of thousandths of a point, so sums are exact and a report breaks at the same lines on every machine. A report is a row of bands, one under
//! another: a text, a row of a table, a picture. A band is cut between its lines only:
//!
//! * A text leaves no single line behind or ahead. One of three lines or fewer is never cut.
//! * A band that is `whole` is cut only when it is taller than a sheet.
//! * A band that `leads` stands with the first lines of the next one, unless they are taller than a sheet together.

use std::ops::Range;

/// The fewest lines of a text on either side of a break.
const FEWEST: u32 = 2;

/// Where the bands of a report are put, sheet after sheet.
struct Stack {
    rooms: Rooms,
    most: usize,
    /// The height used on the last sheet.
    used: u32,
    /// Whether nothing stands on the last sheet.
    empty: bool,
    done: Breaks,
}

/// A band across the sheet, as the breaks see it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Extent {
    /// The room above the band, left out at the head of a sheet.
    pub(super) before: u32,
    /// The room above the first and under the last line of each part of the band, together.
    pub(super) around: u32,
    /// The height of one line. A picture is one line.
    pub(super) line: u32,
    /// How many lines the band has.
    pub(super) lines: u32,
    /// The height of what is shown again above the band at the head of a sheet, a table's header row; 0 for none.
    pub(super) again: u32,
    /// Whether the band starts a sheet.
    pub(super) starts: bool,
    /// Whether the band stands with the start of the next one, as a heading does.
    pub(super) leads: bool,
    /// Whether the band is cut only when it is taller than a sheet, as a row of a table is.
    pub(super) whole: bool,
    /// Whether the band stands on a sheet turned on its side.
    pub(super) turned: bool,
}

/// The height for text on a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rooms {
    /// On an upright sheet.
    pub(super) upright: u32,
    /// On a sheet turned on its side.
    pub(super) turned: u32,
}

/// The lines of one band that stand on one sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Piece {
    /// The index of the band.
    pub(super) band: usize,
    /// The lines, counted from 0.
    pub(super) lines: Range<u32>,
    /// The index of the sheet, counted from 0.
    pub(super) sheet: usize,
    /// Where the piece begins, from the head of the room for text.
    pub(super) y: u32,
    /// Whether the band's `again` is shown above the piece, at the head of the sheet.
    pub(super) again: bool,
}

/// Where everything stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Breaks {
    /// The pieces, in the order of the bands and their lines.
    pub(super) pieces: Vec<Piece>,
    /// For each sheet, whether it is turned on its side. There is always one sheet.
    pub(super) sheets: Vec<bool>,
}

impl Stack {
    /// Whether the last sheet is turned on its side.
    fn turned(&self) -> bool {
        self.done.sheets.last().copied().unwrap_or(false)
    }

    /// The height for text on the last sheet.
    fn room(&self) -> u32 {
        if self.turned() { self.rooms.turned } else { self.rooms.upright }
    }

    /// Starts a sheet; none when the report has as many as it may.
    fn next_sheet(&mut self, turned: bool) -> Option<()> {
        if self.done.sheets.len() >= self.most {
            return None;
        }
        self.done.sheets.push(turned);
        self.used = 0;
        self.empty = true;
        Some(())
    }

    /// Where `band` would begin on the last sheet.
    fn top(&self, band: &Extent) -> u32 {
        if self.empty { band.again } else { self.used.saturating_add(band.before) }
    }

    /// How many more lines of `band` fit on the last sheet.
    fn fits(&self, band: &Extent) -> u32 {
        let rest = self.room().checked_sub(self.top(band)).and_then(|rest| rest.checked_sub(band.around));
        rest.map_or(0, |rest| rest.checked_div(band.line).unwrap_or(u32::MAX))
    }

    /// Whether what stands together from the first of `bands` on fits on a sheet, but not on what is left of the last one.
    fn parts(&self, bands: &[Extent]) -> bool {
        let Some(first) = bands.first() else { return false };
        let height = together(bands, self.room());
        height <= self.room().saturating_sub(first.again) && self.top(first).saturating_add(height) > self.room()
    }

    /// Puts the band `band`, the one at `at`, on the last sheet and as many more as it takes.
    fn place(&mut self, at: usize, band: &Extent) -> Option<()> {
        let mut from = 0;
        loop {
            let left = band.lines.saturating_sub(from);
            let fits = self.fits(band);
            let stands_whole = band.whole && height(band, band.lines) <= self.room().saturating_sub(band.again);
            let take = match cut(left, fits) {
                _ if left <= fits => left,
                // On an empty sheet something stands always, else the report would never end.
                0 if self.empty => fits.clamp(1, left),
                _ if stands_whole && !self.empty => 0,
                take => take,
            };
            if take > 0 || left == 0 {
                self.put(at, band, from..from.saturating_add(take));
                from = from.saturating_add(take);
                if from >= band.lines {
                    return Some(());
                }
            }
            self.next_sheet(band.turned)?;
        }
    }

    /// Puts the lines `lines` of `band` on the last sheet.
    fn put(&mut self, at: usize, band: &Extent, lines: Range<u32>) {
        let y = self.top(band);
        self.used = y.saturating_add(height(band, lines.end.saturating_sub(lines.start)));
        let piece = Piece { band: at, lines, sheet: self.done.sheets.len().saturating_sub(1), y, again: self.empty && band.again > 0 };
        self.done.pieces.push(piece);
        self.empty = false;
    }
}

/// Where each of `bands` stands on sheets with the heights `rooms`; none when they take more than `most` sheets.
pub(super) fn breaks(bands: &[Extent], rooms: Rooms, most: usize) -> Option<Breaks> {
    let mut stack = Stack { rooms, most, used: 0, empty: true, done: Breaks::default() };
    stack.next_sheet(bands.first().is_some_and(|band| band.turned))?;
    for (at, band) in bands.iter().enumerate() {
        if !stack.empty && (band.starts || band.turned != stack.turned() || stack.parts(bands.get(at..).unwrap_or_default())) {
            stack.next_sheet(band.turned)?;
        }
        stack.place(at, band)?;
    }
    Some(stack.done)
}

/// The height of `lines` lines of `band` in one piece.
pub(super) fn height(band: &Extent, lines: u32) -> u32 {
    band.line.saturating_mul(lines).saturating_add(band.around)
}

/// The height that stands together from the first of `bands` on, without the room above it: the first band and all that it leads to. Past `room`, the height of a sheet, the sum may
/// stop.
fn together(bands: &[Extent], room: u32) -> u32 {
    let mut sum = 0u32;
    let mut above: Option<&Extent> = None;
    for band in bands {
        if let Some(above) = above {
            if band.starts || band.turned != above.turned {
                break;
            }
            sum = sum.saturating_add(band.before);
        }
        let full = height(band, band.lines);
        let kept = band.leads || band.lines < 2 * FEWEST || (band.whole && full <= room.saturating_sub(band.again));
        sum = sum.saturating_add(if kept { full } else { height(band, FEWEST) });
        if !band.leads || sum > room {
            break;
        }
        above = Some(band);
    }
    sum
}

/// How many of the `left` lines of a text stay on a sheet where `fits` more fit, so that no single line stands behind or ahead; 0 when the text goes to the next sheet.
fn cut(left: u32, fits: u32) -> u32 {
    let take = fits.min(left.saturating_sub(FEWEST));
    if take < FEWEST { 0 } else { take }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/breaks/tests.rs"]
mod tests;
