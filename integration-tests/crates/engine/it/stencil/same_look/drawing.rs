//! What a drop draws, as this test compares it, and whether two drawings are one.

use diacraft_geom::kurbo::{PathEl, Point};

/// How far two places may lie apart and be the same, as a share of the box.
pub(super) const TOLERANCE: f64 = 0.01;

/// What a drop draws. **Size, turn, text, colors and weight are no part of it**: they are the reasons why two masters may share a drawing.
#[derive(Default)]
pub(super) struct Drawing {
    strokes: Vec<Stroke>,
    /// The line ends, custom patterns and pictures, sorted.
    ends: Vec<String>,
    /// The rows with their formulas and the cells they read: two drawings written the same are one, however the size changes the shares.
    written: Vec<String>,
}

/// A shown `Geometry` section: what it paints, and its path with places as shares of the box of the master's own shape.
pub(super) struct Stroke {
    pub(super) fill: bool,
    pub(super) line: bool,
    pub(super) path: Vec<PathEl>,
}

impl Drawing {
    pub(super) fn new(strokes: Vec<Stroke>, ends: Vec<String>, written: Vec<String>) -> Drawing {
        Drawing { strokes, ends, written }
    }

    /// The shown sections, their places as shares of the box.
    pub(super) fn strokes(&self) -> &[Stroke] {
        &self.strokes
    }

    /// Whether a person would call these one drawing: the same line ends, and either the same places or the same writing.
    pub(super) fn alike(&self, other: &Drawing) -> bool {
        self.ends == other.ends && (self.written == other.written || self.same_places(other))
    }

    /// Whether every section of this drawing has a section of the other that paints the same and lies on the same places.
    pub(super) fn same_places(&self, other: &Drawing) -> bool {
        if self.strokes.len() != other.strokes.len() {
            return false;
        }
        let mut taken = vec![false; other.strokes.len()];
        self.strokes.iter().all(|stroke| {
            let found = other.strokes.iter().enumerate().find(|(at, o)| taken.get(*at) == Some(&false) && stroke.lies_on(o));
            let Some((at, _)) = found else { return false };
            if let Some(slot) = taken.get_mut(at) {
                *slot = true;
            }
            true
        })
    }
}

impl Stroke {
    fn lies_on(&self, other: &Stroke) -> bool {
        (self.fill, self.line, self.path.len()) == (other.fill, other.line, other.path.len())
            && self.path.iter().zip(&other.path).all(|(a, b)| same_element(*a, *b))
    }
}

fn near(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() <= TOLERANCE && (a.y - b.y).abs() <= TOLERANCE
}

fn same_element(a: PathEl, b: PathEl) -> bool {
    match (a, b) {
        (PathEl::MoveTo(p), PathEl::MoveTo(q)) | (PathEl::LineTo(p), PathEl::LineTo(q)) => near(p, q),
        (PathEl::QuadTo(a, p), PathEl::QuadTo(b, q)) => near(a, b) && near(p, q),
        (PathEl::CurveTo(a, c, p), PathEl::CurveTo(b, d, q)) => near(a, b) && near(c, d) && near(p, q),
        (PathEl::ClosePath, PathEl::ClosePath) => true,
        _ => false,
    }
}
