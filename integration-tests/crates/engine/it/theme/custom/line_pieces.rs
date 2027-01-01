//! The 24 patterns of Custom Line Patterns on a line: a line begins and ends with ink, two pieces meet with no gap and no notch, and a drawing that wears them is the same after it is saved as a
//! `.vsdx`, an `.odg` or a `.diacraft` file and opened again.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::stencil::find_master;
use diacraft_geom::kurbo::Affine;
use diacraft_render::{Renderer, View};
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The 24 patterns, by the end of their ids.
const SHORTS: [&str; 24] = [
    "border",
    "border2",
    "borderx2",
    "center",
    "center2",
    "centerx2",
    "dashdot",
    "dashdot2",
    "dashdotx2",
    "dashed",
    "dashed2",
    "dashedx2",
    "divide",
    "divide2",
    "dividex2",
    "dot",
    "dot2",
    "dotx2",
    "hidden",
    "hidden2",
    "hiddenx2",
    "phantom",
    "phantom2",
    "phantomx2",
];

/// The dots to the inch of a strip of a picture.
const PPI: f64 = 1200.0;

/// Where a line begins, in inches.
const FROM: f64 = 0.5;

/// Draws a level line at `y` from [`FROM`] on, `length` inches long, in the pattern of `short` at `points`.
fn line(s: &mut Session, short: &str, y: f64, length: f64, points: f64) {
    let drawn = run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[FROM, y], [FROM + length, y]]}));
    let master = format!("line-patterns.{short}");
    run(s, "shape.format", json!({"ids": [drawn["id"]], "line": "#000000", "weight": points, "line_pattern_master": master}));
}

/// The length of three pieces of `short` on a line of `points`, in inches: a piece is as many thicknesses long as its master's box is long for its height.
fn three_pieces(short: &str, points: f64) -> f64 {
    let spec = find_master(&format!("line-patterns.{short}")).unwrap();
    3.0 * spec.width / spec.height * points / 72.0
}

/// A strip of the page about the level line at `y`, `high` inches tall and from 0 to `right` inches: `(width, pixels, which of them are dark)`.
fn strip(doc: &Document, y: f64, high: f64, right: f64) -> (usize, Vec<bool>) {
    let to_px = Affine::new([PPI, 0.0, 0.0, -PPI, 0.0, (y + high / 2.0) * PPI]);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a few thousand pixels")]
    let view = View { to_px, width: (right * PPI).ceil() as u32, height: (high * PPI).ceil() as u32 };
    let picture = Renderer::new().render(doc, 1, &view);
    assert!(picture.skipped.is_empty(), "{:?}", picture.skipped);
    let dark = picture.rgba_premul.as_chunks::<4>().0.iter().map(|p| p[0] < 128).collect();
    (picture.width as usize, dark)
}

/// Whether the pixel at (`x` inches, `off` inches above the line) of a strip about `y` is dark.
fn dark_at((width, dark): &(usize, Vec<bool>), high: f64, x: f64, off: f64) -> bool {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the strip, not negative")]
    let (column, row) = ((x * PPI) as usize, ((high / 2.0 - off) * PPI) as usize);
    dark[row * width + column]
}

#[test]
fn a_line_of_three_pieces_has_ink_at_both_ends_and_no_gap_or_notch_where_two_pieces_meet() {
    let (points, mut wrong) = (0.75, Vec::new());
    let thickness = points / 72.0;
    for short in SHORTS {
        let length = three_pieces(short, points);
        let mut s = blank_session();
        line(&mut s, short, 5.0, length, points);
        let high = 8.0 * thickness;
        let picture = strip(s.document().unwrap(), 5.0, high, FROM + length + 0.25);
        // Just inside each end of the line, and on both sides of each place where two pieces meet, across almost all the thickness.
        let mut places = vec![FROM + 0.15 * thickness, FROM + length - 0.15 * thickness];
        for joint in [1.0, 2.0] {
            let at = FROM + joint * length / 3.0;
            places.extend([at - 0.15 * thickness, at, at + 0.15 * thickness]);
        }
        for x in places {
            let missing: Vec<f64> = [-0.35, 0.0, 0.35].into_iter().filter(|off| !dark_at(&picture, high, x, off * thickness)).collect();
            if !missing.is_empty() {
                wrong.push(format!("{short}: no ink at {:.4} in from the start, thicknesses {missing:?} off the line", x - FROM));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_line_of_dashdot_with_room_for_three_pieces_has_three_dots_and_half_a_dash_at_each_end() {
    let points = 3.0;
    let thickness = points / 72.0;
    let length = three_pieces("dashdot", points);
    let mut s = blank_session();
    line(&mut s, "dashdot", 5.0, length, points);
    let high = 8.0 * thickness;
    let (width, dark) = strip(s.document().unwrap(), 5.0, high, FROM + length + 0.25);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the strip, not negative")]
    let row = (high / 2.0 * PPI) as usize * width;
    let mut runs = Vec::new();
    for run in dark[row..row + width].chunk_by(|a, b| a == b) {
        if run[0] {
            runs.push(run.len() as f64 / PPI / thickness);
        }
    }
    // Half a dash, then a dot and a dash by turns, and half a dash at the end.
    assert_eq!(runs.len(), 7, "{runs:?}");
    let (dots, dashes): (Vec<f64>, Vec<f64>) = runs.iter().copied().skip(1).partition(|&run| run < 2.0);
    assert_eq!((dots.len(), dashes.len()), (3, 3), "{runs:?}");
    for whole in &dashes[..2] {
        assert!((whole - (2.0 * runs[0] - 1.0)).abs() < 0.2, "a whole dash is two halves and one cap: {runs:?}");
    }
    assert!((runs[0] - runs[6]).abs() < 0.2, "{runs:?}");
}

#[test]
fn the_ink_of_a_line_with_arrowheads_does_not_stand_out_past_their_tips() {
    let (points, length, mut wrong) = (2.25, 6.0, Vec::new());
    let thickness = points / 72.0;
    for short in ["border", "dashdot", "dashed", "dot", "phantom"] {
        let mut s = blank_session();
        let drawn = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[FROM, 5.0], [FROM + length, 5.0]]}));
        let master = format!("line-patterns.{short}");
        run(
            &mut s,
            "shape.format",
            json!({"ids": [drawn["id"]], "line": "#000000", "weight": points, "begin_arrow": 4, "end_arrow": 4, "line_pattern_master": master}),
        );
        let (width, dark) = strip(s.document().unwrap(), 5.0, 12.0 * thickness, FROM + length + 0.25);
        let inked: Vec<usize> = (0..width).filter(|column| dark.iter().skip(*column).step_by(width).any(|&on| on)).collect();
        let (first, last) = (*inked.first().unwrap() as f64 / PPI, (*inked.last().unwrap() + 1) as f64 / PPI);
        if first < FROM - 0.002 || last > FROM + length + 0.002 {
            wrong.push(format!("{short}: ink from {first:.4} to {last:.4}, the line from {FROM} to {}", FROM + length));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The dark pixels of the whole page at 200 to the inch.
fn page_dark(s: &Session) -> Vec<bool> {
    let doc = s.document().unwrap();
    let picture = Renderer::new().render(doc, 1, &View::fit_page(doc, 1, 200.0).unwrap());
    assert!(picture.skipped.is_empty(), "{:?}", picture.skipped);
    picture.rgba_premul.as_chunks::<4>().0.iter().map(|p| p[0] < 128).collect()
}

/// A page with a line of each of the 24 patterns, three pieces long at most, at `points`.
fn all_patterns(points: f64) -> Session {
    let mut s = blank_session();
    for (k, short) in SHORTS.iter().enumerate() {
        line(&mut s, short, 0.4 + 0.33 * k as f64, 9.0, points);
    }
    s
}

#[test]
fn a_drawing_of_the_24_patterns_saved_in_three_forms_draws_the_same_after_it_is_opened() {
    let s = all_patterns(2.25);
    let first = page_dark(&s);
    let mut wrong = Vec::new();
    let dir = Dir::new();
    let mut s = s;
    for form in ["vsdx", "odg", "diacraft"] {
        let path = dir.path(&format!("lines.{form}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": path}));
        let again = page_dark(&opened);
        let differ = first.iter().zip(&again).filter(|(a, b)| a != b).count();
        if first.len() != again.len() || differ > 0 {
            wrong.push(format!("{form}: {differ} of {} pixels differ", first.len()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Writes to the folder `LINE_PIECES_OUT` names, for a person to look at: a picture of each pattern on straight, closed, bent and short lines at 0.75 and 18 points, the dropped samples,
/// and a `.vsdx` drawing with a line of each pattern at 2.25 and 6 points. Not a test of anything.
#[test]
#[ignore = "writes pictures and a drawing to LINE_PIECES_OUT, for a person to look at"]
fn a_look_at_the_line_pieces() {
    let dir = std::path::PathBuf::from(std::env::var_os("LINE_PIECES_OUT").expect("LINE_PIECES_OUT names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let export = |s: &mut Session, name: &str| {
        run(s, "file.export", json!({"path": dir.join(name).to_str().unwrap()}));
    };
    for short in ["border", "center", "dashdot", "dashed", "divide", "dot", "hidden", "phantom"] {
        for points in [0.75, 2.25, 18.0] {
            let mut s = blank_session();
            line(&mut s, short, 7.5, 9.0, points);
            line(&mut s, short, 6.8, 0.3, points);
            let master = format!("line-patterns.{short}");
            let format = |s: &mut Session, id: &Value| {
                run(s, "shape.format", json!({"ids": [id], "line": "#000000", "weight": points, "line_pattern_master": master}));
            };
            let closed = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.5}));
            run(&mut s, "shape.size", json!({"ids": [closed["id"]], "page": 1, "width": 4.0, "height": 2.5}));
            format(&mut s, &closed["id"]);
            let bent = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[6.0, 2.0], [8.0, 2.0]]}));
            for segment in [[[8.0, 2.0], [8.0, 5.0]], [[8.0, 5.0], [10.0, 6.0]]] {
                run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": segment, "continue": bent["id"]}));
            }
            format(&mut s, &bent["id"]);
            let tipped = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 0.8], [6.0, 0.8]]}));
            format(&mut s, &tipped["id"]);
            run(&mut s, "shape.format", json!({"ids": [tipped["id"]], "begin_arrow": 4, "end_arrow": 4}));
            export(&mut s, &format!("{short}-{points}pt.png"));
        }
    }
    let mut s = blank_session();
    for (k, short) in ["border", "center", "dashdot", "dashed", "divide", "dot", "hidden", "phantom"].iter().enumerate() {
        let id = format!("line-patterns.{short}");
        run(&mut s, "shape.drop", json!({"master": id, "page": 1, "x": 4.0, "y": 0.6 + 0.6 * k as f64}));
    }
    export(&mut s, "dropped-samples.png");
    let mut s = blank_session();
    for (k, short) in SHORTS.iter().enumerate() {
        line(&mut s, short, 0.35 + 0.33 * k as f64, 4.5, 2.25);
        let drawn =
            run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5.5, 0.35 + 0.33 * k as f64], [10.0, 0.35 + 0.33 * k as f64]]}));
        let master = format!("line-patterns.{short}");
        run(&mut s, "shape.format", json!({"ids": [drawn["id"]], "line": "#000000", "weight": 6.0, "line_pattern_master": master}));
    }
    export(&mut s, "lines-2.25-6.png");
    run(&mut s, "file.save_as", json!({"path": dir.join("lines-2.25-6.vsdx").to_str().unwrap()}));
}
