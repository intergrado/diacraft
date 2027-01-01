//! The ducts of HVAC Ductwork whose connection points stand where the stencil page has them at true size (
//! the table "The places at true size" and vector), and whose figures are drawn so that the points stand on them.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::test_support::former_identities;
use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

const PLACES: [Places; 6] = [
    ("hvac-ductwork.junction", &[(0.0, 0.5), (0.854, -0.884), (1.0, 0.5)], &[(0.0, 0.5), (0.854, -0.884), (1.0, 0.5)]),
    ("hvac-ductwork.miter-bend", &[(0.25, 0.0), (1.0, 0.75)], &[(0.25, 0.0), (1.0, 0.75)]),
    ("hvac-ductwork.offset-transition", &[(0.0, 0.5), (1.0, 0.333)], &[(0.0, 0.5), (1.0, 0.292)]),
    ("hvac-ductwork.tee-junction", &[(0.0, 0.5), (1.75, 1.25), (1.375, -0.125)], &[(0.0, 0.5), (2.0, 1.25), (1.5, -0.125)]),
    ("hvac-ductwork.vav-box", &[(0.0, 0.573), (1.0, 0.382)], &[(0.0, 0.586), (1.0, 0.414)]),
    (
        "hvac-ductwork.y-junction",
        &[(0.0, 0.5), (1.079, -0.325), (1.0, 0.5), (1.079, 1.325)],
        &[(0.0, 0.5), (1.118, -0.384), (1.0, 0.5), (1.118, 1.384)],
    ),
];

const CORNERS: [Corners; 12] = [
    ("hvac-ductwork.junction", "metric", &[(0.217157, 0.0), (0.712132, -1.237437), (0.994975, -0.53033), (0.782843, 0.0), (1.0, 1.0), (0.0, 1.0)]),
    ("hvac-ductwork.junction", "us", &[(0.217157, 0.0), (0.712132, -1.237437), (0.994975, -0.53033), (0.782843, 0.0), (1.0, 1.0), (0.0, 1.0)]),
    ("hvac-ductwork.miter-bend", "metric", &[(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)]),
    ("hvac-ductwork.miter-bend", "us", &[(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)]),
    ("hvac-ductwork.offset-transition", "metric", &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.666667), (0.0, 1.0)]),
    ("hvac-ductwork.offset-transition", "us", &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.583333), (0.0, 1.0)]),
    (
        "hvac-ductwork.tee-junction",
        "metric",
        &[(1.125, -0.125), (1.625, -0.125), (1.25, 1.25), (2.25, 1.25), (1.567727, 0.136364), (1.0, 0.0), (1.0, 1.0)],
    ),
    (
        "hvac-ductwork.tee-junction",
        "us",
        &[(1.166667, -0.125), (1.833333, -0.125), (1.333333, 1.25), (2.666667, 1.25), (1.756969, 0.136364), (1.0, 0.0), (1.0, 1.0)],
    ),
    (
        "hvac-ductwork.vav-box",
        "metric",
        &[
            (0.1, 0.1),
            (0.9, 1.0),
            (0.0, 0.3),
            (0.0, 0.845455),
            (1.0, 0.2),
            (1.0, 0.563636),
            (0.0, 0.2),
            (0.1, 0.2),
            (0.5, 0.1),
            (0.6, 0.0),
            (1.0, 0.0),
        ],
    ),
    (
        "hvac-ductwork.vav-box",
        "us",
        &[
            (0.1, 0.1),
            (0.9, 1.0),
            (0.0, 0.3),
            (0.0, 0.871429),
            (1.0, 0.2),
            (1.0, 0.628571),
            (0.0, 0.2),
            (0.1, 0.2),
            (0.5, 0.1),
            (0.6, 0.0),
            (1.0, 0.0),
        ],
    ),
    ("hvac-ductwork.y-junction", "metric", &[(0.842865, -0.678511), (1.31427, 0.028595), (1.31427, 0.971405), (0.842865, 1.678511), (1.0, 0.5)]),
    ("hvac-ductwork.y-junction", "us", &[(0.882149, -0.737437), (1.353553, -0.03033), (1.353553, 1.03033), (0.882149, 1.737437), (1.0, 0.5)]),
];

/// A master, the places of its connection points on a metric page and those on a US page, as shares of the box from its lower left corner.
type Places = (&'static str, &'static [(f64, f64)], &'static [(f64, f64)]);

/// A master, its unit, and corners of its figure: the outline of each duct as the spec gives it, in shares of the box.
type Corners = (&'static str, &'static str, &'static [(f64, f64)]);

/// The scale of the stencil's own page in `units`: 1:100 in millimetres, an eighth of an inch to the foot in inches.
fn own(units: &str) -> (f64, &'static str, f64) {
    if units == "us" { (0.125, "in", 12.0) } else { (1.0, "mm", 100.0) }
}

/// Drops `master` on a new drawing of `units` at the stencil's scale, or on a blank page where `scaled` is false, its middle at (4, 5) inches of paper.
fn drop_in(master: &str, units: &str, scaled: bool) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    if scaled {
        let (paper, unit, drawing) = own(units);
        run(&mut s, "page.scale", json!({ "page": 1, "paper": paper, "paper_unit": unit, "drawing": drawing, "drawing_unit": unit }));
    }
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The width and height of the box.
fn frame(d: &Dropped) -> (f64, f64) {
    (d.number(None, "Width"), d.number(None, "Height"))
}

/// The places of the connection points, as shares of the box.
fn points(d: &Dropped) -> Vec<(f64, f64)> {
    let (w, h) = frame(d);
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap());
    let mut places = Vec::new();
    for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let number =
                |name: &str| worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", key.ix, row.key.clone(), name)).unwrap_or(f64::NAN);
            places.push((number("X") / w, number("Y") / h));
        }
    }
    places
}

fn assert_places(d: &Dropped, want: &[(f64, f64)], near: f64, what: &str) {
    let got = points(d);
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (n, (got, want)) in got.iter().zip(want).enumerate() {
        assert!((got.0 - want.0).abs() <= near && (got.1 - want.1).abs() <= near, "{what}: point {} is {got:?}, not {want:?}", n + 1);
    }
}

/// The places of the points of the master of `row` in `units`.
fn wanted(row: &Places, units: &str) -> &'static [(f64, f64)] {
    if units == "us" { row.2 } else { row.1 }
}

#[test]
fn each_duct_has_its_points_where_the_page_has_them_at_every_scale() {
    for row in &PLACES {
        for units in ["metric", "us"] {
            for scaled in [true, false] {
                let d = drop_in(row.0, units, scaled);
                assert_places(&d, wanted(row, units), 1e-6, &format!("{} {units} scaled {scaled}", row.0));
            }
        }
    }
}

#[test]
fn the_points_of_a_duct_stay_through_a_save_in_every_format() {
    for row in &PLACES {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{} {units} {name}", row.0);
                let dir = Dir::new();
                let mut made = drop_in(row.0, units, true);
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                let read = Dropped { s, id };
                assert_places(&read, wanted(row, units), 1e-3, &what);
            }
        }
    }
}

/// How far `point` lies from the nearest drawn sample, as a share of the longer side of the box.
fn apart(pieces: &[Piece], point: (f64, f64), (w, h): (f64, f64)) -> f64 {
    let nearest = |p: &Point| ((p.x - point.0) * w).hypot((p.y - point.1) * h);
    pieces.iter().flat_map(|piece| piece.points.iter()).map(nearest).fold(f64::INFINITY, f64::min) / w.max(h)
}

#[test]
fn each_point_of_a_duct_stands_on_what_it_draws() {
    for row in &PLACES {
        for units in ["metric", "us"] {
            let d = drop_in(row.0, units, true);
            let (w, h) = frame(&d);
            let pieces = d.pieces();
            for (n, &point) in wanted(row, units).iter().enumerate() {
                let off = apart(&pieces, point, (w, h));
                assert!(off <= 0.001, "{} {units}: point {} {point:?} is {off} of the longer side from the drawing", row.0, n + 1);
            }
        }
    }
}

#[test]
fn the_figure_of_a_duct_has_the_corners_of_its_legs_and_openings() {
    for (master, units, corners) in &CORNERS {
        let d = drop_in(master, units, true);
        let (w, h) = frame(&d);
        let pieces = d.pieces();
        for &corner in corners.iter() {
            let off = apart(&pieces, corner, (w, h));
            assert!(off <= 0.001, "{master} {units}: the corner {corner:?} is {off} of the longer side from the drawing");
        }
    }
}

/// The place of the end `name` of the shape `id` on the page, and whether the shape is glued.
fn end(d: &Dropped, id: u32, name: &str) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: String| worked.number_at(&res, &sheet, &CellAddr::direct(&cell)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == id);
    (Point::new(number(format!("{name}X")), number(format!("{name}Y"))), glued)
}

/// Holds the begin of the line `line` on connection point `n` (from 0) of the dropped duct.
fn assert_on_point(d: &Dropped, line: u32, n: usize, what: &str) {
    let (x, y) = points(d)[n];
    let want = d.to_page() * Point::new(x, y);
    let (got, glued) = end(d, line, "Begin");
    assert!(glued && got.distance(want) < 1e-4, "{what}: the line begins at {got:?}, the point is at {want:?}, glued {glued}");
}

#[test]
fn a_line_glued_to_a_duct_point_stays_there_when_the_duct_moves_turns_and_flips() {
    for row in &PLACES {
        for units in ["metric", "us"] {
            let mut d = drop_in(row.0, units, true);
            let id = d.id;
            for n in 0..wanted(row, units).len() {
                let what = format!("{} {units} point {}", row.0, n + 1);
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                assert_on_point(&d, line, n, &what);
                d.command("shape.move", json!({ "page": 1, "ids": [id], "dx": 0.5, "dy": -0.25 }));
                assert_on_point(&d, line, n, &format!("{what} moved"));
                d.command("shape.rotate", json!({ "ids": [id], "by": 35.0 }));
                assert_on_point(&d, line, n, &format!("{what} turned"));
                d.command("shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
                assert_on_point(&d, line, n, &format!("{what} flipped"));
            }
        }
    }
}

/// The `BaseID` of the master of the dropped shape.
fn base_id(d: &Dropped) -> String {
    let doc = d.s.document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    master.raw.get("BaseID").unwrap_or("").to_owned()
}

#[test]
fn the_offset_transition_writes_the_next_identity_of_its_stencil() {
    let d = drop_in("hvac-ductwork.offset-transition", "metric", true);
    assert_eq!(base_id(&d), "{D1AC038E-0000-4000-8000-000000000024}");
    assert_eq!(former_identities::known("{D1AC038E-0000-4000-8000-000000000010}"), Some("hvac-ductwork.offset-transition"));
}

/// The place of the handle `row` of the dropped shape, as shares of its box.
fn handle(d: &mut Dropped, row: &str) -> (f64, f64) {
    let (w, h) = frame(d);
    let mut number = |name: String| d.command("sheet.cell", json!({ "page": 1, "id": d.id, "cell": name }))["value"].as_f64().unwrap_or(f64::NAN);
    (number(format!("Controls.{row}")) / w, number(format!("Controls.{row}.Y")) / h)
}

#[test]
fn the_width_handle_of_the_offset_transition_stands_on_the_upper_corner_of_its_end() {
    let mut d = drop_in("hvac-ductwork.offset-transition", "metric", true);
    let got = handle(&mut d, "Row_3");
    assert!((got.0 - 1.0).abs() < 1e-6 && (got.1 - 0.666667).abs() < 1e-6, "{got:?}");
}

#[test]
fn the_miter_bend_drops_flipped_top_to_bottom() {
    for units in ["metric", "us"] {
        let d = drop_in("hvac-ductwork.miter-bend", units, true);
        let (w, h) = frame(&d);
        assert_eq!((d.number(None, "FlipX"), d.number(None, "FlipY")), (0.0, 1.0), "{units}");
        let centre = d.to_page() * Point::new(0.5, 0.5);
        let first = d.to_page() * Point::new(0.25, 0.0) - centre;
        let second = d.to_page() * Point::new(1.0, 0.75) - centre;
        assert!((first.x + 0.25 * w).abs() < 1e-6 && (first.y - 0.5 * h).abs() < 1e-6, "{units}: the first point is {first:?} from the middle");
        assert!((second.x - 0.5 * w).abs() < 1e-6 && (second.y + 0.25 * h).abs() < 1e-6, "{units}: the second point is {second:?} from the middle");
    }
}

#[test]
fn a_miter_bend_keeps_its_flip_through_a_save_in_every_format() {
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        let dir = Dir::new();
        let mut made = drop_in("hvac-ductwork.miter-bend", "metric", true);
        run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": dir.path(name) }));
        let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
        assert_eq!(Dropped { s, id }.number(None, "FlipY"), 1.0, "{name}");
    }
}
