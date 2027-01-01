//! One line end's art.

use super::{Paint, Piece};

/// One line end's art.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    /// The closed forms and the open strokes, in the mark's frame: x back along the line from the tip, y across it, in `S`.
    pub pieces: Vec<Piece>,
    /// How far from the vertex the shaft stops, in `S`; 0 where the stroke runs on to the vertex: under an open mark, and to the middle of the disc 10 and the square 11.
    pub stop: f64,
}

impl Art {
    /// Whether the rearmost closed part is solid: an opaque line then goes 0.1 `S` further under the mark.
    pub(super) fn solid_back(&self) -> bool {
        let mut rearmost: Option<(f64, Paint)> = None;
        for piece in &self.pieces {
            if let Piece::Closed(form, paint) = piece {
                let back = form.back();
                if rearmost.is_none_or(|(farthest, _)| back > farthest) {
                    rearmost = Some((back, *paint));
                }
            }
        }
        rearmost.is_some_and(|(_, paint)| paint == Paint::Solid)
    }
}
