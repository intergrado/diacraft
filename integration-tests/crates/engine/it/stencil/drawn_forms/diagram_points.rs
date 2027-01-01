//! The diagram, pipe, process and quality shapes whose connection points stand where the stencil page has them at true size (
//! and 2), and the figures among them that are built from their points alone or from the spec's words.
//!
//! None of these stencils has a drawing scale of its own, so the metric and the US form of a master are one drawing and share one row of the table.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

/// How far a share of a point may lie from the one the page has: the page gives its places to three or four decimals.
const NEAR: f64 = 1.1e-3;

/// The points of a UML package: three on each of its sides.
const PACKAGE: [(f64, f64); 12] = [
    (0.25, 1.0),
    (0.5, 1.0),
    (0.75, 1.0),
    (1.0, 0.75),
    (1.0, 0.5),
    (1.0, 0.25),
    (0.75, 0.0),
    (0.5, 0.0),
    (0.25, 0.0),
    (0.0, 0.25),
    (0.0, 0.5),
    (0.0, 0.75),
];

/// The points of the two Venn sets: the sixth stands at the corner of the box, off the circles.
const VENN: [(f64, f64); 6] = [(0.0, 0.67), (0.5, 0.0), (1.0, 0.67), (0.32, 1.0), (0.67, 1.0), (0.0, 0.0)];

const PLACES: [Places; 47] = [
    ("arrows.block", &[(0.0, 0.5), (1.0, 0.5), (0.25, 0.0), (0.25, 1.0)]),
    ("banners.badge-ribbon", &[(1.0, 0.81), (1.0, 0.19), (0.035, 0.5)]),
    ("banners.double-folded-ribbon", &[(1.0, 0.83), (0.0, 0.83), (0.0, 0.2), (1.0, 0.2)]),
    ("banners.single-folded-ribbon", &[(0.0, 0.8), (1.0, 0.8), (0.0, 0.0), (1.0, 0.0)]),
    ("charting.3-d-axis", &[(0.5, 0.5), (1.0857, 0.5714), (-0.029, 0.5), (0.5, -0.029), (0.5714, 1.0857)]),
    ("cycle.partial-layer-1", &[(0.0, 0.0), (0.0, 0.75), (0.0, 1.0), (1.0, 0.0), (0.75, 0.0)]),
    ("cycle.partial-layer-2", &[(0.0, 0.0), (0.0, 0.667), (0.0, 1.0), (1.0, 0.0), (0.667, 0.0)]),
    ("cycle.partial-layer-3", &[(0.0, 0.0), (0.0, 0.5), (0.0, 1.0), (1.0, 0.0), (0.5, 0.0)]),
    ("cycle.pie-arc", &[(0.5, 0.5), (1.0, 0.5052), (0.4972, 1.0), (0.8507, 0.8564)]),
    ("drawing-tools.circle-tangent", &[(0.5, 0.5), (0.616, 0.986), (1.4, 0.8)]),
    ("ee-analog-digital-logic.operational-amplifier", &[(0.0, 0.5), (1.0, 0.5)]),
    ("ee-maps-charts.earth-tracking-station", &[(0.0, 1.028), (0.5, 1.0), (1.0, 1.028)]),
    ("hvac-controls-equipment.water-flow-meter", &[(0.0, 1.0), (1.0, 1.0), (0.5, 0.0)]),
    ("hvac-equipment.centrifugal-fan", &[(0.5, 0.0), (0.5, 1.0), (1.0, 0.5), (0.0, 0.5), (0.5, 0.5), (-0.25, 1.0), (-0.25, 0.65), (-0.25, 0.825)]),
    ("marketing.3-d-matrix", &[(0.225, 0.0), (0.775, 0.0), (0.225, 1.0), (0.775, 1.0), (0.0, 0.2143), (0.0, 0.7857), (1.0, 0.2143), (1.0, 0.7857)]),
    (
        "marketing.3-d-matrix-with-labels",
        &[(0.225, 1.4286), (0.225, 0.0), (0.775, 1.4286), (0.775, 0.0), (-0.3, 0.2143), (-0.3, 0.7857), (1.0, 0.2143), (1.0, 0.7857)],
    ),
    ("marketing.add-on-step", &[(0.6667, 0.0), (0.6667, 1.0)]),
    ("marketing.matrix", &[(1.0, 0.25), (1.0, 0.75), (0.75, 0.0), (0.25, 0.0), (0.25, 1.4), (0.75, 1.4), (-0.25, 0.25), (-0.25, 0.75)]),
    ("marketing.step-chart", &[(0.125, 1.0), (0.5, 1.0), (0.875, 1.0), (0.875, 0.0), (0.125, 0.0), (0.5, 0.0)]),
    ("metro-shapes.metro-curve-1", &[(0.0, 1.0), (1.0, 0.0)]),
    ("metro-shapes.metro-curve-2", &[(0.0, 1.0), (1.0, 0.0)]),
    ("pe-equipment-general.briquetting-machine", &[(0.5, 0.5), (1.0, 0.25), (0.0, 0.25), (0.5, 1.0), (0.5, 0.25), (0.25, 0.0), (0.75, 0.0)]),
    ("pe-equipment-general.electric-motor", &[(1.25, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)]),
    ("pe-heat-exchangers.extractor-hood", &[(0.5, 0.5), (1.0, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)]),
    ("pe-heat-exchangers.oil-burner", &[(0.5, 0.5), (1.0, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)]),
    ("pe-instruments.indicator-recorder", &[(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, 0.5)]),
    ("pe-instruments.level-meters", &[(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, 0.5)]),
    ("pe-instruments.pressure-gauges", &[(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, 0.5)]),
    ("pe-instruments.thermometers", &[(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, 0.5)]),
    ("pipes-1.elbow-45", &[(1.0, 0.0), (0.0, 1.0)]),
    ("pipes-1.elbow-90", &[(0.0, 1.0), (1.0, 0.0)]),
    ("pipes-1.stirring-fan", &[(0.5, 1.6), (0.5, 0.5)]),
    ("pipes-2.liquid-seal-open-closed", &[(0.357, 0.0)]),
    (
        "pipes-2.y-strainer",
        &[(0.75, -1.25), (1.0, 0.5), (0.0, 0.5), (0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.652, -1.562), (0.848, -0.938)],
    ),
    ("plumbing.shower-head", &[(0.0, 1.0), (1.0, 1.0), (0.5, 1.0)]),
    ("process-steps.bending-arrow", &[(0.833, 1.0), (0.119, 0.907), (0.238, 1.0), (0.0, 1.0)]),
    ("road-shapes.corner", &[(0.0, 1.0), (1.0, 0.0)]),
    ("road-shapes.curve-1", &[(0.0, 1.0), (1.0, 0.0)]),
    ("tqm.connected-issues", &[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9), (0.5, 0.3), (0.7, 0.5), (0.5, 0.7), (0.3, 0.5)]),
    ("tqm.inbound-goods", &[(0.5, 1.0), (0.25, 0.5), (0.75, 0.5), (0.5, 0.0)]),
    (
        "tqm.work-flow-loop-2",
        &[(0.147, 0.145), (0.8531, 0.1445), (0.854, 0.853), (0.1455, 0.8516), (0.5, 0.0), (0.9998, 0.5001), (0.4999, 1.0), (0.0, 0.5)],
    ),
    ("transportation-shapes.railway-curve", &[(0.5, 1.0), (1.0, 0.0), (0.0, 1.0)]),
    ("uml-class.package", &PACKAGE),
    ("uml-deployment.package", &PACKAGE),
    ("uml-component.package", &PACKAGE),
    ("venn.3-sets-venn-diagram", &VENN),
    ("venn.3-sets-venn-with-caption", &VENN),
];

const FIGURES: [Figure; 9] = [
    ("cycle.partial-layer-1", &[(0.0, 0.75), (0.0, 1.0), (1.0, 0.0), (0.75, 0.0), (FRAC_1_SQRT_2, FRAC_1_SQRT_2), (half(0.75), half(0.75))]),
    (
        "cycle.partial-layer-2",
        &[(0.0, 0.666_667), (0.0, 1.0), (1.0, 0.0), (0.666_667, 0.0), (FRAC_1_SQRT_2, FRAC_1_SQRT_2), (half(0.666_667), half(0.666_667))],
    ),
    ("cycle.partial-layer-3", &[(0.0, 0.5), (0.0, 1.0), (1.0, 0.0), (0.5, 0.0), (FRAC_1_SQRT_2, FRAC_1_SQRT_2), (half(0.5), half(0.5))]),
    ("pipes-1.elbow-45", &[(0.0, 1.0), (0.457_673, 0.256_282), (0.632_362, 0.066_605), (0.838_423, 0.0), (1.0, 0.0)]),
    ("pipes-1.elbow-90", &[(0.0, 1.0), (0.0, 0.636_276), (0.194_188, 0.186_361), (0.663, 0.0), (1.0, 0.0)]),
    ("road-shapes.corner", &[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)]),
    ("road-shapes.curve-1", &[(0.0, 1.0), (0.0, 0.225), (0.065_901, 0.065_901), (0.225, 0.0), (1.0, 0.0)]),
    ("metro-shapes.metro-curve-1", &[(-0.075, 1.0), (0.075, 1.0), (1.0, -0.075), (1.0, 0.075), (0.012_868, 0.012_868), (0.118_934, 0.118_934)]),
    ("metro-shapes.metro-curve-2", &[(0.0, 0.925), (0.0, 1.075), (0.925, 0.0), (1.075, 0.0), (0.654_074, 0.654_074), (0.760_14, 0.760_14)]),
];

const FULL_OUTLINES: [Figure; 8] = [
    ("arrows.block", &[(0.0, 0.0), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 1.0)]),
    (
        "process-steps.bending-arrow",
        &[
            (0.0, 0.0),
            (0.0, 1.0),
            (0.119, 0.907),
            (0.238, 1.0),
            (0.238, 0.294),
            (0.714, 0.294),
            (0.714, 0.901),
            (0.667, 0.901),
            (0.833, 1.0),
            (1.0, 0.901),
            (0.952, 0.901),
            (0.952, 0.0),
        ],
    ),
    (
        "cycle.pie-arc",
        &[
            (0.999_973, 0.505_236),
            (0.497_382, 0.999_993),
            (0.850_766, 0.856_319),
            (0.829_582, 0.503_452),
            (0.498_274, 0.829_595),
            (0.731_225, 0.734_886),
        ],
    ),
    (
        "charting.3-d-axis",
        &[
            (-0.028_571, -0.028_571),
            (1.0, -0.028_571),
            (1.085_714, 0.057_143),
            (1.085_714, 1.085_714),
            (0.057_143, 1.085_714),
            (-0.028_571, 1.0),
            (0.071_429, 0.071_429),
            (1.071_429, 0.071_429),
            (1.071_429, 1.071_429),
            (0.071_429, 1.071_429),
            (0.0, 0.0),
            (1.0, 0.0),
            (0.0, 1.0),
        ],
    ),
    ("cycle.partial-layer-1", &[(0.0, 0.75), (0.0, 1.0), (1.0, 0.0), (0.75, 0.0), (FRAC_1_SQRT_2, FRAC_1_SQRT_2), (half(0.75), half(0.75))]),
    (
        "cycle.partial-layer-2",
        &[(0.0, 0.666_667), (0.0, 1.0), (1.0, 0.0), (0.666_667, 0.0), (FRAC_1_SQRT_2, FRAC_1_SQRT_2), (half(0.666_667), half(0.666_667))],
    ),
    ("cycle.partial-layer-3", &[(0.0, 0.5), (0.0, 1.0), (1.0, 0.0), (0.5, 0.0), (FRAC_1_SQRT_2, FRAC_1_SQRT_2), (half(0.5), half(0.5))]),
    ("drawing-tools.circle-tangent", &[(0.0, 0.5), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.615_629, 0.986_446), (1.4, 0.8)]),
];

/// The corners of the cross.
const CROSS: [(f64, f64); 12] =
    [(0.0, 0.2), (0.2, 0.0), (0.5, 0.3), (0.8, 0.0), (1.0, 0.2), (0.7, 0.5), (1.0, 0.8), (0.8, 1.0), (0.5, 0.7), (0.2, 1.0), (0.0, 0.8), (0.3, 0.5)];

/// The corners of the triangle on its point.
const GOODS: [(f64, f64); 3] = [(0.0, 1.0), (1.0, 1.0), (0.5, 0.0)];

/// The angles of the eight arrowheads of the loop.
const LOOP_ANGLES: [f64; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];

/// The width of the two blocks of words beside each work flow loop, as a share of the loop's: 12 mm in a metric drawing and 0.5 in in a US one.
const SIDE_WORDS: [(&str, &str, f64); 4] = [
    ("tqm.work-flow-loop-1", "metric", 0.48),
    ("tqm.work-flow-loop-1", "us", 0.5),
    ("tqm.work-flow-loop-2", "metric", 0.8),
    ("tqm.work-flow-loop-2", "us", 0.666_667),
];

/// A master and the places of its connection points, as shares of the box from its lower left corner, in the order of the points.
type Places = (&'static str, &'static [(f64, f64)]);

/// A master and the places its figure passes: the ends of its line, its corners and the middles of its arcs.
type Figure = (&'static str, &'static [(f64, f64)]);

/// The scale of a page that is not the stencil's: 1:100 in millimetres, an eighth of an inch to the foot in inches.
fn scale(units: &str) -> (f64, &'static str, f64) {
    if units == "us" { (0.125, "in", 12.0) } else { (1.0, "mm", 100.0) }
}

/// Drops `master` on a new drawing of `units`, on its blank page or, where `scaled`, on a page at [`scale`], its middle at (4, 5) inches of paper.
fn drop_in(master: &str, units: &str, scaled: bool) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    if scaled {
        let (paper, unit, drawing) = scale(units);
        run(&mut s, "page.scale", json!({ "page": 1, "paper": paper, "paper_unit": unit, "drawing": drawing, "drawing_unit": unit }));
    }
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The width and height of the box and the number of connection points of the shape.
fn frame(d: &Dropped) -> (f64, f64, usize) {
    let (width, height) = (d.number(None, "Width"), d.number(None, "Height"));
    (width, height, points(d).len())
}

/// The places of the connection points, as shares of the box, in the order of their rows.
fn points(d: &Dropped) -> Vec<(f64, f64)> {
    let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let sheet = SheetRef::Shape(at);
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let number =
                |cell: &str| worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", key.ix, row.key.clone(), cell)).unwrap_or(f64::NAN);
            out.push((number("X") / w, number("Y") / h));
        }
    }
    out
}

/// The places the dropped shape lacks or has elsewhere, or `None` where they are `want`.
fn off(d: &Dropped, want: &[(f64, f64)], near: f64, what: &str) -> Option<String> {
    let got = points(d);
    let same = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() <= near && (g.1 - w.1).abs() <= near);
    (!same).then(|| format!("{what}: {got:?}"))
}

#[test]
fn each_diagram_shape_has_its_points_where_the_page_has_them_at_every_scale() {
    let mut wrong = Vec::new();
    for (master, want) in PLACES {
        for units in ["metric", "us"] {
            for scaled in [false, true] {
                wrong.extend(off(&drop_in(master, units, scaled), want, NEAR, &format!("{master} {units} scaled {scaled}")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} drops have their points elsewhere:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_points_of_a_diagram_shape_stay_through_a_save_in_every_format() {
    let mut wrong = Vec::new();
    for (master, want) in PLACES {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{master} {units} {name}");
                let dir = Dir::new();
                let mut made = drop_in(master, units, false);
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                wrong.extend(off(&Dropped { s, id }, want, 2.0 * NEAR, &what));
            }
        }
    }
    assert!(wrong.is_empty(), "{} files have their points elsewhere:\n{}", wrong.len(), wrong.join("\n"));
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

/// Why the begin of the line `line` is not on connection point `n` (from 0) of the dropped shape, or `None` where it is.
fn off_point(d: &Dropped, line: u32, n: usize, what: &str) -> Option<String> {
    let (x, y) = points(d)[n];
    let want = d.to_page() * Point::new(x, y);
    let (got, glued) = end(d, line, "Begin");
    (!(glued && got.distance(want) < 1e-4)).then(|| format!("{what}: the line begins at {got:?}, the point is at {want:?}, glued {glued}"))
}

#[test]
fn a_line_glued_to_a_diagram_point_stays_there_when_the_shape_moves_turns_and_flips() {
    let mut wrong = Vec::new();
    for (master, want) in PLACES {
        for units in ["metric", "us"] {
            let mut d = drop_in(master, units, false);
            let id = d.id;
            let want_at: Vec<Point> = want.iter().map(|&(x, y)| Point::new(x, y)).collect();
            for (n, at) in want_at.iter().enumerate() {
                let what = format!("{master} {units} point {}", n + 1);
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                let (got, _) = end(&d, line, "Begin");
                let meant = d.to_page() * *at;
                wrong.extend((got.distance(meant) >= 2e-3).then(|| format!("{what}: the line begins at {got:?}, the page has {meant:?}")));
                wrong.extend(off_point(&d, line, n, &what));
                d.command("shape.move", json!({ "page": 1, "ids": [id], "dx": 0.5, "dy": -0.25 }));
                wrong.extend(off_point(&d, line, n, &format!("{what} moved")));
                d.command("shape.rotate", json!({ "ids": [id], "by": 35.0 }));
                wrong.extend(off_point(&d, line, n, &format!("{what} turned")));
                d.command("shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
                wrong.extend(off_point(&d, line, n, &format!("{what} flipped")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} ends are off their point:\n{}", wrong.len(), wrong.join("\n"));
}

/// How far `place` lies from the lines of `pieces`, as a share of the longer side of a box of `w` by `h`.
fn apart(pieces: &[Piece], place: (f64, f64), (w, h): (f64, f64)) -> f64 {
    let at = |p: Point| Point::new(p.x * w, p.y * h);
    let target = at(Point::new(place.0, place.1));
    let step = |pair: &[Point]| (pair[1].distance(pair[0]) < 0.05).then(|| Line::new(at(pair[0]), at(pair[1])));
    let segments = pieces.iter().flat_map(|piece| piece.points.windows(2).filter_map(step));
    let ends = pieces.iter().flat_map(|piece| piece.points.iter()).map(|&p| at(p).distance(target));
    let near = segments.map(|line| line.nearest(target, 1e-9).distance_sq.sqrt()).chain(ends);
    near.fold(f64::INFINITY, f64::min) / w.max(h)
}

/// The radius of the inner arc of the partial layer whose inner corners are at `q`, seen at half a right angle.
const fn half(q: f64) -> f64 {
    q * FRAC_1_SQRT_2
}

#[test]
fn the_figures_built_from_their_points_pass_their_points_corners_and_arcs() {
    let mut wrong = Vec::new();
    for (master, places) in FIGURES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units, false);
            let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
            let pieces = d.pieces();
            for &place in places {
                let off = apart(&pieces, place, (w, h));
                wrong.extend((off > 0.001).then(|| format!("{master} {units}: {place:?} is {off:.4} of the longer side from the drawing")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} places are off the drawing:\n{}", wrong.len(), wrong.join("\n"));
}

/// Whether the place lies in one of the filled pieces.
fn inside(pieces: &[Piece], (x, y): (f64, f64)) -> bool {
    pieces.iter().filter(|piece| piece.filled).any(|piece| {
        let mut hit = false;
        for pair in piece.points.windows(2) {
            let [from, to] = pair else { continue };
            if (from.y > y) != (to.y > y) {
                let along = from.x + (y - from.y) * (to.x - from.x) / (to.y - from.y);
                if x < along {
                    hit = !hit;
                }
            }
        }
        hit
    })
}

/// Whether every place of `a` lies within `near` of a line of `b`, in shares of the box.
fn covered(a: &[Piece], b: &[Piece], near: f64) -> bool {
    let lines: Vec<(Point, Point)> =
        b.iter().flat_map(|piece| piece.points.windows(2).filter_map(|pair| if let [from, to] = pair { Some((*from, *to)) } else { None })).collect();
    let off = |p: Point, (from, to): (Point, Point)| {
        let along = to - from;
        let share = if along.hypot2() > 0.0 { ((p - from).dot(along) / along.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
        p.distance(from + along * share)
    };
    a.iter().flat_map(|piece| piece.points.iter()).all(|p| lines.iter().any(|line| off(*p, *line) <= near))
}

/// The place on the circle that fills the box where the tangent from `(px, py)` touches its upper side, in shares of the box.
fn tangent_contact(px: f64, py: f64) -> (f64, f64) {
    let (vx, vy) = (px - 0.5, py - 0.5);
    let d2 = vx * vx + vy * vy;
    let k = 0.25 / d2;
    let s = 0.5 * (d2 - 0.25).max(0.0).sqrt() / d2;
    (0.5 + k * vx - s * vy, 0.5 + k * vy + s * vx)
}

/// What lies off `pieces`: the corners and arcs of the master and the points that should stand on it.
fn shape_marks_faults(master: &str, units: &str, marks: &[(f64, f64)], pieces: &[Piece], (w, h): (f64, f64)) -> Vec<String> {
    let mut wrong = Vec::new();
    for &place in marks {
        let off = apart(pieces, place, (w, h));
        wrong.extend((off > 0.001).then(|| format!("{master} {units}: {place:?} is {off:.4} of the longer side from the drawing")));
    }
    let want = PLACES.iter().find(|(id, _)| *id == master).map(|(_, places)| *places).unwrap_or(&[]);
    let off_shape = matches!(master, "cycle.pie-arc" | "cycle.partial-layer-1" | "cycle.partial-layer-2" | "cycle.partial-layer-3")
        || matches!(master, "charting.3-d-axis" | "drawing-tools.circle-tangent");
    for (n, &place) in want.iter().enumerate() {
        if n == 0 && off_shape {
            continue;
        }
        let off = apart(pieces, place, (w, h));
        wrong
            .extend((off > 0.001).then(|| format!("{master} {units}: point {} at {place:?} is {off:.4} of the longer side from the drawing", n + 1)));
    }
    wrong
}

/// What is off the arc or the corner that the middle of a pie arc or a partial layer stands at.
fn middle_faults(master: &str, units: &str, pieces: &[Piece], (w, h): (f64, f64)) -> Vec<String> {
    let inner = match master {
        "cycle.pie-arc" => 0.3296,
        "cycle.partial-layer-1" => 0.75,
        "cycle.partial-layer-2" => 2.0 / 3.0,
        "cycle.partial-layer-3" => 0.5,
        _ => return Vec::new(),
    };
    let centre = if master == "cycle.pie-arc" { (0.5, 0.5) } else { (0.0, 0.0) };
    let off = apart(pieces, centre, (w, h));
    ((off - inner).abs() > 0.001)
        .then(|| format!("{master} {units}: the middle is {off:.4} of the longer side from the arc, not {inner:.4}"))
        .into_iter()
        .collect()
}

/// What of the 3-D axis is off: its middle, its seven grid lines and the right side of its ink.
fn axis_faults(units: &str, pieces: &[Piece], (w, h): (f64, f64)) -> Vec<String> {
    let master = "charting.3-d-axis";
    let mut wrong = Vec::new();
    if !inside(pieces, (0.5, 0.5)) {
        wrong.push(format!("{master} {units}: the middle is not inside the drawing"));
    }
    let grid: Vec<&Piece> = pieces.iter().filter(|piece| piece.member == "Grid" && piece.lined && !piece.filled).collect();
    if grid.len() != 7 {
        wrong.push(format!("{master} {units}: {} grid lines, not seven", grid.len()));
    }
    for k in 1..=7 {
        let y = 0.125 * f64::from(k);
        let back = 0.071_429 + y;
        let want_line = [(0.0, y), (0.071_429, back), (1.071_429, back)];
        let passes = grid.iter().any(|piece| want_line.iter().all(|&place| apart(std::slice::from_ref(*piece), place, (w, h)) <= 0.001));
        if !passes {
            wrong.push(format!("{master} {units}: no grid line at {y} across the walls"));
        }
    }
    let right = pieces.iter().flat_map(|piece| piece.points.iter()).map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    if right > 1.086 {
        wrong.push(format!("{master} {units}: ink reaches {right:.4} of the width"));
    }
    wrong
}

/// What of the circle tangent is off: its middle, its line square on the radius, and its line and points following the handle.
fn tangent_faults(units: &str, pieces: &[Piece], (w, h): (f64, f64)) -> Vec<String> {
    let master = "drawing-tools.circle-tangent";
    let mut wrong = Vec::new();
    let off = apart(pieces, (0.5, 0.5), (w, h));
    if off < 0.4 {
        wrong.push(format!("{master} {units}: the middle is {off:.4} of the longer side from the drawing"));
    }
    let on_line = |piece: &&Piece, place: (f64, f64)| apart(std::slice::from_ref(*piece), place, (w, h)) <= 0.001;
    let line = pieces.iter().find(|piece| piece.lined && !piece.curved && on_line(piece, (0.615_629, 0.986_446)) && on_line(piece, (1.4, 0.8)));
    if line.is_none() {
        wrong.push(format!("{master} {units}: no tangent line from the contact to the handle"));
    }
    let (from, touch, end) = ((0.5 * w, 0.5 * h), (0.615_629_037_5 * w, 0.986_446_220_7 * h), (1.4 * w, 0.8 * h));
    let (rx, ry) = (touch.0 - from.0, touch.1 - from.1);
    let (dx, dy) = (end.0 - touch.0, end.1 - touch.1);
    let (dot, size) = (rx * dx + ry * dy, rx.hypot(ry) * dx.hypot(dy));
    if dot.abs() > 0.01 * size {
        wrong.push(format!("{master} {units}: the line at the contact is not square on the radius: {}", dot / size));
    }
    wrong
}

/// What of the circle tangent's moved handle does not reach the line or the points.
fn moved_tangent_faults(master: &str, units: &str, w: f64, h: f64) -> Vec<String> {
    let mut moved = drop_in(master, units, false);
    moved.command("shape.move_control", json!({ "id": moved.id, "row": "Row_1", "dx": 0.1 * w, "dy": -0.05 * h }));
    let after = moved.pieces();
    let (px, py) = (1.5, 0.75);
    let (tx, ty) = tangent_contact(px, py);
    let on_line = |piece: &Piece, place: (f64, f64)| apart(std::slice::from_ref(piece), place, (w, h)) <= 0.001;
    let mut wrong = Vec::new();
    let follows = after.iter().any(|piece| piece.lined && !piece.curved && on_line(piece, (tx, ty)) && on_line(piece, (px, py)));
    if !follows {
        wrong.push(format!("{master} {units}: the tangent line does not follow the handle to ({px}, {py})"));
    }
    let got = points(&moved);
    if got.get(1).is_none_or(|p| (p.0 - tx).abs() > 0.001 || (p.1 - ty).abs() > 0.001) {
        wrong.push(format!("{master} {units}: the contact point does not follow the handle: {got:?}"));
    }
    if got.get(2).is_none_or(|p| (p.0 - px).abs() > 0.001 || (p.1 - py).abs() > 0.001) {
        wrong.push(format!("{master} {units}: the end point does not follow the handle: {got:?}"));
    }
    wrong
}

/// What of the turn and flip of the drop is not as the master says.
fn pose_faults(master: &str, units: &str, d: &Dropped) -> Vec<String> {
    let (turn, flip) = if master == "process-steps.bending-arrow" { (FRAC_PI_2, 1.0) } else { (0.0, 0.0) };
    let got = (d.number(None, "Angle"), d.number(None, "FlipX"), d.number(None, "FlipY"));
    let mut wrong = Vec::new();
    if (got.0 - turn).abs() > 1e-9 || (got.1 - flip).abs() > 1e-9 || got.2.abs() > 1e-9 {
        wrong.push(format!("{master} {units}: turn and flip are {got:?}, not ({turn}, {flip}, 0)"));
    }
    if master == "process-steps.bending-arrow" {
        let tip = d.to_page() * Point::new(0.833, 1.0);
        let notch = d.to_page() * Point::new(0.119, 0.907);
        if !(tip.x < notch.x && tip.y < notch.y) {
            wrong.push(format!("{master} {units}: the arrow points to {tip:?}, the notch stands at {notch:?}"));
        }
    }
    wrong
}

#[test]
fn the_figures_of_the_renewed_masters_pass_their_points_outlines_and_turns() {
    let mut wrong = Vec::new();
    for (master, marks) in FULL_OUTLINES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units, false);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            wrong.extend(shape_marks_faults(master, units, marks, &pieces, (w, h)));
            wrong.extend(middle_faults(master, units, &pieces, (w, h)));
            if master == "charting.3-d-axis" {
                wrong.extend(axis_faults(units, &pieces, (w, h)));
            }
            if master == "drawing-tools.circle-tangent" {
                wrong.extend(tangent_faults(units, &pieces, (w, h)));
                wrong.extend(moved_tangent_faults(master, units, w, h));
            }
            wrong.extend(pose_faults(master, units, &d));
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

/// The places of `marks` that the drawing of `master` does not pass after the handle `row` moves by `by`, a share of the width and of the height.
fn moved_handle_faults(master: &str, units: &str, row: &str, by: (f64, f64), marks: &[(f64, f64)]) -> Vec<String> {
    let mut d = drop_in(master, units, false);
    let (w, h, _) = frame(&d);
    d.command("shape.move_control", json!({ "id": d.id, "row": row, "dx": by.0 * w, "dy": by.1 * h }));
    shape_marks_faults("", &format!("{master} {units} after {row}"), marks, &d.pieces(), (w, h))
}

/// The grid of the 3-D axis after its fourth handle goes a twentieth of the height up: five lines 0.175 of the side apart, the other two past the top and gone.
fn moved_grid_faults(units: &str) -> Vec<String> {
    let mut d = drop_in("charting.3-d-axis", units, false);
    let (w, h, _) = frame(&d);
    d.command("shape.move_control", json!({ "id": d.id, "row": "Row_4", "dx": 0.0, "dy": 0.05 * h }));
    let pieces = d.pieces();
    let grid: Vec<&Piece> = pieces.iter().filter(|piece| piece.member == "Grid" && piece.lined && !piece.filled).collect();
    let mut wrong = Vec::new();
    if grid.len() != 5 {
        wrong.push(format!("{units}: {} grid lines, not five", grid.len()));
    }
    for k in 1..=5 {
        let y = 0.175 * f64::from(k);
        let passes = grid.iter().any(|piece| apart(std::slice::from_ref(*piece), (0.0, y), (w, h)) <= 0.001);
        if !passes {
            wrong.push(format!("{units}: no grid line at {y}"));
        }
    }
    wrong
}

#[test]
fn the_handles_of_the_block_arrow_and_the_3d_axis_move_their_figures() {
    let mut wrong = Vec::new();
    for units in ["metric", "us"] {
        // The head's place moves along x alone: the body stays as high as the box.
        wrong.extend(moved_handle_faults("arrows.block", units, "Row_1", (0.2, -0.3), &[(0.0, 0.0), (0.7, 0.0), (1.0, 0.5), (0.7, 1.0), (0.0, 1.0)]));
        // The depth: the back wall goes on with the handle.
        let deeper = [(0.171_429, 0.171_429), (1.171_429, 0.171_429), (1.171_429, 1.171_429), (0.171_429, 1.171_429)];
        wrong.extend(moved_handle_faults("charting.3-d-axis", units, "Row_2", (0.1, 0.0), &deeper));
        // The thickness: the front L.
        let thicker = [(-0.048_571, -0.048_571), (1.0, -0.048_571), (-0.048_571, 1.0)];
        wrong.extend(moved_handle_faults("charting.3-d-axis", units, "Row_3", (0.02, 0.0), &thicker));
        wrong.extend(moved_grid_faults(units));
    }
    assert!(wrong.is_empty(), "{} places did not follow:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_figures_of_the_renewed_masters_stay_through_a_save_in_every_format() {
    let mut wrong = Vec::new();
    for (master, _) in FULL_OUTLINES {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let dir = Dir::new();
                let mut made = drop_in(master, units, false);
                let before = made.pieces();
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                let after = Dropped { s, id }.pieces();
                if !(covered(&before, &after, 0.003) && covered(&after, &before, 0.003)) {
                    wrong.push(format!("{master} {units} {name}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} files have another figure:\n{}", wrong.len(), wrong.join("\n"));
}

/// The three corners of the arrowhead whose tip stands at `degrees` on the circle and points clockwise: its tip and the two ends of its base.
fn loop_arrow(degrees: f64) -> [(f64, f64); 3] {
    let angle = degrees.to_radians();
    let (sin, cos) = angle.sin_cos();
    let tip = (0.5 + 0.5 * cos, 0.5 + 0.5 * sin);
    let base = (tip.0 - 0.095 * sin, tip.1 + 0.095 * cos);
    let across = (cos, sin);
    let one = (base.0 + 0.046 * across.0, base.1 + 0.046 * across.1);
    let other = (base.0 - 0.046 * across.0, base.1 - 0.046 * across.1);
    [tip, one, other]
}

/// Sixteen places round the circle that fills the box.
fn circle() -> Vec<(f64, f64)> {
    (0..16)
        .map(|n| {
            let angle = f64::from(n) * std::f64::consts::TAU / 16.0;
            (0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin())
        })
        .collect()
}

/// What is wrong with the figure `d` of `master`: its outline, its points and its turn.
fn wrong_figure(master: &str, what: &str, d: &Dropped) -> Vec<String> {
    let (w, h, _) = frame(d);
    let size = (w, h);
    let pieces = d.pieces();
    let mut wrong = Vec::new();
    for (cell, want) in [("FlipX", 0.0), ("FlipY", 0.0), ("Angle", 0.0)] {
        let got = d.number(None, cell);
        if (got - want).abs() > 1e-9 {
            wrong.push(format!("{what}: {cell} is {got}, not {want}"));
        }
    }
    let places = points(d);
    for (n, place) in places.iter().copied().enumerate() {
        let off = apart(&pieces, place, size);
        if off > 0.005 {
            wrong.push(format!("{what}: point {} is {off:.4} of the longer side from the figure", n + 1));
        }
    }
    let corners: &[(f64, f64)] = match master {
        "tqm.connected-issues" => &CROSS,
        "tqm.inbound-goods" => &GOODS,
        _ => &[],
    };
    for &place in corners {
        let off = apart(&pieces, place, size);
        if off > 0.001 {
            wrong.push(format!("{what}: the corner {place:?} is {off:.4} of the longer side from the figure"));
        }
    }
    if master == "tqm.work-flow-loop-2" {
        let round = circle();
        let ring = pieces
            .iter()
            .any(|piece| !piece.filled && piece.lined && round.iter().all(|&place| apart(std::slice::from_ref(piece), place, size) <= 0.001));
        if !ring {
            wrong.push(format!("{what}: no open circle filling the box"));
        }
        let mut used = vec![false; pieces.len()];
        for degrees in LOOP_ANGLES {
            let corners = loop_arrow(degrees);
            let found = pieces.iter().enumerate().find_map(|(n, piece)| {
                let here = !used[n] && piece.filled && corners.iter().all(|&place| apart(std::slice::from_ref(piece), place, size) <= 0.001);
                here.then_some(n)
            });
            match found {
                Some(n) => used[n] = true,
                None => wrong.push(format!("{what}: no filled arrowhead at {degrees} degrees pointing clockwise")),
            }
        }
        let filled = pieces.iter().filter(|piece| piece.filled).count();
        if filled != 8 {
            wrong.push(format!("{what}: {filled} filled arrowheads, not 8"));
        }
    } else {
        let one = pieces.len() == 1 && pieces.first().is_some_and(|piece| piece.filled && piece.lined);
        if !one {
            wrong.push(format!("{what}: {} paths, not one filled and lined outline", pieces.len()));
        }
    }
    wrong
}

#[test]
fn the_tqm_shapes_draw_the_outlines_of_their_points() {
    let mut wrong = Vec::new();
    for master in ["tqm.connected-issues", "tqm.inbound-goods", "tqm.work-flow-loop-2"] {
        for units in ["metric", "us"] {
            let what = format!("{master} {units}");
            let mut d = drop_in(master, units, false);
            wrong.extend(wrong_figure(master, &what, &d));
            for n in 0..points(&d).len() {
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": d.id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                wrong.extend(off_point(&d, line, n, &format!("{what} point {}", n + 1)));
            }
        }
    }
    assert!(wrong.is_empty(), "{} places are off the drawing:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_tqm_shapes_keep_their_figures_through_save_in_every_format() {
    let mut wrong = Vec::new();
    for master in ["tqm.connected-issues", "tqm.inbound-goods", "tqm.work-flow-loop-2"] {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{master} {units} {name}");
                let dir = Dir::new();
                let mut made = drop_in(master, units, false);
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                let d = Dropped { s, id };
                wrong.extend(wrong_figure(master, &what, &d));
            }
        }
    }
    assert!(wrong.is_empty(), "{} files have their figures elsewhere:\n{}", wrong.len(), wrong.join("\n"));
}

/// What is wrong with the word in the middle of the loop `d` and the words in the blocks `wide` beside it: each block half a height up, its inner side on the box's side, its words level.
fn side_word_faults(what: &str, d: &Dropped, wide: f64) -> Vec<String> {
    let (w, h, _) = frame(d);
    let mut wrong = Vec::new();
    let middle = [d.number(None, "TxtPinX"), d.number(None, "TxtPinY")];
    if d.words(None) != "Text" || middle.iter().zip([w, h]).any(|(&at, size)| at != 0.0 && (at / size - 0.5).abs() > NEAR) {
        wrong.push(format!("{what}: the word in the middle is {:?} at {middle:?} of {w} by {h}", d.words(None)));
    }
    let names = d.member_names();
    for (name, pin) in [("Left word", -wide / 2.0), ("Right word", 1.0 + wide / 2.0)] {
        if !names.iter().any(|found| found == name) {
            wrong.push(format!("{what}: no member {name}: {names:?}"));
            continue;
        }
        let n = |cell: &str| d.number(Some(name), cell);
        let got = [n("PinX") / w, n("PinY") / h, n("Width") / w, n("Height") / h, n("Angle")];
        let same = got.iter().zip([pin, 0.5, wide, 0.32, 0.0]).all(|(got, want)| (got - want).abs() <= NEAR);
        if !same || d.words(Some(name)) != "Text" {
            wrong.push(format!("{what}: {name} stands at {got:?} and says {:?}", d.words(Some(name))));
        }
    }
    wrong
}

#[test]
fn the_words_beside_the_work_flow_loops_stand_level_and_touch_the_box() {
    let mut wrong = Vec::new();
    for (master, units, wide) in SIDE_WORDS {
        wrong.extend(side_word_faults(&format!("{master} {units}"), &drop_in(master, units, false), wide));
        for name in ["a.vsdx", "a.odg", "a.diacraft"] {
            let dir = Dir::new();
            let mut made = drop_in(master, units, false);
            run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": dir.path(name) }));
            let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
            wrong.extend(side_word_faults(&format!("{master} {units} {name}"), &Dropped { s, id }, wide));
        }
    }
    assert!(wrong.is_empty(), "{} words stand or read elsewhere:\n{}", wrong.len(), wrong.join("\n"));
}
