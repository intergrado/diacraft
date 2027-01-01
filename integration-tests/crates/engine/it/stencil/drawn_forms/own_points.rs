//! The six drawn masters whose figures are our own and whose connection points stand on them: the tower Server and
//! Spare, the Workstation, the Laptop, the User and the 3-D Cloud.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, RawAttrs, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::test_support::former_identities;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::stencil::families::stencils2_support::assert_reads_back_as_made;
use crate::support::native_common::Dir;

/// The cells each side of the square that finds what the lines enclose.
const CELLS: usize = 192;

/// How far a corner or an arc of the table may lie from the figure, as a share of the longer side.
const OUTLINE_NEAR: f64 = 0.001;

/// How far a point may lie from the figure where it stands a hair outside it.
const POINT_NEAR: f64 = 0.005;

/// How far the one point that stands beside its figure may lie from it, as a share of the longer side.
const BESIDE_NEAR: f64 = 0.01;

/// The six masters, with their numbers in shares of the box from its lower left corner.
const CASES: [Case; 6] = [
    Case {
        id: "enterprise-application.server",
        corners: &[(0.0, 0.0), (1.0, 0.0), (4.0 / 3.0, 0.125), (4.0 / 3.0, 1.125), (1.0 / 3.0, 1.125), (0.0, 1.0)],
        points: &[(0.5, 0.5), (1.167, 0.562), (0.0, 0.562), (0.667, 0.0), (0.667, 1.062)],
        beside: &[],
        old_metric: "{D1AC026D-0000-4000-8000-000000000001}",
        old_us: "{D1AC026D-0000-4000-8000-000000000001}",
    },
    Case {
        id: "enterprise-application.spare",
        corners: &[(0.0, 0.0), (1.0, 0.0), (4.0 / 3.0, 0.125), (4.0 / 3.0, 1.125), (1.0 / 3.0, 1.125), (0.0, 1.0)],
        points: &[(0.5, 0.5), (1.167, 0.562), (0.0, 0.562), (0.667, 0.0), (0.667, 1.062)],
        beside: &[],
        old_metric: "{D1AC026D-0000-4000-8000-000000000008}",
        old_us: "{D1AC026D-0000-4000-8000-000000000008}",
    },
    Case {
        id: "enterprise-application.workstation",
        corners: &[
            (0.0, 0.0),
            (1.0, 0.0),
            (0.0, 0.19),
            (1.0, 0.19),
            (0.03, 1.0),
            (0.97, 1.0),
            (1.125, 0.156),
            (1.125, 0.346),
            (1.095, 1.156),
            (0.155, 1.156),
        ],
        points: &[(0.5, 0.5), (1.062, 0.156), (0.0, 0.156), (0.594, 0.0), (0.594, 1.078)],
        beside: &[],
        old_metric: "{D1AC026D-0000-4000-8000-000000000003}",
        old_us: "{D1AC026D-0000-4000-8000-000000000003}",
    },
    Case {
        id: "enterprise-application.laptop",
        corners: &[(0.0, 0.0), (1.0, 0.0), (0.0, 0.12), (0.35, 0.3), (1.33, 0.3), (1.33, 0.18), (0.62, 1.0), (1.6, 1.0)],
        points: &[(0.958, 0.7), (1.167, 0.15), (0.083, 0.15), (0.5, 0.0), (1.125, 1.0)],
        beside: &[],
        old_metric: "{D1AC026D-0000-4000-8000-000000000009}",
        old_us: "{D1AC026D-0000-4000-8000-000000000009}",
    },
    Case {
        id: "enterprise-application.user",
        corners: &[(0.0, 0.727_273), (1.0, 0.727_273), (0.5, 1.0)],
        points: &[(0.0, 0.727), (1.0, 0.727), (0.5, 1.004), (0.5, 0.0)],
        beside: &[3],
        old_metric: "{D1AC026D-0000-4000-8000-000000000004}",
        old_us: "{D1AC026D-0000-4000-8000-000000000004}",
    },
    Case {
        id: "network-locations-3d.cloud",
        corners: &[(0.75, 1.0), (1.0, 0.541_667), (0.375, 0.0), (0.0, 0.375)],
        points: &[(0.75, 1.0), (1.0, 0.542), (0.375, 0.0), (0.0, 0.375), (0.5, 0.5)],
        beside: &[],
        old_metric: "{D1AC01F9-0002-4000-8000-000000000001}",
        old_us: "{D1AC01F9-0001-4000-8000-000000000001}",
    },
];

/// One drawn master, its figure's corners and arcs from the table, its connection points and the one point that stays off it.
struct Case {
    id: &'static str,
    corners: &'static [(f64, f64)],
    points: &'static [(f64, f64)],
    beside: &'static [usize],
    old_metric: &'static str,
    old_us: &'static str,
}

/// Drops `master` on a new drawing of `units`, its middle at (4, 5) inches.
fn drop_in(master: &str, units: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The measures of the box of `d`.
fn frame(d: &Dropped) -> (f64, f64) {
    (d.number(None, "Width"), d.number(None, "Height"))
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

/// Whether the border of a square around the shape and the point reaches the point's cell without crossing a line.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "cell numbers of a grid of 192 a side, each clamped to it"
)]
fn reached_from_outside(pieces: &[Piece], place: (f64, f64), (w, h): (f64, f64)) -> bool {
    let scaled: Vec<Point> = pieces.iter().flat_map(|piece| piece.points.iter()).map(|p| Point::new(p.x * w, p.y * h)).collect();
    let target = Point::new(place.0 * w, place.1 * h);
    let bounds =
        scaled.iter().fold([target.x, target.y, target.x, target.y], |[x0, y0, x1, y1], p| [x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)]);
    let span = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]) * 1.1;
    if !(span.is_finite() && span > 0.0) {
        return true;
    }
    let (left, bottom) = ((bounds[0] + bounds[2]) / 2.0 - span / 2.0, (bounds[1] + bounds[3]) / 2.0 - span / 2.0);
    let cell = span / CELLS as f64;
    let index = |value: f64| (value / cell).clamp(0.0, (CELLS - 1) as f64) as usize;
    let at = |p: Point| index(p.y - bottom) * CELLS + index(p.x - left);
    let mut wall = vec![false; CELLS * CELLS];
    for piece in pieces {
        for pair in piece.points.windows(2) {
            let (a, b) = (Point::new(pair[0].x * w, pair[0].y * h), Point::new(pair[1].x * w, pair[1].y * h));
            let steps = (a.distance(b) / (cell * 0.4)).ceil().clamp(1.0, 8192.0) as u32;
            for step in 0..=steps {
                let t = f64::from(step) / f64::from(steps);
                wall[at(Point::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t))] = true;
            }
        }
    }
    let mut outside = vec![false; CELLS * CELLS];
    let mut stack: Vec<usize> = (0..CELLS).flat_map(|k| [k, CELLS * (CELLS - 1) + k, CELLS * k, CELLS * k + CELLS - 1]).collect();
    while let Some(here) = stack.pop() {
        if wall[here] || outside[here] {
            continue;
        }
        outside[here] = true;
        let (x, y) = (here % CELLS, here / CELLS);
        for next in
            [(x > 0).then(|| here - 1), (x + 1 < CELLS).then(|| here + 1), (y > 0).then(|| here - CELLS), (y + 1 < CELLS).then(|| here + CELLS)]
                .into_iter()
                .flatten()
        {
            stack.push(next);
        }
    }
    outside[at(target)]
}

#[test]
fn each_own_figure_has_the_outline_corners_and_arcs_of_the_table() {
    let mut wrong = Vec::new();
    for case in &CASES {
        for units in ["metric", "us"] {
            let d = drop_in(case.id, units);
            let (w, h) = frame(&d);
            let pieces = d.pieces();
            for &corner in case.corners {
                let off = apart(&pieces, corner, (w, h));
                wrong.extend((off > OUTLINE_NEAR).then(|| format!("{} {units}: {corner:?} is {off:.4} of the longer side off", case.id)));
            }
        }
    }
    assert!(wrong.is_empty(), "{} outline places are off:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn each_connection_point_stands_on_or_in_its_own_figure() {
    let mut wrong = Vec::new();
    for case in &CASES {
        for units in ["metric", "us"] {
            let d = drop_in(case.id, units);
            let (w, h) = frame(&d);
            let pieces = d.pieces();
            for (n, &point) in case.points.iter().enumerate() {
                let off = apart(&pieces, point, (w, h));
                let outside = reached_from_outside(&pieces, point, (w, h));
                let beside = case.beside.contains(&n);
                if beside {
                    let good = outside && off > BESIDE_NEAR;
                    wrong.extend((!good).then(|| format!("{} {units}: {point:?} is not off the figure ({off:.4})", case.id)));
                } else {
                    let off_it = outside && off > POINT_NEAR;
                    wrong.extend(off_it.then(|| format!("{} {units}: {point:?} is off the figure ({off:.4})", case.id)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} connection points are off their figure:\n{}", wrong.len(), wrong.join("\n"));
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

/// The place of connection point `n` of `d`, from 0, on the page.
fn point_on_page(d: &Dropped, n: usize) -> Point {
    let (w, h) = frame(d);
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap());
    let row = RowKey::Ix(u32::try_from(n).unwrap());
    let coordinate = |cell: &str| worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", None, row.clone(), cell)).unwrap_or(0.0);
    d.to_page() * Point::new(coordinate("X") / w, coordinate("Y") / h)
}

#[test]
fn a_line_glued_to_each_point_of_an_own_figure_ends_there() {
    let mut wrong = Vec::new();
    for case in &CASES {
        for units in ["metric", "us"] {
            let mut d = drop_in(case.id, units);
            let mut lines = Vec::new();
            for n in 0..case.points.len() {
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": d.id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                lines.push((n, u32::try_from(added["id"].as_u64().unwrap()).unwrap()));
            }
            for (n, line) in &lines {
                let what = format!("{} {units} point {}", case.id, n + 1);
                let (got, glued) = end(&d, *line, "Begin");
                let meant = point_on_page(&d, *n);
                wrong.extend((!glued || got.distance(meant) >= 2e-3).then(|| format!("{what}: begins at {got:?}, not {meant:?}, glued {glued}")));
            }
            d.command("shape.move", json!({ "page": 1, "ids": [d.id], "dx": 0.25, "dy": -0.125 }));
            for (n, line) in &lines {
                let what = format!("{} {units} point {} moved", case.id, n + 1);
                let (moved, glued) = end(&d, *line, "Begin");
                let meant = point_on_page(&d, *n);
                wrong.extend((!glued || moved.distance(meant) >= 2e-3).then(|| format!("{what}: moved to {moved:?}, not {meant:?}")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} glued ends are off their points:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn each_own_figure_reads_back_the_same_in_every_format() {
    for case in &CASES {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let dir = Dir::new();
                let mut made = drop_in(case.id, units);
                let path = dir.path(name);
                run(&mut made.s, "file.save_as", json!({ "path": path }));
                let mut read = Session::isolated();
                run(&mut read, "file.open", json!({ "path": path }));
                assert_reads_back_as_made(made.s.document().unwrap(), read.document().unwrap(), 0, &format!("{} {units} as {name}", case.id));
            }
        }
    }
}

/// Gives the first master of `s` the old identity `old` and a red fill and line as what an earlier release drew.
fn hold_as_an_earlier_release(s: &mut Session, old: &str) {
    s.edit("hold the drawing as an earlier release", |doc| {
        let master = doc.masters.get_mut(0).unwrap();
        let pairs = master.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { old.to_owned() } else { value.to_owned() }));
        let raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
        let master = Arc::make_mut(master);
        master.raw = raw;
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.set_cell(&CellAddr::direct("FillForegnd"), diacraft_doc::Cell::with_formula("RGB(255,0,0)", None)).unwrap();
        sheet.set_cell(&CellAddr::direct("LineColor"), diacraft_doc::Cell::with_formula("RGB(255,0,0)", None)).unwrap();
        Ok(())
    })
    .unwrap();
}

/// Whether the first master of `doc` holds the old identity `old` and the red fill and line.
fn kept_as_drawn(doc: &Document, old: &str) -> bool {
    let Some(master) = doc.masters.iter().find(|master| master.raw.get("BaseID") == Some(old)) else { return false };
    let Some(shape) = master.shapes.get(0) else { return false };
    ["FillForegnd", "LineColor"]
        .iter()
        .all(|cell| shape.sheet.cell(cell).and_then(|cell| cell.formula.text()).is_some_and(|text| text.eq_ignore_ascii_case("RGB(255,0,0)")))
}

#[test]
fn a_drawing_of_0_3_0_with_an_own_figure_opens_as_it_was_drawn() {
    let mut wrong = Vec::new();
    for case in &CASES {
        for (units, old) in [("metric", case.old_metric), ("us", case.old_us)] {
            if former_identities::known(old) != Some(case.id) {
                wrong.push(format!("{} {units}: {old} is known as {:?}", case.id, former_identities::known(old)));
                continue;
            }
            let mut made = drop_in(case.id, units);
            hold_as_an_earlier_release(&mut made.s, old);
            let dir = Dir::new();
            let path = dir.path("old.diacraft");
            run(&mut made.s, "file.save_as", json!({ "path": path }));
            let mut read = Session::isolated();
            run(&mut read, "file.open", json!({ "path": path }));
            let doc = read.document().unwrap();
            if !kept_as_drawn(doc, old) {
                wrong.push(format!("{} {units}: the master lost {old} or its red fill and line", case.id));
                continue;
            }
            assert_reads_back_as_made(made.s.document().unwrap(), doc, 0, &format!("{} {units} of 0.3.0", case.id));
        }
    }
    assert!(wrong.is_empty(), "{} old drawings did not open as drawn:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_screen_of_the_workstation_hides_the_edges_of_its_unit_behind_it() {
    for units in ["metric", "us"] {
        let d = drop_in("enterprise-application.workstation", units);
        let (w, h) = frame(&d);
        let pieces = d.pieces();
        let line_off = |place| {
            pieces.iter().filter(|piece| piece.lined).map(|piece| apart(std::slice::from_ref(piece), place, (w, h))).fold(f64::INFINITY, f64::min)
        };
        let top = [(0.0, 0.19), (1.0, 0.19), (1.125, 0.346), (0.125, 0.346)];
        assert!(pieces.iter().any(|piece| piece.filled && piece.passes_all(&top)), "{units}: the top face of the unit is filled");
        // The back edge of the unit's top face and its left slant, where the screen stands before them.
        for place in [(0.5, 0.346), (0.99, 0.346), (0.088, 0.3)] {
            let off = line_off(place);
            assert!(off > BESIDE_NEAR, "{units}: a line runs through the screen at {place:?}: {off:.4} off");
        }
        // The keyboard stands as clear of the unit's lower edge as of its upper one: its own lower edge does not run into that line.
        let (clear, edge) = (line_off((0.5, 0.02)), line_off((0.5, 0.04)));
        assert!(clear > BESIDE_NEAR && edge <= OUTLINE_NEAR, "{units}: the keyboard's lower edge: {clear:.4} and {edge:.4}");
        // What of the two edges stands beside the screen.
        for place in [(0.036, 0.235), (1.07, 0.346)] {
            let off = line_off(place);
            assert!(off <= OUTLINE_NEAR, "{units}: the edge beside the screen is not drawn at {place:?}: {off:.4} off");
        }
    }
}

#[test]
fn the_head_of_the_user_is_round() {
    for units in ["metric", "us"] {
        let d = drop_in("enterprise-application.user", units);
        let (w, h) = frame(&d);
        let pieces = d.pieces();
        // Nothing but the head reaches the top of the box.
        let head = pieces.iter().find(|piece| piece.passes((0.5, 1.0))).expect("the head");
        let [x0, y0, x1, y1] = head.bounds();
        let (wide, high) = ((x1 - x0) * w, (y1 - y0) * h);
        assert!((wide - high).abs() <= 0.01 * high, "{units}: the head is {wide:.4} wide and {high:.4} high");
    }
}
