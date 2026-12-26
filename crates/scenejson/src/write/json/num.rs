//! A number as a script writes it: a whole one with no point.

use serde::ser::{Serialize, Serializer};

/// A number as a script writes it: a whole one with no point.
pub(super) struct Num(pub(super) f64);
impl Serialize for Num {
    #[expect(clippy::cast_possible_truncation, reason = "a whole number below 9e15 is exact in f64 and fits i64")]
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        const WHOLE: f64 = 9e15;
        if self.0.fract() == 0. && self.0.abs() < WHOLE { s.serialize_i64(self.0 as i64) } else { s.serialize_f64(self.0) }
    }
}
