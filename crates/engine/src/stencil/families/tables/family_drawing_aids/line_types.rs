//! The line types of Custom Line Patterns: the marks of one piece of each. How long a piece is, the box of its master says: a piece is as high as its line is thick, so it is as many thicknesses
//! of the line long as the box is wide for its height.

use Mark::{Dash, Dot};

/// The line types. The forms at half and at double scale draw the same marks in a shorter and a longer box, but for the one that has a row of its own.
const LINE_TYPES: [LineType; 9] = [
    LineType { name: "border", marks: &[Dash(0.29), Dot, Dash(0.29)], repeats: 1 },
    LineType { name: "center", marks: &[Dash(0.63), Dash(0.13)], repeats: 1 },
    LineType { name: "dashdot", marks: &[Dash(0.52), Dot], repeats: 1 },
    LineType { name: "dashed", marks: &[Dash(0.69)], repeats: 1 },
    LineType { name: "divide", marks: &[Dash(0.41), Dot, Dot], repeats: 1 },
    LineType { name: "dot", marks: &[Dot], repeats: 2 },
    LineType { name: "hidden", marks: &[Dash(0.85)], repeats: 1 },
    LineType { name: "phantom", marks: &[Dash(0.51), Dash(0.11), Dash(0.11)], repeats: 1 },
    // Its short dashes and its gaps are as long as in the plain form.
    LineType { name: "phantomx2", marks: &[Dash(0.67), Dash(0.07), Dash(0.07)], repeats: 1 },
];

/// A mark of a line type.
#[derive(Clone, Copy, Debug)]
pub(super) enum Mark {
    /// A dash with its round ends, as a share of the repeat.
    Dash(f64),
    /// A dot, as wide as the piece is high.
    Dot,
}

/// A line type: its marks in their order, with a gap of one length after each, and how many repeats of them a piece holds. A piece begins with half of the first mark and ends with its other half.
pub(super) struct LineType {
    name: &'static str,
    marks: &'static [Mark],
    repeats: u8,
}

impl LineType {
    /// Whether it is made of dots alone.
    pub(super) fn is_dots(&self) -> bool {
        self.marks.iter().all(|mark| matches!(mark, Dot))
    }

    /// The marks of a piece, each with where it begins and ends as shares of the piece; `thickness` is the height of the piece as a share of its width. A piece begins and ends with half of its first
    /// mark (half a dash or half a dot, whose other half stands at the other end), so that two pieces that meet draw one mark, and a line begins and ends with ink. The two halves reach the ends
    /// exactly, `0.0` and `1.0`.
    #[expect(clippy::cast_precision_loss, reason = "a line type has at most three marks, exact in f64")]
    pub(super) fn marks_of_a_piece(&self, thickness: f64) -> Vec<(Mark, f64, f64)> {
        let repeat = 1.0 / f64::from(self.repeats);
        let length = |mark: &Mark| if let Dash(share) = mark { share * repeat } else { thickness };
        let gap = (repeat - self.marks.iter().map(length).sum::<f64>()) / self.marks.len() as f64;
        let Some(first) = self.marks.first() else { return Vec::new() };
        let half = length(first) / 2.0;
        let mut out = Vec::new();
        for r in 0..self.repeats {
            let mut at = f64::from(r) * repeat - half;
            for mark in self.marks {
                out.push((*mark, at.max(0.0), at + length(mark)));
                at += length(mark) + gap;
            }
        }
        out.push((*first, 1.0 - half, 1.0));
        out
    }
}

/// The line type of the master `short` (`dashedx2` of `line-patterns.dashedx2`), at any of its three scales.
pub(super) fn of(short: &str) -> Option<&'static LineType> {
    let plain = short.strip_suffix("x2").or_else(|| short.strip_suffix('2')).unwrap_or(short);
    let named = |name: &str| LINE_TYPES.iter().find(|line| line.name == name);
    named(short).or_else(|| named(plain))
}
