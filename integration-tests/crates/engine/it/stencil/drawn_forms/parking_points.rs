//! The connection points and figures of the car park and road masters of both stencils of Parking and Roads. A point stands where the page of its stencil
//! has it at true size, as a share of the shape's size (the table "The places at true size" and row M7
//! of for the others), and the curbs are drawn through theirs (the outlines).

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

/// How near a place comes, as a share of the box: the table's places have three figures.
const NEAR: f64 = 1.0e-3;
/// The sample points of one segment of a drawn piece, as [`Dropped::pieces`] gives them.
const SAMPLES: usize = 129;

const STALL_1: Shares = &[(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0), (0.609, 0.0), (0.391, 1.0)];
const CLASSIC_STALL_1: Shares = &[(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0), (0.538, 0.0), (0.391, 1.0)];
const STALL_2: Shares = &[(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.584, 1.0), (1.0, 1.0), (0.0, 0.0), (0.416, 0.0)];
const RADIAL_1: Shares = &[(0.0, 0.0), (0.0, 1.0), (2.323, 0.903), (2.899, -0.175)];
const RADIAL_1_US: Shares = &[(0.0, 0.0), (0.0, 1.0), (3.448, 0.792), (2.972, -0.179)];
const RADIAL_2: Shares = &[(0.0, 0.0), (0.0, 1.0), (2.956, -0.112), (4.139, 0.844), (2.956, -0.112), (3.465, 0.891)];
const CLASSIC_RADIAL_2: Shares = &[(0.0, 0.0), (0.0, 1.0), (3.273, -0.138), (4.582, 0.807), (2.956, -0.112), (4.582, 0.807)];
const RADIAL_2_US: Shares = &[(0.0, 0.0), (0.0, 1.0), (3.304, -0.133), (4.562, 0.816), (2.96, -0.106), (4.562, 0.816)];
const CENTER: Shares = &[(0.0, 0.0), (1.0, 0.0)];
const END: Shares = &[(1.0, 1.0)];
const CURB: Shares = &[(1.0, 0.0), (0.0, 1.0)];
const CLASSIC_CURB: Shares = &[(0.0, 1.0), (1.0, 0.0)];
const ROAD: Shares = &[(0.0, 1.0), (0.445, 1.0), (1.0, 0.0), (1.0, 0.445)];
const ROAD_US: Shares = &[(0.0, 1.0), (0.444, 1.0), (1.0, 0.0), (1.0, 0.444)];
const CROSSING: Shares = &[(1.0, 1.82), (1.82, 1.0), (0.0, 1.82), (-0.82, 1.0), (-0.82, 0.0), (0.0, -0.82), (1.0, -0.82), (1.82, 0.0)];
const CROSSING_US: Shares = &[(1.0, 1.75), (1.75, 1.0), (0.0, 1.75), (-0.75, 1.0), (-0.75, 0.0), (0.0, -0.75), (1.0, -0.75), (1.75, 0.0)];

const PLACES: [Places; 17] = [
    ("parking-roads.radial-strip-1", RADIAL_1, RADIAL_1_US),
    ("parking-roads.radial-strip-2", RADIAL_2, RADIAL_2_US),
    ("parking-roads.parking-stall-1", STALL_1, STALL_1),
    ("parking-roads.parking-stall-2", STALL_2, STALL_2),
    ("parking-roads.center-island-1", CENTER, CENTER),
    ("parking-roads.end-island-1", END, END),
    ("parking-roads.corner-curb-1", CURB, CURB),
    ("parking-roads.curb-with-ramp", CURB, CURB),
    ("parking-roads.curved-road", ROAD, ROAD_US),
    ("parking-roads.intersection", CROSSING, CROSSING_US),
    ("parking-roads-classic.radial-strip-2", CLASSIC_RADIAL_2, RADIAL_2_US),
    ("parking-roads-classic.parking-stall-1", CLASSIC_STALL_1, CLASSIC_STALL_1),
    ("parking-roads-classic.parking-stall-2", STALL_2, STALL_2),
    ("parking-roads-classic.center-island-1", CENTER, CENTER),
    ("parking-roads-classic.end-island-1", END, END),
    ("parking-roads-classic.corner-curb-1", CLASSIC_CURB, CLASSIC_CURB),
    ("parking-roads-classic.curb-with-ramp", CLASSIC_CURB, CLASSIC_CURB),
];

/// The masters whose figure is drawn through their points.
const THROUGH: [&str; 10] = [
    "parking-roads.center-island-1",
    "parking-roads.end-island-1",
    "parking-roads.corner-curb-1",
    "parking-roads.curb-with-ramp",
    "parking-roads.curved-road",
    "parking-roads.intersection",
    "parking-roads-classic.center-island-1",
    "parking-roads-classic.end-island-1",
    "parking-roads-classic.corner-curb-1",
    "parking-roads-classic.curb-with-ramp",
];

/// Places of connection points, in shares of the box.
type Shares = &'static [(f64, f64)];

/// A master, the places of its connection points on a metric page and those on a US page.
type Places = (&'static str, Shares, Shares);

/// The corners of the band of a curb and the middles of its two arcs and of its two ends, in shares of the box: `centre` the middle of the arcs, `inner`
/// the place of the inner edge.
fn band(centre: f64, inner: f64) -> Vec<(f64, f64)> {
    let k = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
    let outer_middle = centre * k;
    let inner_middle = centre - (centre - inner) * std::f64::consts::FRAC_1_SQRT_2;
    vec![
        (0.0, 1.0),
        (0.0, centre),
        (outer_middle, outer_middle),
        (centre, 0.0),
        (1.0, 0.0),
        (1.0, inner),
        (centre, inner),
        (inner_middle, inner_middle),
        (inner, centre),
        (inner, 1.0),
        (inner / 2.0, 1.0),
        (1.0, inner / 2.0),
    ]
}

/// Drops `master` on a new drawing of `units`, on a blank page or on one at the stencil's own scale, its middle at (4, 5) inches of paper.
pub(super) fn drop_in(master: &str, units: &str, scaled: bool) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    if scaled {
        let (unit, drawing) = if units == "us" { ("in", 480.0) } else { ("mm", 500.0) };
        run(&mut s, "page.scale", json!({ "page": 1, "paper": 1.0, "paper_unit": unit, "drawing": drawing, "drawing_unit": unit }));
    }
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The width and height of the box and the number of connection points of the shape.
pub(super) fn frame(d: &Dropped) -> (f64, f64, usize) {
    let doc = d.s.document().unwrap();
    let res = Resolver::new(doc);
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let sheet = SheetRef::Shape(at);
    let count = res
        .effective_sections(&sheet, "Connection")
        .unwrap_or_default()
        .iter()
        .map(|key| res.effective_rows(&sheet, key).map_or(0, |rows| rows.len()))
        .sum();
    (d.number(None, "Width"), d.number(None, "Height"), count)
}

/// The places of the connection points, as shares of the box, in the order of their rows.
pub(super) fn points(d: &Dropped) -> Vec<(f64, f64)> {
    let (w, h, _) = frame(d);
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let sheet = SheetRef::Shape(at);
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let number = |name: &str| {
                let addr = CellAddr::in_row("Connection", key.ix, row.key.clone(), name);
                worked.number_at(&res, &sheet, &addr).unwrap_or(f64::NAN)
            };
            out.push((number("X") / w, number("Y") / h));
        }
    }
    out
}

fn assert_places(d: &Dropped, want: Shares, what: &str) {
    let got = points(d);
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (n, (got, want)) in got.iter().zip(want).enumerate() {
        assert!((got.0 - want.0).abs() <= NEAR && (got.1 - want.1).abs() <= NEAR, "{what}: point {} is {got:?}, not {want:?}", n + 1);
    }
}

fn wanted(row: &Places, units: &str) -> Shares {
    if units == "us" { row.2 } else { row.1 }
}

/// How far `point` lies from the nearest drawn line, as a share of the longer side of the box.
fn apart(pieces: &[Piece], (x, y): (f64, f64), (w, h): (f64, f64)) -> f64 {
    let place = |p: &Point| (p.x * w, p.y * h);
    let (px, py) = (x * w, y * h);
    let to_segment = |a: (f64, f64), b: (f64, f64)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let t = if length > 0.0 { (((px - a.0) * dx + (py - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
        (a.0 + t * dx - px).hypot(a.1 + t * dy - py)
    };
    let mut least = f64::INFINITY;
    for piece in pieces {
        for segment in piece.points.chunks(SAMPLES) {
            for pair in segment.windows(2) {
                if let [a, b] = pair {
                    least = least.min(to_segment(place(a), place(b)));
                }
            }
        }
    }
    least / w.max(h)
}

fn assert_drawn_through(d: &Dropped, places: &[(f64, f64)], what: &str) {
    let (w, h, _) = frame(d);
    let pieces = d.pieces();
    for &place in places {
        let off = apart(&pieces, place, (w, h));
        assert!(off <= 0.001, "{what}: {place:?} is {off} of the longer side from the drawing");
    }
}

#[test]
fn each_road_shape_has_its_points_where_the_page_has_them_at_every_scale() {
    for row in &PLACES {
        for units in ["metric", "us"] {
            for scaled in [true, false] {
                let d = drop_in(row.0, units, scaled);
                assert_places(&d, wanted(row, units), &format!("{} {units} scaled {scaled}", row.0));
            }
        }
    }
}

#[test]
fn the_points_of_a_road_shape_stay_through_a_save_in_every_format() {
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
                assert_places(&Dropped { s, id }, wanted(row, units), &what);
            }
        }
    }
}

#[test]
fn the_points_of_a_figure_drawn_through_them_stand_on_what_it_draws() {
    for row in PLACES.iter().filter(|row| THROUGH.contains(&row.0)) {
        for units in ["metric", "us"] {
            let d = drop_in(row.0, units, true);
            assert_drawn_through(&d, wanted(row, units), &format!("{} {units}", row.0));
        }
    }
}

#[test]
fn a_curb_is_a_closed_band_with_the_corners_of_its_outline() {
    let inner = [("corner-curb-1", 0.322_507, 0.322_435), ("curb-with-ramp", 0.322_835, 0.322_917)];
    let stencil = "parking-roads";
    for (name, metric, us) in inner {
        let master = format!("{stencil}.{name}");
        let d = drop_in(&master, "metric", true);
        assert_drawn_through(&d, &band(0.820_210, metric), &format!("{master} metric"));
        // The outline of a US page is that of its radius of 15 ft.
        let d = drop_in(&master, "us", true);
        assert_drawn_through(&d, &band(0.75, us), &format!("{master} us"));
    }
}

#[test]
fn the_point_of_an_end_island_follows_a_radius_beyond_its_box() {
    for stencil in ["parking-roads", "parking-roads-classic"] {
        let master = format!("{stencil}.end-island-1");
        let mut d = drop_in(&master, "metric", true);
        let id = d.id;
        d.command("shapedata.set", json!({ "id": id, "page": 1, "values": [{ "row": "Radius", "value": "8000 mm" }] }));
        let (w, h, _) = frame(&d);
        let far: f64 = 8000.0 / 25.4;
        let want = (far.max(w) / w, far.max(h) / h);
        let got = points(&d);
        assert_eq!(got.len(), 1, "{master}: {got:?}");
        assert!((got[0].0 - want.0).abs() <= NEAR && (got[0].1 - want.1).abs() <= NEAR, "{master}: {got:?}, not {want:?}");
        assert_drawn_through(&d, &[want], &master);
    }
}

/// The place of the begin of the line `line` on the page, and whether it is glued.
fn begin(d: &Dropped, line: u32) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), line).unwrap());
    let number = |name: &str| worked.number_at(&res, &sheet, &CellAddr::direct(name)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == line);
    (Point::new(number("BeginX"), number("BeginY")), glued)
}

/// Holds the begin of the line `line` on connection point `n` (from 0) of the dropped shape.
fn assert_on_point(d: &Dropped, line: u32, n: usize, what: &str) {
    let (x, y) = points(d)[n];
    let want = d.to_page() * Point::new(x, y);
    let (got, glued) = begin(d, line);
    assert!(glued && got.distance(want) < 1e-4, "{what}: the line begins at {got:?}, the point is at {want:?}, glued {glued}");
}

#[test]
fn a_line_glued_to_a_road_shape_point_stays_there_when_the_shape_moves_turns_and_flips() {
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
