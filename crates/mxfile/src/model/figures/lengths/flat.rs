//! A length with no bound in it: `w` of the box's `Width`, `h` of its `Height` and `c` inches.

use diacraft_doc::{Value, round9};

/// `w` of the box's `Width`, `h` of its `Height` and `c` inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Flat {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) c: f64,
}

impl Flat {
    pub(super) fn plus(self, other: Flat) -> Flat {
        Flat { w: self.w + other.w, h: self.h + other.h, c: self.c + other.c }
    }

    pub(super) fn times(self, k: f64) -> Flat {
        Flat { w: self.w * k, h: self.h * k, c: self.c * k }
    }

    /// Whether it is at most `other` in every box: the sides of a box are not negative.
    pub(super) fn never_above(self, other: Flat) -> bool {
        self.w <= other.w && self.h <= other.h && self.c <= other.c
    }

    /// Whether it names neither side of the box: a constant.
    pub(super) fn is_constant(self) -> bool {
        round9(self.w) == 0.0 && round9(self.h) == 0.0
    }

    /// Whether it is a share of the width (`along_width`) or of the height alone: no constant and no share of the other side.
    pub(super) fn is_share_of(self, along_width: bool) -> bool {
        let other = if along_width { self.h } else { self.w };
        round9(other) == 0.0 && round9(self.c) == 0.0
    }

    /// Its share of the width (`along_width`) or of the height.
    pub(super) fn share(self, along_width: bool) -> f64 {
        if along_width { self.w } else { self.h }
    }

    pub(super) fn value(self, w: f64, h: f64) -> f64 {
        round9(self.w) * w + round9(self.h) * h + round9(self.c)
    }

    pub(super) fn text(self) -> String {
        let mut out = String::new();
        for (k, side) in [(self.w, "Width"), (self.h, "Height"), (self.c, "")] {
            let k = round9(k);
            if k == 0.0 {
                continue;
            }
            if k < 0.0 {
                out.push('-');
            } else if !out.is_empty() {
                out.push('+');
            }
            out.push_str(side);
            if side.is_empty() || k.abs() != 1.0 {
                if !side.is_empty() {
                    out.push('*');
                }
                out.push_str(Value::number9(k.abs()).text());
            }
        }
        if out.is_empty() { "0".to_owned() } else { out }
    }
}
