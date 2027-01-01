//! Where the outline of a shape is drawn on its page, worked out from its own cells and those of the groups around it: what a test compares the shape of a session with what a file is read as.

use diacraft_doc::{Document, Row, Section, Shape, ShapeList, Sheet, Value};
use diacraft_geom::kurbo::{Affine, BezPath, Line, ParamCurveNearest, PathEl, Point, Size};
use diacraft_geom::{GeomRow, Nurbs, build_path};

/// The centimetres of an inch, the length that the cells count in.
const CENTIMETRES: f64 = 2.54;

/// How far the straight pieces of a curve may be off it, in centimetres: a tenth of the hundredth that the tests hold an outline to.
const FLAT_TO: f64 = 0.001;

/// The straight pieces that a shape draws on its page, in centimetres from the page's lower left corner. The pieces of a curve are at most a hundredth of a millimetre off it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawnOutline {
    pub pieces: Vec<Line>,
    /// Whether an area of it is filled, for a shape with a fill.
    pub fills: bool,
}

impl DrawnOutline {
    /// The outline of the shape `id` of the page at `page`: the rows of its sections that are shown. The error says what the shape has that is not worked out here.
    pub fn of(doc: &Document, page: usize, id: u32) -> Result<DrawnOutline, String> {
        let page = doc.pages.get(page).ok_or("there is no such page")?;
        let (shape, map) = find(&page.shapes, id, Affine::scale(CENTIMETRES))?.ok_or_else(|| format!("there is no shape {id}"))?;
        let mut out = DrawnOutline::default();
        for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && !s.del) {
            let is_set = |flag: &str| section.cells.get(flag).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|value| value != 0.0);
            if is_set("NoShow") || is_set("NoLine") {
                continue;
            }
            out.fills |= !is_set("NoFill");
            out.add(&(map * path_of(section, &shape.sheet)?));
        }
        Ok(out)
    }

    fn add(&mut self, path: &BezPath) {
        let (mut start, mut pen) = (Point::ZERO, Point::ZERO);
        diacraft_geom::kurbo::flatten(path, FLAT_TO, |piece| match piece {
            PathEl::MoveTo(p) => (start, pen) = (p, p),
            PathEl::LineTo(p) => {
                self.pieces.push(Line::new(pen, p));
                pen = p;
            }
            PathEl::ClosePath => {
                self.pieces.push(Line::new(pen, start));
                pen = start;
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
        });
    }

    /// How far the two outlines are from each other, in centimetres: the longest way from a point of one of them to the other. Nothing is infinitely far from something.
    pub fn apart_from(&self, other: &DrawnOutline) -> f64 {
        if self.pieces.is_empty() && other.pieces.is_empty() {
            return 0.0;
        }
        self.farthest_from(other).max(other.farthest_from(self))
    }

    fn farthest_from(&self, other: &DrawnOutline) -> f64 {
        let to_other = |p: Point| other.pieces.iter().map(|piece| piece.nearest(p, 1e-9).distance_sq.sqrt()).fold(f64::INFINITY, f64::min);
        // A piece may leave the other outline between its two ends, so the points of a long one are looked at too.
        let steps = |piece: &Line| (0..=8).map(|at| piece.p0.lerp(piece.p1, f64::from(at) / 8.0)).collect::<Vec<_>>();
        self.pieces.iter().flat_map(steps).map(to_other).fold(0.0, f64::max)
    }
}

/// The shape `id` among `shapes` or their members, and the map from its frame to the page in `outer`, the map of what `shapes` stand in.
fn find(shapes: &ShapeList, id: u32, outer: Affine) -> Result<Option<(&Shape, Affine)>, String> {
    for shape in shapes.iter() {
        let map = outer * frame_of(&shape.sheet)?;
        if shape.id == id {
            return Ok(Some((shape, map)));
        }
        if let Some(found) = find(&shape.children, id, map)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The map from the frame of the shape of `sheet` to what the shape stands in.
fn frame_of(sheet: &Sheet) -> Result<Affine, String> {
    let number = |name: &str| match sheet.cell(name) {
        None => Ok(0.0),
        Some(cell) => cell.value.as_ref().and_then(Value::number).ok_or_else(|| format!("{name} holds no number")),
    };
    let flip = |name: &str| number(name).map(|value| if value == 0.0 { 1.0 } else { -1.0 });
    let mirror = Affine::scale_non_uniform(flip("FlipX")?, flip("FlipY")?);
    Ok(Affine::translate((number("PinX")?, number("PinY")?))
        * Affine::rotate(number("Angle")?)
        * mirror
        * Affine::translate((-number("LocPinX")?, -number("LocPinY")?)))
}

/// The path that the rows of `section` draw in the frame of `sheet`.
fn path_of(section: &Section, sheet: &Sheet) -> Result<BezPath, String> {
    let side = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
    let rows: Vec<GeomRow> = section.rows.iter().filter(|row| !row.del).map(|row| row_of(row)).collect::<Result<_, _>>()?;
    build_path(&rows, Size::new(side("Width"), side("Height"))).map_err(|e| e.to_string())
}

fn row_of(row: &Row) -> Result<GeomRow, String> {
    let kind = row.row_type.as_deref().unwrap_or_default();
    let n = |name: &str| {
        let value = row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        value.ok_or_else(|| format!("the cell {name} of a row of the kind {kind:?} holds no number"))
    };
    let (x, y) = (n("X")?, n("Y")?);
    Ok(match kind {
        "MoveTo" => GeomRow::MoveTo { x, y },
        "LineTo" => GeomRow::LineTo { x, y },
        "RelMoveTo" => GeomRow::RelMoveTo { x, y },
        "RelLineTo" => GeomRow::RelLineTo { x, y },
        "ArcTo" => GeomRow::ArcTo { x, y, bow: n("A")? },
        "EllipticalArcTo" => GeomRow::EllipticalArcTo { x, y, mid_x: n("A")?, mid_y: n("B")?, angle: n("C")?, ratio: n("D")? },
        "RelEllipticalArcTo" => GeomRow::RelEllipticalArcTo { x, y, mid_x: n("A")?, mid_y: n("B")?, angle: n("C")?, ratio: n("D")? },
        "RelCubBezTo" => GeomRow::RelCubBezTo { x, y, c1_x: n("A")?, c1_y: n("B")?, c2_x: n("C")?, c2_y: n("D")? },
        "RelQuadBezTo" => GeomRow::RelQuadBezTo { x, y, c_x: n("A")?, c_y: n("B")? },
        "Ellipse" => GeomRow::Ellipse { x, y, first_x: n("A")?, first_y: n("B")?, second_x: n("C")?, second_y: n("D")? },
        "NURBSTo" => {
            let e = row.cells.get("E").ok_or("a NURBSTo row has no E")?;
            let text = e.formula.text().map(str::to_owned).or_else(|| e.value.as_ref().map(|value| value.text().to_owned())).unwrap_or_default();
            GeomRow::NurbsTo {
                x,
                y,
                second_last_knot: n("A")?,
                last_weight: n("B")?,
                first_knot: n("C")?,
                first_weight: n("D")?,
                nurbs: Nurbs::from_text(&text).ok(),
            }
        }
        other => return Err(format!("a row of the kind {other:?} is not worked out here")),
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit/src/drawn_outline/tests.rs"]
mod tests;
