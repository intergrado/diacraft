//! A brush of EMF+: what its object holds, and the paint it is in the frame.

use std::sync::Arc;

use super::{argb, gradient};
use crate::bytes::Bytes;
use crate::limits::Budget;
use crate::model::{LinearPaint, Paint};
use crate::nest;
use crate::xf::Xf;

/// A brush.
#[derive(Clone)]
pub(super) enum Brush {
    Solid([u8; 4]),
    Linear {
        rect: [f64; 4],
        stops: Arc<[(f64, [u8; 4])]>,
        transform: Xf,
        /// Part of what the brush asks for is not drawn.
        left_out: bool,
    },
    Path {
        /// The gradient in the brush's own space: by its boundary, or a radial one where an ellipse is the same or is all there is.
        paint: Paint,
        transform: Xf,
        left_out: bool,
    },
    /// A brush of a kind this crate does not play (hatch, texture).
    Other,
}

impl Brush {
    /// A brush object. `at` is where it starts in `b`, and `budget` has the points left for a path in it.
    pub(super) fn parse(b: Bytes, at: usize, budget: &mut Budget) -> Option<Brush> {
        let kind = b.u32(at + 4)?;
        let d = at + 8;
        match kind {
            0 => Some(Brush::Solid(argb(b.u32(d)?))),
            1 | 2 => Some(Brush::Other),
            3 => gradient::path(b, d, budget),
            4 => gradient::linear(b, d),
            _ => None,
        }
    }

    /// The points the brush keeps, which are charged as a path's are.
    pub(super) fn points(&self) -> u64 {
        match self {
            Brush::Path { paint: Paint::Boundary(b), .. } => b.boundary.points.len() as u64,
            _ => 0,
        }
    }

    /// The part of a gradient it is drawn without, in words.
    pub(super) fn left_out(&self) -> Option<&'static str> {
        match self {
            Brush::Linear { left_out: true, .. } => Some("the vertical blend factors of a gradient"),
            Brush::Path { left_out: true, .. } => Some("the focus scales or some of the points of a gradient's boundary"),
            _ => None,
        }
    }

    /// What it paints in the frame, `xf` being the way from world coordinates to it. `None` is a brush that cannot be played.
    pub(super) fn paint(&self, xf: &Xf) -> Option<Paint> {
        match self {
            Brush::Solid(c) => Some(Paint::Solid(*c)),
            Brush::Linear { rect, stops, transform, .. } => {
                // The gradient runs across the rectangle's width in brush space.
                let line = LinearPaint { start: [rect[0], rect[1]], end: [rect[0] + rect[2], rect[1]], stops: stops.clone() };
                if rect[2] <= 0.0 {
                    return stops.first().map(|s| Paint::Solid(s.1));
                }
                Some(nest::paint(&transform.then(*xf), &Paint::Linear(Arc::new(line))))
            }
            Brush::Path { paint, transform, .. } => Some(nest::paint(&transform.then(*xf), paint)),
            Brush::Other => None,
        }
    }
}
