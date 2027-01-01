//! What the drop of a master draws: the shown lines and filled areas of the shape and its members, as points in shares of the shape's box.

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, RowKey, ShapeRef, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Affine, BezPath, CubicBez, Line, ParamCurve as _, PathEl, PathSeg, Point, QuadBez, Size};
use serde_json::{Value, json};

use crate::run;

/// The points a piece of a path is looked at in.
const STEPS: u32 = 128;

/// How far a place may lie from the one it is meant to be, as a share of the box.
pub(super) const NEAR: f64 = 0.012;

/// One shown `Geometry` section.
pub(super) struct Piece {
    /// The name of the member that draws it, `""` for the shape's own.
    pub member: String,
    pub points: Vec<Point>,
    /// The points of each run of the piece, so that a jump between two runs is no line.
    pub runs: Vec<Vec<Point>>,
    pub filled: bool,
    pub lined: bool,
    /// Whether a row of it is a curve.
    pub curved: bool,
    /// The fill's formula, where the piece is filled.
    pub fill: String,
}

/// A dropped master on a metric page, and the page's session.
pub(super) struct Dropped {
    pub s: Session,
    pub id: u32,
}

impl Piece {
    /// Whether a point of the piece lies at `(x, y)`.
    pub(super) fn passes(&self, (x, y): (f64, f64)) -> bool {
        self.points.iter().any(|p| p.distance(Point::new(x, y)) <= NEAR)
    }

    /// Whether every one of `places` lies on the piece.
    pub(super) fn passes_all(&self, places: &[(f64, f64)]) -> bool {
        places.iter().all(|&place| self.passes(place))
    }

    /// The left, lower, right and upper ends of the piece.
    pub(super) fn bounds(&self) -> [f64; 4] {
        self.points.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[x0, y0, x1, y1], p| {
            [x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)]
        })
    }
}

impl Dropped {
    /// Chooses the menu item of the row `row`.
    pub(super) fn choose(&mut self, row: &str) {
        run(&mut self.s, "shape.run_action", json!({ "id": self.id, "row": row }));
    }

    pub(super) fn command(&mut self, command: &str, params: Value) -> Value {
        run(&mut self.s, command, params)
    }

    fn at(&self, member: Option<&str>) -> ShapeRef {
        let doc = self.s.document().unwrap();
        // The first page: a drawing read back from a file may number its page otherwise than a new one does.
        let top = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), self.id).unwrap();
        let Some(name) = member else { return top };
        let resolver = Resolver::new(doc);
        let mut held_names = Vec::new();
        for held in resolver.effective_members(&top).unwrap_or_default() {
            let (Member::Local(child) | Member::Omitted(child)) = held;
            let found = name_of(doc, &resolver, &top, &child);
            if found == name {
                return child;
            }
            held_names.push(found);
        }
        panic!("no member {name}: {held_names:?}");
    }

    /// The `User.CalPart` and the `Height` of each member of the shape that a calendar built.
    pub(super) fn calendar_parts(&self) -> Vec<(f64, f64)> {
        let doc = self.s.document().unwrap();
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        let part = CellAddr::in_row("User", None, RowKey::name("CalPart"), "Value");
        res.effective_members(&self.at(None))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|held| {
                let (Member::Local(child) | Member::Omitted(child)) = held;
                let sheet = SheetRef::Shape(child);
                Some((worked.number_at(&res, &sheet, &part)?, worked.number_at(&res, &sheet, &CellAddr::direct("Height"))?))
            })
            .collect()
    }

    /// The names of the members of the shape.
    pub(super) fn member_names(&self) -> Vec<String> {
        let doc = self.s.document().unwrap();
        let res = Resolver::new(doc);
        let top = self.at(None);
        let held = res.effective_members(&top).unwrap_or_default();
        held.into_iter()
            .map(|held| {
                let (Member::Local(child) | Member::Omitted(child)) = held;
                name_of(doc, &res, &top, &child)
            })
            .collect()
    }

    /// The characters of the shape, or of its member `member`: its own, else those of the shape of the master that it stands for.
    pub(super) fn words(&self, member: Option<&str>) -> String {
        let doc = self.s.document().unwrap();
        let res = Resolver::new(doc);
        let (top, at) = (self.at(None), self.at(member));
        let Some(shape) = res.shape(&at) else { return String::new() };
        let master = res.shape(&top).and_then(|top| top.master).and_then(|id| doc.master(id)).and_then(|master| master.shapes.get(0));
        let of = if at == top {
            master
        } else {
            shape.master_shape.and_then(|id| master.and_then(|group| group.children.iter().find(|child| child.id == id)))
        };
        let text = shape.text.as_ref().or_else(|| of.and_then(|of| of.text.as_ref()));
        text.map(|text| text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect())
            .unwrap_or_default()
    }

    /// The number the cell `name` of the shape, or of its member `member`, works out to.
    pub(super) fn number(&self, member: Option<&str>, name: &str) -> f64 {
        let doc = self.s.document().unwrap();
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        worked.number_at(&res, &SheetRef::Shape(self.at(member)), &CellAddr::direct(name)).unwrap_or(0.0)
    }

    /// The shown pieces of the shape and its members, in shares of the shape's box (of its width in both directions where it has no height).
    pub(super) fn pieces(&self) -> Vec<Piece> {
        let doc = self.s.document().unwrap();
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        let top = self.at(None);
        // From the page back into the shape's own box, turns and flips taken back too (a line's shape drops turned), then to shares of the box.
        let to_box = self.to_page().inverse();
        let mut pieces = Vec::new();
        read(doc, &res, &worked, &top, &top, to_box, &mut pieces);
        pieces
    }

    /// From shares of the shape's box (of its width in both directions where it has no height) to the page, in drawing units.
    pub(super) fn to_page(&self) -> Affine {
        let doc = self.s.document().unwrap();
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        let sheet = SheetRef::Shape(self.at(None));
        let n = |name: &str| worked.number_at(&res, &sheet, &CellAddr::direct(name)).unwrap_or(0.0);
        let (width, height) = (n("Width"), n("Height"));
        let high = if height.abs() < 1e-9 { width } else { height };
        placed(&n) * Affine::scale_non_uniform(width, high)
    }
}

/// Drops the master `master` on a new metric drawing, its middle at (4, 5) inches.
pub(super) fn drop_master(master: &str) -> Dropped {
    drop_after(&[], master)
}

/// [`drop_master`] on a drawing that holds the masters `before`, dropped first.
pub(super) fn drop_after(before: &[&str], master: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    for first in before {
        run(&mut s, "shape.drop", json!({ "master": first, "page": 1, "x": 4.0, "y": 5.0 }));
    }
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// Drops the master `master` on a new metric drawing whose page is at 1:`scale`, its middle at (4, 5) inches of paper.
pub(super) fn drop_on(master: &str, scale: f64) -> Dropped {
    drop_in(scaled_page(scale), master)
}

/// [`drop_on`] over a blue square of 4 inches of paper, so that a place the shape does not fill shows blue.
pub(super) fn drop_over_blue(master: &str, scale: f64) -> Dropped {
    let mut s = scaled_page(scale);
    let drawn = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 3.0], [6.0, 7.0]] }));
    run(&mut s, "shape.format", json!({ "ids": [drawn["id"]], "fill": "#0000FF" }));
    drop_in(s, master)
}

/// A new metric drawing whose page is at 1:`scale`.
fn scaled_page(scale: f64) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": scale, "drawing_unit": "mm" }));
    s
}

/// Drops `master` on the drawing in `s`, its middle at (4, 5) inches of paper.
fn drop_in(mut s: Session, master: &str) -> Dropped {
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// Adds to `out` the shown pieces of the shape at `at`, the shape `top` or a member of it, and of its members, `map` leading from its parent to shares of `top`'s box.
fn read(doc: &Document, res: &Resolver<'_>, worked: &Worked<'_>, top: &ShapeRef, at: &ShapeRef, map: Affine, out: &mut Vec<Piece>) {
    let member = if at == top { String::new() } else { name_of(doc, res, top, at) };
    let sheet = SheetRef::Shape(at.clone());
    let n = |name: &str| worked.number_at(res, &sheet, &CellAddr::direct(name)).unwrap_or(0.0);
    let size = Size::new(n("Width"), n("Height"));
    let (fills, lines) = (n("FillPattern") != 0.0, n("LinePattern") != 0.0);
    let map = map * placed(&n);
    let fill = res
        .resolve(&sheet, &CellAddr::direct("FillForegnd"))
        .and_then(|found| found.value.cell.and_then(|cell| cell.formula.text().map(str::to_owned)))
        .unwrap_or_default();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| worked.number_at(res, &sheet, &CellAddr::in_section("Geometry", key.ix, name)).unwrap_or(0.0) != 0.0;
        let (filled, lined) = (fills && !flag("NoFill"), lines && !flag("NoLine"));
        if flag("NoShow") || !(filled || lined) {
            continue;
        }
        let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
        let curved = rows.iter().any(|row| row.row_type.as_deref().is_some_and(|kind| kind.contains("Cub") || kind.contains("Arc")));
        let (rows, _) = worked.geom_rows(&sheet, &key, &rows);
        let path: BezPath = build_paths(&rows, size).unwrap().stroke;
        let runs = along(&(map * path));
        let points = runs.iter().flatten().copied().collect();
        out.push(Piece { member: member.clone(), points, runs, filled, lined, curved, fill: if filled { fill.clone() } else { String::new() } });
    }
    for held in res.effective_members(at).unwrap_or_default() {
        let (Member::Local(child) | Member::Omitted(child)) = held;
        read(doc, res, worked, top, &child, map, out);
    }
}

/// How a shape stands in its parent, from its cells `n`.
fn placed(n: &impl Fn(&str) -> f64) -> Affine {
    let mirror = |name: &str| if n(name) == 0.0 { 1.0 } else { -1.0 };
    Affine::translate((n("PinX"), n("PinY")))
        * Affine::rotate(n("Angle"))
        * Affine::scale_non_uniform(mirror("FlipX"), mirror("FlipY"))
        * Affine::translate((-n("LocPinX"), -n("LocPinY")))
}

/// The name of the member at `at` of the shape `top`: its own, else that of the shape of the master that it stands for.
fn name_of(doc: &Document, res: &Resolver<'_>, top: &ShapeRef, at: &ShapeRef) -> String {
    let Some(shape) = res.shape(at) else { return String::new() };
    if let Some(name) = &shape.name {
        return name.to_string();
    }
    let group = res.shape(top).and_then(|top| top.master).and_then(|id| doc.master(id)).and_then(|master| master.shapes.get(0));
    let of = shape.master_shape.and_then(|id| group.and_then(|group| group.children.iter().find(|child| child.id == id)));
    of.and_then(|child| child.name.as_deref()).unwrap_or_default().to_owned()
}

/// Points along `path`, close enough to say its form, one list for each run.
fn along(path: &BezPath) -> Vec<Vec<Point>> {
    if let [PathEl::MoveTo(at)] = path.elements() {
        return vec![vec![*at]];
    }
    let mut runs: Vec<Vec<Point>> = Vec::new();
    let mut run: Vec<Point> = Vec::new();
    let mut pen: Option<Point> = None;
    let mut start: Option<Point> = None;
    let push = |run: &mut Vec<Point>, seg: PathSeg| {
        for n in 0..=STEPS {
            run.push(seg.eval(f64::from(n) / f64::from(STEPS)));
        }
    };
    for el in path.elements() {
        match el {
            PathEl::MoveTo(at) => {
                if !run.is_empty() {
                    runs.push(std::mem::take(&mut run));
                }
                pen = Some(*at);
                start = Some(*at);
            }
            PathEl::LineTo(to) => {
                if let Some(from) = pen {
                    push(&mut run, PathSeg::Line(Line::new(from, *to)));
                    pen = Some(*to);
                }
            }
            PathEl::QuadTo(c, to) => {
                if let Some(from) = pen {
                    push(&mut run, PathSeg::Quad(QuadBez::new(from, *c, *to)));
                    pen = Some(*to);
                }
            }
            PathEl::CurveTo(a, b, to) => {
                if let Some(from) = pen {
                    push(&mut run, PathSeg::Cubic(CubicBez::new(from, *a, *b, *to)));
                    pen = Some(*to);
                }
            }
            PathEl::ClosePath => {
                if let (Some(from), Some(to)) = (pen, start) {
                    if from != to {
                        push(&mut run, PathSeg::Line(Line::new(from, to)));
                    }
                    pen = Some(to);
                }
            }
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}

/// Whether some shown piece passes all of `places`.
pub(super) fn drawn(pieces: &[Piece], places: &[(f64, f64)]) -> bool {
    pieces.iter().any(|piece| piece.passes_all(places))
}

/// Whether two numbers differ by no more than `by`.
pub(super) fn close(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() <= by
}
