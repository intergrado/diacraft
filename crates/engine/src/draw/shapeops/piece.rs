//! One shape that a command makes: a shape with a box round its sections, or one with a begin and an end, which is a straight piece of Trim, a piece of Trim
//! that is one arc, or Offset's copy of a straight path.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Section, Shape, ShapeType, Sheet};
use kurbo::{Affine, Point};

use super::MERGE;
use super::conic::{self, Conic};
use super::look::Look;
use super::rows::{self, Frame};
use super::runs::{Run, Seg};
use crate::draw::Pose;
use crate::draw::pen::Tool;
use crate::draw::pen::edit::one_d_path;
use crate::draw::pen::oned::OneD;
use crate::draw::shapeops::CRow;
use crate::stencil::text_transform_cells;

/// One shape to make, in the working frame.
pub(super) struct Piece {
    /// The sections of the shape and the box they are shares of. A shape with a begin and an end does not use them: its path is made of those.
    pub sections: Vec<Section>,
    pub frame: Frame,
    /// Of a shape with a begin and an end: where it begins, and the row that goes from there to its end, a straight one or an arc's.
    ends: Option<(Point, CRow)>,
}

impl Piece {
    /// A shape with a box.
    pub(super) fn boxed(sections: Vec<Section>, frame: Frame) -> Piece {
        Piece { sections, frame, ends: None }
    }

    /// The shape for a piece of Trim whose path is `run`, with the box and the section it has as a shape with a box. It has a begin and an end when the path is
    /// one straight segment or lies on one of the `arcs` of the rows it was cut from.
    pub(super) fn of_run(run: &Run, section: Section, frame: Frame, arcs: &[Conic]) -> Piece {
        let line = straight(run).map(|(begin, end)| (begin, CRow::Line(end)));
        let ends = line.or_else(|| conic::row_along(run, arcs).map(|arc| (run.start, arc)));
        Piece { sections: vec![section], frame, ends }
    }

    /// This piece as a line when it is Offset's copy of a path of one straight segment: from where the copy begins to where it ends.
    pub(super) fn line_of_copy(mut self, original: &[Run], copy: &[Run]) -> Piece {
        if let ([of], [made]) = (original, copy)
            && straight(of).is_some()
            && !made.closed()
        {
            self.ends = Some((made.start, CRow::Line(made.end())));
        }
        self
    }

    /// Whether the shape has a begin and an end: a line or one arc.
    pub(super) fn has_ends(&self) -> bool {
        self.ends.is_some()
    }

    /// The shape `id`: no master, no name, the frame and the path of the piece, and the first shape's look. `shared` are the look's sections, held once for all the
    /// shapes a command makes: each holds the same `Arc`s and not a copy. `from_work` carries the working frame to the container's.
    pub(super) fn into_shape(self, id: u32, look: &Look, shared: &[Arc<Section>], from_work: Affine) -> Shape {
        let line = self.ends.and_then(|(begin, to_end)| line_parts(from_work * begin, carried(to_end, from_work)));
        let (cells, sections) = match line {
            Some((cells, path)) => (cells, vec![path]),
            None => {
                let Frame { min, width, height } = self.frame;
                let centre = from_work * Point::new(min.x + width * 0.5, min.y + height * 0.5);
                (frame_cells(centre, width, height), self.sections)
            }
        };
        let mut sheet = Sheet { links: look.links, ..Sheet::default() };
        for (name, cell) in cells.into_iter().chain(look.cells.iter().cloned()) {
            sheet.cells.insert(name, cell);
        }
        // The look's own sections first, the geometry after, as a file keeps them.
        sheet.sections.extend(shared.iter().map(Arc::clone));
        sheet.sections.extend(sections.into_iter().map(Arc::new));
        Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text: look.text.clone(), ..Shape::new(id) }
    }
}

/// How many cells of its own, its look apart, a shape that is made holds at the most: a box holds more than a line does.
pub(super) fn frame_cell_count() -> usize {
    frame_cells(Point::ORIGIN, 0.0, 0.0).len()
}

/// The names of the direct cells every made shape has, its look apart: with lines among them, only those that a line has too (it has no text block cells), since the look
/// is one for all the shapes made of an operand.
pub(super) fn frame_names(lines: bool) -> BTreeSet<CellName> {
    let mut names: BTreeSet<CellName> = frame_cells(Point::ORIGIN, 0.0, 0.0).into_iter().map(|(name, _)| name).collect();
    if lines {
        for (name, _) in text_transform_cells(0.0, 0.0) {
            names.remove(&CellName::new(name));
        }
    }
    names
}

/// The ends of a path that is one straight segment, in the path's own direction: `None` for a closed path, a curve and more than one segment. A segment shorter than
/// [`MERGE`] draws nothing and is not counted.
fn straight(run: &Run) -> Option<(Point, Point)> {
    if run.closed() {
        return None;
    }
    let mut pen = run.start;
    let mut drawn = 0_usize;
    for seg in &run.segs {
        if !matches!(seg, Seg::Line(_)) {
            return None;
        }
        if pen.distance(seg.end()) > MERGE {
            drawn = drawn.saturating_add(1);
        }
        pen = seg.end();
    }
    (drawn == 1).then(|| (run.start, run.end()))
}

/// The frame of a shape with a box, as R9 says: unturned and unflipped, the pin in the middle of its box, the local pin half the size by formula, the text block the
/// whole shape. The cells that go with it.
fn frame_cells(centre: Point, width: f64, height: f64) -> Vec<(CellName, Cell)> {
    let mut cells = std::collections::BTreeMap::new();
    let mut put = |name: &str, cell: Cell| {
        cells.insert(CellName::new(name), cell);
    };
    put("PinX", rows::length(centre.x));
    put("PinY", rows::length(centre.y));
    put("Width", rows::length(width));
    put("Height", rows::length(height));
    put("LocPinX", rows::length_formula("Width*0.5", width * 0.5));
    put("LocPinY", rows::length_formula("Height*0.5", height * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(flat, rows::plain(0.0));
    }
    for (name, cell) in text_transform_cells(width, height) {
        put(name, cell);
    }
    cells.into_iter().collect()
}

/// A straight row or an arc's, moved by `by`, which is a move and neither a turn nor a flip: an arc keeps its angle and ratio.
fn carried(row: CRow, by: Affine) -> CRow {
    match row {
        CRow::Line(to) => CRow::Line(by * to),
        CRow::EllipticalArc { to, mid, angle, ratio } => CRow::EllipticalArc { to: by * to, mid: by * mid, angle, ratio },
        other => other,
    }
}

/// The cells of a drawn line or arc and its path, from `begin` along `to_end` in the container's coordinates, its ends plain numbers and its rows as
/// the Arc tool writes them: `None` where no frame can be made of them (two ends at one place).
fn line_parts(begin: Point, to_end: CRow) -> Option<(Vec<(CellName, Cell)>, Section)> {
    let page = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: false, flip_y: false };
    let line = OneD::of(&[CRow::Move(begin), to_end], &page)?;
    let path = one_d_path(&line, Tool::Arc)?;
    let cells = line.cells().into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
    Some((cells, path))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/piece/tests.rs"]
mod tests;
