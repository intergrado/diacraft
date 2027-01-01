//! A length: a sum of shares of the box's sides and inches, or the least, the greatest or the sum of such.

use diacraft_doc::{Cell, Value, round9};

use super::Flat;
use crate::error::DrawioError;
use crate::model::passes::kit::Forms;
use crate::read::geom::PX_PER_IN;

/// A length. The outlines make them of a few terms each; nothing of a file chooses how many.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) enum Len {
    Flat(Flat),
    /// The least of them.
    Min(Vec<Len>),
    /// The greatest of them.
    Max(Vec<Len>),
    Sum(Vec<Len>),
    /// `k` times the whole px that `of` is, in a box of any size: draw.io's `Math.round`.
    Round {
        k: f64,
        of: Box<Len>,
    },
}

impl Len {
    /// No length.
    pub(in crate::model) const ZERO: Len = Len::Flat(Flat { w: 0.0, h: 0.0, c: 0.0 });
    /// The width of the box.
    pub(in crate::model) const WIDTH: Len = Len::Flat(Flat { w: 1.0, h: 0.0, c: 0.0 });
    /// The height of the box.
    pub(in crate::model) const HEIGHT: Len = Len::Flat(Flat { w: 0.0, h: 1.0, c: 0.0 });

    /// `px` px, whatever the size of the box.
    pub(in crate::model) fn px(px: f64) -> Len {
        Len::Flat(Flat { w: 0.0, h: 0.0, c: px / PX_PER_IN })
    }

    /// `k` times the length: a negative `k` makes the least of some lengths the greatest of them.
    pub(in crate::model) fn times(&self, k: f64) -> Len {
        let each = |parts: &[Len]| parts.iter().map(|part| part.times(k)).collect();
        match self {
            Len::Flat(f) => Len::Flat(f.times(k)),
            Len::Min(parts) if k < 0.0 => Len::Max(each(parts)),
            Len::Max(parts) if k < 0.0 => Len::Min(each(parts)),
            Len::Min(parts) => Len::Min(each(parts)),
            Len::Max(parts) => Len::Max(each(parts)),
            Len::Sum(parts) => Len::Sum(each(parts)),
            Len::Round { k: by, of } => Len::Round { k: by * k, of: of.clone() },
        }
    }

    /// The whole px nearest to it, in a box of any size.
    pub(in crate::model) fn rounded(&self) -> Len {
        Len::Round { k: 1.0, of: Box::new(self.clone()) }
    }

    /// The sum of the two. A flat one goes into the bounds of the other, so that a length taken from a side twice is itself again.
    pub(in crate::model) fn plus(&self, other: &Len) -> Len {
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

    pub(in crate::model) fn minus(&self, other: &Len) -> Len {
        self.plus(&other.times(-1.0))
    }

    /// The lesser of the two.
    pub(in crate::model) fn min(&self, other: &Len) -> Len {
        Len::bound(self, other, |len| if let Len::Min(parts) = len { Some(parts) } else { None }, Flat::never_above, Len::Min)
    }

    /// The greater of the two.
    pub(in crate::model) fn max(&self, other: &Len) -> Len {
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
    pub(in crate::model) fn value(&self, w: f64, h: f64) -> f64 {
        let each = |parts: &[Len], join: fn(f64, f64) -> f64| parts.iter().map(|part| part.value(w, h)).reduce(join).unwrap_or(0.0);
        match self {
            Len::Flat(f) => f.value(w, h),
            Len::Min(parts) => each(parts, f64::min),
            Len::Max(parts) => each(parts, f64::max),
            Len::Sum(parts) => each(parts, |a, b| a + b),
            Len::Round { k, of } => k * (of.value(w, h) * PX_PER_IN).round() / PX_PER_IN,
        }
    }

    /// Its formula.
    pub(in crate::model) fn text(&self) -> String {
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
            Len::Round { k, of } => {
                let k = round9(k / PX_PER_IN);
                let sign = if k < 0.0 { "-" } else { "" };
                format!("{sign}ROUND(({})*{},0)*{}", of.text(), Value::number9(PX_PER_IN).text(), Value::number9(k.abs()).text())
            }
        }
    }

    /// The cell that holds it as a share of a side of a box of `w` by `h` inches, as the rows of a relative curve have their places: a share of that side alone is a plain number,
    /// and any other length is its formula over the side. A side of no size gives 0.
    pub(in crate::model) fn share_cell(&self, forms: &mut Forms<'_>, along_width: bool, w: f64, h: f64) -> Result<Cell, DrawioError> {
        let (side, size) = if along_width { ("Width", w) } else { ("Height", h) };
        match self {
            Len::Flat(f) if f.is_share_of(along_width) => Ok(Cell::number(round9(f.share(along_width)))),
            _ if size <= 0.0 => Ok(Cell::number(0.0)),
            _ => forms.formula(&format!("({})/{side}", self.text()), self.value(w, h) / size, None),
        }
    }

    /// The cell that holds it in a box of `w` by `h` inches: its formula with its value, or the constant it is.
    pub(in crate::model) fn cell(&self, forms: &mut Forms<'_>, w: f64, h: f64) -> Result<Cell, DrawioError> {
        match self {
            Len::Flat(f) if f.is_constant() => Ok(Cell::inches(f.value(w, h))),
            _ => forms.length(&self.text(), self.value(w, h)),
        }
    }
}

impl std::ops::Add<&Len> for &Len {
    type Output = Len;

    fn add(self, other: &Len) -> Len {
        self.plus(other)
    }
}

impl std::ops::Sub<&Len> for &Len {
    type Output = Len;

    fn sub(self, other: &Len) -> Len {
        self.minus(other)
    }
}

impl std::ops::Mul<f64> for &Len {
    type Output = Len;

    fn mul(self, k: f64) -> Len {
        self.times(k)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/figures/lengths/len/tests.rs"]
mod tests;
