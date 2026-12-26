//! The sweep of the lines of the Connectors stencil, a scale or two to a part: it holds more one-dimensional masters than any other stencil, and nextest runs the parts side by side.

use diacraft_testkit_base::parts::Part;

use super::sweep;

/// The stencil.
pub(super) const STENCIL: &str = "connectors";

/// The scales a line is dropped at.
pub(super) const SCALES: [f64; 5] = [100.0, 20.0, 8.0, 2.0, 0.05];

fn sweep_connectors(part: Part) {
    let scales: Vec<f64> = part.of(SCALES).collect();
    sweep(STENCIL, &scales);
}

diacraft_testkit_base::in_parts!(sweep_connectors: part_1, part_2, part_3);
