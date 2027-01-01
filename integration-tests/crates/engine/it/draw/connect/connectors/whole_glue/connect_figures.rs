//! A line that is no routed connector, glued to the whole of two shapes (`connector.add` with a stencil master and no point): a wave, a zigzag, a curve and the like
//! hold `ShapeRouteStyle` 16 to keep a reroute off their figure, and their ends land where the page's connector lands.
//! A dimension keeps the places nearest each other, for it measures between them.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::draw::{connection_points, shape_corners};
use diacraft_engine::{Session, stencil};
use serde_json::json;

use crate::draw::connect::connectors::connect_whole::{glue_rows, reopened};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{check_session, for_a_sweep, run};

/// The wave, the zigzag and a curve of the stencil Connectors.
const FIGURES: [&str; 3] = ["connectors.wavy-connector-1", "connectors.comm-link-1", "connectors.curve-connect-1"];

/// The begin's box, 2 by 1 in, and the other in each of the four slanted places round it.
const A: P = (4.0, 6.0);

const SLANTS: [(&str, P, [P; 2]); 4] = [
    ("to the right and lower", (7.0, 3.5), [(4.0, 5.5), (6.0, 3.5)]),
    ("to the right and higher", (7.0, 8.5), [(4.0, 6.5), (6.0, 8.5)]),
    ("to the left and higher", (1.0, 8.5), [(4.0, 6.5), (2.0, 8.5)]),
    ("to the left and lower", (1.0, 3.5), [(4.0, 5.5), (2.0, 3.5)]),
];

/// The lines of the built-in stencils that keep places of their own between two boxes: dimensions, which measure between the places they are glued to, and lines whose routing
/// style is Straight, which DiaCraft routes and which therefore go from corner to corner on a slant, a Note Link among them. Data Flow's arcs and loops are none of
/// these: nobody routes them, so they take the places of the page's connector.
const KEEP_THEIR_OWN: [(&str, &[&str]); 2] = [
    (
        "dimension",
        &[
            "callouts.automatic-dimension",
            "crime-scene-indoor.dimension-line",
            "crime-scene-outdoor.dimension-line",
            "dimensioning-architectural.aligned-even",
            "dimensioning-architectural.aligned-out-even",
            "dimensioning-architectural.aligned-out-uneven",
            "dimensioning-architectural.aligned-uneven",
            "dimensioning-architectural.horizontal",
            "dimensioning-architectural.horizontal-baseline",
            "dimensioning-architectural.horizontal-outside",
            "dimensioning-architectural.vertical",
            "dimensioning-architectural.vertical-baseline",
            "dimensioning-architectural.vertical-outside",
            "dimensioning-engineering.aligned-even",
            "dimensioning-engineering.aligned-out-even",
            "dimensioning-engineering.aligned-out-uneven",
            "dimensioning-engineering.aligned-uneven",
            "dimensioning-engineering.angle-center",
            "dimensioning-engineering.angle-even",
            "dimensioning-engineering.angle-outside",
            "dimensioning-engineering.angle-uneven",
            "dimensioning-engineering.arc-radius",
            "dimensioning-engineering.diameter",
            "dimensioning-engineering.diameter-outside",
            "dimensioning-engineering.horizontal",
            "dimensioning-engineering.horizontal-baseline",
            "dimensioning-engineering.horizontal-outside",
            "dimensioning-engineering.ordinate-horizontal",
            "dimensioning-engineering.ordinate-multi-horizontal",
            "dimensioning-engineering.ordinate-multi-vertical",
            "dimensioning-engineering.ordinate-vertical",
            "dimensioning-engineering.radius",
            "dimensioning-engineering.radius-outside",
            "dimensioning-engineering.vertical",
            "dimensioning-engineering.vertical-baseline",
            "dimensioning-engineering.vertical-outside",
            "rack-equipment.dimensioning-horizontal",
            "rack-equipment.dimensioning-vertical",
            "walls-doors-windows.controller-dimension",
            "walls-shell-structure.controller-dimension",
        ],
    ),
    (
        "straight",
        &[
            "chen.link",
            "chen.total-participation",
            "crows-foot.note-link",
            "object-relational.table-inheritance",
            "object-relational.type-inheritance",
            "uml-class.note-link",
            "uml-communication.message",
            "uml-communication.return-message",
            "uml-deployment.deploy",
            "uml-deployment.manifest",
            "uml-sequence.async-message",
            "uml-sequence.create-message",
            "uml-sequence.message",
            "uml-sequence.note-link",
            "uml-sequence.reply-message",
            "uml-usecase.association",
            "uml-usecase.dependency",
            "uml-usecase.extend",
            "uml-usecase.generalization",
            "uml-usecase.include",
            "uml-usecase.note-link",
        ],
    ),
];

/// The routing styles of a master whose routed connector may place its ends otherwise than the page's connector does: org chart and flowchart.
const OF_THEIR_OWN_STYLE: [u8; 2] = [3, 5];

type P = (f64, f64);

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

/// A rectangle drawn with the Rectangle tool, with no connection point, its middle at `at`, `w` by `h`.
fn drawn(s: &mut Session, at: P, (w, h): P) -> u32 {
    let points = json!([[at.0 - w / 2.0, at.1 - h / 2.0], [at.0 + w / 2.0, at.1 + h / 2.0]]);
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points})))
}

fn boxed(s: &mut Session, at: P) -> u32 {
    drawn(s, at, (2.0, 1.0))
}

/// A line of the stencil of `master` from the whole of `a` to the whole of `b`.
fn figure(s: &mut Session, master: &str, a: u32, b: u32) -> u32 {
    let stencil = master.split('.').next().unwrap();
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}, "stencil": stencil, "master": master})))
}

/// The routed connector of the Connector tool between the whole of `a` and the whole of `b`.
fn routed(s: &mut Session, a: u32, b: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})))
}

/// The begin and the end of line `c`.
fn ends(s: &Session, c: u32) -> [P; 2] {
    let d = doc(s);
    [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))]
}

fn same(a: [P; 2], b: [P; 2]) -> bool {
    a.iter().zip(&b).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6)
}

/// The routing style that line `id` of page 1 holds, 0 where it holds none.
fn held_style(s: &Session, id: u32) -> f64 {
    let d = doc(s);
    let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(d)
        .resolve(&at, &CellAddr::direct("ShapeRouteStyle"))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or(0.0)
}

#[track_caller]
fn assert_ends(what: &str, s: &Session, c: u32, want: [P; 2]) {
    let got = ends(s, c);
    assert!(same(got, want), "{what}: {got:?}, want {want:?}");
}

#[test]
fn a_wave_a_zigzag_and_a_curve_glued_to_two_boxes_on_a_slant_end_where_the_routed_connector_does() {
    for (place, at, want) in SLANTS {
        for master in FIGURES {
            let mut s = drawing();
            let (a, b) = (boxed(&mut s, A), boxed(&mut s, at));
            let line = routed(&mut s, a, b);
            assert_ends(&format!("the connector, B {place}"), &s, line, want);
            let wave = figure(&mut s, master, a, b);
            assert_ends(&format!("{master}, B {place}"), &s, wave, want);
            assert!(glue_rows(doc(&s), wave).iter().map(|row| (row.2, row.3)).eq([(a, 3), (b, 3)]), "{master}: glued to the whole of each");
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

#[test]
fn a_wave_between_boxes_side_by_side_or_one_above_the_other_ends_in_the_middle_of_the_shared_stretch() {
    for (place, at, want) in [
        ("level", (8.0, 6.0), [(5.0, 6.0), (7.0, 6.0)]),
        ("a little lower", (8.0, 5.75), [(5.0, 5.875), (7.0, 5.875)]),
        ("above", (4.0, 9.0), [(4.0, 6.5), (4.0, 8.5)]),
    ] {
        let mut s = drawing();
        let (a, b) = (boxed(&mut s, A), boxed(&mut s, at));
        let wave = figure(&mut s, FIGURES[0], a, b);
        assert_ends(place, &s, wave, want);
    }
}

#[test]
fn a_wave_between_boxes_with_points_a_little_apart_in_height_ends_at_the_middles_of_the_facing_sides() {
    let mut s = drawing();
    let mut dropped = |at: P| {
        let id = drop_shape(&mut s, "rectangle", at.0, at.1);
        run(&mut s, "shape.resize", json!({"id": id, "x": at.0 - 1.0, "y": at.1 - 0.5, "width": 2.0, "height": 1.0}));
        id
    };
    let (a, b) = (dropped(A), dropped((8.0, 5.75)));
    let wave = figure(&mut s, FIGURES[0], a, b);
    assert_ends("the right side of A and the left side of B", &s, wave, [(5.0, 6.0), (7.0, 5.75)]);
}

#[test]
fn a_wave_and_a_turned_box_a_group_and_boxes_that_overlap_end_where_the_routed_connector_does() {
    // A box turned by 30 degrees, and boxes that overlap: the places nearest each other, as for the connector.
    for (what, at, turned) in [("turned", (7.0, 3.5), true), ("overlapping", (5.0, 6.5), false)] {
        let mut s = drawing();
        let (a, b) = (boxed(&mut s, A), boxed(&mut s, at));
        if turned {
            run(&mut s, "shape.rotate", json!({"ids": [b], "angle": 30}));
        }
        let line = routed(&mut s, a, b);
        let want = ends(&s, line);
        let wave = figure(&mut s, FIGURES[0], a, b);
        assert_ends(what, &s, wave, want);
    }
    // A group is one box: its two halves make the box to the right of A and lower.
    let mut s = drawing();
    let a = boxed(&mut s, A);
    let halves = [(6.5, 3.25), (7.5, 3.75)].map(|at| drawn(&mut s, at, (1.0, 0.5)));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": halves})));
    let wave = figure(&mut s, FIGURES[0], a, group);
    assert_ends("a group", &s, wave, SLANTS[0].2);
}

#[test]
fn a_wave_follows_a_move_and_a_resize_of_its_box_and_an_undo_brings_its_ends_back() {
    let mut s = drawing();
    let (a, b) = (boxed(&mut s, A), boxed(&mut s, (7.0, 3.5)));
    let wave = figure(&mut s, FIGURES[0], a, b);
    assert_ends("as made", &s, wave, SLANTS[0].2);
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 5.0}));
    assert_ends("moved above", &s, wave, SLANTS[1].2);
    run(&mut s, "shape.resize", json!({"id": b, "x": 6.0, "y": 7.0, "width": 2.0, "height": 3.0}));
    // Its middle still at (7, 8.5).
    assert_ends("made taller", &s, wave, SLANTS[1].2);
    run(&mut s, "shape.resize", json!({"id": b, "x": 6.0, "y": 2.0, "width": 2.0, "height": 2.0}));
    assert_ends("made shorter and put low", &s, wave, [(4.0, 5.5), (6.0, 3.0)]);
    run(&mut s, "edit.undo", json!({"steps": 3}));
    assert_ends("undone", &s, wave, SLANTS[0].2);
}

#[test]
fn a_wave_keeps_its_ends_through_a_vsdx_and_an_odg_and_lands_by_the_same_rule_after_a_move_in_each() {
    for file in ["wave.vsdx", "wave.odg", "wave.diacraft"] {
        let dir = Dir::new();
        let path = dir.path(file);
        let mut s = drawing();
        let (a, b) = (boxed(&mut s, A), boxed(&mut s, (7.0, 3.5)));
        let wave = figure(&mut s, FIGURES[0], a, b);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = reopened(&path);
        assert_ends(&format!("{file}: opening is no edit"), &again, wave, SLANTS[0].2);
        assert!(glue_rows(doc(&again), wave).iter().map(|row| (row.2, row.3)).eq([(a, 3), (b, 3)]), "{file}: still glued to the whole");
        run(&mut again, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": 5.0}));
        assert_ends(&format!("{file}: after a move"), &again, wave, SLANTS[1].2);
        assert_eq!(check_session(&again), Ok(()), "{file}");
    }
}

#[test]
fn a_dimension_keeps_the_places_nearest_each_other() {
    let mut s = drawing();
    let (a, b) = (boxed(&mut s, A), boxed(&mut s, (7.0, 3.5)));
    let line = figure(&mut s, "dimensioning-engineering.aligned-even", a, b);
    assert_ends("corner to corner", &s, line, [(5.0, 5.5), (6.0, 4.0)]);
}

/// How far `p` is from the edge of the sheet of a note whose box is `(lo, hi)` and whose upper right corner is folded down by `fold`, or of a plain box for a fold of 0.
fn off_the_sheet((lo, hi): (P, P), fold: f64, p: P) -> f64 {
    let edge = [lo, (hi.0, lo.1), (hi.0, hi.1 - fold), (hi.0 - fold, hi.1), (lo.0, hi.1)];
    (0..edge.len())
        .map(|i| {
            let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
            let (ab, ap) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
            let length = (ab.0 * ab.0 + ab.1 * ab.1).max(f64::MIN_POSITIVE);
            let t = ((ap.0 * ab.0 + ap.1 * ab.1) / length).clamp(0.0, 1.0);
            (ap.0 - ab.0 * t).hypot(ap.1 - ab.1 * t)
        })
        .fold(f64::INFINITY, f64::min)
}

/// A Note Link is a straight line. Its end at the note is on the sheet that the note draws, and not beside it, where the corner is folded down. On a slant it runs
/// from the corner of the note, or from where the way to that corner leaves the sheet, to the nearest corner of the box. Side by side it begins at one of the connection points of a
/// note that has some.
#[test]
fn a_note_link_ends_on_the_sheet_of_its_note_and_on_the_edge_of_the_box_it_is_about() {
    // The fold of UML Class's note is 3 mm, and that of the others 0.15 inch.
    for (family, fold) in [("uml-class", 3.0 / 25.4), ("uml-sequence", 0.15), ("uml-usecase", 0.15), ("crows-foot", 0.15)] {
        let beside = [(8.0, 6.25), (1.0, 6.0), (4.0, 9.0), (4.25, 3.0)];
        for (at, on_a_slant) in SLANTS.map(|(_, at, _)| (at, true)).into_iter().chain(beside.map(|at| (at, false))) {
            let mut s = drawing();
            let note = drop_shape(&mut s, &format!("{family}.note"), A.0, A.1);
            let about = boxed(&mut s, at);
            let link = figure(&mut s, &format!("{family}.note-link"), note, about);
            let [begin, end] = ends(&s, link);
            let what = format!("{family}, the box at {at:?}: {begin:?} to {end:?}");
            let corners = shape_corners(doc(&s), 1, note).unwrap();
            let least = corners.iter().fold((f64::INFINITY, f64::INFINITY), |least, c| (least.0.min(c.0), least.1.min(c.1)));
            let most = corners.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |most, c| (most.0.max(c.0), most.1.max(c.1)));
            assert!(off_the_sheet((least, most), fold, begin) < 1.0e-6, "{what}: the note is {least:?} to {most:?}");
            if on_a_slant {
                let middle = ((least.0 + most.0) / 2.0, (least.1 + most.1) / 2.0);
                let corner = (if at.0 > middle.0 { most.0 } else { least.0 }, if at.1 > middle.1 { most.1 } else { least.1 });
                let (way, out) = ((corner.0 - middle.0, corner.1 - middle.1), (begin.0 - middle.0, begin.1 - middle.1));
                assert!(
                    (way.0 * out.1 - way.1 * out.0).abs() < 1.0e-6 && way.0 * out.0 > 0.0,
                    "{what}: on the way to the corner {corner:?} of the note"
                );
                let nearest = (at.0 - (at.0 - middle.0).signum(), at.1 - 0.5 * (at.1 - middle.1).signum());
                assert!((end.0 - nearest.0).hypot(end.1 - nearest.1) < 1.0e-6, "{what}: the corner {nearest:?} of the box");
            } else {
                let points = connection_points(doc(&s), 1, note);
                assert!(points.is_empty() || points.iter().any(|p| (p.x - begin.0).hypot(p.y - begin.1) < 1.0e-6), "{what}: a point of the note");
            }
            assert!(off_the_sheet(((at.0 - 1.0, at.1 - 0.5), (at.0 + 1.0, at.1 + 0.5)), 0.0, end) < 1.0e-6, "{what}: the box");
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

/// Every line master of every built-in stencil, glued to two boxes on a slant and to two side by side: it ends where the routed connector between the same boxes ends,
/// one of the same routing style where the master holds org chart or flowchart, but for the lines of [`KEEP_THEIR_OWN`]. A master `connector.add` refuses is left out: another test holds it to refuse what a drop of the master refuses.
#[test]
fn every_line_master_ends_where_the_routed_connector_does_but_those_that_keep_places_of_their_own() {
    let mut differing = BTreeSet::new();
    for at in [(7.0, 3.5), (8.0, 5.75)] {
        // One drawing for them all: each line is added, read and taken back.
        let mut s = drawing();
        for_a_sweep(&mut s);
        let (a, b) = (boxed(&mut s, A), boxed(&mut s, at));
        let connector = routed(&mut s, a, b);
        let want = ends(&s, connector);
        run(&mut s, "edit.undo", json!({}));
        let of_style = OF_THEIR_OWN_STYLE.map(|style| {
            let connector = routed(&mut s, a, b);
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": connector, "cell": "ShapeRouteStyle", "formula": style.to_string()}));
            let found = (f64::from(style), ends(&s, connector));
            run(&mut s, "edit.undo", json!({"steps": 2}));
            found
        });
        for st in stencil::stencils() {
            for master in st.masters().iter().filter(|m| m.is_connector() && !m.is_part()) {
                let asked = json!({"page": 1, "from": {"id": a}, "to": {"id": b}, "stencil": st.id, "master": master.id});
                let Ok(made) = s.execute("connector.add", &asked) else { continue };
                // A timeline grows the page about its middle, which moves every shape: the ends are taken from A's middle.
                let moved = (num(doc(&s), a, "PinX") - A.0, num(doc(&s), a, "PinY") - A.1);
                let line = id_of(&made);
                let style = held_style(&s, line);
                let want = of_style.iter().find(|(of, _)| *of == style).map_or(want, |(_, ends)| *ends);
                if !same(ends(&s, line).map(|p| (p.0 - moved.0, p.1 - moved.1)), want) {
                    differing.insert(master.id);
                }
                run(&mut s, "edit.undo", json!({}));
            }
        }
        assert_eq!(check_session(&s), Ok(()));
    }
    let kept: BTreeSet<&str> = KEEP_THEIR_OWN.iter().flat_map(|(_, ids)| ids.iter().copied()).collect();
    let (elsewhere, gone): (Vec<&&str>, Vec<&&str>) = (differing.difference(&kept).collect(), kept.difference(&differing).collect());
    assert!(elsewhere.is_empty() && gone.is_empty(), "end elsewhere and are not listed: {elsewhere:?}; listed and end with the connector: {gone:?}");
}
