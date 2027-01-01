//! A line of an opened drawing that is no plain line any more, saved: no save writes a line that is not there, and none leaves in silence what its element cannot say. The drawings are written by hand
//! from the standard, and every edit is a command of the program.

use diacraft_odg::Say;

use crate::support::line_edits::{ENDS, Edit, NEAR, drawing, edited, line, off_the_session};
use Edit::{Add, Bend, Cell, Close, DrawOn, Move, Save, Shift, Turn, Undo};

/// The edits that make a line of a figure: a point more, a line drawn on, an area, and a bent one.
const FIGURES: [&[Edit]; 7] = [
    &[Add],
    &[Add, Move(2, 9.0, 2.0)],
    &[DrawOn],
    &[Add, Move(2, 9.0, 2.0), Close],
    &[DrawOn, Close, Shift],
    &[Add, Move(2, 9.0, 2.0), Turn],
    &[Bend],
];

/// Whether the drawing was saved. A refusal must be in the words for an outline that its element cannot follow, and leave the file as it was.
fn is_saved(bytes: &[u8], edits: &[Edit]) -> bool {
    is_saved_or_refused_for(&[Say::OutlineKind], bytes, edits)
}

/// Whether the drawing was saved. A refusal must be in the words of one of `reasons`, and leave the file as it was.
fn is_saved_or_refused_for(reasons: &[Say], bytes: &[u8], edits: &[Edit]) -> bool {
    let mut file = edited(bytes, "l", edits);
    let before = file.bytes().unwrap();
    match file.run("file.save", &serde_json::json!({})) {
        Ok(_) => {
            let (elsewhere, here) = off_the_session(&file, "l");
            assert!(elsewhere <= NEAR, "{edits:?}: another program has it {elsewhere} cm off");
            assert!(here <= NEAR, "{edits:?}: it is read {here} cm off");
            true
        }
        Err(words) => {
            assert!(reasons.iter().any(|say| words.contains(say.words())), "{edits:?}: {words}");
            assert!(file.bytes().unwrap() == before, "{edits:?}: a refused save wrote the file");
            false
        }
    }
}

/// The element of a line says its two ends and nothing else. A line that gained a point has no ends, and was written as a dot in the corner of the page; one that was bent was written straight.
#[test]
fn a_line_that_became_a_figure_is_saved_as_it_or_refused_in_words() {
    let plain = drawing(&line("plain", ENDS, "")).bytes();
    for edits in FIGURES {
        is_saved(&plain, edits);
    }
}

/// The points of a polygon, and those of a polyline of more than two, are on the steps of their view box: a point between two steps and a curve are refused in words, and a point on a step is saved.
#[test]
fn a_figure_with_a_point_more_is_saved_as_it_or_refused_in_words() {
    let frame = r#"svg:x="3cm" svg:y="3cm" svg:width="8cm" svg:height="5cm" svg:viewBox="0 0 8000 5000""#;
    let edits: [&[Edit]; 4] = [&[Add], &[Add, Move(2, 9.0, 2.0)], &[Add, Turn], &[Bend]];
    for says in [r#"polygon draw:points="0,0 8000,5000 8000,0""#, r#"polyline draw:points="0,0 8000,5000 8000,0""#] {
        let figure = drawing(&format!(r#"<draw:{says} draw:style-name="plain" draw:name="l" {frame}/>"#)).bytes();
        let saved = edits.map(|edits| is_saved_or_refused_for(&[Say::OutlineKind, Say::OutlineRows], &figure, edits));
        assert!(saved[0] && !saved[3], "{says}: {saved:?}");
    }
}

/// An arc with a fill is an open outline that is filled, which no element for a line says, and a line that is not drawn is none.
#[test]
fn a_line_that_no_element_can_show_is_refused_in_words() {
    let filled = drawing(&line("filled", ENDS, "")).bytes();
    assert!(!is_saved(&filled, &[Bend]));
    let plain = drawing(&line("plain", ENDS, "")).bytes();
    for flag in ["Geometry1.NoLine", "Geometry1.NoShow"] {
        assert!(!is_saved(&plain, &[Cell(flag, "TRUE")]), "{flag}");
    }
}

/// A line whose end is dragged, one that another formula draws the same way, and one that a figure was made of and undone, stay lines.
#[test]
fn a_line_that_is_one_still_is_saved() {
    let plain = drawing(&line("plain", ENDS, "")).bytes();
    let still: [&[Edit]; 4] =
        [&[Move(2, 13.0, 6.0)], &[Cell("Geometry1.X2", "Width")], &[Add, Move(2, 9.0, 2.0), Undo(2)], &[Bend, Undo(1), Save, Shift]];
    for edits in still {
        assert!(is_saved(&plain, edits), "{edits:?}");
    }
}
