//! The renewed Marketing Diagrams and Banners figures: their outlines, their points, a line glued to each point, and the files that hold them.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

/// How far a place may lie from the figure, as a share of the longer side of the box.
const NEAR: f64 = 1.1e-3;

/// The arrow of the Step chart and of Add-on step: the share of its length at which its head begins, one millimetre of 7.03125 mm.
const ARROW_NECK: f64 = 193.0 / 225.0;

/// The depth of the 3-D matrix's blocks, a share of the width to the right and down.
const DEPTH: f64 = 0.061;

/// The eight masters, and the places of their connection points, as shares of the box from its lower left corner.
const PLACES: [(&str, &[(f64, f64)]); 8] = [
    ("banners.badge-ribbon", &[(1.0, 0.81), (1.0, 0.19), (0.035, 0.5)]),
    ("banners.double-folded-ribbon", &[(1.0, 0.83), (0.0, 0.83), (0.0, 0.2), (1.0, 0.2)]),
    ("banners.single-folded-ribbon", &[(0.0, 0.8), (1.0, 0.8), (0.0, 0.0), (1.0, 0.0)]),
    ("marketing.3-d-matrix", &[(0.225, 0.0), (0.775, 0.0), (0.225, 1.0), (0.775, 1.0), (0.0, 0.2143), (0.0, 0.7857), (1.0, 0.2143), (1.0, 0.7857)]),
    (
        "marketing.3-d-matrix-with-labels",
        &[(0.225, 1.4286), (0.225, 0.0), (0.775, 1.4286), (0.775, 0.0), (-0.3, 0.2143), (-0.3, 0.7857), (1.0, 0.2143), (1.0, 0.7857)],
    ),
    ("marketing.add-on-step", &[(0.6667, 0.0), (0.6667, 1.0)]),
    ("marketing.matrix", &[(1.0, 0.25), (1.0, 0.75), (0.75, 0.0), (0.25, 0.0), (0.25, 1.4), (0.75, 1.4), (-0.25, 0.25), (-0.25, 0.75)]),
    ("marketing.step-chart", &[(0.125, 1.0), (0.5, 1.0), (0.875, 1.0), (0.875, 0.0), (0.125, 0.0), (0.5, 0.0)]),
];

/// Drops `master` on a new drawing of `units`, its middle at (4, 5) inches.
fn drop_in(master: &str, units: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The width and height of the box of `d`.
fn size(d: &Dropped) -> (f64, f64) {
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

/// The four corners of the rectangle `frame`, in shares of the box.
fn corners((x0, y0, x1, y1): (f64, f64, f64, f64)) -> Vec<(f64, f64)> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// The corners of a block whose front is `front` and whose depth reaches `depth` to the right and down.
fn block_corners(front: (f64, f64, f64, f64), (dx, dy): (f64, f64)) -> Vec<(f64, f64)> {
    let (x0, y0, x1, y1) = front;
    let mut out = corners(front);
    out.extend([(x1 + dx, y1 - dy), (x1 + dx, y0 - dy), (x0 + dx, y0 - dy)]);
    out
}

/// The corners of an arrow whose box is `frame`.
fn arrow_corners((x0, y0, x1, y1): (f64, f64, f64, f64)) -> Vec<(f64, f64)> {
    let (h, middle) = (y1 - y0, (y0 + y1) / 2.0);
    let neck = x0 + (x1 - x0) * ARROW_NECK;
    vec![(x0, y0 + h * 0.25), (x0, y0 + h * 0.75), (neck, y0 + h * 0.25), (neck, y0 + h * 0.75), (neck, y0), (neck, y1), (x1, middle)]
}

/// The corners of the two arrows in the gap `(from, to)` of the box, at the two heights of the chart.
fn gap_arrows(from: f64, to: f64) -> Vec<(f64, f64)> {
    let (wide, middle) = (0.75 * (to - from), (from + to) / 2.0);
    let (x0, x1) = (middle - wide / 2.0, middle + wide / 2.0);
    let mut out = Vec::new();
    for (y0, y1) in [(2.0 / 7.0, 3.0 / 7.0), (11.0 / 14.0, 13.0 / 14.0)] {
        out.extend(arrow_corners((x0, y0, x1, y1)));
    }
    out
}

/// The corners and arc places of the renewed figure of `master`, as shares of a box of `w` by `h`.
fn outline(master: &str, w: f64, h: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    match master {
        "marketing.matrix" => {
            for x in [0.0, 0.5, 1.0] {
                for y in [0.0, 0.5, 1.0] {
                    out.push((x, y));
                }
            }
            for x in [0.0, 0.5, 1.0] {
                for y in [1.12, 1.4] {
                    out.push((x, y));
                }
            }
            for x in [-0.25, -0.075] {
                for y in [0.0, 0.5, 1.0] {
                    out.push((x, y));
                }
            }
        }
        "marketing.3-d-matrix" | "marketing.3-d-matrix-with-labels" => {
            let depth = (DEPTH, DEPTH * w / h);
            for (x0, x1) in [(0.0, 0.45), (0.55, 1.0)] {
                for (y0, y1) in [(0.0, 0.428_571), (0.571_429, 1.0)] {
                    out.extend(block_corners((x0, y0, x1, y1), depth));
                }
            }
            if master.ends_with("with-labels") {
                for (x0, x1) in [(0.0, 0.45), (0.55, 1.0)] {
                    out.extend(block_corners((x0, 1.142_857, x1, 1.428_571), depth));
                }
                for (y0, y1) in [(0.0, 0.428_571), (0.571_429, 1.0)] {
                    out.extend(block_corners((-0.3, y0, -0.1, y1), depth));
                }
            }
        }
        "marketing.step-chart" => {
            for (x0, x1) in [(0.0, 0.25), (0.375, 0.625), (0.75, 1.0)] {
                out.extend(corners((x0, 0.0, x1, 0.642_857)));
                out.extend(corners((x0, 0.714_286, x1, 1.0)));
            }
            out.extend(gap_arrows(0.25, 0.375));
            out.extend(gap_arrows(0.625, 0.75));
        }
        "marketing.add-on-step" => {
            out.extend(corners((1.0 / 3.0, 0.0, 1.0, 0.642_857)));
            out.extend(corners((1.0 / 3.0, 0.714_286, 1.0, 1.0)));
            out.extend(gap_arrows(0.0, 1.0 / 3.0));
        }
        "banners.badge-ribbon" => {
            out.extend([(1.0, 0.81), (0.924, 0.5), (1.0, 0.19)]);
            let (cx, cy) = (0.2015, 0.5);
            for k in 0..14_u8 {
                let tip = (90.0 + 360.0 * f64::from(k) / 14.0).to_radians();
                let dent = (90.0 + 180.0 / 14.0 + 360.0 * f64::from(k) / 14.0).to_radians();
                out.push((cx + 0.208 * tip.cos(), cy + 10.4 / 21.0 * tip.sin()));
                out.push((cx + 0.166 * dent.cos(), cy + 8.3 / 21.0 * dent.sin()));
            }
            for k in 0..8_u8 {
                let angle = (360.0 * f64::from(k) / 8.0).to_radians();
                out.push((cx + 7.0 / 50.0 * angle.cos(), cy + 7.0 / 21.0 * angle.sin()));
            }
        }
        "banners.double-folded-ribbon" => {
            out.extend(corners((0.0, 0.2, 1.0, 0.83)));
            out.extend([(0.0, 0.2), (0.0, 0.83), (0.161, 1.0), (0.161, 0.37)]);
            out.extend([(0.782, 0.2), (1.0, 0.2), (0.782, 0.0)]);
        }
        "banners.single-folded-ribbon" => {
            out.extend(corners((0.0, 0.0, 1.0, 0.8)));
            out.extend([(0.695, 0.8), (0.695, 1.0), (1.0, 0.8)]);
        }
        _ => {}
    }
    out
}

/// The place of the end `name` of the shape `id` on the page, and whether it is glued.
fn end(d: &Dropped, id: u32, name: &str) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: String| worked.number_at(&res, &sheet, &CellAddr::direct(&cell)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == id);
    (Point::new(number(format!("{name}X")), number(format!("{name}Y"))), glued)
}

/// Why the outline of `pieces` lacks `places` of `master`, or `None` where it has them all.
fn missing(pieces: &[Piece], places: &[(f64, f64)], (w, h): (f64, f64), what: &str) -> Vec<String> {
    places
        .iter()
        .filter_map(|&place| {
            let off = apart(pieces, place, (w, h));
            (off > NEAR).then(|| format!("{what}: {place:?} is {off:.4} of the longer side from the figure"))
        })
        .collect()
}

#[test]
fn the_renewed_marketing_and_banner_figures_have_their_corners_and_arcs() {
    let mut wrong = Vec::new();
    for (master, _) in PLACES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h) = size(&d);
            let pieces = d.pieces();
            let what = format!("{master} {units}");
            wrong.extend(missing(&pieces, &outline(master, w, h), (w, h), &what));
        }
    }
    assert!(wrong.is_empty(), "{} places are off the figures:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_points_of_the_renewed_marketing_and_banner_figures_stand_on_them() {
    let mut wrong = Vec::new();
    for (master, places) in PLACES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h) = size(&d);
            let pieces = d.pieces();
            let what = format!("{master} {units}");
            wrong.extend(missing(&pieces, places, (w, h), &what));
        }
    }
    assert!(wrong.is_empty(), "{} points are off their figures:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_renewed_marketing_and_banner_drops_stand_unflipped_and_unturned() {
    let mut wrong = Vec::new();
    for (master, _) in PLACES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            for cell in ["FlipX", "FlipY", "Angle"] {
                let value = d.number(None, cell);
                if value.abs() > 1e-9 {
                    wrong.push(format!("{master} {units} {cell} is {value}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} cells are not level:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_line_glued_to_each_point_of_the_renewed_marketing_and_banner_figures_ends_there() {
    let mut wrong = Vec::new();
    for (master, places) in PLACES {
        for units in ["metric", "us"] {
            let mut d = drop_in(master, units);
            for (n, &(x, y)) in places.iter().enumerate() {
                let what = format!("{master} {units} point {}", n + 1);
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": d.id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                let (got, glued) = end(&d, line, "Begin");
                let meant = d.to_page() * Point::new(x, y);
                if !(glued && got.distance(meant) < 1e-4) {
                    wrong.push(format!("{what}: begins at {got:?}, the point is at {meant:?}, glued {glued}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} glued ends are off their points:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_renewed_marketing_and_banner_figures_are_the_same_in_every_file() {
    let mut wrong = Vec::new();
    for (master, places) in PLACES {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let dir = Dir::new();
                let mut made = drop_in(master, units);
                let (w, h) = size(&made);
                let before = made.pieces();
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                let opened = Dropped { s, id };
                let (ow, oh) = size(&opened);
                let pieces = opened.pieces();
                let what = format!("{master} {units} {name}");
                if (ow - w).abs() > NEAR * w.max(h) || (oh - h).abs() > NEAR * w.max(h) {
                    wrong.push(format!("{what}: the box is {ow} by {oh}, was {w} by {h}"));
                }
                if pieces.len() != before.len() {
                    wrong.push(format!("{what}: {} pieces, were {}", pieces.len(), before.len()));
                }
                wrong.extend(missing(&pieces, &outline(master, ow, oh), (ow, oh), &what));
                wrong.extend(missing(&pieces, places, (ow, oh), &what));
                for cell in ["FlipX", "FlipY", "Angle"] {
                    if opened.number(None, cell).abs() > 1e-9 {
                        wrong.push(format!("{what}: {cell} is not level"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} changes in a file:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_renewed_ribbon_folds_are_a_darker_tint_of_the_front() {
    let mut wrong = Vec::new();
    for (master, members) in [
        ("banners.badge-ribbon", &["Ribbon"][..]),
        ("banners.double-folded-ribbon", &["Flap", "Fold"][..]),
        ("banners.single-folded-ribbon", &["Fold"][..]),
    ] {
        let d = drop_in(master, "metric");
        let pieces = d.pieces();
        for name in members {
            match pieces.iter().find(|piece| piece.member == *name) {
                Some(piece) if piece.fill.contains("TINT(Sheet.5!FillForegnd,-25)") => {}
                Some(piece) => wrong.push(format!("{master}: {name} has fill {:?}", piece.fill)),
                None => wrong.push(format!("{master}: no member {name}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{} folds are not a darker tint:\n{}", wrong.len(), wrong.join("\n"));
}
