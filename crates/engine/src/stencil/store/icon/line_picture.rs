//! The picture of a line pattern that a tile and an icon show: the line it makes, each mark from where it begins to where it ends.

use diacraft_doc::Document;
use diacraft_render::PatternDashes;

use crate::stencil::{find_master, known_master};

/// The thicknesses of line that the picture of a built-in pattern of single dashes is wide. The six of them share it, so dashes of twice the length look twice as long.
const SINGLE_DASH_ACROSS: f64 = 96.0;

/// The repeats that the longest form of any other built-in line type shows. Its two shorter forms are drawn at its scale, so they show two and four times as many.
const LONG_REPEATS: f64 = 1.25;

/// The repeats that the picture of a line pattern that is not built in shows.
const OWN_REPEATS: f64 = 2.5;

/// The most marks a picture holds.
const MOST_MARKS: usize = 200;

/// The share of the picture's width under which a mark that its end cuts off is left out.
const SLIVER: f64 = 1.0 / 40.0;

/// A run of less than this many thicknesses has no length: the mark of a dot, which the reading of its piece can leave a rounding of.
const NOUGHT: f64 = 1.0e-6;

/// Where the marks of a line pattern's picture begin and end, each as a share of the picture's width; a dot begins where it ends. The line starts with the first mark.
#[derive(Clone, Debug, PartialEq)]
pub struct LinePicture {
    marks: Vec<(f64, f64)>,
}

impl LinePicture {
    /// The picture of the line pattern master `master` of `doc`. `None` for a master that is no line pattern of dashes and dots ([`PatternDashes`]).
    #[must_use]
    pub fn of(doc: &Document, master: u32) -> Option<LinePicture> {
        // The marks and gaps of one piece of the master in thicknesses of the line, a mark first: what the Dash type list of Format Shape is drawn from.
        let runs = PatternDashes::of(doc, master)?.on_line(1.0 / 72.0, 1.0)?;
        let piece: Vec<f64> = runs.into_iter().map(|run| if run < NOUGHT { 0.0 } else { run }).collect();
        let repeat = repeated(&piece);
        Some(LinePicture { marks: laid(repeat, across(doc, master, repeat)) })
    }

    /// The marks from left to right.
    #[must_use]
    pub fn marks(&self) -> &[(f64, f64)] {
        &self.marks
    }
}

/// The shortest run of marks and gaps that `piece` repeats: a piece of dots holds two.
fn repeated(piece: &[f64]) -> &[f64] {
    let total: f64 = piece.iter().sum();
    let same = |(one, other): (&f64, &f64)| (one - other).abs() <= total * 1.0e-3;
    let shortest = (2..piece.len()).step_by(2).find(|&run| piece.len().is_multiple_of(run) && piece.iter().skip(run).zip(piece).all(same));
    shortest.and_then(|run| piece.get(..run)).unwrap_or(piece)
}

/// The thicknesses of line that the picture of `master`, which repeats `repeat`, is wide.
fn across(doc: &Document, master: u32, repeat: &[f64]) -> f64 {
    let own: f64 = repeat.iter().sum();
    let Some((_, spec)) = doc.master(master).and_then(|held| known_master(held)) else { return OWN_REPEATS * own };
    let Some(short) = spec.id.strip_prefix("line-patterns.") else { return OWN_REPEATS * own };
    if matches!(repeat, [mark, _] if *mark > 0.0) {
        return SINGLE_DASH_ACROSS;
    }
    // The longest form of the same line type: its repeat is as much longer than this one as its box is longer for its height.
    let line = short.strip_suffix("x2").or_else(|| short.strip_suffix('2')).unwrap_or(short);
    let Some(long) = find_master(&format!("line-patterns.{line}x2")) else { return OWN_REPEATS * own };
    LONG_REPEATS * own * (long.width / long.height) / (spec.width / spec.height)
}

/// The marks of a line that repeats `repeat` from its start for `across` thicknesses, as shares of `across`.
fn laid(repeat: &[f64], across: f64) -> Vec<(f64, f64)> {
    let mut marks = Vec::new();
    let mut at = 0.0;
    for &[mark, gap] in repeat.as_chunks::<2>().0.iter().cycle().take(MOST_MARKS) {
        if at > across {
            break;
        }
        let end = (at + mark).min(across);
        if end - at >= mark.min(across * SLIVER) {
            marks.push((at / across, end / across));
        }
        at += mark + gap;
    }
    marks
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/icon/line_picture/tests.rs"]
mod tests;
