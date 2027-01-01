//! What the parking strip tests share: the lines, arcs and points that a strip draws, in millimetres of its own box, and the lines, arcs and points that its stalls ask for.

use std::f64::consts::PI;

use diacraft_calc::cell_address;
use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{ParamCurve as _, PathEl, PathSeg, Point, Size};
use serde_json::{Value, json};

use crate::run;

/// Millimetres to the drawing inch that the cells hold.
pub(super) const MM: f64 = 25.4;

/// The four strips of one edition.
pub(super) const STRIPS: [&str; 4] = ["parking-strip-1", "parking-strip-2", "radial-strip-1", "radial-strip-2"];
pub(super) const EDITIONS: [&str; 2] = ["parking-roads", "parking-roads-classic"];

/// The stall of a drawing: its width, length and angle, and the curve radius of the radial strips, in millimetres and radians.
#[derive(Clone, Copy)]
pub(super) struct Stall {
    pub width: f64,
    pub length: f64,
    pub angle: f64,
    pub radius: f64,
}

pub(super) type Pt = (f64, f64);
/// A straight line, the lower end first.
pub(super) type Line = (Pt, Pt);

impl Stall {
    /// The way from stall to stall along the strip.
    pub(super) fn step(&self) -> f64 {
        self.width / self.angle.sin()
    }

    /// How far the upper end of the first line stands to the right of the lower one in one row, and the height of a single row.
    pub(super) fn lean(&self) -> f64 {
        self.length * self.angle.cos()
    }

    pub(super) fn height(&self, rows: f64) -> f64 {
        rows * self.length * self.angle.sin() + self.width * self.angle.cos()
    }

    /// The way that a slanted line goes along over the whole height of a strip of `rows` rows.
    pub(super) fn drift(&self, rows: f64) -> f64 {
        self.height(rows) / self.angle.tan()
    }

    /// How many whole stalls a strip of `rows` rows, `w` wide, holds.
    pub(super) fn fitting(&self, rows: f64, w: f64) -> u32 {
        let lead = if rows > 1.0 { self.drift(rows) } else { self.lean() };
        ((w - lead) / self.step() + 1e-9).floor().max(0.0) as u32
    }

    /// The angle whose chord is one stall width at the radius `r`.
    pub(super) fn turn(&self, r: f64) -> f64 {
        2.0 * (self.width / (2.0 * r)).min(1.0).asin()
    }
}

pub(super) fn stall_of(units: &str) -> Stall {
    let (width, length, radius) = if units == "us" { (96.0 * MM, 192.0 * MM, 1200.0 * MM) } else { (2500.0, 5000.0, 30000.0) };
    Stall { width, length, angle: 70.0_f64.to_radians(), radius }
}

/// The handle of a radial strip as shares of the box, `rows` 1 or 2.
pub(super) fn handle_share(classic: bool, rows: u32, units: &str) -> Pt {
    match (rows, classic, units) {
        (1, false, _) => (2.972, -0.179),
        (1, true, "us") => (2.97206, -0.179233),
        (1, true, _) => (2.9843, -0.226519),
        (_, false, _) => (4.562, 0.8),
        (_, true, "us") => (4.56239, 0.815881),
        _ => (5.171566, 0.8133),
    }
}

/// The distance from the lower left corner of the box straight down to the middle of the circle of a radial strip of `rows` rows.
pub(super) fn depth(stall: Stall, rows: u32) -> f64 {
    stall.radius - if rows > 1 { stall.length } else { 0.0 }
}

/// The stalls of each row of a radial strip (outer and inner) whose handle stands at `(x, y)` in millimetres of the box.
pub(super) fn counted(stall: Stall, rows: u32, handle: Pt) -> (u32, u32) {
    let angle = handle.0.atan2(handle.1 + depth(stall, rows));
    let many = |r: f64| (angle / stall.turn(r) + 0.001).floor().max(0.0) as u32;
    let inner = if rows > 1 { many(stall.radius - stall.length) } else { 0 };
    (many(stall.radius), inner)
}

/// A point at `angle` from the upright, `r` from the middle of the circle, `depth` below the lower left corner.
pub(super) fn at(angle: f64, r: f64, depth: f64) -> Pt {
    (r * angle.sin(), r * angle.cos() - depth)
}

/// The slanted lines, base line and feet of a single row of `n` stalls.
pub(super) fn single_row(stall: Stall, classic: bool, n: u32) -> Vec<Line> {
    let (step, lean, height, drift) = (stall.step(), stall.lean(), stall.height(1.0), stall.drift(1.0));
    let foot = stall.width * stall.angle.cos();
    let mut lines = Vec::new();
    for k in 0..=n {
        let x = lean + f64::from(k) * step;
        let low = if classic && k == 0 { (0.0, foot) } else { (x - drift, 0.0) };
        lines.push((low, (x, height)));
    }
    if classic {
        for k in 0..n {
            let x = f64::from(k) * step;
            lines.push(((x + stall.width * stall.angle.sin(), 0.0), (x, foot)));
        }
    } else {
        lines.push(((lean - drift, 0.0), (lean - drift + f64::from(n) * step, 0.0)));
    }
    lines
}

/// The slanted lines and the middle line or lines of two rows of `n` stalls each.
pub(super) fn double_row(stall: Stall, classic: bool, n: u32) -> Vec<Line> {
    let (step, height, drift) = (stall.step(), stall.height(2.0), stall.drift(2.0));
    let mut lines: Vec<Line> = (0..=n).map(|k| ((f64::from(k) * step, 0.0), (f64::from(k) * step + drift, height))).collect();
    if classic {
        let y = (height + stall.width * stall.angle.cos()) / 2.0;
        let x = y / stall.angle.tan();
        for k in 0..n {
            let x = f64::from(k) * step + x;
            lines.push(((x + stall.width * stall.angle.sin(), y - stall.width * stall.angle.cos()), (x, y)));
        }
    } else {
        lines.push(((drift / 2.0, height / 2.0), (f64::from(n) * step + drift / 2.0, height / 2.0)));
    }
    lines
}

/// The lines of a radial strip of `rows` rows with `n` and `inner` stalls in the outer and inner row.
pub(super) fn radial_lines(stall: Stall, rows: u32, (n, inner): (u32, u32)) -> Vec<Line> {
    let depth = depth(stall, rows);
    let (r, l) = (stall.radius, stall.length);
    let mut lines: Vec<Line> = (0..=n)
        .map(|k| {
            let a = f64::from(k) * stall.turn(r);
            (at(a, r, depth), at(a, r + l, depth))
        })
        .collect();
    if rows > 1 {
        for k in 0..=inner {
            let a = f64::from(k) * stall.turn(r - l);
            lines.push((at(a, r, depth), at(a, r - l, depth)));
        }
    }
    lines
}

/// The angle that the arc of a radial strip reaches.
pub(super) fn reach(stall: Stall, rows: u32, (n, inner): (u32, u32)) -> f64 {
    let outer = f64::from(n) * stall.turn(stall.radius);
    if rows > 1 { outer.max(f64::from(inner) * stall.turn(stall.radius - stall.length)) } else { outer }
}

/// The connection points of a strip `w` by `h` millimetres with `n` stalls (in the outer row, and `inner`).
pub(super) fn points_wanted(stall: Stall, master: &str, units: &str, (w, h): (f64, f64), (n, inner): (u32, u32)) -> Vec<Pt> {
    let along = f64::from(n) * stall.step();
    let (lean, drift) = (stall.lean(), stall.drift(1.0));
    if master.ends_with("parking-strip-1") {
        return vec![(0.0, h), (lean + along, h), (lean + along, 0.0), (0.0, 0.0), (lean + along - drift, 0.0), (lean, h)];
    }
    if master.ends_with("parking-strip-2") {
        let drift = stall.drift(2.0);
        return vec![(0.0, h), (w, h), (w, 0.0), (drift, h), (drift + along, h), (0.0, 0.0), (along, 0.0)];
    }
    let rows = if master.ends_with("radial-strip-2") { 2 } else { 1 };
    let (depth, r, l) = (depth(stall, rows), stall.radius, stall.length);
    let end = reach(stall, rows, (n, inner));
    let outer = f64::from(n) * stall.turn(r);
    if rows == 1 {
        // The fourth point of the metric master of the current file stands beside its handle, where it was read.
        let fourth = if master == "parking-roads.radial-strip-1" && units == "metric" { (2.899 * w, -0.175 * h) } else { at(outer, r, depth) };
        return vec![(0.0, 0.0), (0.0, h), at(outer, r + l, depth), fourth];
    }
    let inside = f64::from(inner) * stall.turn(r - l);
    vec![(0.0, 0.0), (0.0, h), at(end, r - l, depth), at(end, r + l, depth), at(inside, r - l, depth), at(outer, r + l, depth)]
}

/// The places of the shape `id` on the page `page` (its place in the drawing).
fn sheet_of(s: &Session, page: usize, id: u32) -> (SheetRef, &diacraft_doc::Document) {
    let doc = s.document().unwrap();
    let page = doc.pages.get(page).unwrap().id;
    (SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap()), doc)
}

/// The number that the cell `name` of the shape works out to.
pub(super) fn number(s: &Session, page: usize, id: u32, name: &str) -> f64 {
    let (sheet, doc) = sheet_of(s, page, id);
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let address = cell_address(name).unwrap_or_else(|e| panic!("{name} names no cell: {e}"));
    worked.number_at(&res, &sheet, &address).unwrap_or(f64::NAN)
}

/// The width and height of the box, millimetres.
pub(super) fn size(s: &Session, page: usize, id: u32) -> Pt {
    (number(s, page, id, "Width") * MM, number(s, page, id, "Height") * MM)
}

/// The connection points, millimetres from the lower left corner of the box.
pub(super) fn points(s: &Session, page: usize, id: u32) -> Vec<Pt> {
    let (sheet, doc) = sheet_of(s, page, id);
    let res = Resolver::new(doc);
    let count: usize = res
        .effective_sections(&sheet, "Connection")
        .unwrap_or_default()
        .iter()
        .map(|key| res.effective_rows(&sheet, key).map_or(0, |rows| rows.len()))
        .sum();
    (1..=count).map(|n| (number(s, page, id, &format!("Connections.X{n}")) * MM, number(s, page, id, &format!("Connections.Y{n}")) * MM)).collect()
}

/// The shown, lined paths of the shape, in millimetres of its own box.
fn paths(s: &Session, page: usize, id: u32) -> Vec<Vec<PathEl>> {
    let (sheet, doc) = sheet_of(s, page, id);
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let (width, height) = size(s, page, id);
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| worked.number_at(&res, &sheet, &CellAddr::in_section("Geometry", key.ix, name)).unwrap_or(0.0) != 0.0;
        if flag("NoShow") || flag("NoLine") {
            continue;
        }
        let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
        let (rows, _) = worked.geom_rows(&sheet, &key, &rows);
        let built = build_paths(&rows, Size::new(width / MM, height / MM)).unwrap();
        out.push(built.stroke.elements().to_vec());
    }
    out
}

fn mm(p: Point) -> Pt {
    (p.x * MM, p.y * MM)
}

fn ordered(a: Pt, b: Pt) -> Line {
    if (a.1, a.0) <= (b.1, b.0) { (a, b) } else { (b, a) }
}

fn near(a: Pt, b: Pt, by: f64) -> bool {
    (a.0 - b.0).abs() <= by && (a.1 - b.1).abs() <= by
}

/// Whether two lines are one, whichever end each is told from: the ends of a line that lies level may differ in the last digit of their heights.
fn same_line(a: Line, b: Line, by: f64) -> bool {
    (near(a.0, b.0, by) && near(a.1, b.1, by)) || (near(a.0, b.1, by) && near(a.1, b.0, by))
}

/// The straight lines the shape draws, each once, and no line shorter than a millimetre.
pub(super) fn lines(s: &Session, page: usize, id: u32) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for path in paths(s, page, id) {
        let mut from = Point::ZERO;
        for el in path {
            match el {
                PathEl::MoveTo(p) => from = p,
                PathEl::LineTo(to) => {
                    let line = ordered(mm(from), mm(to));
                    let long = (line.1.0 - line.0.0).hypot(line.1.1 - line.0.1) > 1.0;
                    if long && !lines.iter().any(|held| same_line(*held, line, 0.5)) {
                        lines.push(line);
                    }
                    from = to;
                }
                PathEl::CurveTo(_, _, to) | PathEl::QuadTo(_, to) => from = to,
                PathEl::ClosePath => {}
            }
        }
    }
    lines
}

/// Points along every curve the shape draws, millimetres.
pub(super) fn arc_points(s: &Session, page: usize, id: u32) -> Vec<Pt> {
    let mut out = Vec::new();
    for path in paths(s, page, id) {
        let mut from = Point::ZERO;
        for el in path {
            match el {
                PathEl::MoveTo(p) | PathEl::LineTo(p) => from = p,
                PathEl::CurveTo(a, b, to) => {
                    let curve = PathSeg::Cubic(diacraft_geom::kurbo::CubicBez::new(from, a, b, to));
                    out.extend((0..=16).map(|n| mm(curve.eval(f64::from(n) / 16.0))));
                    from = to;
                }
                PathEl::QuadTo(_, to) => from = to,
                PathEl::ClosePath => {}
            }
        }
    }
    out
}

/// How near two places come, millimetres: a thousandth of the longer side of the box.
pub(super) fn close_to((w, h): Pt) -> f64 {
    w.max(h) / 1000.0
}

/// Holds the lines the shape draws to `wanted`: each wanted line is drawn with both its ends, and nothing else is.
pub(super) fn assert_lines(s: &Session, page: usize, id: u32, wanted: &[Line], what: &str) {
    let got = lines(s, page, id);
    let by = close_to(size(s, page, id));
    let wanted: Vec<Line> = wanted.iter().map(|l| ordered(l.0, l.1)).filter(|l| (l.1.0 - l.0.0).hypot(l.1.1 - l.0.1) > 1.0).collect();
    let missing: Vec<&Line> = wanted.iter().filter(|w| !got.iter().any(|g| same_line(*g, **w, by))).collect();
    let extra: Vec<&Line> = got.iter().filter(|g| !wanted.iter().any(|w| same_line(**g, *w, by))).collect();
    assert!(missing.is_empty() && extra.is_empty(), "{what}: missing {missing:?}, extra {extra:?}");
}

/// Holds the curves of the shape to the arc of radius `r` about the point `depth` below the lower left corner, from the upright to `angle`.
pub(super) fn assert_arc(s: &Session, page: usize, id: u32, (r, depth, angle): (f64, f64, f64), what: &str) {
    let curve = arc_points(s, page, id);
    if angle <= 0.0 {
        assert!(curve.is_empty(), "{what}: no arc");
        return;
    }
    let by = close_to(size(s, page, id));
    let angle = angle.min(2.0 * PI);
    for place in &curve {
        let off = (place.0.hypot(place.1 + depth) - r).abs();
        assert!(off <= by, "{what}: {place:?} is {off} off the circle of radius {r}");
    }
    for end in [at(0.0, r, depth), at(angle, r, depth)] {
        assert!(curve.iter().any(|p| near(*p, end, by)), "{what}: the arc does not reach {end:?}: {curve:?}");
    }
}

/// Holds the connection points to `wanted`.
pub(super) fn assert_points(s: &Session, page: usize, id: u32, wanted: &[Pt], what: &str) {
    let got = points(s, page, id);
    let by = close_to(size(s, page, id));
    assert_eq!(got.len(), wanted.len(), "{what}: {got:?}");
    for (n, (got, want)) in got.iter().zip(wanted).enumerate() {
        assert!(near(*got, *want, by), "{what}: point {} is {got:?}, not {want:?}", n + 1);
    }
}

/// The words of the shape's `User.Text`.
pub(super) fn words(s: &mut Session, id: u32) -> String {
    let answer = run(s, "sheet.cell", json!({ "id": id, "cell": "User.Text" }));
    answer["value"].as_str().unwrap_or_default().to_owned()
}

/// Every error that a cell of the shape on the page at `page` shows.
pub(super) fn errors(s: &mut Session, page: usize, id: u32) -> Vec<String> {
    fn walk(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let Some(error) = map.get("error").filter(|e| !e.is_null()) {
                    out.push(format!("{:?}: {error}", map.get("ref")));
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    let mut from = 0;
    let page = s.document().unwrap().pages.get(page).unwrap().id;
    loop {
        let answer = run(s, "sheet.read", json!({ "id": id, "page": page, "count": 2000, "from": from }));
        walk(&answer["lines"], &mut out);
        let read = answer["lines"].as_array().map_or(0, Vec::len);
        from += read;
        if read == 0 || answer["more"] != json!(true) {
            return out;
        }
    }
}

/// Holds what the strip `id` of `master` on the page at `page` draws to the lines, arc and points that its box, fields and handle ask for, with no error in a cell.
pub(super) fn assert_strip(s: &mut Session, page: usize, master: &str, units: &str, id: u32, stall: Stall, what: &str) {
    assert_eq!(errors(s, page, id), Vec::<String>::new(), "{what}: no error in a cell");
    let classic = master.contains("classic");
    let (w, h) = size(s, page, id);
    if master.contains("parking-strip") {
        let two = master.ends_with('2');
        let n = stall.fitting(if two { 2.0 } else { 1.0 }, w);
        let wanted = if two { double_row(stall, classic, n) } else { single_row(stall, classic, n) };
        assert_lines(s, page, id, &wanted, what);
        assert_points(s, page, id, &points_wanted(stall, master, units, (w, h), (n, 0)), what);
        return;
    }
    let rows = if master.ends_with('2') { 2 } else { 1 };
    let handle = (number(s, page, id, "Controls.Row_1") * MM, number(s, page, id, "Controls.Row_1.Y") * MM);
    let many = counted(stall, rows, handle);
    assert_lines(s, page, id, &radial_lines(stall, rows, many), what);
    assert_arc(s, page, id, (stall.radius, depth(stall, rows), reach(stall, rows, many)), what);
    assert_points(s, page, id, &points_wanted(stall, master, units, (w, h), many), what);
}

/// A new drawing of `units` at 1:200 (metric) or 1:480 (US), with the master `master` dropped in the middle of its first page.
pub(super) fn dropped(master: &str, units: &str) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let (unit, drawing) = if units == "us" { ("in", 480.0) } else { ("mm", 200.0) };
    run(&mut s, "page.scale", json!({ "page": 1, "paper": 1.0, "paper_unit": unit, "drawing": drawing, "drawing_unit": unit }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    (s, id)
}
