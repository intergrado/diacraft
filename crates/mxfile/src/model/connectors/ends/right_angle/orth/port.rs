//! One end of an orthogonal route as draw.io's router has it (S-R64 points 2 and 3).

use super::super::tenth::{tenth_point, tenth_rect};
use super::super::{Terminal, Way};
use crate::read::geom::{Pt, Rect};

/// How near an edge of its box a fixed point is to be at that side, in px.
const AT_EDGE: f64 = 1.0;

/// What the router knows of one end.
#[derive(Clone, Copy, Debug)]
pub(super) struct Port {
    /// The upright box round the turned shape, or 1 by 1 px with its top left corner at a free end's point.
    pub(super) bounds: Rect,
    /// The end's own point, of a fixed end and a free one.
    point: Option<Pt>,
    /// The end names a shape.
    shaped: bool,
}

impl Port {
    pub(super) fn of(end: &Terminal) -> Port {
        let point = (!end.floating).then(|| tenth_point(end.at));
        let bounds = match end.shape {
            Some(shape) => upright(tenth_rect(shape.rect), shape.xf.rotation),
            None => {
                let at = tenth_point(end.at);
                Rect { x: at.x, y: at.y, width: 1.0, height: 1.0 }
            }
        };
        Port { bounds, point, shaped: end.shape.is_some() }
    }

    /// A box of no width or no height has no route round it.
    pub(super) fn is_flat(&self) -> bool {
        self.bounds.width == 0.0 || self.bounds.height == 0.0
    }

    /// The side the end's own point puts it at: left or right within 1 px of that edge, then top or bottom, which win at a corner.
    pub(super) fn point_side(&self) -> Option<Way> {
        let (p, b) = (self.point.filter(|_| self.shaped)?, self.bounds);
        let near = |a: f64, edge: f64| (a - edge).abs() <= AT_EDGE;
        let level = if near(p.x, b.x) { Some(Way::Left) } else { near(p.x, b.right()).then_some(Way::Right) };
        let upright = if near(p.y, b.y) { Some(Way::Up) } else { near(p.y, b.bottom()).then_some(Way::Down) };
        upright.or(level)
    }

    /// The share of the box's width and height at which the end's middle is: its point's, the middle of a floating end's box, the corner of a free end's.
    fn share(&self) -> (f64, f64) {
        match self.point {
            Some(p) if self.shaped => ((p.x - self.bounds.x) / self.bounds.width, (p.y - self.bounds.y) / self.bounds.height),
            None if self.shaped => (0.5, 0.5),
            _ => (0.0, 0.0),
        }
    }

    /// The end's middle along x (`level`) or y.
    pub(super) fn middle(&self, level: bool) -> f64 {
        let (x, y) = self.share();
        if level { self.bounds.x + x * self.bounds.width } else { self.bounds.y + y * self.bounds.height }
    }

    /// The jetty line on the side `way`, `jetty` px out: its x or its y.
    pub(super) fn jetty_line(&self, way: Way, jetty: f64) -> f64 {
        match way {
            Way::Left => self.bounds.x - jetty,
            Way::Up => self.bounds.y - jetty,
            Way::Right => self.bounds.right() + jetty,
            Way::Down => self.bounds.bottom() + jetty,
        }
    }

    /// Where the pen begins: on the jetty line of the side `out`, in line with the end's middle.
    pub(super) fn leave(&self, out: Way, jetty: f64) -> Pt {
        let line = self.jetty_line(out, jetty);
        if out.is_level() { Pt { x: line, y: self.middle(false) } } else { Pt { x: self.middle(true), y: line } }
    }
}

/// The upright box round `rect` turned about its middle by `degrees`.
fn upright(rect: Rect, degrees: f64) -> Rect {
    if degrees == 0.0 || !degrees.is_finite() {
        return rect;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let width = rect.width * cos.abs() + rect.height * sin.abs();
    let height = rect.width * sin.abs() + rect.height * cos.abs();
    let centre = rect.centre();
    Rect { x: centre.x - width * 0.5, y: centre.y - height * 0.5, width, height }
}
