//! A line whose largest character is no letter: the blanks at its end, the break that ends it and the mark at the end of the text make it as high as a
//! letter of their size does, and its baseline follows. In a block that measures its lines by the font they do not.

use diacraft_fonts::FontDb;
use diacraft_text::{BlockFormat, Laid, ParaFormat, Run, lay_out};

use crate::{baselines, cf, close, em_db, left, pt, run};

/// The height of every block here, inches.
const TALL: f64 = 3.0;

/// The runs `text`, each with its size in points, in the face `Em`.
fn runs(text: &[(&str, f64)]) -> Vec<Run> {
    text.iter().map(|(words, size)| run(words, &cf("Em", *size), &left())).collect()
}

/// A block with no margins and its text at the top.
fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(TALL), ..BlockFormat::default() }
}

/// How far each baseline is under the top of [`block`], points.
fn depths(laid: &Laid) -> Vec<f64> {
    baselines(laid).iter().map(|y| (TALL - y) * 72.0).collect()
}

/// `text` in a block with room for `letters` letters of 12 points.
fn laid(text: &[(&str, f64)], letters: f64, block: &BlockFormat, db: &FontDb) -> Laid {
    lay_out(&runs(text), block, Some(pt(12.0 * letters)), db)
}

#[track_caller]
fn at(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{got:?}: wanted {want:?}");
    for (got, want) in got.iter().zip(want) {
        close(*got, *want);
    }
}

#[test]
fn the_first_baseline_is_three_quarters_down_a_line_whose_break_is_the_largest() {
    let db = em_db();
    for end in ["\n", "\u{2028}"] {
        // The first line is 28.8 points high and the second 14.4: by the letters alone they stand at 10.8 and 25.2.
        at(&depths(&laid(&[("one", 12.0), (end, 24.0), ("two\n", 12.0)], 12.0, &block(), &db)), &[21.6, 39.6]);
    }
}

#[test]
fn a_blank_at_which_a_line_wraps_counts_on_the_line_it_ends_and_not_on_the_next() {
    let laid = laid(&[("aaa", 12.0), (" ", 24.0), ("bbb\n", 12.0)], 4.0, &block(), &em_db());
    at(&depths(&laid), &[21.6, 39.6]);
}

#[test]
fn the_mark_at_the_end_of_the_text_counts_on_the_last_line_alone() {
    let db = em_db();
    at(&depths(&laid(&[("aaa bbb", 12.0), ("\n", 24.0)], 4.0, &block(), &db)), &[10.8, 36.0]);
    // Text in the middle of its block goes down by a quarter of what the line is higher.
    let middle = BlockFormat { vertical_align: 1, ..block() };
    let of = |mark: f64| depths(&laid(&[("one", 12.0), ("\n", mark)], 12.0, &middle, &db))[0];
    close(of(24.0) - of(12.0), 14.4 / 4.0);
}

#[test]
fn a_column_of_text_that_runs_down_is_as_wide_as_its_largest_character() {
    let down = BlockFormat { text_direction: 1, ..block() };
    let laid = laid(&[("one", 12.0), ("\n", 24.0), ("two\n", 12.0)], 12.0, &down, &em_db());
    close(laid.size.width, pt(43.2));
}

#[test]
fn a_line_that_is_measured_by_its_font_does_not_count_its_break() {
    let (db, by_font) = (em_db(), BlockFormat { font_lines: true, ..block() });
    let single = ParaFormat { sp_line: -1.0, ..left() };
    let of = |size: f64| {
        let runs = [
            run("one", &cf("Em", 12.0), &single),
            run("\n", &cf("Em", size), &single),
            run("two", &cf("Em", 12.0), &single),
            run("\n", &cf("Em", size), &single),
        ];
        depths(&lay_out(&runs, &by_font, Some(2.0), &db))
    };
    at(&of(24.0), &of(12.0));
}

#[test]
fn a_raised_break_is_as_wide_as_a_raised_space() {
    // A face that says nothing of raised letters draws them at 65 percent. In `Em` a space is as wide as its size.
    for (pos, share) in [(0, 1.0), (1, 0.65)] {
        for end in ["\n", "\u{2028}"] {
            let raised = diacraft_text::CharFormat { pos, ..cf("Em", 24.0) };
            let runs = [run("one", &cf("Em", 12.0), &left()), run(end, &raised, &left()), run("a\n", &cf("Em", 12.0), &left())];
            let laid = lay_out(&runs, &block(), None, &em_db());
            close(laid.reach, pt(36.0));
            close(laid.behind, pt(24.0 * share));
        }
    }
}

#[test]
fn a_face_that_only_a_break_names_is_not_missed() {
    let runs = [run("one", &cf("Em", 12.0), &left()), run("\n", &cf("Nowhere", 12.0), &left())];
    let laid = lay_out(&runs, &block(), None, &em_db());
    assert_eq!(laid.notes, Vec::new());
}
