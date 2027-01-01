//! The form of the masters whose families draw them: what stands on the page after a drop has the form of the drawing, though handles and data move it.

mod free;

use super::*;
use crate::draw::worked::Worked;
use crate::stencil::ensure_master_in;
use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Affine, BezPath, ParamCurve as _, PathEl, Point, Size};

/// How far a line of the drawing and one of the master may lie apart, as a share of the box: a handle stands where the reference has it.
const NEAR: f64 = 0.05;
/// The points a piece of a path is looked at in.
const STEPS: u32 = 32;

/// The masters whose drawing is a picture in a part of the box, beside more that the family draws.
const IN_A_PART: [(&str, Area); 3] = [
    ("crime-scene-evidence.crowbar", Area { x: 0.05, y: 0.05, w: 0.66, h: 0.66 }),
    // A tile of 0.4 by 0.4 in about the middle of a box of 0.02 by 0.06 mm: the box keeps its size and the drawing reaches past it.
    ("hvac-ductwork.flexible-duct-pattern", DUCT_TILE),
    ("hvac-ductwork.flexible-duct-pattern-2", DUCT_TILE),
];
/// Where the tile of a flexible duct pattern lies, in shares of its box.
const DUCT_TILE: Area = Area { x: 0.5 - 0.2 / (0.02 / 25.4), y: 0.5 - 0.2 / (0.06 / 25.4), w: 0.4 / (0.02 / 25.4), h: 0.4 / (0.06 / 25.4) };

/// The masters that a US box of other proportions makes draw otherwise: their drawing is that of the metric drop. The line of each is longer, against the circles on it,
/// than on a metric page.
const FLAT_ON_US_PAGES: [&str; 3] =
    ["me-fluid-power-equipment.pump-motor-1", "me-fluid-power-equipment.pump-motor-2", "metro-shapes.transfer-station"];

/// What the master of a drawing draws in its first state.
struct Form<'d> {
    res: Resolver<'d>,
    worked: Worked<'d>,
}

impl Form<'_> {
    fn number(&self, sheet: &SheetRef, addr: &CellAddr) -> f64 {
        self.worked.number_at(&self.res, sheet, addr).unwrap_or(0.0)
    }

    /// How the shape of `sheet` stands in its parent.
    fn placed(&self, sheet: &SheetRef) -> Affine {
        let n = |name: &str| self.number(sheet, &CellAddr::direct(name));
        let mirror = |name: &str| if n(name) == 0.0 { 1.0 } else { -1.0 };
        Affine::translate((n("PinX"), n("PinY")))
            * Affine::rotate(n("Angle"))
            * Affine::scale_non_uniform(mirror("FlipX"), mirror("FlipY"))
            * Affine::translate((-n("LocPinX"), -n("LocPinY")))
    }

    /// Adds to `points` the shown lines and filled edges of the shape at `at` and of its members, `out` leading from its parent to shares of the box.
    fn read(&self, at: &ShapeRef, out: Affine, points: &mut Vec<Point>) {
        let sheet = SheetRef::Shape(at.clone());
        let n = |name: &str| self.number(&sheet, &CellAddr::direct(name));
        let size = Size::new(n("Width"), n("Height"));
        let (fills, lines) = (n("FillPattern") != 0.0, n("LinePattern") != 0.0);
        let out = out * self.placed(&sheet);
        for key in self.res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            let flag = |name: &str| self.number(&sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
            if flag("NoShow") || !((fills && !flag("NoFill")) || (lines && !flag("NoLine"))) {
                continue;
            }
            let rows = self.res.effective_rows(&sheet, &key).unwrap_or_default();
            let (rows, _) = self.worked.geom_rows(&sheet, &key, &rows);
            let path: BezPath = build_paths(&rows, size).unwrap().stroke;
            points.extend(along(&(out * path)));
        }
        for member in self.res.effective_members(at).unwrap_or_default() {
            let (Member::Local(child) | Member::Omitted(child)) = member;
            self.read(&child, out, points);
        }
    }
}

/// Points along `path`, close enough to say its form.
fn along(path: &BezPath) -> Vec<Point> {
    path.segments().flat_map(|seg| (0..=STEPS).map(move |n| seg.eval(f64::from(n) / f64::from(STEPS)))).collect()
}

/// The points of the master `id` in shares of its box.
fn of_the_master(id: &str) -> Vec<Point> {
    let mut doc = Document::new_blank();
    let units = if FLAT_ON_US_PAGES.contains(&id) { Units::Metric } else { Units::of_drawing(Some(&doc)) };
    let copy = ensure_master_in(&mut doc, find_any(id).unwrap(), units).unwrap();
    let at = ShapeRef::top(Owner::Master(copy), 0);
    let form = Form { res: Resolver::new(&doc), worked: Worked::new(&doc) };
    let sheet = SheetRef::Shape(at.clone());
    let n = |name: &str| form.number(&sheet, &CellAddr::direct(name));
    let (width, height) = (n("Width"), n("Height"));
    let high = if height.abs() < 1e-9 { width } else { height };
    // From the shape's parent back into its own box, its turn and flips taken back too (a line's shape drops turned), then to shares of it.
    let to_box = Affine::scale_non_uniform(width.recip(), high.recip()) * form.placed(&sheet).inverse();
    let mut points = Vec::new();
    form.read(&at, to_box, &mut points);
    points
}

/// The points of `drawing` in shares of its box.
fn of_the_drawing(drawing: &Drawing) -> Vec<Point> {
    of_paths(drawing, None)
}

/// The points of `drawing` in shares of its box, without the path at place `left_out` of its file.
fn of_paths(drawing: &Drawing, left_out: Option<usize>) -> Vec<Point> {
    let mut path = BezPath::new();
    for run in drawing.layers.iter().flat_map(|layer| layer.paths).filter(|path| Some(path.at) != left_out).flat_map(|path| path.runs) {
        path.push(PathEl::MoveTo(run.start.into()));
        path.extend(run.segs.iter().map(|seg| match *seg {
            IconSeg::Line(x, y) => PathEl::LineTo((x, y).into()),
            IconSeg::Quad(a, b, x, y) => PathEl::QuadTo((a, b).into(), (x, y).into()),
            IconSeg::Cubic(a, b, c, d, x, y) => PathEl::CurveTo((a, b).into(), (c, d).into(), (x, y).into()),
        }));
    }
    along(&path)
}

/// The point of `some` that lies farthest from every one of `others`, and how far.
fn farthest(some: &[Point], others: &[Point]) -> (Point, f64) {
    let nearest = |p: &Point| others.iter().map(|o| p.distance(*o)).fold(f64::INFINITY, f64::min);
    some.iter().map(|p| (*p, nearest(p))).fold((Point::ZERO, 0.0), |most, one| if one.1 > most.1 { one } else { most })
}

#[test]
fn a_master_that_its_family_draws_has_the_form_of_its_drawing_on_drop() {
    let mut wrong = Vec::new();
    for drawing in DRAWINGS.iter().filter(|drawing| drawing.goes == Goes::Family && !free::covers(drawing.id)) {
        let (mut wanted, made) = (of_the_drawing(drawing), of_the_master(drawing.id));
        let part = IN_A_PART.iter().find(|(id, _)| *id == drawing.id);
        if let Some((_, area)) = part {
            wanted.iter_mut().for_each(|p| *p = Point::new(area.x + p.x * area.w, area.y + p.y * area.h));
        }
        let ways = [("nothing of the master lies near", &wanted, &made), ("the drawing has nothing near", &made, &wanted)];
        for (what, some, others) in ways.into_iter().take(if part.is_some() { 1 } else { 2 }) {
            let (at, far) = farthest(some, others);
            if far > NEAR {
                wrong.push(format!("{}: {what} ({:.3}, {:.3}), by {far:.3} of the box", drawing.id, at.x, at.y));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}
