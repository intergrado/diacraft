//! Drawing tools, the dynamic grid and the alignment box: a drawn corner, a line's end and a connector's free end stay where the pointer puts
//! them with the dynamic grid alone on or an alignment box alone on, while a moved box still pulls.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::snap::{Axis, Query, Rect, SnapPage, SnapSettings, Snapped, Subject, Target, Use, snap};
use diacraft_testkit::build::ShapeBuilder;

use super::{page_of, rect};

/// The screen points of an inch at 100%.
const ZOOM: f64 = 96.0;

/// The levels of the shape: its top side, middle and bottom side.
const LEVELS: [f64; 3] = [5.5, 6.0, 6.5];

/// How far off a level the corner of a drawn rectangle is let go, in screen pixels.
const OFFSETS: [f64; 4] = [3.0, 6.0, 10.0, 15.0];

/// A rectangle 2 by 1 inch with its middle at (3, 6), with a drawn outline around its frame.
fn drawn_rectangle() -> ShapeBuilder {
    let (x0, y0, x1, y1) = (2.0, 5.5, 4.0, 6.5);
    let (w, h) = (x1 - x0, y1 - y0);
    let mut shape = rect(1, (x0, y0, x1, y1));
    for (i, (x, y)) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)].iter().enumerate() {
        let row = RowKey::Ix(u32::try_from(i).unwrap());
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        shape = shape.row_type("Geometry", Some(0), row.clone(), kind).row_cell("Geometry", Some(0), row.clone(), "X", &x.to_string()).row_cell(
            "Geometry",
            Some(0),
            row,
            "Y",
            &y.to_string(),
        );
    }
    shape
}

/// A page with the rectangle of [`drawn_rectangle`].
fn document() -> Document {
    page_of(vec![drawn_rectangle()])
}

/// Snap and the dynamic grid on, every other option off.
fn dynamic_grid_only() -> SnapSettings {
    let mut settings = SnapSettings::none();
    settings.snap = true;
    settings.dynamic_grid = true;
    settings
}

fn pixels_to_inches(pixels: f64) -> f64 {
    pixels / ZOOM
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

fn snap_point(doc: &Document, settings: &SnapSettings, at: (f64, f64), using: Use) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    snap(doc, &page, settings, &Query { subject: Subject::Point(at), using, moving: &[], zoom: ZOOM, own_points: &[] })
}

#[test]
fn a_drawn_corner_and_a_connector_end_stay_free_of_the_dynamic_grid_and_no_line_shows() {
    let doc = document();
    let settings = dynamic_grid_only();
    for using in [Use::Place, Use::Connect] {
        for level in LEVELS {
            for pixels in OFFSETS {
                let pointer = (5.5, level - pixels_to_inches(pixels));
                let out = snap_point(&doc, &settings, pointer, using);
                assert!(
                    near(out.dx, 0.0) && near(out.dy, 0.0),
                    "{using:?}, {pixels} pixels below {level}: the corner stays where the pointer was: {out:?}"
                );
                assert!(out.hits.is_empty(), "{using:?}, {pixels} pixels below {level}: no hit: {out:?}");
                assert!(out.marks.is_empty(), "{using:?}, {pixels} pixels below {level}: no line is drawn: {out:?}");
            }
        }
    }
}

#[test]
fn the_end_of_a_level_line_five_pixels_off_the_levels_is_not_pulled() {
    let doc = document();
    let settings = dynamic_grid_only();
    for using in [Use::Place, Use::Connect] {
        for level in LEVELS {
            for side in [-1.0, 1.0] {
                let pointer = (5.5, level + side * pixels_to_inches(5.0));
                let out = snap_point(&doc, &settings, pointer, using);
                assert!(near(out.dx, 0.0) && near(out.dy, 0.0), "{using:?}, 5 pixels off {level}: the end stays where the pointer is: {out:?}");
                assert!(out.hits.is_empty(), "{using:?}, 5 pixels off {level}: no hit: {out:?}");
                assert!(out.marks.is_empty(), "{using:?}, 5 pixels off {level}: no line is drawn: {out:?}");
            }
        }
    }
}

#[test]
fn a_moved_box_still_meets_the_middle_and_an_alignment_box_pulls_no_drawn_corner() {
    let doc = document();
    let settings = dynamic_grid_only();
    let page = SnapPage::read(&doc, 1).unwrap();
    let middle = 6.0 + pixels_to_inches(3.0);
    let (side, x) = (0.4, 5.5);
    let moving = Rect { x0: x - side / 2.0, y0: middle - side / 2.0, x1: x + side / 2.0, y1: middle + side / 2.0 };
    let out = snap(&doc, &page, &settings, &Query { subject: Subject::Box(moving), using: Use::Place, moving: &[], zoom: ZOOM, own_points: &[] });
    assert!(near(out.dy, -pixels_to_inches(3.0)), "the moved box meets the middle at 6: {out:?}");
    assert!(
        out.hits.iter().any(|h| h.axis == Some(Axis::Y) && h.target == Target::Alignment && h.shape == Some(1)),
        "the middle is a hit on the shape: {out:?}"
    );

    let mut aligned = SnapSettings::none();
    aligned.snap = true;
    aligned.alignment_box = true;
    // A drawn corner meets no side or middle of the shape across the page.
    for using in [Use::Place, Use::Connect] {
        for level in LEVELS {
            let pointer = (5.5, level - pixels_to_inches(4.0));
            let out = snap_point(&doc, &aligned, pointer, using);
            assert!(near(out.dx, 0.0) && near(out.dy, 0.0), "{using:?}, 4 pixels below {level}: the corner stays where the pointer was: {out:?}");
            assert!(out.hits.is_empty(), "{using:?}, 4 pixels below {level}: no hit: {out:?}");
            assert!(out.marks.is_empty(), "{using:?}, 4 pixels below {level}: no line is drawn: {out:?}");
        }
    }
}
