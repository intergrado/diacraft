//! Lines on one axis: at `origin + n * pitch` for whole `n`, in paper inches.

/// Lines on one axis: at `origin + n * pitch` for whole `n`, in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    /// The distance between two lines, in paper inches: more than 0 and finite.
    pub pitch: f64,
    /// Where a line falls, in paper inches.
    pub origin: f64,
}

impl Marks {
    /// Lines `pitch` drawing inches apart through `origin` drawing inches, in paper inches; `None` for numbers that make no line.
    pub(super) fn new(pitch: f64, origin: f64, k: f64) -> Option<Marks> {
        let ok = |n: f64| n.is_finite();
        if !(ok(pitch) && ok(origin) && ok(k) && pitch > 0.0 && k > 0.0) {
            return None;
        }
        let marks = Marks { pitch: pitch / k, origin: origin / k };
        (marks.pitch.is_finite() && marks.pitch > 0.0 && marks.origin.is_finite()).then_some(marks)
    }

    /// The line nearest `v`, if there is a finite one.
    pub fn nearest(&self, v: f64) -> Option<f64> {
        if !v.is_finite() {
            return None;
        }
        let n = ((v - self.origin) / self.pitch).round();
        if !n.is_finite() || n.abs() > 1.0e12 {
            return None;
        }
        let line = self.origin + n * self.pitch;
        line.is_finite().then_some(line)
    }

    /// The first line more than `apart` past `from`, above it when `forward`, else below; `None` where the lines are no farther apart than that, or far past any page.
    pub(crate) fn next_line(&self, from: f64, forward: bool, apart: f64) -> Option<f64> {
        let at = (from - self.origin) / self.pitch;
        if !(at.is_finite() && at.abs() <= 1.0e12 && self.pitch > apart) {
            return None;
        }
        let (first, sign) = if forward { (at.floor(), 1.0) } else { (at.ceil(), -1.0) };
        // The line at or behind `from`, and the two after it: a side within `apart` of a line is on it.
        (0..3).map(|i| self.origin + (first + sign * f64::from(i)) * self.pitch).find(|line| (line - from) * sign > apart)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/grid/marks/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/grid/marks/kani_proofs.rs"]
mod kani_proofs;
