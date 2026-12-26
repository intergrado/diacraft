//! Refusals of pictures past a cap.

use std::fmt;

use crate::limits::{self, MAX_INCHES};

/// Marks a sentence that a person reads: the rows of the catalogs are made from these (`cargo xtask i18n`), as from the engine's `said!`.
macro_rules! said {
    ($text:literal) => {
        $text
    };
}

/// Why a picture was refused: a cap of the writer it would pass. [`Refusal::words`] are the spec's.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The file would pass this many bytes.
    Bytes(usize),
    Records,
    Points,
    Saves,
    Clips,
    ClipPoints,
    /// More clips in force at once than a Dual file holds ([`limits::MAX_DUAL_CLIPS`]).
    DualSaves,
    /// More points of the clips in force than a Dual file holds ([`limits::MAX_DUAL_CLIP_POINTS`]).
    DualClipPoints,
    /// The reader of the file would spend more than its caps on it (`limits::READER_POINTS`, `limits::READER_WORK`).
    Reader,
    PictureSide,
    PicturePixels,
    /// The area's width and height in inches.
    Area(f64, f64),
}

impl Refusal {
    /// The words.
    pub fn words(&self) -> String {
        match self {
            Refusal::Bytes(cap) => format!(said!("the EMF picture would pass {cap} bytes"), cap = cap),
            Refusal::Records => {
                format!(said!("the EMF picture would hold more than {records} records"), records = grouped(u64::from(limits::MAX_RECORDS)))
            }
            Refusal::Points => format!(said!("the EMF picture would hold more than {points} points"), points = grouped(limits::MAX_POINTS)),
            Refusal::Saves => format!(said!("the EMF picture would nest more than {saves} clips"), saves = limits::MAX_SAVES),
            Refusal::Clips => format!(said!("the EMF picture would hold more than {clips} clips"), clips = grouped(limits::MAX_CLIPS)),
            Refusal::ClipPoints => {
                format!(said!("a clip of the EMF picture would hold more than {points} points"), points = grouped(limits::MAX_CLIP_POINTS))
            }
            Refusal::DualSaves => format!(said!("the EMF picture would nest more than {saves} clips"), saves = limits::MAX_DUAL_CLIPS),
            Refusal::DualClipPoints => {
                format!(said!("a clip of the EMF picture would hold more than {points} points"), points = grouped(limits::MAX_DUAL_CLIP_POINTS))
            }
            Refusal::Reader => format!(
                said!("the EMF picture would take a reader more than {points} points or {work} units of work"),
                points = grouped(limits::READER_POINTS),
                work = grouped(limits::READER_WORK)
            ),
            Refusal::PictureSide => said!("a picture in the copy is too large for an EMF").to_owned(),
            Refusal::PicturePixels => said!("the pictures in the copy are too large for an EMF").to_owned(),
            Refusal::Area(w, h) => {
                format!(
                    said!("{width} by {height} inches are past the {most} of an EMF picture"),
                    width = inches(*w),
                    height = inches(*h),
                    most = MAX_INCHES
                )
            }
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.words())
    }
}

/// `n` with a comma between each three digits, as the spec writes its caps.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Inches with at most two decimals and no trailing zeros.
fn inches(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_owned()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/refusal/tests.rs"]
mod tests;
