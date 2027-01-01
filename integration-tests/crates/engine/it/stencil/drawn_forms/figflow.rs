//! The flowchart, quality and banner figures whose connection points stood off their drawing: what each draws in its own frame, where its points stand, how a line sticks to them, how the drawing reads back from every format, and how an old identity keeps its drawing.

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

/// How far a place of a figure table may lie from the drawing, as a share of the longer side of the box.
const OUTLINE: f64 = 0.001;

/// How far an observed connection point may lie from the drawing, as a share of the longer side of the box.
const POINT: f64 = 0.012;

/// How far a place that stands in a gap or beside a sheet must lie from the drawn lines, as a share of the longer side of the box.
const OFF: f64 = 0.02;

const MASTERS: [&str; 13] = [
    "audit.multi-document",
    "audit.multi-proc-doc",
    "sdl.multi-document",
    "database",
    "process-improvement.database",
    "flowchart-misc.transmittal-tape",
    "flowchart-misc.vertical-xor",
    "fault-tree.or-gate",
    "fault-tree.voting-gate",
    "process-steps.bending-chevron",
    "tqm.move",
    "tqm.work-flow-loop-1",
    "banners.rolled-ribbon",
];

const OUTLINES: [Places; 13] = [
    (
        "audit.multi-document",
        &[
            (0.0, 0.125),
            (0.0, 0.5),
            (0.0, 1.0),
            (1.0, 1.0),
            (1.0, 0.125),
            (0.75, 0.25),
            (0.5, 0.125),
            (0.25, 0.0),
            (0.254, 1.423333),
            (1.254, 1.423333),
            (1.254, 0.548333),
            (1.004, 0.673333),
            (0.508, 1.423333),
            (0.508, 1.846666),
            (1.508, 1.846666),
            (1.508, 0.971666),
            (1.258, 1.096666),
        ],
    ),
    (
        "audit.multi-proc-doc",
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.254, 1.423333),
            (1.254, 1.423333),
            (1.254, 0.423333),
            (1.0, 0.423333),
            (0.508, 1.846666),
            (1.508, 1.846666),
            (1.508, 0.846666),
            (1.254, 0.846666),
        ],
    ),
    (
        "sdl.multi-document",
        &[
            (0.0, 0.125),
            (0.0, 1.0),
            (1.0, 1.0),
            (1.0, 0.125),
            (0.75, 0.25),
            (0.5, 0.125),
            (0.25, 0.0),
            (0.2, 1.333333),
            (1.2, 1.333333),
            (1.2, 0.458333),
            (0.95, 0.583333),
            (0.4, 1.666667),
            (1.4, 1.666667),
            (1.4, 0.791667),
            (1.15, 0.916667),
        ],
    ),
    ("database", &[(0.0, 0.5), (0.075, 1.0), (1.0, 1.0), (1.075, 0.5), (1.0, 0.0), (0.075, 0.0), (0.925, 0.5)]),
    ("process-improvement.database", &[(0.0, 0.5), (0.075, 1.0), (1.0, 1.0), (1.075, 0.5), (1.0, 0.0), (0.075, 0.0), (0.925, 0.5)]),
    (
        "flowchart-misc.transmittal-tape",
        &[(0.0, 0.0), (0.0, 0.5), (0.0, 1.0), (1.0, 1.0), (1.0, 0.5), (1.0, -0.15), (0.757129, -0.037951), (0.5, 0.0), (0.25, 0.0)],
    ),
    (
        "flowchart-misc.vertical-xor",
        &[
            (0.0, 0.0),
            (0.0, 0.617647),
            (0.5, 1.0),
            (1.0, 0.617647),
            (1.0, 0.0),
            (0.5, 0.0),
            (0.75, 0.0),
            (0.24, 0.0),
            (0.0, 0.5),
            (1.0, 0.5),
            (0.25, 0.5),
            (0.75, 0.5),
        ],
    ),
    (
        "fault-tree.or-gate",
        &[
            (0.0, 0.0),
            (0.054, 0.25),
            (0.134, 0.5),
            (0.249, 0.75),
            (0.351, 0.9),
            (0.5, 1.0),
            (0.649, 0.9),
            (0.751, 0.75),
            (0.866, 0.5),
            (0.946, 0.25),
            (1.0, 0.0),
            (0.5, 0.083333),
            (0.75, 0.063),
            (0.25, 0.0626),
        ],
    ),
    (
        "fault-tree.voting-gate",
        &[
            (0.0, 0.0),
            (0.054, 0.25),
            (0.134, 0.5),
            (0.249, 0.75),
            (0.351, 0.9),
            (0.5, 1.0),
            (0.649, 0.9),
            (0.751, 0.75),
            (0.866, 0.5),
            (0.946, 0.25),
            (1.0, 0.0),
            (0.5, 0.083333),
            (0.75, 0.063),
            (0.25, 0.0626),
        ],
    ),
    (
        "process-steps.bending-chevron",
        &[
            (0.0, 1.0),
            (1.0, 1.0),
            (1.0, 0.0),
            (0.088194, 0.0),
            (0.0, 0.165),
            (0.088194, 0.33),
            (0.592, 0.33),
            (0.592, 0.67),
            (0.0, 0.67),
            (0.088194, 0.835),
        ],
    ),
    ("tqm.move", &[(0.0, 1.0), (1.0, 1.0), (0.25, 0.5), (0.75, 0.5), (0.5, 0.0)]),
    (
        "tqm.work-flow-loop-1",
        &[
            (0.004924, 0.57),
            (0.995076, 0.57),
            (0.995076, 0.43),
            (0.004924, 0.43),
            (0.455, 0.997971),
            (0.545, 0.997971),
            (0.545, 0.002029),
            (0.455, 0.002029),
            (0.146447, 0.853553),
            (0.853553, 0.853553),
            (0.853553, 0.146447),
            (0.146447, 0.146447),
        ],
    ),
    ("banners.rolled-ribbon", &[(0.0, 0.15), (1.0, 0.15), (1.0, 0.85), (0.0, 0.85), (0.893, 1.0), (0.4465, 0.925), (0.107, 0.0), (0.5535, 0.075)]),
];

const HIDDEN: [Places; 2] = [
    ("audit.multi-document", &[(0.254, 0.8), (0.754, 0.548333), (0.508, 1.2), (1.05, 0.9717)]),
    ("audit.multi-proc-doc", &[(0.254, 0.8), (0.508, 1.2), (1.1, 0.846666)]),
];

const POINTS_OFF: [(&str, &[usize]); 4] =
    [("audit.multi-document", &[0, 7]), ("audit.multi-proc-doc", &[7]), ("sdl.multi-document", &[7]), ("tqm.work-flow-loop-1", &[4, 5, 6, 7])];

const POINTS_INSIDE: [(&str, &[usize]); 2] = [("database", &[4]), ("process-improvement.database", &[4])];

type Places = (&'static str, &'static [(f64, f64)]);

/// A new drawing in `units`, with `master` dropped at (4, 5) inches.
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
    (1..=count)
        .map(|n| {
            let ix = u32::try_from(n - 1).unwrap();
            let number = |name: &str| worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(ix), name)).unwrap_or(f64::NAN);
            (number("X") / w, number("Y") / h)
        })
        .collect()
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

fn inside(piece: &Piece, place: (f64, f64)) -> bool {
    let (x, y) = place;
    let mut held = false;
    for pair in piece.points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.y > y) != (b.y > y) {
            let at = a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x);
            if x < at {
                held = !held;
            }
        }
    }
    held
}

#[test]
fn the_flowchart_business_fault_tree_tqm_and_banners_figures_pass_their_table_outlines() {
    let mut wrong = Vec::new();
    for (master, places) in OUTLINES {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for &place in places {
                let off = apart(&pieces, place, (w, h));
                if off > OUTLINE {
                    wrong.push(format!("{master} {units}: {place:?} is {off:.4} of the longer side from the drawing"));
                }
            }
            if master == "tqm.work-flow-loop-1" {
                let dot = pieces.iter().any(|piece| {
                    if !piece.filled {
                        return false;
                    }
                    let [x0, y0, x1, y1] = piece.bounds();
                    let (cx, cy, rw, rh) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5, x1 - x0, y1 - y0);
                    (cx - 0.0).abs() < 0.002 && (cy - 0.57).abs() < 0.002 && (rw - 0.036).abs() < 0.004 && (rh - 0.06).abs() < 0.006
                });
                if !dot {
                    wrong.push(format!("{master} {units}: no dot of 0.9 mm about (0, 0.57)"));
                }
            }
        }
    }
    for (master, places) in HIDDEN {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for &place in places {
                let off = apart(&pieces, place, (w, h));
                if off <= OFF {
                    wrong.push(format!("{master} {units}: the hidden place {place:?} is {off:.4} of the longer side from a line"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} figure places are off:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_flowchart_business_fault_tree_tqm_and_banners_points_stand_on_or_off_their_figures() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_in(master, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            let places = points(&d);
            for (n, &place) in places.iter().enumerate() {
                let off = apart(&pieces, place, (w, h));
                let listed_off = POINTS_OFF.iter().any(|(id, list)| *id == master && list.contains(&n));
                let listed_inside = POINTS_INSIDE.iter().any(|(id, list)| *id == master && list.contains(&n));
                if listed_off {
                    if off <= OFF {
                        wrong.push(format!("{master} {units} point {}: {place:?} is {off:.4} from a line, not in a gap or beside the sheet", n + 1));
                    }
                } else if listed_inside {
                    let held = pieces.iter().any(|piece| piece.filled && inside(piece, place));
                    if !held || off <= OUTLINE {
                        wrong.push(format!("{master} {units} point {}: {place:?} is not inside the filled figure (off {off:.4})", n + 1));
                    }
                } else if off > POINT {
                    wrong.push(format!("{master} {units} point {}: {place:?} is {off:.4} of the longer side from the drawing", n + 1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} points are off their figures:\n{}", wrong.len(), wrong.join("\n"));
}

fn end(d: &Dropped, id: u32, name: &str) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: String| worked.number_at(&res, &sheet, &CellAddr::direct(cell.as_str())).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == id);
    (Point::new(number(format!("{name}X")), number(format!("{name}Y"))), glued)
}

#[test]
fn the_flowchart_business_fault_tree_tqm_and_banners_points_hold_a_glued_line() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let mut d = drop_in(master, units);
            let id = d.id;
            let places = points(&d);
            for (n, &place) in places.iter().enumerate() {
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                let (got, glued) = end(&d, line, "Begin");
                let want = d.to_page() * Point::new(place.0, place.1);
                if !glued || got.distance(want) >= 1e-4 {
                    wrong.push(format!("{master} {units} point {}: the line begins at {got:?}, the point is at {want:?}, glued {glued}", n + 1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} glued lines end elsewhere:\n{}", wrong.len(), wrong.join("\n"));
}

fn compare_pieces(a: &[Piece], b: &[Piece], what: &str, wrong: &mut Vec<String>) {
    if a.len() != b.len() {
        wrong.push(format!("{what}: {} pieces, not {}", b.len(), a.len()));
        return;
    }
    for (n, (x, y)) in a.iter().zip(b).enumerate() {
        let same = x.member == y.member
            && x.filled == y.filled
            && x.lined == y.lined
            && x.curved == y.curved
            && x.fill.is_empty() == y.fill.is_empty()
            && x.points.len() == y.points.len()
            && x.points.iter().zip(&y.points).all(|(p, q)| p.distance(*q) <= 2e-3);
        if !same {
            wrong.push(format!(
                "{what}: piece {n} differs ({:?} against {:?}, fill {:?} against {:?}, filled {} against {}, lined {} against {}, curved {} against {}, {} points against {})",
                x.member,
                y.member,
                x.fill,
                y.fill,
                x.filled,
                y.filled,
                x.lined,
                y.lined,
                x.curved,
                y.curved,
                x.points.len(),
                y.points.len()
            ));
        }
    }
}

#[test]
fn the_flowchart_business_fault_tree_tqm_and_banners_figures_read_back_from_every_format() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let dir = Dir::new();
                let mut made = drop_in(master, units);
                let before = made.pieces();
                let places = points(&made);
                run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let page = s.document().unwrap().pages.get(0).unwrap().id;
                let id = s.document().unwrap().page(page).unwrap().shapes.iter().next().unwrap().id;
                let read = Dropped { s, id };
                assert_reads_back_as_made(made.s.document().unwrap(), read.s.document().unwrap(), 0, &format!("{master} {units} {name}"));
                compare_pieces(&before, &read.pieces(), &format!("{master} {units} {name}"), &mut wrong);
                let got = points(&read);
                if got.len() != places.len()
                    || got.iter().zip(&places).any(|(g, w)| (g.0 - w.0).abs() > 2.0 * POINT || (g.1 - w.1).abs() > 2.0 * POINT)
                {
                    wrong.push(format!("{master} {units} {name}: the points moved to {got:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} files draw differently after reading back:\n{}", wrong.len(), wrong.join("\n"));
}

fn old_identity(master: &str) -> &'static str {
    former_identities::rows().find(|(_, id)| *id == master).map(|(guid, _)| guid).unwrap_or_else(|| panic!("no former identity for {master}"))
}

fn give_base_id(s: &mut Session, shape: u32, guid: &str) {
    s.edit("Former identity", |doc: &mut Document| {
        let at = doc.find_shape(Owner::Page(1), shape).unwrap();
        let master = doc.shape(&at).and_then(|held| held.master).unwrap();
        let slot = doc.masters.iter().position(|held| held.id == master).unwrap();
        if let Some(held) = doc.masters.get_mut(slot) {
            let held = Arc::make_mut(held);
            let pairs = held
                .raw
                .iter()
                .map(|(name, value)| (name.to_owned(), if name == "BaseID" { guid.to_owned() } else { value.to_owned() }))
                .collect::<Vec<_>>();
            held.raw = RawAttrs::from_pairs(pairs);
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_drawing_of_an_old_identity_opens_as_it_was_drawn() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        let old = old_identity(master);
        let mut d = drop_in(master, "metric");
        let before = d.pieces();
        give_base_id(&mut d.s, d.id, old);
        assert_eq!(former_identities::known(old), Some(master), "{master}: the old identity is known");
        let dir = Dir::new();
        run(&mut d.s, "file.save_as", json!({ "path": dir.path("old.diacraft") }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": dir.path("old.diacraft") }));
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let id = s.document().unwrap().page(page).unwrap().shapes.iter().next().unwrap().id;
        let read = Dropped { s, id };
        compare_pieces(&before, &read.pieces(), &format!("{master} old identity"), &mut wrong);
    }
    assert!(wrong.is_empty(), "{} old drawings draw differently:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_folds_of_the_rolled_ribbon_are_a_tint_of_its_front() {
    let d = drop_in("banners.rolled-ribbon", "metric");
    let pieces = d.pieces();
    let mut wrong = Vec::new();
    for name in ["Upper Fold", "Lower Fold"] {
        match pieces.iter().find(|piece| piece.member == name) {
            Some(piece) if piece.filled && piece.fill == "GUARD(TINT(Sheet.5!FillForegnd,-25))" => {}
            Some(piece) => wrong.push(format!("{name}: fill {:?}", piece.fill)),
            None => wrong.push(format!("no member {name}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The first handle of the bending chevron sets how thick its band is: the figure is no fixed picture of the size it drops with.
#[test]
fn the_handle_of_the_bending_chevron_sets_the_thickness_of_its_band() {
    let mut d = drop_in("process-steps.bending-chevron", "metric");
    let far = |d: &Dropped, place: (f64, f64)| {
        let (w, h, _) = frame(d);
        apart(&d.pieces(), place, (w, h))
    };
    assert!(far(&d, (0.0, 0.67)) < OUTLINE && far(&d, (0.0, 0.8)) > OFF, "as it drops");
    let id = d.id;
    run(&mut d.s, "sheet.set_cell", json!({"id": id, "cell": "Controls.Row_1.Y", "formula": "Height*0.2"}));
    assert!(far(&d, (0.0, 0.8)) < OUTLINE && far(&d, (0.088, 0.2)) < OUTLINE, "the band is a fifth of the height thick");
    assert!(far(&d, (0.0, 0.67)) > OFF, "and no longer a third");
}
