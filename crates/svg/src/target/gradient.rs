//! The definition of a gradient.

use std::fmt::Write as _;

use diacraft_render::{Gradient, GradientKind};
use kurbo::Affine;

use crate::num::{hex, matrix, num, opacity};

use super::SvgTarget;

impl SvgTarget {
    /// Defines a gradient whose space reaches output units through `to_px`, and gives its id.
    pub(super) fn gradient(&mut self, g: &Gradient, to_px: Affine) -> String {
        let id = self.id("g");
        let c = to_px.as_coeffs();
        let mut def = String::new();
        let transform = matrix(c);
        match g.kind {
            GradientKind::Linear { start, end } => {
                let _ = write!(
                    def,
                    "<linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" gradientTransform=\"{transform}\">",
                    num(start.x, 6),
                    num(start.y, 6),
                    num(end.x, 6),
                    num(end.y, 6)
                );
            }
            GradientKind::Radial { center, radius } => {
                let _ = write!(
                    def,
                    "<radialGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" cx=\"{x}\" cy=\"{y}\" fx=\"{x}\" fy=\"{y}\" r=\"{}\" gradientTransform=\"{transform}\">",
                    num(radius, 6),
                    x = num(center.x, 6),
                    y = num(center.y, 6)
                );
            }
        }
        for stop in &g.stops {
            let _ = write!(def, "<stop offset=\"{}\" stop-color=\"{}\"", num(stop.offset.clamp(0.0, 1.0), 4), hex(stop.color));
            if let Some(o) = opacity(stop.color.a) {
                let _ = write!(def, " stop-opacity=\"{o}\"");
            }
            def.push_str("/>");
        }
        def.push_str(match g.kind {
            GradientKind::Linear { .. } => "</linearGradient>\n",
            GradientKind::Radial { .. } => "</radialGradient>\n",
        });
        self.put_def(&def);
        id
    }
}
