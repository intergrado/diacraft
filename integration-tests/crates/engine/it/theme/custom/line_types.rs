//! The 24 patterns of Custom Line Patterns on a line of 95 mm, at 0.75 and 2.25 points: how many pieces it holds, and how long each dash and dot is.

use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The marks of one piece from its beginning with their round ends, as shares of its length, a dot as nothing. The first mark stands half at each end of the piece.
const BORDER: &[f64] = &[0.29, 0.0, 0.29];
const CENTER: &[f64] = &[0.63, 0.13];
const DASHDOT: &[f64] = &[0.52, 0.0];
const DASHED: &[f64] = &[0.69];
const DIVIDE: &[f64] = &[0.41, 0.0, 0.0];
const DOTS: &[f64] = &[0.0, 0.0];
const HIDDEN: &[f64] = &[0.85];
const PHANTOM: &[f64] = &[0.51, 0.11, 0.11];
const PHANTOM_X2: &[f64] = &[0.67, 0.07, 0.07];

/// The 24 patterns.
const PATTERNS: [Pattern; 24] = [
    ("border", (179.39, 1.79), [4.0, 1.0], BORDER),
    ("border2", (90.49, 1.79), [7.0, 2.0], BORDER),
    ("borderx2", (357.19, 1.69), [2.0, 1.0], BORDER),
    ("center", (203.2, 1.59), [3.0, 1.0], CENTER),
    ("center2", (101.6, 1.59), [6.0, 2.0], CENTER),
    ("centerx2", (406.4, 1.59), [1.0, 1.0], CENTER),
    ("dashdot", (101.6, 1.79), [6.0, 2.0], DASHDOT),
    ("dashdot2", (50.8, 1.79), [13.0, 4.0], DASHDOT),
    ("dashdotx2", (203.2, 1.79), [3.0, 1.0], DASHDOT),
    ("dashed", (76.2, 1.59), [7.0, 2.0], DASHED),
    ("dashed2", (38.1, 1.59), [15.0, 5.0], DASHED),
    ("dashedx2", (152.4, 1.59), [4.0, 1.0], DASHED),
    ("divide", (127.0, 1.79), [5.0, 2.0], DIVIDE),
    ("divide2", (63.5, 1.79), [10.0, 3.0], DIVIDE),
    ("dividex2", (254.0, 1.79), [3.0, 1.0], DIVIDE),
    ("dot", (50.8, 1.79), [13.0, 4.0], DOTS),
    ("dot2", (25.4, 1.79), [25.0, 8.0], DOTS),
    ("dotx2", (101.6, 1.79), [6.0, 2.0], DOTS),
    ("hidden", (31.75, 1.59), [18.0, 6.0], HIDDEN),
    ("hidden2", (15.88, 1.59), [36.0, 12.0], HIDDEN),
    ("hiddenx2", (63.5, 1.59), [9.0, 3.0], HIDDEN),
    ("phantom", (254.0, 1.59), [2.0, 1.0], PHANTOM),
    ("phantom2", (127.0, 1.59), [4.0, 1.0], PHANTOM),
    ("phantomx2", (381.0, 1.59), [1.0, 1.0], PHANTOM_X2),
];

/// The two weights of the lines, in points.
const WEIGHTS: [f64; 2] = [0.75, 2.25];

const PPI: f64 = 600.0;
/// How long a line is, in inches: 95 mm, from 1 inch on.
const LENGTH: f64 = 95.0 / 25.4;

/// A pattern: its name, the box of its master in mm, how many pieces the line holds at 0.75 and at 2.25 points, and the marks of a piece.
type Pattern = (&'static str, (f64, f64), [f64; 2], &'static [f64]);

/// The marks of each pattern on a line of `points`, in thicknesses of the line: `(where it begins, how long it is)`. All 24 lines stand on one page, 8.5 inches high.
fn marks_at(points: f64) -> Vec<Vec<(f64, f64)>> {
    let mut s = blank_session();
    let places: Vec<f64> = (0..PATTERNS.len()).map(|k| 0.5 + 0.32 * k as f64).collect();
    for ((name, ..), y) in PATTERNS.iter().zip(&places) {
        let line = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, y], [1.0 + LENGTH, y]]}));
        let master = format!("line-patterns.{name}");
        run(&mut s, "shape.format", json!({"ids": [line["id"]], "line": "#000000", "weight": points, "line_pattern_master": master}));
    }
    let doc = s.document().unwrap();
    let picture = Renderer::new().render(doc, 1, &View::fit_page(doc, 1, PPI).unwrap());
    assert!(picture.skipped.is_empty(), "{:?}", picture.skipped);
    let height = f64::from(picture.height) / PPI;
    assert!(places.iter().all(|y| (0.0..height).contains(y)), "a line is off the page, {height} inches high: {places:?}");
    let thickness = points / 72.0 * PPI;
    let marks = |y: &f64| {
        let row = ((height - y) * PPI) as usize * picture.width as usize;
        let dark: Vec<bool> = (0..picture.width as usize).map(|x| picture.rgba_premul[(row + x) * 4] < 128).collect();
        let (mut at, mut out) = (0, Vec::new());
        for run in dark.chunk_by(|a, b| a == b) {
            if run[0] {
                out.push(((at as f64 - PPI) / thickness, run.len() as f64 / thickness));
            }
            at += run.len();
        }
        out
    };
    places.iter().map(marks).collect()
}

#[test]
fn a_custom_line_pattern_has_the_dashes_and_the_dots_of_its_type_at_both_weights() {
    let mut wrong = Vec::new();
    for (k, points) in WEIGHTS.into_iter().enumerate() {
        let line = LENGTH * 72.0 / points;
        for ((name, size, counts, marks), found) in PATTERNS.iter().zip(marks_at(points)) {
            let pieces = counts[k];
            // A line begins and ends with half a mark, and the halves of two pieces that meet are one mark.
            if found.len() != pieces as usize * marks.len() + 1 {
                wrong.push(format!("{name} at {points}: {} marks, wanted {pieces} times {} and one", found.len(), marks.len()));
                continue;
            }
            // A dot is stretched or squeezed with its piece, and so is a dash between its round ends, which keep their size.
            let (own, stretch) = (size.0 / size.1, line / pieces / (size.0 / size.1));
            for (at, ((_, long), part)) in found.iter().zip(marks.iter().cycle()).enumerate() {
                let end = at == 0 || at + 1 == found.len();
                let wanted = match (*part > 0.0, end) {
                    (true, false) => (part * own - 1.0) * stretch + 1.0,
                    (true, true) => (part * own - 1.0) * stretch / 2.0 + 1.0,
                    (false, false) => stretch,
                    (false, true) => stretch / 2.0,
                };
                if (long - wanted).abs() > 2.0 / (points / 72.0 * PPI) {
                    wrong.push(format!("{name} at {points}: mark {at} is {long:.2} thicknesses long, wanted {wanted:.2}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn no_two_custom_line_patterns_look_the_same_on_a_thin_line() {
    let drawn = marks_at(0.75);
    for (k, marks) in drawn.iter().enumerate() {
        for (other, others) in drawn.iter().enumerate().skip(k + 1) {
            let near = |(a, b): (&(f64, f64), &(f64, f64))| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0;
            let same = marks.len() == others.len() && marks.iter().zip(others).all(near);
            assert!(!same, "{} and {} have the same marks: {marks:?}", PATTERNS[k].0, PATTERNS[other].0);
        }
    }
}

#[test]
fn a_custom_line_pattern_is_written_to_a_drawio_file_as_its_dashes_and_dots() {
    // The marks without their round ends, in line weights: a piece of Dashdot is 56.76 weights long, one of Dashed 47.92.
    let patterns: [(&str, &[f64]); 3] = [("dot", &[0.0, 0.0]), ("dashdot", &[0.52 * 56.76 - 1.0, 0.0]), ("dashed", &[0.69 * 47.92 - 1.0])];
    for (name, marks) in patterns {
        let mut s = blank_session();
        let line = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 5.0], [1.0 + LENGTH, 5.0]]}));
        run(
            &mut s,
            "shape.format",
            json!({"ids": [line["id"]], "line": "#000000", "weight": 1.0, "line_pattern_master": format!("line-patterns.{name}")}),
        );
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({"path": dir.path("line.drawio")}));
        let file = std::fs::read_to_string(dir.path("line.drawio")).unwrap();
        let list = file.split("dashPattern=").nth(1).unwrap_or_else(|| panic!("{name} has no dashes: {file}"));
        let list: Vec<f64> = list.split([';', '"']).next().unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
        assert_eq!(list.len(), marks.len() * 2, "{name}: {list:?}");
        for (found, wanted) in list.iter().step_by(2).zip(marks) {
            assert!((found - wanted).abs() < 0.05, "{name}: {list:?}, wanted the marks {marks:?}");
        }
    }
}
