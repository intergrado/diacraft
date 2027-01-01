//! How many copies of a built-in line pattern stand on a line: the nearest whole number of the pieces that its length holds.

use serde_json::json;

use crate::stencil::signal_lines::pixels;
use crate::{blank_session, run};

/// The page inches of a millimetre.
const MM: f64 = 1.0 / 25.4;

/// The dots of a page inch in the picture that [`pixels`] draws.
const DOTS: f64 = 200.0;

/// The long marks along a level line of `length` millimetres drawn with `pattern` at 0.75 points: the runs of ink at least half as long as the longest. A copy begins and ends with half a long dash, so a
/// line holds one more long mark than it holds copies.
fn long_marks(pattern: &str, length: f64) -> usize {
    let mut s = blank_session();
    let line = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "line", "points": [[0.5, 6.0], [0.5 + length * MM, 6.0]] }));
    run(&mut s, "shape.format", json!({ "ids": [line["id"]], "page": 1, "line_pattern_master": pattern, "weight": 0.75 }));
    let at = pixels(s.document().unwrap());
    let ink = |x: f64| (-2..=2).any(|row| at(x, 6.0 + f64::from(row) / DOTS).iter().map(|&c| u32::from(c)).sum::<u32>() < 384);
    let mut runs = vec![0_u32];
    let mut x = 0.4;
    while x < 0.6 + length * MM {
        if ink(x) {
            if let Some(last) = runs.last_mut() {
                *last += 1;
            }
        } else if runs.last().is_some_and(|&run| run > 0) {
            runs.push(0);
        }
        x += 1.0 / DOTS;
    }
    let longest = runs.iter().copied().max().unwrap_or(0);
    runs.iter().filter(|&&run| run > 0 && 2 * run >= longest).count()
}

#[test]
fn divide_and_phantom_patterns_stand_in_the_nearest_whole_number_of_copies() {
    assert_eq!(long_marks("line-patterns.dividex2", 95.0), 4, "three copies of 31.7 mm");
    assert_eq!(long_marks("line-patterns.phantomx2", 250.0), 5, "four copies of 62.5 mm");
}
