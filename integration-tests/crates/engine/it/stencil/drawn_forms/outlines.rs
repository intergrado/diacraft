//! The outlines, points, drop poses and glue of the nine pipe, plumbing, air and map masters whose figures follow their connection points.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

const MM_PER_INCH: f64 = 25.4;

const MASTERS: [&str; 9] = [
    "hvac-controls-equipment.water-flow-meter",
    "hvac-equipment.centrifugal-fan",
    "pipes-1.elbow-45",
    "pipes-1.elbow-90",
    "pipes-1.stirring-fan",
    "pipes-2.liquid-seal-open-closed",
    "pipes-2.y-strainer",
    "plumbing.shower-head",
    "ee-maps-charts.earth-tracking-station",
];

const SHAPES: [(&str, &[(f64, f64)]); 8] = [
    ("hvac-controls-equipment.water-flow-meter", &[(0.0, 0.7), (0.0, 1.3), (0.5, 1.1), (1.0, 1.3), (1.0, 0.7), (0.5, 0.9), (0.5, 0.0)]),
    (
        "hvac-equipment.centrifugal-fan",
        &[
            (0.5, 1.0),
            (-0.25, 1.0),
            (-0.25, 0.65),
            (0.023030, 0.65),
            (0.0, 0.5),
            (0.005791, 0.575879),
            (0.146447, 0.146447),
            (0.5, 0.0),
            (0.853553, 0.146447),
            (1.0, 0.5),
            (0.853553, 0.853553),
            (0.5, 1.0),
            (0.7, 0.5),
            (0.5, 0.7),
            (0.3, 0.5),
            (0.5, 0.3),
        ],
    ),
    ("pipes-1.elbow-45", &[(0.0, 1.0), (0.457673, 0.256282), (0.632362, 0.066605), (0.838423, 0.0), (1.0, 0.0)]),
    ("pipes-1.elbow-90", &[(0.0, 1.0), (0.0, 0.636276), (0.194188, 0.186361), (0.663, 0.0), (1.0, 0.0)]),
    ("pipes-1.stirring-fan", &[(0.143, 1.0), (0.857, 0.0), (0.857, 1.0), (0.143, 0.0), (1.0, 0.5), (0.0, 0.5), (0.5, 0.5), (0.5, 1.6)]),
    (
        "pipes-2.liquid-seal-open-closed",
        &[(0.0, 0.0), (0.714, 0.0), (0.714, 0.625), (0.0, 0.625), (0.357, 0.1875), (0.357, 1.0), (0.0, 0.375), (1.0, 0.375)],
    ),
    (
        "pipes-2.y-strainer",
        &[(0.0, 0.0), (0.339912, 0.0), (0.652391, -1.562348), (0.847609, -0.937652), (0.660088, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
    ),
    ("plumbing.shower-head", &[(0.0, 1.0), (1.0, 1.0), (0.5, 1.0), (0.5, 0.5), (0.2, 0.6), (0.8, 0.6)]),
];

const POSES: [(&str, f64, f64); 9] = [
    ("hvac-controls-equipment.water-flow-meter", 0.0, 0.0),
    ("hvac-equipment.centrifugal-fan", 1.0, 0.0),
    ("pipes-1.elbow-45", 1.0, 180.0),
    ("pipes-1.elbow-90", 1.0, -180.0),
    ("pipes-1.stirring-fan", 0.0, 0.0),
    ("pipes-2.liquid-seal-open-closed", 0.0, 0.0),
    ("pipes-2.y-strainer", 0.0, 0.0),
    ("plumbing.shower-head", 0.0, 0.0),
    ("ee-maps-charts.earth-tracking-station", 0.0, 0.0),
];

fn drop_in(master: &str, units: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

fn frame(d: &Dropped) -> (f64, f64, usize) {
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

fn points(d: &Dropped) -> Vec<(f64, f64)> {
    let (w, h, count) = frame(d);
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let sheet = SheetRef::Shape(at);
    let number = |n: usize, cell: &str| {
        let row = RowKey::Ix(u32::try_from(n).unwrap());
        worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", None, row, cell)).unwrap_or(f64::NAN)
    };
    (0..count).map(|n| (number(n, "X") / w, number(n, "Y") / h)).collect()
}

fn apart(pieces: &[Piece], place: (f64, f64), (w, h): (f64, f64)) -> f64 {
    let at = |p: Point| Point::new(p.x * w, p.y * h);
    let target = at(Point::new(place.0, place.1));
    let step = |pair: &[Point]| (pair[1].distance(pair[0]) < 0.05).then(|| Line::new(at(pair[0]), at(pair[1])));
    let segments = pieces.iter().flat_map(|piece| piece.points.windows(2).filter_map(step));
    let ends = pieces.iter().flat_map(|piece| piece.points.iter()).map(|&p| at(p).distance(target));
    let near = segments.map(|line| line.nearest(target, 1e-9).distance_sq.sqrt()).chain(ends);
    near.fold(f64::INFINITY, f64::min) / w.max(h)
}

fn inside(points: &[Point], at: Point) -> bool {
    let mut cuts = 0usize;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            cuts += 1;
        }
    }
    cuts % 2 == 1
}

fn places(master: &str, w: f64, h: f64) -> Vec<(f64, f64)> {
    if master == "ee-maps-charts.earth-tracking-station" {
        return earth_places(w, h);
    }
    SHAPES.iter().find(|(id, _)| *id == master).map_or_else(Vec::new, |(_, places)| places.to_vec())
}

fn earth_places(w: f64, h: f64) -> Vec<(f64, f64)> {
    let (w_mm, h_mm) = (w * MM_PER_INCH, h * MM_PER_INCH);
    let base = 5.0 / 11.0;
    let centre = (0.5, base / 2.0);
    let (rx, ry) = (1.56 / w_mm, 1.56 / h_mm);
    let mut out = vec![
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, base),
        (0.0, base),
        (0.5, 0.0),
        (0.5, base),
        (0.5, 1.0),
        (0.0, 1.028409),
        (0.5, 0.914773),
        (1.0, 1.028409),
        (centre.0 + rx, centre.1),
        (centre.0 - rx, centre.1),
        (centre.0, centre.1 + ry),
        (centre.0, centre.1 - ry),
        (0.25, 0.632),
        (0.75, 0.768),
        (0.25, 0.768),
        (0.75, 0.632),
    ];
    for (cx, cy) in [(0.125, 0.125), (0.875, 0.125), (0.875, 0.875), (0.125, 0.875)] {
        let target = (cx, cy * base);
        out.push(target);
        let (dx, dy) = ((target.0 - centre.0) * w_mm, (target.1 - centre.1) * h_mm);
        let d = dx.hypot(dy);
        out.push(((centre.0 * w_mm + 1.56 * dx / d) / w_mm, (centre.1 * h_mm + 1.56 * dy / d) / h_mm));
    }
    out
}

fn end(d: &Dropped, id: u32, name: &str) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: String| worked.number_at(&res, &sheet, &CellAddr::direct(&cell)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == id);
    (Point::new(number(format!("{name}X")), number(format!("{name}Y"))), glued)
}

#[test]
fn the_figures_of_pipes_hvac_plumbing_and_maps_pass_their_outline_corners_and_arcs() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for place in places(master, w, h) {
                let off = apart(&pieces, place, (w, h));
                wrong.extend((off > 0.001).then(|| format!("{master} {units}: {place:?} is {off:.4} of the longer side from the drawing")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} places are off the drawing:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_points_of_pipes_hvac_plumbing_and_maps_stand_on_their_outlines_or_inside_them() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for (n, &place) in points(&d).iter().enumerate() {
                let off = apart(&pieces, place, (w, h));
                if master == "hvac-equipment.centrifugal-fan" && n == 4 {
                    let held = pieces.iter().any(|piece| piece.filled && inside(&piece.points, Point::new(place.0, place.1)));
                    wrong.extend((!held).then(|| format!("{master} {units}: point {} at {place:?} is not inside the filled figure", n + 1)));
                } else {
                    wrong.extend(
                        (off > 0.001)
                            .then(|| format!("{master} {units}: point {} at {place:?} is {off:.4} of the longer side from the drawing", n + 1)),
                    );
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} points are off the drawing:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_drops_of_pipes_hvac_plumbing_and_maps_have_their_figures_flip_and_turn() {
    let mut wrong = Vec::new();
    for (master, flip, angle) in POSES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let flip_x = if d.number(None, "FlipX") != 0.0 { 1.0 } else { 0.0 };
            let flip_y = if d.number(None, "FlipY") != 0.0 { 1.0 } else { 0.0 };
            let degrees = d.number(None, "Angle").to_degrees();
            if flip_x != flip || flip_y != 0.0 || (degrees - angle).abs() > 1e-6 {
                wrong.push(format!("{master} {units}: FlipX {flip_x}, FlipY {flip_y}, Angle {degrees}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} drops are posed otherwise:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_figures_of_pipes_hvac_plumbing_and_maps_have_no_old_marks() {
    let mut wrong = Vec::new();
    let absent = [("hvac-controls-equipment.water-flow-meter", &[(0.1, 0.5)][..]), ("pipes-2.y-strainer", &[(0.5, 0.7), (0.5, 0.0)][..])];
    for units in ["metric", "us"] {
        for (master, places) in absent {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for &place in places {
                let off = apart(&pieces, place, (w, h));
                wrong.extend((off <= 0.01).then(|| format!("{master} {units}: a former mark is still at {place:?}")));
            }
        }
        let shower = drop_in("plumbing.shower-head", units);
        let pieces = shower.pieces();
        wrong.extend(
            pieces.iter().any(|piece| piece.filled || piece.curved).then(|| format!("plumbing.shower-head {units}: a circle or filled face remains")),
        );
    }
    assert!(wrong.is_empty(), "{} old marks remain:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn lines_glued_to_the_points_of_pipes_hvac_plumbing_and_maps_end_there_and_the_three_formats_keep_them() {
    let mut wrong = Vec::new();
    let dir = Dir::new();
    for (master, flip, angle) in POSES {
        for units in ["metric", "us"] {
            for ext in ["vsdx", "odg", "diacraft"] {
                let what = format!("{master} {units} .{ext}");
                let mut d = drop_in(master, units);
                let (_, _, count) = frame(&d);
                let want_points = points(&d);
                let mut lines = Vec::new();
                for (n, place) in want_points.iter().enumerate().take(count) {
                    let added = d.command("connector.add", json!({ "page": 1, "from": { "id": d.id, "point": n }, "to": { "x": 0.3, "y": 0.3 } }));
                    let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                    let want = d.to_page() * Point::new(place.0, place.1);
                    let (got, glued) = end(&d, line, "Begin");
                    if !(glued && got.distance(want) < 1e-4) {
                        wrong.push(format!("{what} point {}: the line begins at {got:?}, the point is at {want:?}, glued {glued}", n + 1));
                    }
                    lines.push((line, n));
                }
                let path = dir.path(&format!("{}-{units}.{ext}", master.replace('.', "_")));
                run(&mut d.s, "file.save_as", json!({ "path": path }));
                let id = d.id;
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": path }));
                let back = Dropped { s, id };
                let got_points = points(&back);
                if got_points.len() != want_points.len()
                    || got_points.iter().zip(&want_points).any(|(a, b)| (a.0 - b.0).abs() > 2e-3 || (a.1 - b.1).abs() > 2e-3)
                {
                    wrong.push(format!("{what}: points changed to {got_points:?}"));
                }
                let (back_w, back_h, _) = frame(&back);
                let pieces = back.pieces();
                for place in places(master, back_w, back_h) {
                    let off = apart(&pieces, place, (back_w, back_h));
                    wrong.extend((off > 0.001).then(|| format!("{what}: {place:?} is {off:.4} of the longer side from the drawing after opening")));
                }
                let flip_x = if back.number(None, "FlipX") != 0.0 { 1.0 } else { 0.0 };
                let flip_y = if back.number(None, "FlipY") != 0.0 { 1.0 } else { 0.0 };
                let degrees = back.number(None, "Angle").to_degrees();
                if flip_x != flip || flip_y != 0.0 || (degrees - angle).abs() > 1e-6 {
                    wrong.push(format!("{what}: pose changed to FlipX {flip_x}, FlipY {flip_y}, Angle {degrees}"));
                }
                for (line, n) in lines {
                    let want = back.to_page() * Point::new(got_points[n].0, got_points[n].1);
                    let (got, glued) = end(&back, line, "Begin");
                    if !(glued && got.distance(want) < 1e-4) {
                        wrong.push(format!("{what} point {}: the line ends at {got:?}, the point is at {want:?}, glued {glued}", n + 1));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} glued lines or files changed:\n{}", wrong.len(), wrong.join("\n"));
}
