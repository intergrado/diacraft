//! The points that the rows of a `Geometry` section go through, by subpath: whether it is open, and whether its parts enclose anything.

mod merged_row;
mod merged_rows;

use diacraft_doc::{CellName, Resolved, Resolver, SectionKey, SheetRef};

use super::{NEAR, number};
use merged_rows::MergedRows;

/// One part of a path, from a `MoveTo` to the next.
struct Part {
    start: Point,
    end: Point,
    /// The points it goes through, with the control points of its curves.
    through: Vec<Point>,
    /// A curve whose shape the points do not show: a bow, a spline row or a polyline row that names points of its own.
    bent: bool,
}

/// A `Geometry` section as its parts.
pub(super) struct Path {
    parts: Vec<Part>,
    /// It has an `Ellipse` row, which is closed and is no part.
    round: bool,
}

type Point = (f64, f64);

impl Path {
    /// The path of the section `key` of the shape at `at`, or `None` when a row is of a kind that is not known or its numbers cannot be read.
    pub(super) fn of(resolver: &Resolver<'_>, at: &SheetRef, key: &SectionKey) -> Option<Path> {
        let size = (number(resolver, at, "Width")?, number(resolver, at, "Height")?);
        let Some(rows) = MergedRows::of(&resolver.section_layers(at, key)?) else { return Path::resolved(resolver, at, key, size) };
        let mut path = Path::empty();
        for row in rows {
            path.row(row.kind()?, &|name: &str| row.number(name), size)?;
        }
        Some(path)
    }

    /// The path by the resolver, which knows what counts of rows that stand in any order, share a number or have none.
    fn resolved(resolver: &Resolver<'_>, at: &SheetRef, key: &SectionKey, size: Point) -> Option<Path> {
        let mut path = Path::empty();
        for row in resolver.effective_rows(at, key)? {
            path.row(row.row_type.as_deref()?, &|name: &str| number_in(&row.cells, name), size)?;
        }
        Some(path)
    }

    fn empty() -> Path {
        Path { parts: Vec::new(), round: false }
    }

    /// Adds the row of the type `kind` whose cells hold the numbers that `cells` gives by name.
    fn row(&mut self, kind: &str, cells: &impl Fn(&str) -> Option<f64>, size: Point) -> Option<()> {
        let relative = kind.starts_with("Rel");
        let by = if relative { size } else { (1.0, 1.0) };
        match kind {
            "Ellipse" => self.round = true,
            "MoveTo" | "RelMoveTo" => self.start(point(cells, "X", "Y", by)?),
            "LineTo" | "RelLineTo" | "SplineStart" | "SplineKnot" => self.go(point(cells, "X", "Y", by)?, &[], false),
            "ArcTo" => self.go(point(cells, "X", "Y", by)?, &[], cells("A")? != 0.0),
            "EllipticalArcTo" | "RelEllipticalArcTo" | "RelQuadBezTo" => {
                let control = point(cells, "A", "B", by)?;
                self.go(point(cells, "X", "Y", by)?, &[control], false);
            }
            "RelCubBezTo" => {
                let control = [point(cells, "A", "B", by)?, point(cells, "C", "D", by)?];
                self.go(point(cells, "X", "Y", by)?, &control, false);
            }
            "NURBSTo" | "PolylineTo" => self.go(point(cells, "X", "Y", by)?, &[], true),
            "InfiniteLine" => {
                let (from, to) = (point(cells, "X", "Y", by)?, point(cells, "A", "B", by)?);
                self.start(from);
                self.go(to, &[], false);
            }
            _ => return None,
        }
        Some(())
    }

    fn start(&mut self, at: Point) {
        self.parts.push(Part { start: at, end: at, through: vec![at], bent: false });
    }

    /// Goes to `to` by `control`. A path that begins with no `MoveTo` begins at (0, 0).
    fn go(&mut self, to: Point, control: &[Point], bent: bool) {
        if self.parts.is_empty() {
            self.start((0.0, 0.0));
        }
        if let Some(part) = self.parts.last_mut() {
            part.through.extend_from_slice(control);
            part.through.push(to);
            part.end = to;
            part.bent |= bent;
        }
    }

    /// Whether a part that goes anywhere ends where it did not begin.
    pub(super) fn is_open(&self) -> bool {
        self.parts.iter().any(|part| part.through.len() > 1 && !same(part.start, part.end))
    }

    /// Whether a fill of the path covers nothing: every part is straight, and the points of **all parts together** stand on one line. The parts bound one ring, where a move is a straight edge:
    /// two lines side by side have the area between them.
    pub(super) fn has_no_area(&self) -> bool {
        let through: Vec<Point> = self.parts.iter().flat_map(|part| part.through.iter().copied()).collect();
        !self.round && self.parts.iter().all(|part| !part.bent) && on_one_line(&through)
    }
}

fn same((x, y): Point, (u, v): Point) -> bool {
    (x - u).abs() <= NEAR && (y - v).abs() <= NEAR
}

fn on_one_line(points: &[Point]) -> bool {
    let Some(&(x, y)) = points.first() else { return true };
    let away = |p: &Point| (p.0 - x).hypot(p.1 - y);
    let Some(far) = points.iter().max_by(|a, b| away(a).total_cmp(&away(b))) else { return true };
    let length = away(far);
    let (dx, dy) = (far.0 - x, far.1 - y);
    points.iter().all(|p| length <= NEAR || ((p.0 - x) * dy - (p.1 - y) * dx).abs() / length <= NEAR)
}

/// The number of the cell `name` of one row: 0 for a cell the row has not, and `None` for a value that is no number or for a cell that ends the search and holds no value.
fn number_in(cells: &[(CellName, Resolved<'_>)], name: &str) -> Option<f64> {
    let Some((_, held)) = cells.iter().find(|(cell, _)| cell.as_str() == name) else { return Some(0.0) };
    match held.value.cell.and_then(|cell| cell.value.as_ref()) {
        Some(value) => value.number(),
        None if held.formula.cell.is_some() => None,
        None => Some(0.0),
    }
}

fn point(cells: &impl Fn(&str) -> Option<f64>, x: &str, y: &str, (wide, high): Point) -> Option<Point> {
    Some((cells(x)? * wide, cells(y)? * high))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/open_paths/path/tests.rs"]
mod tests;
