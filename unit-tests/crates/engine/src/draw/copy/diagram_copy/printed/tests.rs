use diacraft_render::print::paper;

use super::*;

const LETTER: Pair = (850.0, 1100.0);

/// The printer paper of a page that names the code `kind`, held the way `way`.
fn setup(kind: Option<u32>, way: Option<Orientation>) -> PaperSetup {
    let known = kind.and_then(paper);
    PaperSetup {
        kind,
        known,
        assumed: known.is_none(),
        width: 8.5,
        height: 11.0,
        orientation: way.unwrap_or(Orientation::Portrait),
        orientation_set: way.is_some(),
    }
}

#[test]
fn the_paper_of_the_file_stays_until_the_page_names_another() {
    let (upright, sideways) = (Some(Orientation::Portrait), Some(Orientation::Landscape));
    for (now, held, want) in [
        (setup(Some(1), upright), LETTER, LETTER),
        // A page that names none is as it was read.
        (setup(None, None), LETTER, LETTER),
        (setup(None, None), (1600.0, 900.0), (1600.0, 900.0)),
        // A code with no size in the table names no paper.
        (setup(Some(256), None), LETTER, LETTER),
        (setup(Some(1), sideways), LETTER, (1100.0, 850.0)),
        (setup(None, upright), (1600.0, 900.0), (900.0, 1600.0)),
        (setup(Some(3), upright), LETTER, (1100.0, 1700.0)),
        (setup(Some(3), None), (1100.0, 850.0), (1700.0, 1100.0)),
        // A size that was no paper, and Letter chosen for it.
        (setup(Some(1), upright), (1600.0, 900.0), LETTER),
        // The file's own px of A4 stay as they are.
        (setup(Some(9), sideways), (1169.0, 827.0), (1169.0, 827.0)),
    ] {
        assert_eq!(paper_now(&now, held), want, "{now:?} for {held:?}");
    }
}

#[test]
fn a_page_is_whole_sheets_within_half_a_pixel() {
    for (size, want) in [
        (LETTER, true),
        ((1700.0, 1100.0), true),
        ((2550.4, 2199.7), true),
        ((1651.0, 1100.0), false),
        ((850.0, 1000.0), false),
        // Less than a sheet is none, however near to nothing.
        ((0.1, 1100.0), false),
    ] {
        assert_eq!(whole_sheets(size, LETTER), want, "{size:?}");
    }
}

#[test]
fn a_page_takes_the_sheets_that_cover_it() {
    for (length, want) in [(850.0, 1.0), (850.4, 1.0), (852.0, 2.0), (1700.0, 2.0), (1650.0, 2.0), (1.0, 1.0), (0.0, 1.0)] {
        assert_eq!(sheets(length, 850.0), want, "{length}");
    }
}
