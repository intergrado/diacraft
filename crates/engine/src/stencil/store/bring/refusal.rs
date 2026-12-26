//! Why a master was not brought in.

use std::fmt;

use super::named::MAX_PATTERNS;
use crate::stencil::refs;

/// Why a master was not brought in. The target is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoSuchMaster,
    /// It holds this many of something of the stencil's file that a copy does not bring.
    Holds(NotBrought, usize),
    /// A picture its shapes show is more than a picture may be, or more than the target has room for, in words.
    Picture(String),
    /// Kept text declares more namespace prefixes than a copy reads (`refs::MAX_XMLNS_PER_ELEMENT`, `MAX_XMLNS_IN_SCOPE`).
    KeptTooComplex,
    /// More shapes, cells and styles than a copy visits: the bound it was held to.
    TooBig(usize),
    /// The target already holds the most of this kind.
    Limit(&'static str),
    /// No colour number from 24 to 253 is free.
    ColourTableFull,
    /// The masters that formulas name by `USE()`, one by way of another, are more than a copy follows.
    TooManyPatterns,
}

/// What a master holds of its stencil's file that a copy does not bring, in the order a refusal names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotBrought {
    /// An object of another program, in the file or linked to it.
    Object,
    Control,
    /// A relationship to anything else, or one that an element or an attribute the model has no field for names.
    Other,
    /// A picture kept outside the file, at a web address or in another file.
    Outside,
    /// A picture whose part the file lacks, or that could not be read.
    Unreadable,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NoSuchMaster => write!(f, "the stencil has no such master"),
            Refusal::Holds(part, count) => f.write_str(&words_of(*part, *count)),
            Refusal::Picture(why) => f.write_str(why),
            // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
            Refusal::TooBig(most) => write!(f, "it is too large to copy (more than {most} shapes, rows, cells and styles)"),
            // i18n: what = color table entries | face names | masters | styles | master ids | style ids | cells
            Refusal::Limit(what) => write!(f, "the drawing already holds as many {what} as it can"),
            Refusal::KeptTooComplex => write!(
                f,
                "it holds text of the stencil's file that declares more namespace prefixes than a copy reads ({} on one element, {} at once)",
                refs::MAX_XMLNS_PER_ELEMENT,
                refs::MAX_XMLNS_IN_SCOPE
            ),
            Refusal::ColourTableFull => write!(f, "the drawing's color table has no number free for the master's colors"),
            Refusal::TooManyPatterns => write!(f, "its patterns name more masters than a copy follows (more than {MAX_PATTERNS})"),
        }
    }
}

impl std::error::Error for Refusal {}

/// Why a master that holds `count` of `part` is refused, in words.
fn words_of(part: NotBrought, count: usize) -> String {
    match (part, count) {
        (NotBrought::Object, 1) => {
            crate::said!("it holds an object of another program (embedded or linked), which a copy from a stencil does not bring").to_owned()
        }
        (NotBrought::Object, n) => {
            format!(crate::said!("it holds {n} objects of other programs (embedded or linked), which a copy from a stencil does not bring"), n = &n)
        }
        (NotBrought::Control, 1) => crate::said!("it holds a control, which a copy from a stencil does not bring").to_owned(),
        (NotBrought::Control, n) => format!(crate::said!("it holds {n} controls, which a copy from a stencil does not bring"), n = &n),
        (NotBrought::Other, 1) => {
            // i18n: A part is one of the files that together make a drawing or stencil file.
            crate::said!("it refers to a part of the stencil's file that is no picture, which a copy does not bring").to_owned()
        }
        (NotBrought::Other, n) => {
            // i18n: A part is one of the files that together make a drawing or stencil file.
            format!(crate::said!("it refers {n} times to parts of the stencil's file that are no pictures, which a copy does not bring"), n = &n)
        }
        (NotBrought::Outside, 1) => {
            crate::said!("it shows a picture that is kept outside the stencil's file, and DiaCraft does not fetch it").to_owned()
        }
        (NotBrought::Outside, n) => {
            format!(crate::said!("it shows {n} pictures that are kept outside the stencil's file, and DiaCraft does not fetch them"), n = &n)
        }
        (NotBrought::Unreadable, 1) => crate::said!("it shows a picture that is missing from the stencil's file or cannot be read there").to_owned(),
        (NotBrought::Unreadable, n) => {
            format!(crate::said!("it shows {n} pictures that are missing from the stencil's file or cannot be read there"), n = &n)
        }
    }
}

/// The words that say a master's references to parts of the package it came from were left out (`refs::leave_package_for_another`): `whose` is the package's owner ("the stencil's").
pub(crate) fn left_out_words(n: usize, whose: &str) -> String {
    format!(
        crate::said!(
            // i18n: whose = the stencil's | its
            // i18n: A part is one of the files that together make a drawing or stencil file.
            "{n} reference(s) to parts of {whose} file in what the master keeps beside its shapes were left out: the drawing does not have those parts, so they would lead nowhere"
        ),
        n = &n,
        whose = &whose
    )
}
