//! The sides of an outline: which segments of it belong together.

use super::outline::Joint;

/// Which side each segment belongs to, and for each side its length and how many segments it has.
pub(super) struct Sides {
    of: Vec<usize>,
    sides: Vec<(f64, usize)>,
}

impl Sides {
    /// The sides of the segments that `joints` and `lengths` tell of.
    pub(super) fn of(joints: &[Joint], lengths: &[f64]) -> Sides {
        let mut out = Sides { of: Vec::with_capacity(joints.len()), sides: Vec::new() };
        for (joint, length) in joints.iter().zip(lengths) {
            if *joint != Joint::Same || out.sides.is_empty() {
                out.sides.push((0.0, 0));
            }
            out.of.push(out.sides.len().saturating_sub(1));
            if let Some(side) = out.sides.last_mut() {
                *side = (side.0 + length, side.1 + 1);
            }
        }
        // A curve that runs on over the start of a closed path is one side with the last one.
        if joints.first() == Some(&Joint::Same) && out.sides.len() > 1 {
            let (last, first) = (out.sides.len() - 1, out.sides.first().copied().unwrap_or_default());
            if let Some(side) = out.sides.get_mut(last) {
                *side = (side.0 + first.0, side.1 + first.1);
            }
            out.of.iter_mut().take(first.1).for_each(|side| *side = last);
        }
        out
    }

    /// The length of the side that the segment belongs to, and how many segments that side has.
    pub(super) fn of_segment(&self, segment: usize) -> Option<(f64, usize)> {
        self.sides.get(*self.of.get(segment)?).copied()
    }
}
