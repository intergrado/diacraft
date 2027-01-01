//! The dash pattern of a line: the nearest of the program's own lists, by the marks and gaps in line widths and by the cap.

use diacraft_render::line_pattern_lengths;
use diacraft_svg::read::{NoteKind, ReadError};

use crate::read_support::*;

/// Lines of many widths and lists, as programs write them; the patterns from top to bottom.
const LINES: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"460\" height=\"420\" viewBox=\"0 0 460 420\"><g stroke=\"#000\" fill=\"none\">\
<path d=\"M20 20H440\" stroke-width=\"1\" stroke-dasharray=\"6 4\"/>\
<path d=\"M20 40H440\" stroke-width=\"3\" stroke-dasharray=\"6 4\"/>\
<path d=\"M20 60H440\" stroke-width=\"3\" stroke-dasharray=\"0 6\" stroke-linecap=\"round\"/>\
<path d=\"M20 80H440\" stroke-width=\"0.72\" stroke-dasharray=\"0.72,1.44\" stroke-linecap=\"round\"/>\
<path d=\"M20 100H440\" stroke-width=\"0.72\" stroke-dasharray=\"5.04,3.6\" stroke-linecap=\"round\"/>\
<path d=\"M20 120H440\" stroke-width=\"2\" stroke-dasharray=\"12 4 2 4\"/>\
<path d=\"M20 140H440\" stroke-width=\"2\" stroke-dasharray=\"12 4 2 4 2 4\"/>\
<path d=\"M20 160H440\" stroke-width=\"2\" stroke-dasharray=\"20\"/>\
<path d=\"M20 180H440\" stroke-width=\"2\" stroke-dasharray=\"20 5 5\"/>\
<path d=\"M20 200H440\" stroke-width=\"2\" stroke-dasharray=\"10 10\" stroke-dashoffset=\"10\"/>\
<path d=\"M20 220H440\" stroke-width=\"1\" stroke-dasharray=\"40 10\"/>\
<path d=\"M20 240H440\" stroke-width=\"6\" stroke-dasharray=\"6 6\"/>\
<path d=\"M20 260H440\" stroke-width=\"2\" stroke-dasharray=\"10%\"/>\
<g transform=\"translate(20 280) scale(2)\"><path d=\"M0 0H210\" stroke-width=\"1\" stroke-dasharray=\"6 4\"/></g>\
<rect x=\"20\" y=\"300\" width=\"200\" height=\"40\" stroke-width=\"2\" stroke-dasharray=\"6 4\"/>\
<path d=\"M20 370C100 340 200 420 440 360\" stroke-width=\"2\" stroke-dasharray=\"6 4\"/>\
</g></svg>";

/// The `LinePattern` of a line of a width with dashes and a cap.
fn pattern(width: f64, dashes: &str, cap: &str) -> f64 {
    let s = ok(&drawing(
        5.0,
        1.0,
        &format!(
            "<path d=\"M0 50H400\" fill=\"none\" stroke=\"#000\" stroke-width=\"{width}\" stroke-dasharray=\"{dashes}\" stroke-linecap=\"{cap}\"/>"
        ),
    ));
    num(&top(&s)[0].sheet, "LinePattern")
}

/// A list of line widths as the lengths of a line `width` wide.
fn times(list: &[f64], width: f64) -> String {
    list.iter().map(|d| (d * width).to_string()).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_list_of_line_widths_takes_the_pattern_it_is_nearest_to() {
    let table: [(&[f64], &str, f64); 16] = [
        (&[7.0, 5.0], "round", 2.0),
        (&[1.0, 2.0], "round", 23.0),
        (&[3.0, 3.0], "round", 9.0),
        (&[15.0, 9.0], "round", 16.0),
        (&[0.0, 3.0], "round", 10.0),
        (&[7.0, 5.0], "butt", 2.0),
        (&[3.0, 3.0], "butt", 9.0),
        (&[6.0, 4.0], "butt", 2.0),
        (&[2.0, 1.0], "butt", 23.0),
        (&[8.0, 4.0], "butt", 2.0),
        (&[4.0, 2.0], "butt", 9.0),
        (&[1.0, 2.0], "butt", 10.0),
        (&[1.0, 4.0], "butt", 3.0),
        (&[6.0, 2.0, 1.0, 2.0], "butt", 11.0),
        (&[6.0, 2.0, 1.0, 2.0, 1.0, 2.0], "butt", 12.0),
        (&[2.0, 1.33], "butt", 23.0),
    ];
    for (list, cap, want) in table {
        assert_eq!(pattern(2.0, &times(list, 2.0), cap), want, "{list:?} {cap}");
    }
}

#[test]
fn each_of_the_programs_own_lists_is_read_back_as_itself() {
    for number in 2..=23 {
        let list = line_pattern_lengths(number).expect("a pattern");
        let flat: Vec<f64> = list.iter().enumerate().map(|(i, d)| if i.is_multiple_of(2) { d + 1.0 } else { d - 1.0 }).collect();
        for (cap, own) in [("round", list), ("square", list), ("butt", flat.as_slice())] {
            assert_eq!(pattern(3.0, &times(own, 3.0), cap), number as f64, "{number} {cap}");
        }
    }
}

#[test]
fn the_dashed_lines_of_a_drawing_take_their_patterns() {
    let s = ok(LINES);
    let patterns: Vec<f64> =
        all_shapes(&s.document, s.page).iter().filter(|sh| sh.children.is_empty()).map(|sh| num(&sh.sheet, "LinePattern")).collect();
    assert_eq!(patterns, [2.0, 23.0, 10.0, 23.0, 2.0, 11.0, 12.0, 16.0, 15.0, 2.0, 16.0, 10.0, 16.0, 2.0, 9.0, 9.0]);
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::Dashes), "{:?}", s.notes);
}

#[test]
fn a_list_that_is_a_shorter_one_repeated_is_the_shorter_one() {
    assert_eq!(pattern(1.0, "7 5 7 5", "round"), 2.0);
    assert_eq!(pattern(1.0, "6 4 6 4 6 4 6 4", "butt"), 2.0);
    // A list longer than any of the program's is a dash, dots or both.
    assert_eq!(pattern(1.0, "12 4 1 4 1 4 1 4", "butt"), 4.0);
    assert_eq!(pattern(1.0, "1 4 1 5 1 6 1 7", "butt"), 3.0);
}

#[test]
fn any_dash_list_is_read_or_refused_in_words() {
    // All zeros draw a solid line.
    assert_eq!(pattern(1.0, "0 0 0", "butt"), 1.0);
    // The largest numbers a drawing may hold against the thinnest line.
    for dashes in ["1e9 1e9", "1e9", "1e-300 1e9", "10% 200%", "0 1e9", "1e9 0 0 1e9"] {
        let got = pattern(1e-9, dashes, "butt");
        assert!((2.0..=23.0).contains(&got), "{dashes}: {got}");
    }
    // Past what a number of a drawing may be, and too many of them.
    for dashes in ["1e300 1e300".to_owned(), "1e11%".to_owned(), "1 ".repeat(100_000)] {
        let body = format!("<path d=\"M0 0H9\" stroke=\"#000\" stroke-dasharray=\"{dashes}\"/>");
        assert!(matches!(refused(&drawing(1.0, 1.0, &body)), ReadError::Malformed { .. }), "{}", &dashes[..dashes.len().min(20)]);
    }
}
