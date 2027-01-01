//! The eleven masters whose connection points stood off their drawing: their figures have the
//! corners and arcs the stencil pages give, every point stands on or inside its figure, a line
//! glued to a point ends there, the figure and its points survive a save in every format, and a
//! drawing from an older release keeps the shape it holds when it is opened.

use std::f64::consts::TAU;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, RawAttrs, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::test_support::former_identities;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

/// A share of the longer side of the box, with the least room for the three decimals of the page.
const NEAR: f64 = 1.1e-3;

/// How many points [`Piece::points`] holds for one segment of a path.
const SAMPLES: usize = 129;

/// Each master and the number of its connection points.
const MASTERS: [(&str, usize); 11] = [
    ("com-ole.com-object", 31),
    ("com-ole.open-folder", 4),
    ("ee-maps-charts.space-station", 7),
    ("ee-rotating-mechanical.brush", 1),
    ("ee-switches-relays.circuit-breaker", 3),
    ("ui-dialogs.resize-grabber", 1),
    ("ui-toolbars.menu-item", 2),
    ("ui-toolbars.menu-bar-item", 2),
    ("ui-controls.list-box-item", 2),
    ("garden-accessories.wood-gate", 2),
    ("garden-accessories-classic.wood-gate", 2),
];

/// Each master and the identity that release 0.3.0 wrote for it.
const OLD: [(&str, &str); 11] = [
    ("com-ole.com-object", "{D1AC026C-0000-4000-8000-000000000001}"),
    ("com-ole.open-folder", "{D1AC026C-0000-4000-8000-000000000010}"),
    ("ee-maps-charts.space-station", "{D1AC03B0-0000-4000-8000-00000000000A}"),
    ("ee-rotating-mechanical.brush", "{D1AC03B1-0000-4000-8000-000000000003}"),
    ("ee-switches-relays.circuit-breaker", "{D1AC03A6-0000-4000-8000-00000000002F}"),
    ("ui-dialogs.resize-grabber", "{D1AC030C-0000-4000-8000-00000000000D}"),
    ("ui-toolbars.menu-item", "{D1AC030D-0000-4000-8000-000000000004}"),
    ("ui-toolbars.menu-bar-item", "{D1AC030D-0000-4000-8000-000000000002}"),
    ("ui-controls.list-box-item", "{D1AC030E-0000-4000-8000-000000000006}"),
    ("garden-accessories.wood-gate", "{D1AC034F-0000-4000-8000-000000000008}"),
    ("garden-accessories-classic.wood-gate", "{D1AC035A-0000-4000-8000-000000000008}"),
];

/// Drops `master` on a new drawing of `units`, its middle at (4, 5) inches.
fn drop_in(master: &str, units: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The width and height of the box and the number of connection points of the shape.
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

/// The places of the connection points, as shares of the box.
fn points(d: &Dropped) -> Vec<(f64, f64)> {
    let doc = d.s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let inv = d.to_page().inverse();
    diacraft_engine::draw::connection_points(doc, page, d.id)
        .into_iter()
        .map(|point| {
            let at = inv * Point::new(point.x, point.y);
            (at.x, at.y)
        })
        .collect()
}

/// Adds a ring of `n` points on the ellipse about `centre` with the shares `rx` and `ry`.
fn ring(out: &mut Vec<(f64, f64)>, centre: (f64, f64), rx: f64, ry: f64, n: u16) {
    for k in 0..n {
        let a = TAU * f64::from(k) / f64::from(n);
        out.push((centre.0 + rx * a.cos(), centre.1 + ry * a.sin()));
    }
}

/// The places the drawn outline of `master` passes, as shares of its box.
fn outline_places(master: &str, d: &Dropped) -> Vec<(f64, f64)> {
    match master {
        "com-ole.com-object" => {
            let centre = points(d).get(20).copied().unwrap_or((0.4947, 1.299_618));
            // The stem ends at the rim of the circle, 1.59 mm of the box's 25 under its middle: 1.236 on a metric page.
            let mut out = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (centre.0, 1.0), (centre.0, centre.1 - 1.59 / 25.0)];
            ring(&mut out, centre, 1.59 / 20.0, 1.59 / 25.0, 16);
            out
        }
        "com-ole.open-folder" => {
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0), (0.406_25, 1.1875), (0.093_75, 1.1875), (0.0, 1.0), (1.375, 0.75), (0.375, 0.75)]
        }
        "ee-maps-charts.space-station" => {
            let mut out = vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
            ring(&mut out, (0.5, 0.5), 1.67 / 5.0, 1.67 / 5.0, 16);
            out
        }
        "ee-rotating-mechanical.brush" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        "ee-switches-relays.circuit-breaker" => {
            vec![(0.5, 1.0), (0.5, 0.68), (0.5, 0.3), (0.22, 0.66), (0.5, 0.0), (0.4, 0.58), (0.6, 0.78), (0.4, 0.78), (0.6, 0.58), (0.36, 0.48)]
        }
        "ui-dialogs.resize-grabber" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        "ui-toolbars.menu-item" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.133, 0.0), (0.133, 0.5), (0.133, 1.0)],
        "ui-toolbars.menu-bar-item" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        "ui-controls.list-box-item" => vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        "garden-accessories.wood-gate" | "garden-accessories-classic.wood-gate" => {
            let mut out = vec![(0.9, 1.0), (1.0, 1.0), (1.0, 11.0), (0.9, 11.0), (0.0, 1.0), (0.1, 5.36), (0.294, 8.0), (0.9, 11.0)];
            ring(&mut out, (-0.0625, 0.5), 0.0625, 0.625, 16);
            ring(&mut out, (1.0625, 0.5), 0.0625, 0.625, 16);
            for x in [-0.0625, 1.0625] {
                out.extend([(x, 1.0), (x, 0.0), (x, -0.125)]);
            }
            out
        }
        other => panic!("no outline places for {other}"),
    }
}

/// How far `place` lies from the lines of `pieces`, as a share of the longer side of a box `w` by `h`.
fn apart(pieces: &[Piece], place: (f64, f64), (w, h): (f64, f64)) -> f64 {
    let at = |p: Point| Point::new(p.x * w, p.y * h);
    let target = at(Point::new(place.0, place.1));
    let segments =
        pieces.iter().flat_map(|piece| piece.points.chunks(SAMPLES).flat_map(|run| run.windows(2).map(|pair| Line::new(at(pair[0]), at(pair[1])))));
    let ends = pieces.iter().flat_map(|piece| piece.points.iter()).map(|&p| at(p).distance(target));
    let near = segments.map(|line| line.nearest(target, 1e-9).distance_sq.sqrt()).chain(ends);
    near.fold(f64::INFINITY, f64::min) / w.max(h)
}

/// Whether the closed `piece` holds `place` inside it.
fn holds(piece: &Piece, place: (f64, f64)) -> bool {
    let Some(&last) = piece.points.last() else { return false };
    if piece.points.len() < 4 || piece.points[0].distance(last) > 1e-6 {
        return false;
    }
    let mut held = false;
    for pair in piece.points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.y > place.1) != (b.y > place.1) {
            let x = a.x + (place.1 - a.y) * (b.x - a.x) / (b.y - a.y);
            if place.0 < x {
                held = !held;
            }
        }
    }
    held
}

/// Whether a closed piece of the drawing holds `place` inside it.
fn inside(pieces: &[Piece], place: (f64, f64)) -> bool {
    pieces.iter().any(|piece| holds(piece, place))
}

#[test]
fn the_figures_of_the_eleven_masters_have_the_corners_and_arcs_of_the_pages() {
    let mut wrong = Vec::new();
    for (master, _) in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for &place in &outline_places(master, &d) {
                let off = apart(&pieces, place, (w, h));
                if off > NEAR {
                    wrong.push(format!("{master} {units}: {place:?} is {off:.4} of the longer side from the drawing"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} places are off the drawing:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn each_wood_gate_draws_its_way_as_a_curve_and_has_its_own_look() {
    for master in ["garden-accessories.wood-gate", "garden-accessories-classic.wood-gate"] {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            let arc = [(0.0, 1.0), (0.1, 5.36), (0.294, 8.0), (0.9, 11.0)];
            let on = |piece: &Piece, place: (f64, f64)| apart(std::slice::from_ref(piece), place, (w, h)) <= NEAR;
            assert!(
                pieces.iter().any(|piece| piece.curved && arc.iter().all(|&place| on(piece, place))),
                "{master} {units}: the way of the leaf is a curve through {arc:?}"
            );
        }
        let d = drop_in(master, "metric");
        let leaf = d.pieces().iter().any(|piece| piece.filled && holds(piece, (0.95, 6.0)));
        assert_eq!(leaf, master == "garden-accessories.wood-gate", "{master}: only the current gate fills its leaf and posts");
    }
    let grip = drop_in("ui-dialogs.resize-grabber", "metric").pieces();
    let dots = grip.iter().filter(|piece| piece.member == "Dots" && piece.filled).count();
    let shadows = grip.iter().filter(|piece| piece.member == "Shadows" && piece.filled).count();
    assert_eq!((dots, shadows), (6, 6), "the grip has six dots and their six shadows");
    assert!(
        grip.iter().filter(|piece| piece.member == "Dots").all(|piece| {
            let [x0, y0, x1, y1] = piece.bounds();
            x0 >= 0.5 && y0 >= 0.0 && x1 <= 1.0 && y1 <= 0.5
        }),
        "the dots stand in the lower right half"
    );
}

#[test]
fn the_open_folder_shows_its_back_through_its_flap_and_is_filled_as_one() {
    let d = drop_in("com-ole.open-folder", "metric");
    let (w, h, _) = frame(&d);
    let pieces = d.pieces();
    // The right side of the back, where the flap lies over it.
    let lines = pieces.iter().filter(|piece| piece.lined);
    let off = lines.map(|line| apart(std::slice::from_ref(line), (1.0, 0.375), (w, h))).fold(f64::INFINITY, f64::min);
    assert!(off <= NEAR, "the side of the back under the flap is drawn: {off:.4} off");
    for place in [(0.5, 0.375), (1.1, 0.7), (0.25, 1.1)] {
        assert!(pieces.iter().any(|piece| piece.filled && holds(piece, place)), "the folder is filled at {place:?}");
    }
}

#[test]
fn the_grip_has_a_line_round_it_only_as_the_grip_of_a_scroll_bar() {
    let mut grip = drop_in("ui-dialogs.resize-grabber", "metric");
    let square = |d: &Dropped| d.pieces().iter().filter(|piece| piece.member.is_empty()).map(|piece| (piece.filled, piece.lined)).collect::<Vec<_>>();
    assert_eq!(square(&grip), [(true, false)], "a light square with no line");
    grip.command("shapedata.set", json!({ "id": grip.id, "row": "Type", "value": "Scroll bar" }));
    assert_eq!(square(&grip), [(true, false), (false, true)], "the grip of a scroll bar is framed");
}

#[test]
fn every_point_of_the_eleven_masters_stands_on_or_inside_its_figure() {
    let mut wrong = Vec::new();
    for (master, want) in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, count) = frame(&d);
            assert_eq!(count, want, "{master} {units}: the number of points");
            let pieces = d.pieces();
            for (n, place) in points(&d).into_iter().enumerate() {
                let off = apart(&pieces, place, (w, h));
                if off > NEAR && !inside(&pieces, place) {
                    wrong.push(format!("{master} {units} point {}: {place:?} is {off:.4} of the longer side off, and not inside", n + 1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} points stand off their figure:\n{}", wrong.len(), wrong.join("\n"));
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
fn a_line_glued_to_each_point_of_the_eleven_masters_ends_there() {
    let mut wrong = Vec::new();
    for (master, want) in MASTERS {
        for units in ["metric", "us"] {
            let mut d = drop_in(master, units);
            let id = d.id;
            for n in 0..want {
                let what = format!("{master} {units} point {}", n + 1);
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                wrong.extend(off_point(&d, line, n, &what));
                d.command("shape.move", json!({ "page": 1, "ids": [id], "dx": 0.5, "dy": -0.25 }));
                wrong.extend(off_point(&d, line, n, &format!("{what} moved")));
                d.command("shape.rotate", json!({ "ids": [id], "by": 20.0 }));
                wrong.extend(off_point(&d, line, n, &format!("{what} turned")));
            }
        }
    }
    assert!(wrong.is_empty(), "{} ends are off their point:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_figures_and_points_of_the_eleven_masters_survive_every_save_format() {
    let mut wrong = Vec::new();
    for (master, _) in MASTERS {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{master} {units} {name}");
                let dir = Dir::new();
                let mut made = drop_in(master, units);
                let (w, h, _) = frame(&made);
                let before = points(&made);
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                let opened = Dropped { s, id };
                let (ow, oh, _) = frame(&opened);
                if (w - ow).abs() > 1e-4 || (h - oh).abs() > 1e-4 {
                    wrong.push(format!("{what}: the box is {ow} by {oh}, not {w} by {h}"));
                }
                let after = points(&opened);
                if after.len() != before.len()
                    || after.iter().zip(&before).any(|(a, b)| (a.0 - b.0).abs() > 2.0 * NEAR || (a.1 - b.1).abs() > 2.0 * NEAR)
                {
                    wrong.push(format!("{what}: the points moved from {before:?} to {after:?}"));
                }
                let pieces = opened.pieces();
                for &place in &outline_places(master, &opened) {
                    let off = apart(&pieces, place, (ow, oh));
                    if off > 2.0 * NEAR {
                        wrong.push(format!("{what}: {place:?} is {off:.4} of the longer side from the drawing"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} files changed their figure or points:\n{}", wrong.len(), wrong.join("\n"));
}

/// The `BaseID` of the master the shape `id` is an instance of.
fn base_id_of(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    master.raw.get("BaseID").unwrap_or("").to_owned()
}

/// Gives the master of the shape `id` the identity `guid`.
fn give_base_id(s: &mut Session, id: u32, guid: &str) {
    s.edit("Former identity", |doc| {
        let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
        let master = doc.shape(&at).and_then(|held| held.master).unwrap();
        let slot = doc.masters.iter().position(|held| held.id == master).unwrap();
        if let Some(held) = doc.masters.get_mut(slot) {
            let held = Arc::make_mut(held);
            let pairs = held.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { guid.to_owned() } else { value.to_owned() }));
            held.raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_shape_saved_by_an_older_release_keeps_its_figure_and_is_known() {
    let mut wrong = Vec::new();
    for (master, old) in OLD {
        assert_eq!(former_identities::known(old), Some(master), "{master}: the old identity is known");
        for units in ["metric", "us"] {
            let what = format!("{master} {units}");
            let mut d = drop_in(master, units);
            let today = base_id_of(&d.s, d.id);
            if today == old {
                wrong.push(format!("{what}: writes the identity of the older release"));
            }
            let (w, h, _) = frame(&d);
            let places = outline_places(master, &d);
            give_base_id(&mut d.s, d.id, old);
            let dir = Dir::new();
            run(&mut d.s, "file.save_as", json!({ "path": dir.path("old.diacraft") }));
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": dir.path("old.diacraft") }));
            let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
            let opened = Dropped { s, id };
            let (ow, oh, _) = frame(&opened);
            if (w - ow).abs() > 1e-4 || (h - oh).abs() > 1e-4 {
                wrong.push(format!("{what}: the box became {ow} by {oh}"));
            }
            let pieces = opened.pieces();
            for &place in &places {
                let off = apart(&pieces, place, (ow, oh));
                if off > 2.0 * NEAR {
                    wrong.push(format!("{what}: {place:?} is {off:.4} of the longer side from the opened drawing"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} old shapes changed:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_stem_of_the_com_object_ends_at_the_rim_of_its_circle() {
    for units in ["metric", "us"] {
        let d = drop_in("com-ole.com-object", units);
        let (w, h, _) = frame(&d);
        // Point 21 is the middle of the circle, whose radius is 0.064 of the box's height.
        let centre = points(&d).get(20).copied().unwrap();
        let off = apart(&d.pieces(), centre, (w, h));
        assert!(off > 0.05, "{units}: the stem runs into the circle, {off:.4} from its middle");
    }
}
