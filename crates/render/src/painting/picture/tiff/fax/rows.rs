//! One row of a fax-compressed piece (ITU-T T.4 and T.6): the places where its color changes, from white, with the code tables of the `fax` crate.
//!
//! Every code read moves on in the row, so a row takes no more codes than it has pixels, whatever the file holds.

use ::fax::maps::{Mode, black, mode, white};

use super::bits::Bits;

/// Why a row is not read.
pub(super) enum Fault {
    /// The piece ends before the row does.
    Short,
    /// Bits that are no code here, or a run or a change of color that goes back or past the end of the row.
    Bad,
    /// The uncompressed mode, which is not read.
    Uncompressed,
}

/// A row in one dimension (Modified Huffman and Group 3): runs of white and black in turn, `width` pixels together. Only the first, a white one,
/// may be of no pixel.
pub(super) fn runs(bits: &mut Bits<'_>, width: u32, line: &mut Vec<u32>) -> Result<(), Fault> {
    line.clear();
    let (mut at, mut dark) = (0, false);
    while at < width {
        let length = run(bits, dark, width - at)?;
        if length == 0 && (at > 0 || dark) {
            return Err(Fault::Bad);
        }
        at += length;
        if at < width {
            line.push(at);
        }
        dark = !dark;
    }
    Ok(())
}

/// A row in two dimensions (Group 4), each change of color written from the changes of the row above, `reference`, or as two runs.
pub(super) fn changes(bits: &mut Bits<'_>, width: u32, reference: &[u32], line: &mut Vec<u32>) -> Result<(), Fault> {
    line.clear();
    let end = i64::from(width);
    // The pixel before the row is white; the first change of the reference past `at` is found going on alone.
    let (mut at, mut dark, mut past) = (-1i64, false, 0usize);
    while at < end {
        while reference.get(past).is_some_and(|&change| i64::from(change) <= at) {
            past += 1;
        }
        // The first change past `at` to the other color: even ones are to black.
        let first = if past % 2 == usize::from(dark) { past } else { past + 1 };
        let element = |i: usize| reference.get(i).map_or(end, |&change| i64::from(change));
        let step = mode::decode(bits).ok_or_else(|| fault(bits))?;
        match step {
            Mode::Pass => at = element(first + 1),
            Mode::Vertical(by) => {
                let next = element(first) + i64::from(by);
                if next <= at || next > end {
                    return Err(Fault::Bad);
                }
                push(line, next, end);
                (at, dark) = (next, !dark);
            }
            Mode::Horizontal => at = two_runs(bits, dark, at, end, line)?,
            Mode::Extension => return Err(Fault::Uncompressed),
            Mode::EOF => return Err(Fault::Short),
        }
    }
    Ok(())
}

/// The two runs of a horizontal mode from `at`, of the color there and the other; the place where the second ends.
fn two_runs(bits: &mut Bits<'_>, dark: bool, at: i64, end: i64, line: &mut Vec<u32>) -> Result<i64, Fault> {
    let start = at.max(0);
    let room = u32::try_from(end - start).map_err(|_| Fault::Bad)?;
    let first = run(bits, dark, room)?;
    let second = run(bits, !dark, room - first)?;
    let (middle, next) = (start + i64::from(first), start + i64::from(first) + i64::from(second));
    if next <= at {
        return Err(Fault::Bad);
    }
    push(line, middle, end);
    push(line, next, end);
    Ok(next)
}

/// A change of color at `place`, unless it is the end of the row.
fn push(line: &mut Vec<u32>, place: i64, end: i64) {
    if place < end
        && let Ok(place) = u32::try_from(place)
    {
        line.push(place);
    }
}

/// The length of one run: make-up codes and then one below 64, `room` pixels at the most.
fn run(bits: &mut Bits<'_>, dark: bool, room: u32) -> Result<u32, Fault> {
    let mut length = 0;
    loop {
        let code = if dark { black::decode(bits) } else { white::decode(bits) };
        let Some(code) = code else { return Err(fault(bits)) };
        length += u32::from(code);
        if length > room {
            return Err(Fault::Bad);
        }
        if code < 64 {
            return Ok(length);
        }
    }
}

fn fault(bits: &Bits<'_>) -> Fault {
    if bits.nearly_ended() { Fault::Short } else { Fault::Bad }
}
