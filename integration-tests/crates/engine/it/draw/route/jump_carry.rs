//! The line jumps come in the same step as a paste, a duplicate, a drop of a group, a group and an ungroup, across the border of a group too, with no route made again.
//!
//! The page here: rectangle A at (2, 4) and rectangle B at (9, 4), joined by a level connector, and rectangle C at (5.5, 1.5) and rectangle D at (5.5, 7), joined by an upright one that crosses
//! the level one at (5.5, 4) and stands above it in the drawing order.

use diacraft_container::zip::Archive;
use diacraft_doc::{Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{Pose, connection_points};
use serde_json::{Value, json};

use crate::draw::group::group::{group, pose};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The page's `LineJumpCode`, and whether the level and the upright connector of the page carry the jump where they stand side by side.
const CODES: [(u32, (bool, bool)); 5] = [(0, (false, false)), (1, (true, false)), (2, (false, true)), (4, (false, true)), (5, (true, false))];

/// How near two places are the same, in inches.
const SAME: f64 = 1.0e-6;

/// The page of the tests: the four shapes and the two connectors.
struct Page {
    s: Session,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    level: u32,
    upright: u32,
}

type P = (f64, f64);

impl Page {
    /// The page, made with the jumps of `code` (0 makes none).
    fn new(code: u32) -> Page {
        Page::ordered(code, false)
    }

    /// The page, made with the jumps of `code` (0 makes none), with the upright connector made first when `upright_below` is true so that it stands at the back.
    fn ordered(code: u32, upright_below: bool) -> Page {
        let mut s = blank_session();
        // A shape that lands on a connector here leaves it whole.
        run(&mut s, "page.set_routing", json!({"page": 1, "split": false}));
        set_code(&mut s, 1, code);
        let [a, b, c, d] = [(2.0, 4.0), (9.0, 4.0), (5.5, 1.5), (5.5, 7.0)].map(|(x, y)| drop_shape(&mut s, "rectangle", x, y));
        let (level, upright) = if upright_below {
            let upright = join(&mut s, (c, (0.0, 1.0)), (d, (0.0, -1.0)));
            let level = join(&mut s, (a, (1.0, 0.0)), (b, (-1.0, 0.0)));
            (level, upright)
        } else {
            let level = join(&mut s, (a, (1.0, 0.0)), (b, (-1.0, 0.0)));
            let upright = join(&mut s, (c, (0.0, 1.0)), (d, (0.0, -1.0)));
            (level, upright)
        };
        Page { s, a, b, c, d, level, upright }
    }

    /// The page with no jump made yet and `code` written on its sheet, which makes none (a file may hold such a page).
    fn without_jumps(code: u32) -> Page {
        let mut p = Page::new(0);
        write_code(&mut p.s, code);
        assert_eq!(hops(doc(&p.s), 1, p.level).len() + hops(doc(&p.s), 1, p.upright).len(), 0, "the fixture holds no jump");
        p
    }

    fn all(&self) -> [u32; 6] {
        [self.a, self.b, self.c, self.d, self.level, self.upright]
    }

    /// Checks that of the two connectors only the ones `carries` says hold jumps, one at each place they cross.
    fn check(&self, carries: (bool, bool), what: &str) {
        check_pair(doc(&self.s), 1, (self.level, self.upright), carries, what);
    }
}

fn set_code(s: &mut Session, page: u32, code: u32) {
    run(s, "connector.line_jumps", json!({"page": page, "code": code}));
}

/// Writes the page's code as a cell, which makes and takes away no jump.
fn write_code(s: &mut Session, code: u32) {
    run(s, "sheet.set_cell", json!({"page": 1, "cell": "LineJumpCode", "formula": code.to_string()}));
}

/// An end glued to the middle of the side of shape `id` that faces the way `way`.
fn side(s: &Session, (id, way): (u32, P)) -> Value {
    let pin = (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"));
    let score = |x: f64, y: f64| {
        let (dx, dy) = (x - pin.0, y - pin.1);
        dx * way.0 + dy * way.1 - 0.01 * (dx * way.1 - dy * way.0).abs()
    };
    let points = connection_points(doc(s), 1, id);
    let best = points.iter().max_by(|p, q| score(p.x, p.y).total_cmp(&score(q.x, q.y))).unwrap();
    json!({"id": id, "point": best.index})
}

/// A connector from a side of one shape to a side of another.
fn join(s: &mut Session, from: (u32, P), to: (u32, P)) -> u32 {
    let ends = json!({"from": side(s, from), "to": side(s, to)});
    id_of(&run(s, "connector.add", ends))
}

fn place(d: &Document, page: u32, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

/// The poses that take the frame of shape `id` to the page, its own first.
fn poses(d: &Document, page: u32, id: u32) -> Vec<Pose> {
    let at = place(d, page, id);
    (1..=at.path.len()).rev().map(|k| pose(d, &ShapeRef { owner: at.owner, path: at.path[..k].to_vec() })).collect()
}

/// The rows of the route of connector `id`: the type, `X`, `Y` and `A` of each, in its own frame.
fn rows(d: &Document, page: u32, id: u32) -> Vec<(String, P, f64)> {
    let found = Resolver::new(d).effective_rows(&SheetRef::Shape(place(d, page, id)), &SectionKey::new("Geometry", Some(0))).unwrap();
    found
        .iter()
        .map(|row| {
            let number = |name: &str| {
                row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
            };
            (row.row_type.as_deref().unwrap_or_default().to_owned(), (number("X"), number("Y")), number("A"))
        })
        .collect()
}

/// The points of the route of connector `id` on the page.
fn route(d: &Document, page: u32, id: u32) -> Vec<P> {
    let up = poses(d, page, id);
    rows(d, page, id).into_iter().map(|(_, p, _)| up.iter().fold(p, |p, pose| pose.up(p))).collect()
}

/// Each jump of connector `id` on the page: the middle of its chord and the top of its arc.
fn arcs(d: &Document, page: u32, id: u32) -> Vec<(P, P)> {
    let up = poses(d, page, id);
    let on_page = |p: P| up.iter().fold(p, |p, pose| pose.up(p));
    rows(d, page, id)
        .windows(2)
        .filter(|w| w[1].0 == "ArcTo")
        .map(|w| {
            let ((_, from, _), (_, to, bow)) = (&w[0], &w[1]);
            let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
            let chord = (to.0 - from.0, to.1 - from.1);
            let long = chord.0.hypot(chord.1);
            // `A` is negative to the left of the way the pen goes.
            let top = (middle.0 + bow * chord.1 / long, middle.1 - bow * chord.0 / long);
            (on_page(middle), on_page(top))
        })
        .collect()
}

/// Where the jumps of connector `id` are on the page.
fn hops(d: &Document, page: u32, id: u32) -> Vec<P> {
    arcs(d, page, id).into_iter().map(|(middle, _)| middle).collect()
}

/// Whether the route of connector `id` of page 1 holds an `ArcTo` row.
fn has_arc(d: &Document, id: u32) -> bool {
    rows(d, 1, id).iter().any(|row| row.0 == "ArcTo")
}

/// Where the routes of two connectors cross on the page.
fn crossings(d: &Document, page: u32, (a, b): (u32, u32)) -> Vec<P> {
    let (a, b) = (route(d, page, a), route(d, page, b));
    let mut out = Vec::new();
    for (p, r) in a.windows(2).flat_map(|p| b.windows(2).map(move |r| (p, r))) {
        let (u, v) = ((p[1].0 - p[0].0, p[1].1 - p[0].1), (r[1].0 - r[0].0, r[1].1 - r[0].1));
        let area = u.0 * v.1 - u.1 * v.0;
        if area.abs() < 1.0e-9 {
            continue;
        }
        let q = (r[0].0 - p[0].0, r[0].1 - p[0].1);
        let (t, w) = ((q.0 * v.1 - q.1 * v.0) / area, (q.0 * u.1 - q.1 * u.0) / area);
        if (1.0e-6..1.0 - 1.0e-6).contains(&t) && (1.0e-6..1.0 - 1.0e-6).contains(&w) {
            out.push((p[0].0 + u.0 * t, p[0].1 + u.1 * t));
        }
    }
    out
}

fn same_places(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().all(|p| b.iter().any(|q| (p.0 - q.0).abs() < SAME && (p.1 - q.1).abs() < SAME))
}

/// Checks that the connectors `pair`, which cross, hold a jump at each crossing where `carries` says so, and none elsewhere.
fn check_pair(d: &Document, page: u32, pair: (u32, u32), carries: (bool, bool), what: &str) {
    let crossed = crossings(d, page, pair);
    assert!(!crossed.is_empty(), "{what}: the two cross");
    for (id, carries, which) in [(pair.0, carries.0, "the level one"), (pair.1, carries.1, "the upright one")] {
        let held = hops(d, page, id);
        assert!(same_places(&held, if carries { &crossed } else { &[] }), "{what}: {which} jumps at {held:?}, the two cross at {crossed:?}");
    }
}

fn pasted(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

/// The corners of the route of connector `id`, which a jump is no part of.
fn corners(s: &mut Session, id: u32) -> Vec<[f64; 2]> {
    serde_json::from_value(run(s, "connector.path", json!({"id": id}))["points"].clone()).unwrap()
}

/// Checks that the connectors of `p` run along the corners `paths`.
fn check_paths(p: &mut Page, paths: &[Vec<[f64; 2]>; 2], what: &str) {
    for (id, path) in [p.level, p.upright].into_iter().zip(paths) {
        let now = corners(&mut p.s, id);
        let same = now.len() == path.len() && now.iter().zip(path).all(|(a, b)| (a[0] - b[0]).abs() < SAME && (a[1] - b[1]).abs() < SAME);
        assert!(same, "{what}: connector {id} runs along {now:?}, it ran along {path:?}");
    }
}

/// The words of the answer about the rules that followed the command.
fn notes(answer: &Value) -> String {
    answer.get("follow_notes").map(ToString::to_string).unwrap_or_default()
}

/// A page of the four shapes and the two connectors with no jump at first, the level connector grouped when `level_grouped` is true and the upright connector's shapes and connector
/// grouped otherwise; `connector.line_jumps` gives the page `code`, then a shape of the connector outside the group moves away and back.
fn grouped_crossing(code: u32, level_grouped: bool, upright_below: bool) -> (Page, u32) {
    let mut p = Page::ordered(0, upright_below);
    let g = if level_grouped { group(&mut p.s, &[p.a, p.b, p.level]) } else { group(&mut p.s, &[p.c, p.d, p.upright]) };
    set_code(&mut p.s, 1, code);
    let outside = if level_grouped { p.c } else { p.a };
    run(&mut p.s, "shape.move", json!({"ids": [outside], "dx": 0.75, "dy": 0.0}));
    run(&mut p.s, "shape.move", json!({"ids": [outside], "dx": -0.75, "dy": 0.0}));
    (p, g)
}

#[test]
fn the_page_of_the_tests_jumps_by_its_code() {
    for (code, carries) in CODES {
        let p = Page::new(code);
        assert!(same_places(&crossings(doc(&p.s), 1, (p.level, p.upright)), &[(5.5, 4.0)]));
        p.check(carries, &format!("code {code}"));
    }
}

/// All four shapes and both connectors are copied to a page whose code is another, or that holds no jump yet: the jump is there at once, on the connector the page they came to gives it to.
#[test]
fn a_paste_on_another_page_jumps_at_once_by_the_code_of_that_page() {
    for (code, carries) in CODES {
        for mut p in [Page::new(1), Page::without_jumps(1)] {
            let page = id_of(&run(&mut p.s, "page.add", json!({})));
            set_code(&mut p.s, page, code);
            let all = p.all();
            run(&mut p.s, "edit.copy", json!({"page": 1, "ids": all}));
            let before = snapshot(&p.s);
            let copies = pasted(&run(&mut p.s, "edit.paste", json!({"page": page})));
            check_pair(doc(&p.s), page, (copies[4], copies[5]), carries, &format!("code {code}"));
            assert_eq!(snapshot(&p.s).undo_steps, before.undo_steps + 1, "code {code}: one step");
            run(&mut p.s, "edit.undo", json!({}));
            assert_eq!(snapshot(&p.s).document, before.document, "code {code}: undo gives the page back");
            assert_eq!(check_session(&p.s), Ok(()));
        }
    }
}

/// C, D and their connector are cut, A and B moved, and C to D pasted across A to B: the jump is there at once at the new crossing, on A to B, which was not pasted, and stays when C moves.
#[test]
fn a_paste_across_a_connector_that_was_there_jumps_at_once_at_the_new_crossing() {
    for (code, carries) in CODES {
        let mut p = Page::new(code);
        run(&mut p.s, "edit.cut", json!({"ids": [p.c, p.d, p.upright]}));
        assert!(hops(doc(&p.s), 1, p.level).is_empty(), "code {code}: the jump goes with the line it was over");
        run(&mut p.s, "shape.move", json!({"ids": [p.a, p.b], "dx": 0.0, "dy": 0.5}));
        let before = snapshot(&p.s);
        let copies = pasted(&run(&mut p.s, "edit.paste", json!({"page": 1})));
        let (c, upright) = (copies[0], copies[2]);
        check_pair(doc(&p.s), 1, (p.level, upright), carries, &format!("code {code}, pasted"));
        assert_eq!(snapshot(&p.s).undo_steps, before.undo_steps + 1, "code {code}: one step");
        run(&mut p.s, "edit.undo", json!({}));
        assert_eq!(snapshot(&p.s).document, before.document, "code {code}: undo brings the rows back");
        run(&mut p.s, "edit.redo", json!({}));
        run(&mut p.s, "shape.move", json!({"ids": [c], "dx": -1.0, "dy": 0.0}));
        check_pair(doc(&p.s), 1, (p.level, upright), carries, &format!("code {code}, C moved"));
        assert_eq!(check_session(&p.s), Ok(()));
    }
}

/// All grouped, then ungrouped: the jump is there at once after each, on a page that held none and on one whose jumps were made, and no route is another.
#[test]
fn a_group_and_an_ungroup_of_everything_jump_at_once() {
    for (code, carries) in CODES {
        for mut p in [Page::without_jumps(code), Page::new(code)] {
            let paths = [corners(&mut p.s, p.level), corners(&mut p.s, p.upright)];
            let before = snapshot(&p.s);
            let all = p.all();
            let g = group(&mut p.s, &all);
            p.check(carries, &format!("code {code}, grouped"));
            assert_eq!(snapshot(&p.s).undo_steps, before.undo_steps + 1, "code {code}: one step");
            check_paths(&mut p, &paths, &format!("code {code}, grouped"));
            run(&mut p.s, "edit.undo", json!({}));
            assert_eq!(snapshot(&p.s).document, before.document, "code {code}: undo brings the rows back");
            run(&mut p.s, "edit.redo", json!({}));
            run(&mut p.s, "shape.ungroup", json!({"ids": [g]}));
            p.check(carries, &format!("code {code}, ungrouped"));
            check_paths(&mut p, &paths, &format!("code {code}, ungrouped"));
            assert_eq!(check_session(&p.s), Ok(()));
        }
    }
}

#[test]
fn an_ungroup_makes_the_jump_that_was_missing() {
    for (code, carries) in CODES {
        let mut p = Page::new(0);
        let all = p.all();
        let g = group(&mut p.s, &all);
        write_code(&mut p.s, code);
        run(&mut p.s, "shape.ungroup", json!({"ids": [g]}));
        p.check(carries, &format!("code {code}"));
    }
}

/// A connector whose jumps are right is not written by a group or an ungroup.
#[test]
fn a_group_writes_no_route_that_comes_out_as_it_is() {
    let mut p = Page::new(1);
    let held = |s: &Session, id: u32| {
        let shape = doc(s).shape(&place(doc(s), 1, id)).unwrap();
        shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap().clone()
    };
    let before = [held(&p.s, p.level), held(&p.s, p.upright)];
    let all = p.all();
    let g = group(&mut p.s, &all);
    assert_eq!([held(&p.s, p.level), held(&p.s, p.upright)], before, "grouped");
    run(&mut p.s, "shape.ungroup", json!({"ids": [g]}));
    assert_eq!([held(&p.s, p.level), held(&p.s, p.upright)], before, "ungrouped");
}

/// Only A, B and their connector are grouped: either connector jumps as the page's code names, and the jump stays when C, outside, moves.
#[test]
fn a_connector_in_a_group_goes_by_the_page_code_as_one_outside_it() {
    for (code, carries) in CODES {
        for mut p in [Page::new(code), Page::without_jumps(code)] {
            let (a, b, level) = (p.a, p.b, p.level);
            let g = group(&mut p.s, &[a, b, level]);
            p.check(carries, &format!("code {code}, grouped"));
            for dx in [0.75, -1.5] {
                let before = crossings(doc(&p.s), 1, (p.level, p.upright));
                run(&mut p.s, "shape.move", json!({"ids": [p.c], "dx": dx, "dy": 0.0}));
                assert!(!same_places(&crossings(doc(&p.s), 1, (p.level, p.upright)), &before), "code {code}: the crossing moved");
                p.check(carries, &format!("code {code}, C moved by {dx}"));
            }
            run(&mut p.s, "shape.ungroup", json!({"ids": [g]}));
            p.check(carries, &format!("code {code}, ungrouped"));
            assert_eq!(check_session(&p.s), Ok(()));
        }
    }
}

/// A group inside the group changes nothing: the page's code chooses which of the two connectors jumps.
#[test]
fn a_group_in_a_group_leaves_the_jump_to_the_page_code() {
    for (code, carries) in [(1, (true, false)), (2, (false, true)), (4, (false, true)), (5, (true, false))] {
        let mut p = Page::new(code);
        let (a, b, c, d, level, upright) = (p.a, p.b, p.c, p.d, p.level, p.upright);
        let inner = group(&mut p.s, &[a, b, level]);
        group(&mut p.s, &[inner, c, d, upright]);
        p.check(carries, &format!("code {code}"));
    }
}

/// Two connectors each in a group of its own go by the page's code, and by the order of the groups where the code does.
#[test]
fn two_connectors_in_two_groups_jump_by_the_code_and_the_order_of_the_groups() {
    for (code, carries) in CODES {
        let mut p = Page::new(code);
        let (a, b, c, d, level, upright) = (p.a, p.b, p.c, p.d, p.level, p.upright);
        group(&mut p.s, &[a, b, level]);
        let over = group(&mut p.s, &[c, d, upright]);
        p.check(carries, &format!("code {code}"));
        run(&mut p.s, "shape.order", json!({"ids": [over], "to": "back"}));
        let turned = if matches!(code, 4 | 5) { (carries.1, carries.0) } else { carries };
        p.check(turned, &format!("code {code}, the upper group sent to the back"));
        run(&mut p.s, "shape.delete", json!({"ids": [over]}));
        assert!(hops(doc(&p.s), 1, level).is_empty(), "code {code}: no jump stays over a line of a group that is gone");
    }
}

/// The page's setting chooses which of two crossing connectors jumps when one is in a group, and the group's border plays no part.
#[test]
fn a_group_border_does_not_choose_which_connector_jumps() {
    // Code, level connector grouped (else the upright connector's shapes and it), upright connector below the group, and whether the level and the upright connector jump.
    let cases: [(u32, bool, bool, (bool, bool)); 6] = [
        (2, true, false, (false, true)),
        (1, false, false, (true, false)),
        (5, true, false, (true, false)),
        (5, true, true, (false, true)),
        (4, true, false, (false, true)),
        (4, true, true, (true, false)),
    ];
    for (code, level_grouped, upright_below, want) in cases {
        let (p, _) = grouped_crossing(code, level_grouped, upright_below);
        let what = format!("code {code}, level grouped {level_grouped}, upright below {upright_below}");
        assert_eq!((has_arc(doc(&p.s), p.level), has_arc(doc(&p.s), p.upright)), want, "{what}");
        p.check(want, &what);
        assert_eq!(check_session(&p.s), Ok(()));
    }
}

/// On a page whose code is the last displayed line, bringing the group of the level connector to the front and sending it to the back moves the jump from one connector to the other.
#[test]
fn a_group_brought_to_the_front_and_sent_to_the_back_moves_the_jump() {
    let mut p = Page::new(4);
    let (a, b, level) = (p.a, p.b, p.level);
    let g = group(&mut p.s, &[a, b, level]);
    p.check((false, true), "the group below the upright connector");
    run(&mut p.s, "shape.order", json!({"ids": [g], "to": "front"}));
    p.check((true, false), "the group brought to the front");
    run(&mut p.s, "shape.order", json!({"ids": [g], "to": "back"}));
    p.check((false, true), "the group sent to the back");
    assert_eq!(check_session(&p.s), Ok(()));
}

/// In a group that is turned, or flipped, the jump is on the crossing and bulges up the page, in rows of the connector's own frame.
#[test]
fn a_jump_in_a_turned_or_flipped_group_is_on_the_crossing_and_bulges_up_the_page() {
    for (command, params) in [
        ("shape.rotate", json!({"by": 30.0})),
        ("shape.rotate", json!({"by": 200.0})),
        ("shape.flip", json!({"axis": "horizontal"})),
        ("shape.flip", json!({"axis": "vertical"})),
    ] {
        let mut p = Page::new(1);
        let (a, b, level) = (p.a, p.b, p.level);
        let g = group(&mut p.s, &[a, b, level]);
        let mut posed = params.clone();
        posed["ids"] = json!([g]);
        run(&mut p.s, command, posed);
        for dx in [0.0, 0.5] {
            run(&mut p.s, "shape.move", json!({"ids": [p.c, p.d], "dx": dx, "dy": 0.0}));
            let what = format!("{command} {params}, C and D moved by {dx}");
            p.check((true, false), &what);
            for (middle, top) in arcs(doc(&p.s), 1, p.level) {
                assert!(top.1 > middle.1 + 0.02, "{what}: the jump at {middle:?} bulges to {top:?}");
            }
        }
        assert_eq!(check_session(&p.s), Ok(()));
    }
}

/// A connector put into a group, and taken out of it, goes by the page's code.
#[test]
fn a_connector_added_to_a_group_or_removed_from_it_goes_by_the_page_code() {
    let mut p = Page::new(2);
    let (a, b, level) = (p.a, p.b, p.level);
    let g = group(&mut p.s, &[a, b]);
    p.check((false, true), "beside the group");
    run(&mut p.s, "shape.add_to_group", json!({"group": g, "ids": [level]}));
    p.check((false, true), "in the group");
    run(&mut p.s, "shape.remove_from_group", json!({"ids": [level]}));
    p.check((false, true), "out of it again");
}

#[test]
fn a_duplicate_across_a_connector_jumps_at_once() {
    let mut p = Page::new(1);
    let copies = pasted(&run(&mut p.s, "shape.duplicate", json!({"ids": [p.c, p.d, p.upright], "dx": 1.0, "dy": 0.0})));
    let held = hops(doc(&p.s), 1, p.level);
    assert!(same_places(&held, &[(5.5, 4.0), (6.5, 4.0)]), "one over each of the two upright lines: {held:?}");
    assert!(hops(doc(&p.s), 1, copies[2]).is_empty());
}

/// A copy of A, B and their connector alone, on a page where nothing crosses it, has no jump over a line that did not come.
#[test]
fn a_copy_leaves_the_jump_over_a_line_that_was_not_copied() {
    let mut p = Page::new(1);
    let page = id_of(&run(&mut p.s, "page.add", json!({})));
    let copies = pasted(&run(&mut p.s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [p.a, p.b, p.level], "copy": true})));
    assert_eq!(rows(doc(&p.s), page, copies[2]).len(), 2, "a straight line: {:?}", rows(doc(&p.s), page, copies[2]));
    p.check((true, false), "the page they were copied from is as it was");
}

/// A master made of A, B and their connector is dropped across C to D: the connector inside the new group jumps at once. Dropped where nothing crosses it, it holds no jump, whatever its master
/// holds.
#[test]
fn a_group_dropped_from_a_stencil_jumps_the_line_it_is_dropped_across() {
    let mut p = Page::new(1);
    let (a, b, level) = (p.a, p.b, p.level);
    let g = group(&mut p.s, &[a, b, level]);
    p.check((true, false), "the group the master is made of holds a jump");
    run(&mut p.s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [g], "name": "Pair"}));
    run(&mut p.s, "shape.delete", json!({"ids": [g]}));
    let clear = id_of(&run(&mut p.s, "page.add", json!({})));
    let connector = |s: &mut Session, page: u32| {
        let dropped = id_of(&run(s, "shape.drop", json!({"stencil": "document", "master": "Pair", "page": page, "x": 5.0, "y": 3.5})));
        doc(s).shape(&place(doc(s), page, dropped)).unwrap().children.get(2).unwrap().id
    };
    let across = connector(&mut p.s, 1);
    check_pair(doc(&p.s), 1, (across, p.upright), (true, false), "dropped across");
    let alone = connector(&mut p.s, clear);
    assert!(hops(doc(&p.s), clear, alone).is_empty(), "{:?}", rows(doc(&p.s), clear, alone));
    assert_eq!(check_session(&p.s), Ok(()));
}

/// More connectors than jumps are made for: the copies come with none and the answer says so, and the jumps that were on the page stay.
#[test]
fn a_paste_of_3_000_connectors_makes_no_jump_and_says_so() {
    let mut s = blank_session();
    let mut line = |from: P, to: P| id_of(&run(&mut s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}})));
    let (level, upright) = (line((1.0, 1.0), (2.0, 1.0)), line((1.5, 0.5), (1.5, 1.5)));
    let mut every = json!({"rows": 30, "row_spacing": 2.0, "columns": 50, "column_spacing": 2.0, "between": "centers", "match_rotation": false});
    every["ids"] = json!([level, upright]);
    run(&mut s, "shape.array", every);
    let all: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(all.len(), 3_000);
    assert_eq!(hops(doc(&s), 1, level).len(), 1, "the first pair jumps");
    run(&mut s, "edit.copy", json!({"page": 1, "ids": all}));
    let answer = run(&mut s, "edit.paste", json!({"page": 1, "x": 200.0, "y": 200.0}));
    assert!(notes(&answer).contains("line jumps"), "{}", notes(&answer));
    let copies = pasted(&answer);
    assert_eq!(copies.len(), 3_000);
    let jumped = copies.iter().filter(|id| rows(doc(&s), 1, **id).len() != 2).count();
    assert_eq!(jumped, 0, "copies that hold a jump");
    assert_eq!(hops(doc(&s), 1, level).len(), 1, "a jump that was there stays");
}

/// A paste, a group and an ungroup of shapes with no connector say nothing of jumps and write no route.
#[test]
fn shapes_with_no_connector_among_them_change_no_route() {
    let mut p = Page::without_jumps(1);
    let alone = drop_shape(&mut p.s, "rectangle", 5.5, 4.0);
    let other = drop_shape(&mut p.s, "rectangle", 5.0, 4.5);
    let held = |p: &Page| [rows(doc(&p.s), 1, p.level), rows(doc(&p.s), 1, p.upright)];
    let before = held(&p);
    run(&mut p.s, "shape.duplicate", json!({"ids": [alone, other]}));
    let g = group(&mut p.s, &[alone, other]);
    run(&mut p.s, "shape.ungroup", json!({"ids": [g]}));
    assert_eq!(held(&p), before);
}

/// An open makes no jumps, and a save of what nobody edited writes the page as it was.
#[test]
fn a_file_opened_and_saved_with_no_edit_keeps_its_routes() {
    let mut p = Page::without_jumps(1);
    let (a, b, level) = (p.a, p.b, p.level);
    group(&mut p.s, &[a, b]);
    let dir = Dir::new();
    let path = dir.path("no_jumps.vsdx");
    run(&mut p.s, "file.save_as", json!({"path": path}));
    let page_of = |path: &str| {
        let bytes = std::fs::read(path).unwrap();
        let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
        let at = archive.entries().iter().position(|entry| entry.name.ends_with("pages/page1.xml")).unwrap();
        archive.inflate(at, &mut diacraft_container::Work::default()).unwrap()
    };
    let before = page_of(&path);
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert!(hops(doc(&t), 1, level).is_empty(), "an open makes no jump");
    run(&mut t, "file.save", json!({}));
    assert!(page_of(&path) == before, "the page of the file is as it was");
}

/// How long a paste of 1,000 connectors that cross takes, in pairs and in grids of 25 by 25: read by a person, and nothing asserts it.
#[test]
#[ignore = "timed: cargo nextest run -p diacraft-engine --test it --run-ignored only jump_carry"]
fn a_paste_of_1_000_crossing_connectors_timed() {
    for (what, side, gap, blocks) in [("500 pairs", 1_u32, 2.0, 500_u32), ("20 grids of 25 by 25", 25, 10.0, 20)] {
        let mut s = blank_session();
        for block in 0..blocks {
            let (x, y) = (f64::from(block % 25) * gap, f64::from(block / 25) * gap);
            let long = f64::from(side) * 0.3;
            for k in 0..side {
                let off = 0.15 + f64::from(k) * 0.3;
                for (from, to) in [((x, y + off), (x + long, y + off)), ((x + off, y), (x + off, y + long))] {
                    run(&mut s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}}));
                }
            }
        }
        let all: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        run(&mut s, "edit.copy", json!({"page": 1, "ids": all}));
        for _ in 0..3 {
            let start = std::time::Instant::now();
            run(&mut s, "edit.paste", json!({"page": 1}));
            eprintln!("{what}: {} connectors pasted in {:?}", all.len(), start.elapsed());
            run(&mut s, "edit.undo", json!({}));
        }
    }
}
