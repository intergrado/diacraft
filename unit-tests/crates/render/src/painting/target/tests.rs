//! The trait's implementations and a line of no length: none of them leaves ink or reaches farther for it. The SVG, PDF and EMF targets have
//! the same test in their own crates, which this crate cannot see.

use std::collections::BTreeSet;
use std::path::Path;

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, Cap, PathEl, Point, Stroke};

use super::*;
use crate::painting::canvas::Canvas;
use crate::painting::effects::black::Blacked;
use crate::painting::effects::gray::Grayed;
use crate::{Op, Recorder};

fn to_px() -> Affine {
    Affine::new([20.0, 0.0, 0.0, -20.0, 0.0, 200.0])
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// A closed piece of one point, a curve whose points are all one, a line onto its own start, and two of the same.
fn nowhere() -> Vec<PathEl> {
    vec![
        PathEl::MoveTo(p(2.0, 8.0)),
        PathEl::ClosePath,
        PathEl::MoveTo(p(4.0, 8.0)),
        PathEl::CurveTo(p(4.0, 8.0), p(4.0, 8.0), p(4.0, 8.0)),
        PathEl::MoveTo(p(6.0, 8.0)),
        PathEl::LineTo(p(6.0, 8.0)),
        PathEl::LineTo(p(6.0, 8.0)),
        PathEl::ClosePath,
    ]
}

/// A triangle that is closed, then a line back onto its start: a piece of no length after a `ClosePath` with no `MoveTo`.
fn drawn() -> Vec<PathEl> {
    vec![PathEl::MoveTo(p(1.0, 1.0)), PathEl::LineTo(p(5.0, 1.0)), PathEl::LineTo(p(5.0, 4.0)), PathEl::ClosePath]
}

fn with_pieces() -> BezPath {
    let mut elements = drawn();
    elements.push(PathEl::LineTo(p(1.0, 1.0)));
    elements.extend(nowhere());
    BezPath::from_vec(elements)
}

fn pen() -> Stroke {
    Stroke::new(0.5).with_caps(Cap::Round)
}

fn black() -> Paint {
    Paint::Solid(Rgba::rgb(0, 0, 0))
}

fn canvas_of(path: &BezPath) -> Vec<u8> {
    let mut canvas = Canvas::new(200, 200, to_px());
    canvas.stroke(path, &pen(), &black());
    canvas.finish()
}

fn gray_of(path: &BezPath) -> Vec<u8> {
    let mut canvas = Canvas::new(200, 200, to_px());
    Grayed::new(&mut canvas).stroke(path, &pen(), &black());
    canvas.finish()
}

fn black_of(path: &BezPath) -> Vec<u8> {
    let mut canvas = Canvas::new(200, 200, to_px());
    Blacked::new(&mut canvas).stroke(path, &pen(), &Paint::Solid(Rgba::rgb(255, 0, 0)));
    canvas.finish()
}

#[track_caller]
fn leaves_no_ink_for_pieces_of_no_length(draw: fn(&BezPath) -> Vec<u8>) {
    assert!(draw(&BezPath::from_vec(nowhere())).iter().all(|&v| v == 0), "a dot");
    let real = draw(&BezPath::from_vec(drawn()));
    assert!(real.iter().any(|&v| v != 0) && draw(&with_pieces()) == real, "the pieces changed the picture");
}

#[test]
fn a_canvas_and_a_grayed_canvas_leave_no_ink_for_pieces_of_no_length() {
    for draw in [canvas_of, gray_of] {
        leaves_no_ink_for_pieces_of_no_length(draw);
    }
}

#[test]
fn a_blacked_canvas_leaves_no_ink_for_pieces_of_no_length() {
    leaves_no_ink_for_pieces_of_no_length(black_of);
    let drawn = BezPath::from_vec(drawn());
    assert_eq!(black_of(&drawn), canvas_of(&drawn), "a red line is the black one");
}

#[test]
fn a_recording_holds_no_piece_of_no_length_and_its_box_does_not_grow() {
    let record = |path: &BezPath| {
        let mut recorder = Recorder::new(200, 200, to_px());
        recorder.stroke(path, &pen(), &black());
        recorder.finish().nodes
    };
    assert!(record(&BezPath::from_vec(nowhere())).is_empty(), "a step for nothing");
    let (real, with) = (record(&BezPath::from_vec(drawn())), record(&with_pieces()));
    assert_eq!((real.len(), with.len()), (1, 1));
    assert_eq!(with[0].bbox, real[0].bbox, "the box reaches to a piece of no length");
    let Op::Stroke { path, .. } = &with[0].op else { panic!("a stroke") };
    assert_eq!(path.elements(), drawn(), "the step holds the pieces that have length");
}

/// The source folders the shipped programs are built from.
fn sources(folder: &Path, found: &mut BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            for line in text.lines().map(str::trim_start).filter(|line| line.starts_with("impl")) {
                if let Some((_, rest)) = line.split_once(" Target for ") {
                    found.insert(rest.chars().take_while(|c| c.is_alphanumeric()).collect());
                }
            }
        }
    }
}

#[test]
fn every_target_is_one_that_a_test_of_a_line_of_no_length_holds() {
    // A target that strokes a path takes the pieces of no length out of it first (`without_points` or `for_stroker`), and gets a test that
    // says so: here for this crate's, in the crate's own for SVG, PDF, EMF and the clipboard picture's box (`Extent`).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = BTreeSet::new();
    for tree in ["crates", "apps"] {
        let Ok(entries) = std::fs::read_dir(root.join(tree)) else { continue };
        for entry in entries.flatten() {
            sources(&entry.path().join("src"), &mut found);
        }
    }
    let held: BTreeSet<String> =
        ["Blacked", "Canvas", "EmfTarget", "Extent", "Grayed", "PdfTarget", "Recorder", "SvgTarget"].into_iter().map(str::to_owned).collect();
    assert_eq!(found, held);
}
