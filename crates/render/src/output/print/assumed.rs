//! The paper of a page that names none, or one with no size in the table (`docs/commands/page.md`): the page setup, Auto Size, the
//! window's page breaks and dialog, and every print ask this one function.

use super::papers::{LETTER, PAPERS};
use super::{Cut, Paper, PrintSetup, Way};

/// How far a side of a page may be from a paper's and still be its side, in inches: a file holds a size rounded.
const SAME_SIZE: f64 = 0.02;

/// The paper of a page of `size` inches: the first paper of the table with that size, either way round, and else US Letter. A page that is several
/// whole sheets of Letter, with the margins and at the scale of `setup`, is those sheets, and is not taken for a paper that is as large.
pub fn assumed_paper((width, height): (f64, f64), setup: &PrintSetup) -> &'static Paper {
    let (short, long) = (width.min(height), width.max(height));
    let same = |p: &&Paper| (p.width.min(p.height) - short).abs() <= SAME_SIZE && (p.width.max(p.height) - long).abs() <= SAME_SIZE;
    match PAPERS.iter().find(same) {
        Some(found) if !several_letter_sheets((width, height), setup) => found,
        _ => &LETTER,
    }
}

/// Whether a page of `size` inches is a whole number of Letter sheets, more than one, held one way or the other.
fn several_letter_sheets((width, height): (f64, f64), setup: &PrintSetup) -> bool {
    let scale = if setup.fit { 1.0 } else { setup.scale_x };
    [(LETTER.width, LETTER.height), (LETTER.height, LETTER.width)].into_iter().any(|sheet| {
        let cut = Cut::new(sheet, setup).usable();
        match (whole_sheets(cut.across, width * scale), whole_sheets(cut.down, height * scale)) {
            (Some(across), Some(down)) => across > 1 || down > 1,
            _ => false,
        }
    })
}

/// The sheets that `way` covers `length` inches with, when that is a whole number of them.
fn whole_sheets(way: Way, length: f64) -> Option<u32> {
    let sheets = u32::try_from(way.sheets(length)).ok()?;
    ((way.covered(sheets) - length).abs() <= SAME_SIZE).then_some(sheets)
}
