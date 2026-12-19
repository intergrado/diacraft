//! Lengths of an outline: coordinates in inches that a formula of the box's `Width` and `Height` gives, for the outlines whose measures draw.io keeps in px whatever the size of the
//! box (a `folder`'s tab, a `module`'s jetties).
//!
//! **A length is held to the box by the formula**, `MIN(0.6,Width)`, as draw.io's code holds it each time it draws, so that the shape is the same in both programs after a resize.
//! The sums, the mirrors and the bounds of lengths are lengths again ([`Len::plus`], [`Len::times`], [`Len::min`], [`Len::max`]), each with its formula and the value it has in a box, both
//! made from the same numbers of nine places. A length that names neither side is a constant and no formula.

use diacraft_doc::Cell;

use super::kit::{self, Forms};
use crate::error::DrawioError;
use crate::geom::PX_PER_IN;

/// `w` of the box's `Width`, `h` of its `Height` and `c` inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Flat {
    w: f64,
    h: f64,
    c: f64,
}

impl Flat {
    fn plus(self, other: Flat) -> Flat {
        Flat { w: self.w + other.w, h: self.h + other.h, c: self.c + other.c }
    }

    /// Whether it is at most `other` in every box: the sides of a box are not negative.
    fn never_above(self, other: Flat) -> bool {
        self.w <= other.w && self.h <= other.h && self.c <= other.c
    }

    fn value(self, w: f64, h: f64) -> f64 {
        kit::round9(self.w) * w + kit::round9(self.h) * h + kit::round9(self.c)
    }

    fn text(self) -> String {
        let mut out = String::new();
        for (k, side) in [(self.w, "Width"), (self.h, "Height"), (self.c, "")] {
            let k = kit::round9(k);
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
                out.push_str(kit::value(k.abs()).text());
            }
        }
        if out.is_empty() { "0".to_owned() } else { out }
    }
}

/// A length. The outlines make them of a few terms each; nothing of a file chooses how many.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Len {
    Flat(Flat),
    /// The least of them.
    Min(Vec<Len>),
    /// The greatest of them.
    Max(Vec<Len>),
    Sum(Vec<Len>),
}

impl Len {
    /// No length.
    pub(super) const ZERO: Len = Len::Flat(Flat { w: 0.0, h: 0.0, c: 0.0 });
    /// The width of the box.
    pub(super) const WIDTH: Len = Len::Flat(Flat { w: 1.0, h: 0.0, c: 0.0 });
    /// The height of the box.
    pub(super) const HEIGHT: Len = Len::Flat(Flat { w: 0.0, h: 1.0, c: 0.0 });

    /// `px` px, whatever the size of the box.
    pub(super) fn px(px: f64) -> Len {
        Len::Flat(Flat { w: 0.0, h: 0.0, c: px / PX_PER_IN })
    }

    /// `k` times the length: a negative `k` makes the least of some lengths the greatest of them.
    pub(super) fn times(&self, k: f64) -> Len {
        let each = |parts: &[Len]| parts.iter().map(|part| part.times(k)).collect();
        match self {
            Len::Flat(f) => Len::Flat(Flat { w: f.w * k, h: f.h * k, c: f.c * k }),
            Len::Min(parts) if k < 0.0 => Len::Max(each(parts)),
            Len::Max(parts) if k < 0.0 => Len::Min(each(parts)),
            Len::Min(parts) => Len::Min(each(parts)),
            Len::Max(parts) => Len::Max(each(parts)),
            Len::Sum(parts) => Len::Sum(each(parts)),
        }
    }

    /// The sum of the two. A flat one goes into the bounds of the other, so that a length taken from a side twice is itself again.
    pub(super) fn plus(&self, other: &Len) -> Len {
        match (self, other) {
            (Len::Flat(a), Len::Flat(b)) => Len::Flat(a.plus(*b)),
            (flat @ Len::Flat(_), Len::Min(parts)) | (Len::Min(parts), flat @ Len::Flat(_)) => {
                parts.iter().map(|part| part.plus(flat)).reduce(|a, b| a.min(&b)).unwrap_or(Len::ZERO)
            }
            (flat @ Len::Flat(_), Len::Max(parts)) | (Len::Max(parts), flat @ Len::Flat(_)) => {
                parts.iter().map(|part| part.plus(flat)).reduce(|a, b| a.max(&b)).unwrap_or(Len::ZERO)
            }
            (flat @ Len::Flat(_), Len::Sum(parts)) | (Len::Sum(parts), flat @ Len::Flat(_)) => match parts.split_first() {
                Some((first, rest)) => Len::Sum(std::iter::once(first.plus(flat)).chain(rest.iter().cloned()).collect()),
                None => flat.clone(),
            },
            (a, b) => Len::Sum(vec![a.clone(), b.clone()]),
        }
    }

    pub(super) fn minus(&self, other: &Len) -> Len {
        self.plus(&other.times(-1.0))
    }

    /// The lesser of the two.
    pub(super) fn min(&self, other: &Len) -> Len {
        Len::bound(self, other, |len| if let Len::Min(parts) = len { Some(parts) } else { None }, Flat::never_above, Len::Min)
    }

    /// The greater of the two.
    pub(super) fn max(&self, other: &Len) -> Len {
        Len::bound(self, other, |len| if let Len::Max(parts) = len { Some(parts) } else { None }, |a, b| b.never_above(a), Len::Max)
    }

    /// The bound of `a` and `b` with the terms of each that is such a bound already (`parts`), less those another term makes idle in every box (`beats`).
    fn bound(a: &Len, b: &Len, parts: fn(&Len) -> Option<&Vec<Len>>, beats: fn(Flat, Flat) -> bool, made: fn(Vec<Len>) -> Len) -> Len {
        let mut kept: Vec<Len> = Vec::new();
        for len in [a, b] {
            for term in parts(len).map_or(std::slice::from_ref(len), Vec::as_slice) {
                let idle = |by: &Len, term: &Len| match (by, term) {
                    (Len::Flat(by), Len::Flat(term)) => beats(*by, *term),
                    _ => by == term,
                };
                if kept.iter().any(|by| idle(by, term)) {
                    continue;
                }
                kept.retain(|other| !idle(term, other));
                kept.push(term.clone());
            }
        }
        match kept.as_slice() {
            [one] => one.clone(),
            _ => made(kept),
        }
    }

    /// Its value in a box of `w` by `h` inches.
    pub(super) fn value(&self, w: f64, h: f64) -> f64 {
        let each = |parts: &[Len], join: fn(f64, f64) -> f64| parts.iter().map(|part| part.value(w, h)).reduce(join).unwrap_or(0.0);
        match self {
            Len::Flat(f) => f.value(w, h),
            Len::Min(parts) => each(parts, f64::min),
            Len::Max(parts) => each(parts, f64::max),
            Len::Sum(parts) => each(parts, |a, b| a + b),
        }
    }

    /// Its formula.
    pub(super) fn text(&self) -> String {
        let list = |parts: &[Len]| parts.iter().map(Len::text).collect::<Vec<_>>().join(",");
        match self {
            Len::Flat(f) => f.text(),
            Len::Min(parts) => format!("MIN({})", list(parts)),
            Len::Max(parts) => format!("MAX({})", list(parts)),
            Len::Sum(parts) => {
                let mut out = String::new();
                for text in parts.iter().map(Len::text) {
                    if !out.is_empty() && !text.starts_with('-') {
                        out.push('+');
                    }
                    out.push_str(&text);
                }
                out
            }
        }
    }

    /// The cell that holds it in a box of `w` by `h` inches: its formula with its value, or the constant it is.
    pub(super) fn cell(&self, forms: &mut Forms<'_>, w: f64, h: f64) -> Result<Cell, DrawioError> {
        match self {
            Len::Flat(f) if kit::round9(f.w) == 0.0 && kit::round9(f.h) == 0.0 => Ok(kit::length(f.c)),
            _ => forms.length(&self.text(), self.value(w, h)),
        }
    }
}

#[cfg(test)]
mod tests;
