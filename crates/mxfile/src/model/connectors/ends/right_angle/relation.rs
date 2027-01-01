//! The bends of an entity-relation connector (S-R58 point 2): a level stub out of each end and one line between.
//!
//! Adapted from draw.io's `mxEdgeStyle.EntityRelation` (`src/main/webapp/mxgraph/src/view/mxEdgeStyle.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use super::Terminal;
use crate::read::geom::Pt;

/// How long a stub is with no `segment` key, in px.
pub(super) const STUB: f64 = 30.0;

/// The bends between the two ends, `left` saying of each whether its stub goes to the left, with stubs of `stub` px.
pub(super) fn bends([source, target]: &[Terminal; 2], left: [bool; 2], stub: f64) -> Vec<Pt> {
    let [source_left, target_left] = left;
    let (from, to) = (source.route_box(), target.route_box());
    let x0 = if source_left { from.x } else { from.x + from.width };
    let xe = if target_left { to.x } else { to.x + to.width };
    let (y0, ye) = (source.routing_centre().y, target.routing_centre().y);
    let out = |x: f64, leftward: bool| if leftward { x - stub } else { x + stub };
    if source_left == target_left {
        // Both on one side: one upright leg, a stub past the end that lies further to that side.
        let x = out(if source_left { x0.min(xe) } else { x0.max(xe) }, source_left);
        return vec![Pt { x, y: y0 }, Pt { x, y: ye }];
    }
    let (leave, arrive) = (Pt { x: out(x0, source_left), y: y0 }, Pt { x: out(xe, target_left), y: ye });
    if (leave.x < arrive.x) == source_left {
        let middle = y0 + (ye - y0) / 2.0;
        return vec![leave, Pt { x: leave.x, y: middle }, Pt { x: arrive.x, y: middle }, arrive];
    }
    vec![leave, arrive]
}
