//! **Curbs, islands and roads follow their field Radius**: the drawn outline follows Shape Data, a
//! change of the field redraws in one undo step, and the points, the stripe and the sizes follow.

use diacraft_doc::{CellAddr, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{BezPath, PathEl, Size, flatten};
use serde_json::{Value as Json, json};

use super::{drawing, drop, in_row, number, run, scale, undo_steps};
use crate::Session;
use crate::draw::Reader;

/// How far a place of V8 may be from the reading, in millimetres.
const V8_MM: f64 = 5.0;
/// How far a connection point may be from the drawn outline, in millimetres.
const ON_MM: f64 = 0.2;
/// One less the cosine of 45 degrees, as the figures write it.
const K: f64 = 0.292_893_219;
/// Both stencils of parking and roads.
const STENCILS: [&str; 2] = ["parking-roads", "parking-roads-classic"];
/// The stencil whose curbs and islands are bands with a stripe; the older one draws thin lines.
const CURRENT: &str = "parking-roads";
/// The masters whose corners follow the field, in the metric stencil.
const METRIC: [&str; 11] = [
    "corner-curb-1",
    "corner-curb-2",
    "corner-curb-3",
    "curb-with-ramp",
    "center-island-1",
    "center-island-2",
    "end-island-1",
    "end-island-2",
    "wrap-around-island",
    "curved-road",
    "intersection",
];
/// The masters whose corners follow the field, in the classic stencil.
const CLASSIC: [&str; 10] = [
    "corner-curb-1",
    "corner-curb-2",
    "curb-with-ramp",
    "center-island-1",
    "center-island-2",
    "end-island-1",
    "end-island-2",
    "wrap-around-island",
    "intersection",
    "driveway-rounded",
];
/// The connection points of the masters whose points moved to the ends of the drawing.
const POINTS: [(&str, [f64; 2]); 8] = [
    ("corner-curb-1", [5000.0, 5000.0]),
    ("corner-curb-3", [5000.0, 5000.0]),
    ("curb-with-ramp", [5000.0, 5000.0]),
    ("center-island-1", [1500.0, 1500.0]),
    ("end-island-1", [1500.0, 1500.0]),
    ("curved-road", [5000.0, 5000.0]),
    ("intersection", [5000.0, 5000.0]),
    ("driveway-rounded", [600.0, 600.0]),
];

fn full(stencil: &str, master: &str) -> String {
    format!("{stencil}.{master}")
}

fn has_master(stencil: &str, master: &str) -> bool {
    crate::stencil::find_master(&full(stencil, master)).is_some()
}

/// Drops `master` on a page of `units` at 1 : `denominator`, and gives the shape.
fn dropped(units: &str, stencil: &str, master: &str, denominator: f64) -> (Session, u32) {
    let mut s = drawing(units, stencil);
    scale(&mut s, denominator);
    let id = drop(&mut s, stencil, &full(stencil, master));
    (s, id)
}

/// Sets the field `Radius` to `value`.
fn set_radius(s: &mut Session, id: u32, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "page": 1, "values": [{"row": "Radius", "value": value}]}));
}

/// The runs of a path in millimetres from the lower left corner, one for each move.
fn runs_of(path: &BezPath) -> Vec<Vec<(f64, f64)>> {
    let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
    flatten(path.iter(), 1.0e-4, |step| match step {
        PathEl::MoveTo(p) => runs.push(vec![(p.x * 25.4, p.y * 25.4)]),
        PathEl::LineTo(p) => {
            let place = (p.x * 25.4, p.y * 25.4);
            if let Some(run) = runs.last_mut() {
                run.push(place);
            } else {
                runs.push(vec![place]);
            }
        }
        _ => {}
    });
    runs
}

/// The name of the member at `at`: its own, or that of the shape of the master it stands for, since a dropped member has none.
fn member_name(res: &Resolver<'_>, at: &ShapeRef) -> Option<String> {
    let own = |at: &ShapeRef| res.shape(at).and_then(|shape| shape.name_u.as_deref().or(shape.name.as_deref()).map(str::to_owned));
    own(at).or_else(|| res.master_step(at).ok().flatten().and_then(|step| own(&step.shape)))
}

/// The drawn outline of shape `id`, or of its member `member`, as runs in millimetres from the box's lower left corner.
fn outline_of(s: &Session, id: u32, member: Option<&str>) -> Vec<Vec<(f64, f64)>> {
    let doc = s.document().unwrap();
    let top = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let at = match member {
        Some(name) => res
            .effective_members(&top)
            .unwrap_or_default()
            .into_iter()
            .map(|held| match held {
                Member::Local(child) | Member::Omitted(child) => child,
            })
            .find(|child| member_name(&res, child).as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no member {name} of shape {id}")),
        None => top,
    };
    let sheet = SheetRef::Shape(at);
    let reader = Reader::new(doc);
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let mut runs = Vec::new();
    for key in reader.resolver().effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let rows = reader.resolver().effective_rows(&sheet, &key).unwrap_or_default();
        let (rows, _) = reader.worked().geom_rows(&sheet, &key, &rows);
        let built = build_paths(&rows, size).unwrap();
        let path = if !built.fill.is_empty() { &built.fill } else { &built.stroke };
        runs.extend(runs_of(path));
    }
    runs
}

fn outline(s: &Session, id: u32) -> Vec<Vec<(f64, f64)>> {
    outline_of(s, id, None)
}

fn point_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 <= 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) };
    let q = (a.0 + t * dx, a.1 + t * dy);
    (p.0 - q.0).hypot(p.1 - q.1)
}

fn run_distance(run: &[(f64, f64)], p: (f64, f64)) -> f64 {
    if run.len() == 1 {
        return run.first().map_or(f64::INFINITY, |a| (p.0 - a.0).hypot(p.1 - a.1));
    }
    let mut least = f64::INFINITY;
    for pair in run.windows(2) {
        if let [a, b] = pair {
            least = least.min(point_segment(p, *a, *b));
        }
    }
    if let (Some(first), Some(last)) = (run.first(), run.last()) {
        least = least.min(point_segment(p, *last, *first));
    }
    least
}

fn distance(runs: &[Vec<(f64, f64)>], p: (f64, f64)) -> f64 {
    runs.iter().map(|run| run_distance(run, p)).fold(f64::INFINITY, f64::min)
}

fn place(runs: &[Vec<(f64, f64)>], x: f64, y: f64, tolerance: f64, what: &str) {
    let far = distance(runs, (x, y));
    assert!(far <= tolerance, "{what}: ({x}, {y}) is {far:.2} mm from the outline");
}

fn extents(runs: &[Vec<(f64, f64)>]) -> (f64, f64, f64, f64) {
    let mut e = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for &(x, y) in runs.iter().flatten() {
        e = (e.0.min(x), e.1.max(x), e.2.min(y), e.3.max(y));
    }
    e
}

/// The connection points of shape `id` in millimetres from the box's lower left corner.
fn connection_points(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let reader = Reader::new(doc);
    let mut out = Vec::new();
    for key in reader.resolver().effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in reader.resolver().effective_rows(&sheet, &key).unwrap_or_default() {
            let point = |cell: &str| reader.addr_number(&sheet, &CellAddr::in_row("Connection", key.ix, row.key.clone(), cell)) * 25.4;
            out.push((point("X"), point("Y")));
        }
    }
    out
}

/// Any cell error of the sections that the new formulas write.
fn formula_errors(s: &Session, id: u32) -> Vec<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    let mut errors = Vec::new();
    for name in ["Geometry", "User", "Connection", "Property"] {
        for key in res.effective_sections(&sheet, name).unwrap_or_default() {
            for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
                for (cell, found) in &row.cells {
                    if let Some(error) = found.value.cell.as_ref().and_then(|held| held.error.as_deref()) {
                        errors.push(format!("{name}.{}: {error}", cell.as_str()));
                    }
                }
            }
        }
    }
    errors
}

/// Whether every arc of shape `id` has its end and its middle at its start: square corners.
fn arcs_are_square(s: &Session, id: u32) -> bool {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let res = Resolver::new(doc);
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let mut previous = (0.0, 0.0);
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let value = |name: &str| {
                res.resolve(&sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name))
                    .and_then(|found| found.value.cell)
                    .and_then(|cell| cell.value.as_ref().and_then(|value| value.number()))
                    .unwrap_or(0.0)
            };
            let (x, y) = (value("X"), value("Y"));
            if row.row_type.as_deref() == Some("EllipticalArcTo") {
                let (a, b) = (value("A"), value("B"));
                if (x - previous.0).hypot(y - previous.1) > 1.0e-6 || (a - previous.0).hypot(b - previous.1) > 1.0e-6 {
                    return false;
                }
            }
            previous = (x, y);
        }
    }
    true
}

/// A Shape Data field of shape `id` from the list command.
fn field(s: &mut Session, id: u32, row: &str) -> Json {
    let answer = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    answer["fields"]
        .as_array()
        .and_then(|fields| fields.iter().find(|field| field["row"].as_str() == Some(row)))
        .cloned()
        .unwrap_or_else(|| panic!("no field {row}: {answer}"))
}

/// A radius value as a formula with its unit.
fn mm(value: f64) -> String {
    format!("{value} mm")
}

/// The width and height of shape `id` in millimetres.
fn box_mm(s: &mut Session, id: u32) -> (f64, f64) {
    (number(s, id, "Width") * 25.4, number(s, id, "Height") * 25.4)
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() <= V8_MM, "{what}: {got:.2} is not {want:.2} mm");
}

/// The place of the handle `row` of shape `id`, in millimetres from the box's lower left corner.
fn handle_mm(s: &mut Session, id: u32, row: &str) -> (f64, f64) {
    let mut at = |cell: String| {
        let answer = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}));
        answer["value"].as_f64().unwrap_or_else(|| panic!("no number in {answer}"))
    };
    let x = at(format!("Controls.{row}"));
    let y = at(format!("Controls.{row}.Y"));
    (x * 25.4, y * 25.4)
}

#[test]
fn v8_corner_curb_1_with_5000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "corner-curb-1") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "corner-curb-1", 500.0);
        let before = box_mm(&mut s, id);
        set_radius(&mut s, id, &mm(5000.0));
        assert_eq!(box_mm(&mut s, id), before, "{stencil}: Width and Height stay as dropped");
        let runs = outline(&s, id);
        let what = format!("{stencil}.corner-curb-1");
        for (x, y) in [(0.0, 6096.0), (0.0, 5500.0), (0.0, 5000.0), (1464.0, 1464.0), (5000.0, 0.0), (5500.0, 0.0), (6096.0, 0.0)] {
            place(&runs, x, y, V8_MM, &what);
        }
        if stencil == CURRENT {
            place(&runs, 2855.0, 2855.0, V8_MM, &what);
        } else {
            assert!(distance(&runs, (2855.0, 2855.0)) > V8_MM, "{what}: the older file draws no inner edge");
        }
    }
}

#[test]
fn v8_corner_curb_1_with_3000_and_8000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "corner-curb-1") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "corner-curb-1", 500.0);
        let what = format!("{stencil}.corner-curb-1");
        for (radius, via) in [(3000.0, 879.0), (8000.0, 2343.0)] {
            set_radius(&mut s, id, &mm(radius));
            let runs = outline(&s, id);
            place(&runs, via, via, V8_MM, &format!("{what} at {radius} mm"));
            if radius > 6096.0 {
                place(&runs, 0.0, 8000.0, V8_MM, &format!("{what} at {radius} mm"));
                place(&runs, 8000.0, 0.0, V8_MM, &format!("{what} at {radius} mm"));
            }
        }
    }
}

#[test]
fn v8_corner_curb_1_with_1000_mm_has_a_square_inner_corner() {
    let stencil = CURRENT;
    let (mut s, id) = dropped("metric", stencil, "corner-curb-1", 500.0);
    set_radius(&mut s, id, &mm(1000.0));
    let runs = outline(&s, id);
    let what = format!("{stencil}.corner-curb-1 at 1000 mm");
    for (x, y) in [(1966.0, 3000.0), (1966.0, 1966.0), (3000.0, 1966.0)] {
        place(&runs, x, y, V8_MM, &what);
    }
    assert!(distance(&runs, (2000.0, 2000.0)) > V8_MM, "{what}: the inner corner is square");
}

#[test]
fn v8_corner_curb_3_follows_5000_2500_and_8000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "corner-curb-3") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "corner-curb-3", 500.0);
        let before = box_mm(&mut s, id);
        let what = format!("{stencil}.corner-curb-3");
        for radius in [5000.0, 2500.0, 8000.0] {
            set_radius(&mut s, id, &mm(radius));
            assert_eq!(box_mm(&mut s, id), before, "{what} at {radius} mm: Width and Height stay as dropped");
            let (w, h) = before;
            let (x, y) = (w.max(radius), h.max(radius));
            let (curb, out) = (1966.0, radius + 1966.0);
            let (inner, outer) = (radius * K, out * K - curb);
            let runs = outline(&s, id);
            let (min_x, max_x, min_y, max_y) = extents(&runs);
            near(min_x, -curb, &format!("{what} at {radius} mm: the left"));
            near(max_x, x, &format!("{what} at {radius} mm: the right"));
            near(min_y, -curb, &format!("{what} at {radius} mm: the low"));
            near(max_y, y, &format!("{what} at {radius} mm: the high"));
            for (px, py) in [
                (0.0, y),
                (0.0, radius),
                (inner, inner),
                (radius, 0.0),
                (x, 0.0),
                (x, -curb),
                (radius, -curb),
                (outer, outer),
                (-curb, radius),
                (-curb, y),
            ] {
                place(&runs, px, py, V8_MM, &format!("{what} at {radius} mm"));
            }
            let stripe = outline_of(&s, id, Some("Stripe"));
            for (px, py) in [(0.0, y), (0.0, radius), (inner, inner), (radius, 0.0), (x, 0.0)] {
                place(&stripe, px, py, V8_MM, &format!("{what} stripe at {radius} mm"));
            }
        }
    }
}

#[test]
fn v8_center_island_1_flat_top_follows_1500_500_and_3000() {
    for stencil in STENCILS {
        if !has_master(stencil, "center-island-1") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "center-island-1", 500.0);
        let before = box_mm(&mut s, id);
        let what = format!("{stencil}.center-island-1");
        for (radius, flat) in [(1500.0, 1572.0), (500.0, 3572.0), (3000.0, 0.0)] {
            set_radius(&mut s, id, &mm(radius));
            assert_eq!(box_mm(&mut s, id), before, "{what}: Width and Height stay as dropped");
            let runs = outline(&s, id);
            let (w, h) = before;
            let top = h.max(radius);
            let left = (w * 0.5 - radius).min(0.0);
            let right = w.max(w * 0.5 + radius);
            let (a, b) = (left + radius, right - radius);
            near((b - a).max(0.0), flat, &format!("{what} at {radius} mm: the flat top"));
            place(&runs, a, top, V8_MM, &format!("{what} at {radius} mm"));
            place(&runs, left, 10.0, ON_MM, &format!("{what}: lower corner"));
            place(&runs, right, 10.0, ON_MM, &format!("{what}: lower corner"));
            if stencil == CURRENT {
                place(&runs, left + 10.0, 0.0, ON_MM, &format!("{what}: lower corner"));
                place(&runs, right - 10.0, 0.0, ON_MM, &format!("{what}: lower corner"));
            } else {
                assert!(runs.iter().all(|run| run.first() != run.last()), "{what} at {radius} mm: the older file leaves it open below");
            }
            if radius == 3000.0 {
                let (min_x, max_x, _, _) = extents(&runs);
                near(min_x, -714.0, &format!("{what}: the left edge"));
                near(max_x, 5286.0, &format!("{what}: the right edge"));
            }
        }
    }
}

#[test]
fn v8_center_island_2_with_1500_500_and_3000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "center-island-2") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "center-island-2", 500.0);
        let before = box_mm(&mut s, id);
        let what = format!("{stencil}.center-island-2");
        for (radius, flat) in [(1500.0, 1572.0), (500.0, 3572.0), (3000.0, 0.0)] {
            set_radius(&mut s, id, &mm(radius));
            assert_eq!(box_mm(&mut s, id), before, "{what} at {radius} mm: Width and Height stay as dropped");
            let runs = outline(&s, id);
            let (w, h) = before;
            let top = h.max(2.0 * radius);
            let left = (w * 0.5 - radius).min(0.0);
            let right = w.max(w * 0.5 + radius);
            near((right - left - 2.0 * radius).max(0.0), flat, &format!("{what} at {radius} mm: the flat top"));
            for (x, y) in [
                (left + radius * K, top - radius * K),
                (right - radius * K, top - radius * K),
                (right - radius * K, radius * K),
                (left + radius * K, radius * K),
                (left, radius),
                (right, radius),
                (left + radius, 0.0),
                (right - radius, 0.0),
            ] {
                place(&runs, x, y, V8_MM, &format!("{what} at {radius} mm"));
            }
            assert!(distance(&runs, (left, 0.0)) > V8_MM, "{what} at {radius} mm: the lower left corner is round");
            assert!(distance(&runs, (right, 0.0)) > V8_MM, "{what} at {radius} mm: the lower right corner is round");
            if radius == 3000.0 {
                let (min_x, max_x, _, _) = extents(&runs);
                near(min_x, -714.0, &format!("{what}: the left edge"));
                near(max_x, 5286.0, &format!("{what}: the right edge"));
            }
        }
    }
}

fn same_outline(a: &[Vec<(f64, f64)>], b: &[Vec<(f64, f64)>], what: &str) {
    let (one, two): (Vec<_>, Vec<_>) = (a.iter().flatten().copied().collect(), b.iter().flatten().copied().collect());
    assert_eq!(one.len(), two.len(), "{what}: the count of drawn places");
    for (p, q) in one.iter().zip(&two) {
        assert!((p.0 - q.0).abs() < 1.0e-3 && (p.1 - q.1).abs() < 1.0e-3, "{what}: {p:?} is not {q:?}");
    }
}

#[test]
fn setting_the_field_redraws_in_one_undo_step_and_undo_gives_the_figure_back() {
    let (mut s, id) = dropped("metric", "parking-roads", "corner-curb-1", 500.0);
    let before = outline(&s, id);
    let steps = undo_steps(&mut s);
    set_radius(&mut s, id, &mm(3000.0));
    assert_eq!(undo_steps(&mut s), steps + 1, "one undo step for shaping the field");
    let changed = outline(&s, id);
    let (narrow, wide) = (3000.0 * K, 5000.0 * K);
    place(&changed, narrow, narrow, ON_MM, "the redrawn corner at 3000 mm");
    assert!(distance(&changed, (wide, wide)) > V8_MM, "the old corner is gone");
    run(&mut s, "edit.undo", json!({}));
    let back = outline(&s, id);
    same_outline(&before, &back, "after Undo");
    place(&back, wide, wide, ON_MM, "the corner back at 5000 mm");
}

#[test]
fn a_radius_of_zero_one_mm_a_hundred_metres_empty_or_negative_draws_without_error() {
    const VALUES: [&str; 5] = ["0 mm", "1 mm", "100 m", "", "-500 mm"];
    for stencil in STENCILS {
        let masters: &[&str] = if stencil == "parking-roads" { &METRIC } else { &CLASSIC };
        for master in masters {
            let (mut s, id) = dropped("metric", stencil, master, 500.0);
            for value in VALUES {
                set_radius(&mut s, id, value);
                let errors = formula_errors(&s, id);
                assert!(errors.is_empty(), "{stencil}.{master} at {value:?}: {errors:?}");
                let runs = outline(&s, id);
                let (min_x, max_x, min_y, max_y) = extents(&runs);
                assert!(
                    max_x - min_x > 0.1 && max_y - min_y > 0.1,
                    "{stencil}.{master} at {value:?}: a figure with an area ({min_x}, {max_x}, {min_y}, {max_y})"
                );
                if value == "0 mm" && *master != "corner-curb-3" {
                    assert!(arcs_are_square(&s, id), "{stencil}.{master} at 0 mm: every corner is square");
                }
            }
        }
    }
}

#[test]
fn a_wider_and_higher_box_keeps_the_radius_and_grows_the_legs() {
    for stencil in STENCILS {
        if !has_master(stencil, "corner-curb-1") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "corner-curb-1", 500.0);
        let (w, h) = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": format!("{}", w * 1.5)}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": format!("{}", h * 1.5)}));
        let runs = outline(&s, id);
        let what = format!("{stencil}.corner-curb-1 grown");
        let (w_new, h_new) = (w * 1.5 * 25.4, h * 1.5 * 25.4);
        place(&runs, 5000.0 * K, 5000.0 * K, ON_MM, &format!("{what}: the radius stays"));
        place(&runs, w_new, 0.0, ON_MM, &format!("{what}: the bottom leg grows"));
        place(&runs, 0.0, h_new, ON_MM, &format!("{what}: the left leg grows"));
        place(&runs, 0.0, 7000.0, ON_MM, &format!("{what}: the left leg is longer"));
    }
}

#[test]
fn moving_the_end_of_an_end_island_keeps_the_radius_and_grows_the_legs() {
    for stencil in STENCILS {
        if !has_master(stencil, "end-island-1") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "end-island-1", 500.0);
        let k = {
            let doc = s.document().unwrap();
            Reader::new(doc).units_per_inch(1)
        };
        let (bx, by, ex, ey) = (number(&mut s, id, "BeginX"), number(&mut s, id, "BeginY"), number(&mut s, id, "EndX"), number(&mut s, id, "EndY"));
        let length = (ex - bx).hypot(ey - by);
        assert!(length > 0.0, "{stencil}: the line has ends");
        let (dx, dy) = ((ex - bx) / length, (ey - by) / length);
        let moved = 0.25;
        run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": ex / k + dx * moved, "y": ey / k + dy * moved}));
        let (new_ex, new_ey) = (number(&mut s, id, "EndX"), number(&mut s, id, "EndY"));
        let moved_in = (new_ex - ex).hypot(new_ey - ey);
        near(moved_in * 25.4, moved * k * 25.4, &format!("{stencil}: the end moved"));
        let runs = outline(&s, id);
        let (w, _) = box_mm(&mut s, id);
        let what = format!("{stencil}.end-island-1 with its end moved");
        place(&runs, 439.0, 2609.0, V8_MM, &format!("{what}: the radius stays"));
        place(&runs, w, 3048.0, V8_MM, &format!("{what}: the upper side grows"));
        let old_w = (length * 25.4).max(1500.0);
        assert!(w > old_w + 100.0, "{what}: the width grew from {old_w} to {w}");
    }
}

#[test]
fn v8_end_island_1_with_1500_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "end-island-1") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "end-island-1", 500.0);
        set_radius(&mut s, id, &mm(1500.0));
        let runs = outline(&s, id);
        let (w, h) = box_mm(&mut s, id);
        let what = format!("{stencil}.end-island-1");
        for (x, y) in [(0.0, 1548.0), (1500.0, 3048.0), (0.0, 0.0), (w, h)] {
            place(&runs, x, y, V8_MM, &what);
        }
        if stencil == CURRENT {
            place(&runs, w * 0.5, h * 0.5, V8_MM, &what);
        } else {
            assert!(runs.iter().all(|run| run.first() != run.last()), "{what}: the older file draws no slanted side");
        }
        place(&runs, 0.0, 1000.0, ON_MM, &format!("{what}: the left side"));
        place(&runs, w - 10.0, h, ON_MM, &format!("{what}: the top right corner"));
        assert!(distance(&runs, (4000.0, 500.0)) > V8_MM, "{what}: the lower right corner lies outside");
        assert!(distance(&runs, (w, 0.0)) > V8_MM, "{what}: the slanted side goes back to where the outline began");
    }
}

#[test]
fn v8_end_island_2_with_1500_and_8000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "end-island-2") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "end-island-2", 500.0);
        let before = box_mm(&mut s, id);
        let what = format!("{stencil}.end-island-2");
        for radius in [1500.0, 8000.0] {
            set_radius(&mut s, id, &mm(radius));
            assert_eq!(box_mm(&mut s, id), before, "{what} at {radius} mm: Width and Height stay as dropped");
            let runs = outline(&s, id);
            let (w, h) = before;
            let top = h.max(radius);
            let right = w.max(2.0 * radius);
            let (min_x, max_x, min_y, max_y) = extents(&runs);
            near(min_x, 0.0, &format!("{what} at {radius} mm: the left"));
            near(max_x, right, &format!("{what} at {radius} mm: the right"));
            near(min_y, 0.0, &format!("{what} at {radius} mm: the low"));
            near(max_y, top, &format!("{what} at {radius} mm: the high"));
            for (x, y) in [
                (0.0, 0.0),
                (0.0, top - radius),
                (radius, top),
                (radius * K, top - radius * K),
                (right - radius, top),
                (right, top - radius),
                (right - radius * K, top - radius * K),
                (right, 0.0),
            ] {
                place(&runs, x, y, V8_MM, &format!("{what} at {radius} mm"));
            }
        }
    }
}

#[test]
fn v8_curved_road_with_5000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "curved-road") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "curved-road", 500.0);
        let before = box_mm(&mut s, id);
        set_radius(&mut s, id, &mm(5000.0));
        assert_eq!(box_mm(&mut s, id), before, "{stencil}: Width and Height stay as dropped");
        let runs = outline(&s, id);
        let what = format!("{stencil}.curved-road");
        near(before.0, 13716.0, &format!("{what}: the width"));
        near(before.1, 13716.0, &format!("{what}: the height"));
        for (x, y) in [(1464.0, 1464.0), (7564.0, 7564.0), (0.0, 13716.0), (6100.0, 13716.0), (13716.0, 0.0), (13716.0, 6100.0)] {
            place(&runs, x, y, V8_MM, &what);
        }
    }
}

#[test]
fn v8_curved_road_with_10000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "curved-road") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "curved-road", 500.0);
        set_radius(&mut s, id, &mm(10000.0));
        let runs = outline(&s, id);
        let what = format!("{stencil}.curved-road at 10000 mm");
        let (min_x, max_x, min_y, max_y) = extents(&runs);
        near(min_x, 0.0, &format!("{what}: across from"));
        near(max_x, 18484.0, &format!("{what}: across to"));
        near(min_y, -4768.0, &format!("{what}: up from"));
        near(max_y, 13716.0, &format!("{what}: up to"));
        for (x, y) in [(0.0, 13716.0), (6100.0, 13716.0), (18484.0, -4768.0), (18484.0, 1332.0)] {
            place(&runs, x, y, V8_MM, &what);
        }
    }
}

#[test]
fn v6_wrap_around_island_with_1500_3000_and_4000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "wrap-around-island") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "wrap-around-island", 500.0);
        let (w, h) = box_mm(&mut s, id);
        let what = format!("{stencil}.wrap-around-island");
        for radius in [1500.0, 3000.0, 4000.0] {
            set_radius(&mut s, id, &mm(radius));
            let runs = outline(&s, id);
            let edge = w * 0.14;
            let tip = (radius - edge).max(0.0);
            let top = h.max(2.0 * radius);
            let (min_x, max_x, min_y, max_y) = extents(&runs);
            near(min_x, -edge, &format!("{what} at {radius} mm: the left"));
            near(max_x, w + edge, &format!("{what} at {radius} mm: the right"));
            near(min_y, 0.0, &format!("{what} at {radius} mm: the low"));
            near(max_y, top, &format!("{what} at {radius} mm: the high"));
            assert_eq!(runs.len(), 1, "{what} at {radius} mm: one open path");
            let first = runs.first().and_then(|run| run.first()).copied().unwrap_or((f64::NAN, f64::NAN));
            let last = runs.first().and_then(|run| run.last()).copied().unwrap_or((f64::NAN, f64::NAN));
            near(first.0, tip, &format!("{what} at {radius} mm: the first tip"));
            near(first.1, 0.0, &format!("{what} at {radius} mm: the first tip"));
            near(last.0, w - tip, &format!("{what} at {radius} mm: the second tip"));
            near(last.1, 0.0, &format!("{what} at {radius} mm: the second tip"));
            if radius == 3000.0 {
                near(top - radius, 3967.0, &format!("{what} at 3000 mm: the legs"));
            }
            for (x, y) in [
                (radius * K - edge, radius * K),
                (radius * K - edge, top - radius * K),
                (w + edge - radius * K, top - radius * K),
                (w + edge - radius * K, radius * K),
                (-edge, radius),
                (-edge, top - radius),
                (w + edge, radius),
                (w + edge, top - radius),
            ] {
                place(&runs, x, y, V8_MM, &format!("{what} at {radius} mm"));
            }
        }
    }
}

#[test]
fn v8_intersection_with_2500_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "intersection") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "intersection", 500.0);
        set_radius(&mut s, id, &mm(2500.0));
        let runs = outline(&s, id);
        let what = format!("{stencil}.intersection at 2500 mm");
        let (min_x, max_x, min_y, max_y) = extents(&runs);
        near(min_x, -2500.0, &format!("{what}: the left"));
        near(max_x, 8596.0, &format!("{what}: the right"));
        near(min_y, -2500.0, &format!("{what}: the low"));
        near(max_y, 8596.0, &format!("{what}: the high"));
        for (x, y) in [
            (6096.0, 8596.0),
            (6828.0, 6828.0),
            (8596.0, 6096.0),
            (0.0, 8596.0),
            (-732.0, 6828.0),
            (-2500.0, 6096.0),
            (0.0, -2500.0),
            (-732.0, -732.0),
            (-2500.0, 0.0),
            (6096.0, -2500.0),
            (6828.0, -732.0),
            (8596.0, 0.0),
        ] {
            place(&runs, x, y, V8_MM, &what);
        }
    }
}

#[test]
fn v8_intersection_with_1000_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "intersection") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "intersection", 500.0);
        set_radius(&mut s, id, &mm(1000.0));
        let runs = outline(&s, id);
        let what = format!("{stencil}.intersection at 1000 mm");
        let (min_x, max_x, min_y, max_y) = extents(&runs);
        near(min_x, -1969.0, &format!("{what}: the left"));
        near(max_x, 8065.0, &format!("{what}: the right"));
        near(min_y, -1969.0, &format!("{what}: the low"));
        near(max_y, 8065.0, &format!("{what}: the high"));
        for (x, y) in [
            (6096.0, 8065.0),
            (6096.0, 7096.0),
            (6389.0, 6389.0),
            (7096.0, 6096.0),
            (8065.0, 6096.0),
            (0.0, 8065.0),
            (0.0, 7096.0),
            (-293.0, 6389.0),
            (-1000.0, 6096.0),
            (-1969.0, 6096.0),
            (0.0, -1969.0),
            (0.0, -1000.0),
            (-293.0, -293.0),
            (-1000.0, 0.0),
            (-1969.0, 0.0),
            (6096.0, -1969.0),
            (6096.0, -1000.0),
            (6389.0, -293.0),
            (7096.0, 0.0),
            (8065.0, 0.0),
        ] {
            place(&runs, x, y, V8_MM, &what);
        }
    }
}

#[test]
fn the_handle_of_the_intersection_stands_on_the_end_of_its_curb_at_5000_and_2500_mm() {
    let stencil = CURRENT;
    let (mut s, id) = dropped("metric", stencil, "intersection", 500.0);
    let what = format!("{stencil}.intersection handle");
    for radius in [5000.0, 2500.0] {
        set_radius(&mut s, id, &mm(radius));
        let runs = outline(&s, id);
        let (_, h) = box_mm(&mut s, id);
        let reach = radius.max(1969.0);
        let (x, y) = handle_mm(&mut s, id, "Row_2");
        near(x, -1969.0, &format!("{what} at {radius} mm: across"));
        near(y, h + reach, &format!("{what} at {radius} mm: up"));
        place(&runs, x, y, V8_MM, &format!("{what} at {radius} mm: on the end of the curb"));
    }
}

#[test]
fn v8_driveway_rounded_with_600_and_2500_mm() {
    for stencil in STENCILS {
        if !has_master(stencil, "driveway-rounded") {
            continue;
        }
        let (mut s, id) = dropped("metric", stencil, "driveway-rounded", 500.0);
        let what = format!("{stencil}.driveway-rounded");
        near(in_row(&s, id, "Property", "Radius", "Value") * 25.4, 600.0, &format!("{what}: the dropped radius"));
        assert_eq!(field(&mut s, id, "Radius")["formula"].as_str(), Some("600 mm"), "{what}: the field writes 600 mm");
        for (radius, road_wide) in [(600.0, 5772.0), (2500.0, 9572.0)] {
            set_radius(&mut s, id, &mm(radius));
            let runs = outline(&s, id);
            let (w, h) = box_mm(&mut s, id);
            let (min_x, max_x, min_y, max_y) = extents(&runs);
            near(max_x - min_x, road_wide, &format!("{what} at {radius} mm: the road width"));
            near(w, 4572.0, &format!("{what} at {radius} mm: the other end"));
            near(min_x, -radius, &format!("{what} at {radius} mm: the left"));
            near(max_x, w + radius, &format!("{what} at {radius} mm: the right"));
            near(min_y, 0.0, &format!("{what} at {radius} mm: the low end"));
            near(max_y, h.max(radius), &format!("{what} at {radius} mm: the high end"));
            if radius == 600.0 {
                place(&runs, -600.0, 3048.0, V8_MM, &what);
                place(&runs, 5172.0, 3048.0, V8_MM, &what);
                assert!(runs.iter().all(|run| run.first() != run.last()), "{what}: no line runs along the road or along the lower side");
            }
        }
    }
}

#[test]
fn v9_us_page_has_15_ft_radius_and_5_ft_legs_on_a_20_ft_box() {
    let (mut s, id) = dropped("us", "parking-roads", "corner-curb-1", 480.0);
    assert_eq!(field(&mut s, id, "Radius")["formula"].as_str(), Some("15 ft"), "the field says 15 ft");
    assert_eq!(field(&mut s, id, "Radius")["unit"].as_str(), Some("FT"), "the field is in feet");
    near(in_row(&s, id, "Property", "Radius", "Value") * 25.4, 15.0 * 304.8, "the radius in the field");
    let (w, h) = box_mm(&mut s, id);
    near(w, 20.0 * 304.8, "the box width");
    near(h, 20.0 * 304.8, "the box height");
    let runs = outline(&s, id);
    let what = "corner-curb-1 on a US page";
    for (x, y) in [(0.0, 6096.0), (0.0, 5334.0), (0.0, 4572.0), (1339.1, 1339.1), (4572.0, 0.0), (5334.0, 0.0), (6096.0, 0.0)] {
        place(&runs, x, y, V8_MM, what);
    }
}

#[test]
fn v9_metric_pages_of_1_and_100_scale_the_figure_of_500() {
    let (mut s1, id1) = dropped("metric", "parking-roads", "corner-curb-1", 1.0);
    let (w1, h1) = box_mm(&mut s1, id1);
    assert!((w1 - 12.192).abs() < 0.05 && (h1 - 12.192).abs() < 0.05, "a metric page of 1:1 is {w1} by {h1} mm");
    let runs1 = outline(&s1, id1);
    for (x, y) in [(0.0, 12.192), (0.0, 10.0), (2.928, 2.928), (10.0, 0.0), (12.192, 0.0)] {
        let far = distance(&runs1, (x, y));
        assert!(far < 0.05, "a metric page of 1:1: ({x}, {y}) is {far:.3} mm from the outline");
    }
    let (mut s2, id2) = dropped("metric", "parking-roads", "corner-curb-1", 100.0);
    let (w2, h2) = box_mm(&mut s2, id2);
    near(w2, 6096.0, "a metric page of 1:100 width");
    near(h2, 6096.0, "a metric page of 1:100 height");
    let runs2 = outline(&s2, id2);
    for (x, y) in [(0.0, 6096.0), (0.0, 5000.0), (1464.0, 1464.0), (5000.0, 0.0), (6096.0, 0.0)] {
        place(&runs2, x, y, V8_MM, "a metric page of 1:100");
    }
    let k = {
        let doc = s2.document().unwrap();
        Reader::new(doc).units_per_inch(1)
    };
    let paper = (number(&mut s2, id2, "Width") / k) * 25.4;
    assert!((paper - 5.0 * 12.192).abs() < 0.05, "a metric page of 1:100 draws {paper} mm on paper");
}

#[test]
fn every_connection_point_stands_on_the_outline_at_the_dropped_radius_its_half_and_twice() {
    for (master, radius) in POINTS {
        for stencil in STENCILS {
            if !has_master(stencil, master) {
                continue;
            }
            for factor in [1.0, 0.5, 2.0] {
                let (mut s, id) = dropped("metric", stencil, master, 500.0);
                if factor != 1.0 {
                    set_radius(&mut s, id, &mm(radius[0] * factor));
                }
                let runs = outline(&s, id);
                let points = connection_points(&s, id);
                assert!(!points.is_empty(), "{stencil}.{master}: its points");
                for (x, y) in points {
                    let far = distance(&runs, (x, y));
                    assert!(far <= ON_MM, "{stencil}.{master} at {factor} times its radius: ({x:.1}, {y:.1}) is {far:.2} mm from the outline");
                }
            }
        }
    }
}

#[test]
fn the_stripe_of_the_intersection_lies_on_the_road_edge_at_2500_mm() {
    let stencil = CURRENT;
    let (mut s, id) = dropped("metric", stencil, "intersection", 500.0);
    set_radius(&mut s, id, &mm(2500.0));
    let runs = outline_of(&s, id, Some("Stripe"));
    let what = format!("{stencil}.intersection stripe at 2500 mm");
    let (min_x, max_x, min_y, max_y) = extents(&runs);
    near(min_x, -2500.0, &format!("{what}: the left"));
    near(max_x, 8596.0, &format!("{what}: the right"));
    near(min_y, -2500.0, &format!("{what}: the low"));
    near(max_y, 8596.0, &format!("{what}: the high"));
    for (x, y) in [
        (6096.0, 8596.0),
        (6828.0, 6828.0),
        (8596.0, 6096.0),
        (0.0, 8596.0),
        (-732.0, 6828.0),
        (-2500.0, 6096.0),
        (0.0, -2500.0),
        (-732.0, -732.0),
        (-2500.0, 0.0),
        (6096.0, -2500.0),
        (6828.0, -732.0),
        (8596.0, 0.0),
    ] {
        place(&runs, x, y, V8_MM, &what);
    }
}

#[test]
fn the_stripe_of_the_intersection_lies_on_the_road_edge_at_1000_mm() {
    let stencil = CURRENT;
    let (mut s, id) = dropped("metric", stencil, "intersection", 500.0);
    set_radius(&mut s, id, &mm(1000.0));
    let runs = outline_of(&s, id, Some("Stripe"));
    let what = format!("{stencil}.intersection stripe at 1000 mm");
    let (min_x, max_x, min_y, max_y) = extents(&runs);
    near(min_x, -1969.0, &format!("{what}: the left"));
    near(max_x, 8065.0, &format!("{what}: the right"));
    near(min_y, -1969.0, &format!("{what}: the low"));
    near(max_y, 8065.0, &format!("{what}: the high"));
    for (x, y) in [
        (6096.0, 8065.0),
        (6096.0, 7096.0),
        (6389.0, 6389.0),
        (7096.0, 6096.0),
        (8065.0, 6096.0),
        (0.0, 8065.0),
        (0.0, 7096.0),
        (-293.0, 6389.0),
        (-1000.0, 6096.0),
        (-1969.0, 6096.0),
        (0.0, -1969.0),
        (0.0, -1000.0),
        (-293.0, -293.0),
        (-1000.0, 0.0),
        (-1969.0, 0.0),
        (6096.0, -1969.0),
        (6096.0, -1000.0),
        (6389.0, -293.0),
        (7096.0, 0.0),
        (8065.0, 0.0),
    ] {
        place(&runs, x, y, V8_MM, &what);
    }
}
