//! The drawn figure of a dropped shape and the block of its words, read from the drawing as the window reads them.

use std::f64::consts::FRAC_PI_2;

use diacraft_calc::cell_address;
use diacraft_doc::{CellAddr, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Affine, ParamCurve as _, PathEl, PathSeg, Point, Size};
use serde_json::{Value, json};

use crate::run;

/// The points a piece of a path is looked at in.
const STEPS: u32 = 24;

/// A quarter turn and its sign, for blocks that stand upright on the page.
pub(super) const QUARTER: f64 = FRAC_PI_2;

/// One run of a shown section, in the frame of the dropped shape, in inches.
pub(super) struct Stroke {
    /// The points of the run, close enough to say its form.
    pub points: Vec<Point>,
    /// The ends of the run's pieces, the places a figure turns at.
    pub corners: Vec<Point>,
    pub filled: bool,
    pub lined: bool,
}

pub(super) fn drawing() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

pub(super) fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

pub(super) fn drop_at(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let page = page_of(s);
    let answer = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": 4.0, "y": 8.0, "page": page}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The shape `id` of the page.
pub(super) fn at(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(page_of(s)), id).unwrap()
}

/// The number the cell `cell` of the shape at `shape` holds: inches for a length, radians for an angle.
pub(super) fn number_of(s: &Session, shape: &ShapeRef, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    let address = cell_address(cell).unwrap_or_else(|e| panic!("{cell} names no cell: {e}"));
    Worked::new(doc).number_at(&res, &SheetRef::Shape(shape.clone()), &address).unwrap_or(0.0)
}

pub(super) fn number(s: &Session, id: u32, cell: &str) -> f64 {
    number_of(s, &at(s, id), cell)
}

/// What places the frame of the shape at `shape` in the frame it stands in.
fn placed(s: &Session, shape: &ShapeRef) -> Affine {
    let n = |cell: &str| number_of(s, shape, cell);
    let mirror = |cell: &str| if n(cell) == 0.0 { 1.0 } else { -1.0 };
    Affine::translate((n("PinX"), n("PinY")))
        * Affine::rotate(n("Angle"))
        * Affine::scale_non_uniform(mirror("FlipX"), mirror("FlipY"))
        * Affine::translate((-n("LocPinX"), -n("LocPinY")))
}

/// The shapes of the group at `shape`, itself first, in the order they are drawn, with what moves each one's frame into the dropped shape's.
fn walk(s: &Session, shape: &ShapeRef, out: Affine, found: &mut Vec<(ShapeRef, Affine)>) {
    found.push((shape.clone(), out));
    let doc = s.document().unwrap();
    for member in Resolver::new(doc).effective_members(shape).unwrap_or_default() {
        let (Member::Local(child) | Member::Omitted(child)) = member;
        walk(s, &child, out * placed(s, &child), found);
    }
}

/// The shown runs of the shape `id` and of its members, back to front, in the shape's own frame.
pub(super) fn figure(s: &Session, id: u32) -> Vec<Stroke> {
    runs_from(s, &at(s, id), Affine::IDENTITY)
}

/// The shown runs of the one shape of the first page and of its members, at their places on the page.
pub(super) fn figure_on_the_page(s: &Session) -> Vec<Stroke> {
    let page = s.document().unwrap().pages.iter().next().unwrap();
    let top = at(s, page.shapes.get(0).unwrap().id);
    let place = placed(s, &top);
    runs_from(s, &top, place)
}

fn runs_from(s: &Session, top: &ShapeRef, out_of: Affine) -> Vec<Stroke> {
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut shapes = Vec::new();
    walk(s, top, out_of, &mut shapes);
    let mut out = Vec::new();
    for (shape, place) in shapes {
        let sheet = SheetRef::Shape(shape.clone());
        let value = |addr: CellAddr| worked.number_at(&res, &sheet, &addr).unwrap_or(0.0);
        let shape_on = |cell: &str| value(CellAddr::direct(cell)) != 0.0;
        let size = Size::new(value(CellAddr::direct("Width")), value(CellAddr::direct("Height")));
        for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            let flag = |cell: &str| value(CellAddr::in_section("Geometry", key.ix, cell)) != 0.0;
            let filled = !flag("NoFill") && shape_on("FillPattern");
            let lined = !flag("NoLine") && shape_on("LinePattern");
            if flag("NoShow") || !(filled || lined) {
                continue;
            }
            let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
            let (rows, _) = worked.geom_rows(&sheet, &key, &rows);
            let path = place * build_paths(&rows, size).unwrap_or_else(|e| panic!("a section cannot be drawn: {e}")).stroke;
            let mut run = Vec::new();
            for element in path.elements().iter().copied().chain([PathEl::MoveTo(Point::ZERO)]) {
                if matches!(element, PathEl::MoveTo(_)) && !run.is_empty() {
                    out.push(stroke_of(&run, filled, lined));
                    run = Vec::new();
                }
                run.push(element);
            }
        }
    }
    out
}

fn stroke_of(elements: &[PathEl], filled: bool, lined: bool) -> Stroke {
    let mut points = Vec::new();
    let mut corners = Vec::new();
    let path: diacraft_geom::kurbo::BezPath = elements.iter().copied().collect();
    for segment in path.segments() {
        points.extend((0..=STEPS).map(|n| segment.eval(f64::from(n) / f64::from(STEPS))));
        let ends = match segment {
            PathSeg::Line(line) => [line.p0, line.p1],
            PathSeg::Quad(quad) => [quad.p0, quad.p2],
            PathSeg::Cubic(cubic) => [cubic.p0, cubic.p3],
        };
        corners.extend(ends);
    }
    Stroke { points, corners, filled, lined }
}

/// Whether some run of `figure` has a corner within `near` inches of `(x, y)`.
pub(super) fn turns_at(figure: &[Stroke], x: f64, y: f64, near: f64) -> bool {
    figure.iter().any(|stroke| stroke.corners.iter().any(|p| p.distance(Point::new(x, y)) <= near))
}

/// The block of the words of the shape at `shape`, its four corners in the shape's own frame.
pub(super) fn block(s: &Session, shape: &ShapeRef) -> [Point; 4] {
    let n = |cell: &str| number_of(s, shape, cell);
    let (width, height) = (n("TxtWidth"), n("TxtHeight"));
    let place =
        Affine::translate((n("TxtPinX"), n("TxtPinY"))) * Affine::rotate(n("TxtAngle")) * Affine::translate((-n("TxtLocPinX"), -n("TxtLocPinY")));
    [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].map(|p| place * Point::from(p))
}

/// Whether a line of `figure` passes through the block `corners`, drawn in by `inset` inches on each side.
pub(super) fn crosses(figure: &[Stroke], corners: [Point; 4], inset: f64) -> bool {
    let centre = corners.iter().fold(Point::ZERO, |a, p| Point::new(a.x + p.x / 4.0, a.y + p.y / 4.0));
    let across = corners[1] - corners[0];
    let up = corners[3] - corners[0];
    let (wide, high) = (across.hypot(), up.hypot());
    let (ex, ey) = if wide > 0.0 && high > 0.0 { (across / wide, up / high) } else { return false };
    let inside = |p: Point| {
        let d = p - centre;
        d.dot(ex).abs() < wide / 2.0 - inset && d.dot(ey).abs() < high / 2.0 - inset
    };
    figure.iter().filter(|stroke| stroke.lined).any(|stroke| stroke.points.iter().any(|p| inside(*p)))
}

/// Sets the cell `cell` of the shape `id` to `formula`.
pub(super) fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    let page = page_of(s);
    run(s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
}

/// Moves the handle of row `row` of the shape `id` to `(x, y)` of its own frame, in inches.
pub(super) fn handle_to(s: &mut Session, id: u32, row: u32, x: f64, y: f64) {
    set(s, id, &format!("Controls.Row_{row}"), &format!("{x} in"));
    set(s, id, &format!("Controls.Row_{row}.Y"), &format!("{y} in"));
}

fn menu(s: &mut Session, id: u32) -> Value {
    let page = page_of(s);
    run(s, "shape.actions", json!({"id": id, "page": page}))["items"].clone()
}

fn item(s: &mut Session, id: u32, label: &str) -> Value {
    let items = menu(s, id);
    items.as_array().unwrap().iter().find(|i| i["label"] == label).cloned().unwrap_or_else(|| panic!("no item {label} in {items}"))
}

/// Picks the menu item `label` of the shape `id`.
pub(super) fn pick(s: &mut Session, id: u32, label: &str) {
    let page = page_of(s);
    let row = item(s, id, label)["row"].as_str().unwrap().to_owned();
    run(s, "shape.run_action", json!({"id": id, "page": page, "row": row}));
}

pub(super) fn ticked(s: &mut Session, id: u32, label: &str) -> bool {
    item(s, id, label)["checked"] == true
}
