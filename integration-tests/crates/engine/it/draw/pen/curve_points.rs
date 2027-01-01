//! The inner control points of a drawn curve in Edit Points: `shape.vertices` lists them, `shape.vertex_move` with
//! `point` moves one, the count, the degree, the knots and the weights stay, and the curve looks as it did everywhere but at the moved point, after a save and a
//! reopen too. Lengths are paper inches from the page's left and bottom edges.

use diacraft_doc::{CellName, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::Pose;
use diacraft_geom::{build_path, kurbo};
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{first_page, num_of, num0, shape_of};
use crate::draw::pen::vertices::{at, open_path, refused, row_of, undo_label, vertices};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

/// A hundredth of a point, in inches: how near the curve must stay.
pub(crate) const UNSEEN: f64 = 0.01 / 72.0;

/// A deterministic run of numbers from 0 to 1.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn within(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.roll()
    }
}

/// The pose the shape draws itself by.
pub(crate) fn pose_of(d: &Document, id: u32) -> Pose {
    Pose {
        pin: (num_of(d, id, "PinX"), num_of(d, id, "PinY")),
        loc: (num_of(d, id, "LocPinX"), num_of(d, id, "LocPinY")),
        angle: num0(d, id, "Angle"),
        flip_x: num0(d, id, "FlipX") != 0.0,
        flip_y: num0(d, id, "FlipY") != 0.0,
    }
}

/// Every point of every element of the path shape `id` draws (the ends and the control points of its Beziers), on the page in inches.
pub(crate) fn page_path(d: &Document, id: u32) -> Vec<(f64, f64)> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    let res = Resolver::new(d);
    let rows = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    let (geom, _) = diacraft_render::geom_rows(&rows);
    let path = build_path(&geom, kurbo::Size::new(num_of(d, id, "Width"), num_of(d, id, "Height"))).unwrap();
    let pose = pose_of(d, id);
    let mut out = Vec::new();
    for el in path.elements() {
        let points: &[kurbo::Point] = match el {
            kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) => std::slice::from_ref(p),
            kurbo::PathEl::QuadTo(a, b) => &[*a, *b],
            kurbo::PathEl::CurveTo(a, b, c) => &[*a, *b, *c],
            kurbo::PathEl::ClosePath => &[],
        };
        out.extend(points.iter().map(|p| pose.up((p.x, p.y))));
    }
    out
}

pub(crate) fn same_within(a: &[(f64, f64)], b: &[(f64, f64)], tolerance: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) <= tolerance)
}

/// The points the listing gives for a row (`points`), on the page.
pub(crate) fn inner_of(listing: &Json, row: u64) -> Vec<(f64, f64)> {
    row_of(listing, 0, row)["points"].as_array().map(|p| p.iter().map(at).collect()).unwrap_or_default()
}

/// The `E` cell of a row as the shape holds it: the four leading numbers and the tuples (x, y, knot, weight).
pub(crate) fn constructor(d: &Document, id: u32, row: u32) -> ([f64; 4], Vec<[f64; 4]>) {
    let section = shape_of(d, id).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0)).unwrap();
    let held = section.rows.iter().find(|r| r.ix == Some(row)).unwrap();
    let cell = held.cells.get(&CellName::new("E")).unwrap();
    let text = cell.value.as_ref().map(|v| v.text().to_owned()).or_else(|| cell.formula.text().map(str::to_owned)).unwrap();
    let inside = text.trim_start_matches("GUARD(").trim_start_matches("NURBS(").trim_end_matches(')');
    let numbers: Vec<f64> = inside.split(',').map(|n| n.trim().parse().unwrap()).collect();
    let head = [numbers[0], numbers[1], numbers[2], numbers[3]];
    (head, numbers[4..].chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect())
}

pub(crate) fn freeform(s: &mut Session, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "freeform", "points": points})))
}

/// An S-shaped freeform stroke from (1, 3) to (5, 3): one `NURBSTo` row of several cubics.
pub(crate) fn wave(s: &mut Session) -> u32 {
    freeform(s, json!([[1, 3], [1.5, 3.8], [2, 4], [2.5, 3.7], [3, 3], [3.5, 2.3], [4, 2], [4.5, 2.3], [5, 3]]))
}

fn move_point(s: &mut Session, id: u32, row: u64, point: usize, (x, y): (f64, f64)) -> Json {
    run(s, "shape.vertex_move", json!({"id": id, "section": 0, "row": row, "point": point, "x": x, "y": y}))
}

#[test]
fn the_inner_points_of_a_curve_are_listed_where_its_constructor_puts_them() {
    let mut s = blank_session();
    let id = wave(&mut s);
    let listing = vertices(&mut s, id);
    let row = row_of(&listing, 0, 2);
    assert_eq!(row["kind"], "NURBSTo");
    let (head, tuples) = constructor(doc(&s), id, 2);
    assert!(tuples.len() >= 5, "a wave has several cubics: {tuples:?}");
    assert_eq!((head[2], head[3]), (0.0, 0.0), "shares");
    let listed = inner_of(&listing, 2);
    assert_eq!(listed.len(), tuples.len(), "a mark for each inner point: {listing}");
    let d = doc(&s);
    let pose = pose_of(d, id);
    let (width, height) = (num_of(d, id, "Width"), num_of(d, id, "Height"));
    for (got, t) in listed.iter().zip(&tuples) {
        let want = pose.up((t[0] * width, t[1] * height));
        assert!((got.0 - want.0).hypot(got.1 - want.1) < 1.0e-6, "{got:?} against {want:?}");
    }
    assert!(row["editable"].as_bool().unwrap());
    // The first row has no inner point, and a line has none.
    assert_eq!(inner_of(&listing, 1), Vec::<(f64, f64)>::new());
    let path = open_path(&mut s);
    assert!(vertices(&mut s, path)["sections"][0]["rows"].as_array().unwrap().iter().all(|r| r.get("points").is_none()));
}

#[test]
fn moving_an_inner_point_moves_it_alone_and_keeps_the_count_the_degree_the_knots_and_the_weights() {
    let mut s = blank_session();
    let id = wave(&mut s);
    let before = doc(&s).clone();
    let listing = vertices(&mut s, id);
    let (old_head, old_tuples) = constructor(doc(&s), id, 2);
    let old_points = inner_of(&listing, 2);
    let ends = (at(row_of(&listing, 0, 1)), at(row_of(&listing, 0, 2)));
    let target = (old_points[2].0 + 0.2, old_points[2].1 + 0.6);
    let steps = s.history().unwrap().undo_len();
    let answer = move_point(&mut s, id, 2, 3, target);
    assert_eq!(answer["changed"], json!(true));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(undo_label(&s).as_deref(), Some("Edit Segment"));
    let after = vertices(&mut s, id);
    let new_points = inner_of(&after, 2);
    assert_eq!(new_points.len(), old_points.len());
    for (n, (new, old)) in new_points.iter().zip(&old_points).enumerate() {
        let want = if n == 2 { target } else { *old };
        assert!((new.0 - want.0).hypot(new.1 - want.1) < 1.0e-6, "point {} is at {new:?}, not {want:?}", n + 1);
    }
    let now = (at(row_of(&after, 0, 1)), at(row_of(&after, 0, 2)));
    assert!((now.0.0 - ends.0.0).hypot(now.0.1 - ends.0.1) < 1.0e-6 && (now.1.0 - ends.1.0).hypot(now.1.1 - ends.1.1) < 1.0e-6, "{ends:?} {now:?}");
    let (head, tuples) = constructor(doc(&s), id, 2);
    assert_eq!((head[0], head[1], head[2], head[3]), (old_head[0], old_head[1], 0.0, 0.0), "the last knot and the degree stay, shares");
    assert_eq!(tuples.len(), old_tuples.len());
    assert!(tuples.iter().zip(&old_tuples).all(|(a, b)| a[2] == b[2] && a[3] == b[3]), "knots and weights stay");
    // The 1-D line keeps its ends and the formulas of its frame.
    assert_eq!((num_of(doc(&s), id, "BeginX"), num_of(doc(&s), id, "EndX")), (num_of(&before, id, "BeginX"), num_of(&before, id, "EndX")));
    assert_eq!(shape_of(doc(&s), id).sheet.cell("Width").unwrap().formula.text(), shape_of(&before, id).sheet.cell("Width").unwrap().formula.text());
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*doc(&s), before, "one Undo gives the stroke back");
}

#[test]
fn a_point_that_a_row_does_not_have_is_refused_in_words() {
    let mut s = blank_session();
    let id = wave(&mut s);
    let count = inner_of(&vertices(&mut s, id), 2).len();
    for point in [0, count + 1] {
        let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "point": point, "x": 2, "y": 2}));
        assert!(words.contains("control point"), "{words}");
    }
    let path = open_path(&mut s);
    let words = refused(&mut s, "shape.vertex_move", json!({"id": path, "section": 0, "row": 2, "point": 1, "x": 2, "y": 2}));
    assert!(words.contains("control point"), "{words}");
    // Without `point` the end vertex of the curve moves, as it did.
    let answer = run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 5.5, "y": 3}));
    assert_eq!(answer["changed"], json!(true));
}

#[test]
fn a_guarded_constructor_and_locked_vertices_refuse_in_words() {
    let mut s = blank_session();
    let id = wave(&mut s);
    let (head, tuples) = constructor(doc(&s), id, 2);
    let numbers: Vec<String> = head.iter().chain(tuples.iter().flatten()).map(f64::to_string).collect();
    let guarded = format!("GUARD(NURBS({}))", numbers.join(","));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Geometry1.E2", "formula": guarded}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "point": 1, "x": 2, "y": 2}));
    assert!(words.contains("Geometry1.E2") && words.contains("GUARD"), "{words}");
    let listing = vertices(&mut s, id);
    assert_eq!(row_of(&listing, 0, 2)["editable"], json!(false), "{listing}");
    let other = wave(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "LockVtxEdit", "formula": "1"}));
    let words = refused(&mut s, "shape.vertex_move", json!({"id": other, "section": 0, "row": 2, "point": 1, "x": 2, "y": 2}));
    assert!(words.contains("LockVtxEdit"), "{words}");
}

/// A random stroke on a Letter page, turned and flipped as its number says.
fn random_curve(s: &mut Session, dice: &mut Dice, n: usize) -> u32 {
    let mut at = (dice.within(2.0, 6.0), dice.within(2.0, 8.0));
    let mut stroke = vec![json!([at.0, at.1])];
    let steps = 6 + (dice.roll() * 8.0) as usize;
    for _ in 0..steps {
        at = ((at.0 + dice.within(-0.7, 0.9)).clamp(0.5, 8.0), (at.1 + dice.within(-0.8, 0.8)).clamp(0.5, 10.0));
        stroke.push(json!([at.0, at.1]));
    }
    let closed = n % 11 == 5;
    if closed {
        stroke.push(stroke[0].clone());
    }
    let mut params = json!({"page": 1, "tool": "freeform", "points": stroke});
    if closed {
        params["close"] = json!(true);
    }
    let id = id_of(&run(s, "shape.draw", params));
    if n % 3 == 1 {
        run(s, "shape.rotate", json!({"ids": [id], "angle": dice.within(-180.0, 180.0)}));
    }
    if n % 5 == 2 {
        run(s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    }
    if n % 7 == 3 {
        run(s, "shape.flip", json!({"ids": [id], "axis": "vertical"}));
    }
    id
}

/// Edits one inner point of each of `count` random curves and checks that nothing else of the curve moved; answers the ids and the paths after the edit.
fn edit_random_curves(s: &mut Session, count: usize) -> Vec<(u32, Vec<(f64, f64)>)> {
    let mut dice = Dice(0x5EED_CAFE);
    let mut drawn = Vec::new();
    for n in 0..count {
        let id = random_curve(s, &mut dice, n);
        let listing = vertices(s, id);
        let Some(row) = listing["sections"][0]["rows"].as_array().unwrap().iter().find(|r| r["kind"] == "NURBSTo") else { continue };
        let row = row["row"].as_u64().unwrap();
        let points = inner_of(&listing, row);
        assert!(!points.is_empty(), "curve {n}: a curve lists its inner points");
        let k = 1 + (dice.roll() * points.len() as f64) as usize;
        let k = k.min(points.len());
        let before = page_path(doc(s), id);
        let target = (points[k - 1].0 + dice.within(-0.3, 0.3), points[k - 1].1 + dice.within(-0.3, 0.3));
        move_point(s, id, row, k, target);
        let after = page_path(doc(s), id);
        assert_eq!(after.len(), before.len(), "curve {n}: the number of pieces stays");
        for (i, (a, b)) in after.iter().zip(&before).enumerate() {
            // The path is the start, then three points to each piece: the point `k` of the constructor is element `k` of that list.
            if i != k {
                assert!((a.0 - b.0).hypot(a.1 - b.1) <= UNSEEN, "curve {n}, point {i} moved from {b:?} to {a:?} when point {k} did");
            }
        }
        assert!((after[k].0 - target.0).hypot(after[k].1 - target.1) <= UNSEEN, "curve {n}: point {k} did not reach {target:?}: {:?}", after[k]);
        drawn.push((id, after));
    }
    drawn
}

/// The paths of the shapes of the first page of a drawing, in the order of the page.
fn all_paths(d: &Document) -> Vec<Vec<(f64, f64)>> {
    let page = d.page(first_page(d)).unwrap();
    page.shapes.iter().map(|shape| page_path(d, shape.id)).collect()
}

#[test]
fn a_thousand_random_curves_keep_their_shape_but_at_the_moved_point_and_after_a_save_in_every_format() {
    let mut s = blank_session();
    let drawn = edit_random_curves(&mut s, 1_000);
    assert!(drawn.len() >= 900, "only {} curves were curves", drawn.len());
    let kept = all_paths(doc(&s));
    let dir = Dir::new();
    for name in ["curves.vsdx", "curves.odg", "curves.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let back = opened(&path);
        let read = all_paths(doc(&back));
        assert_eq!(read.len(), kept.len(), "{name}");
        for (n, (a, b)) in read.iter().zip(&kept).enumerate() {
            assert!(same_within(a, b, UNSEEN), "{name}: shape {n} is not as it was: {a:?} against {b:?}");
        }
    }
}
