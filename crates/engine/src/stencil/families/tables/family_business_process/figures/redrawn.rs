//! The redrawn offset document sheets and the cylinder on its side of the Business Process figures.

use crate::stencil::{PathSpec, Seg, fh, fw};

use super::paths::{arc, on, open, solid, to};

/// Three offset copies of a step's rectangle, toward the top right: the back two as strokes, the front one filled.
pub(in crate::stencil::families::tables::family_business_process) static MULTI_PROCESS: [PathSpec; 3] = [
    open(&[to(0.508, 1.423333), on(0.508, 1.846666), on(1.508, 1.846666), on(1.508, 0.846666), on(1.254, 0.846666)]),
    open(&[to(0.254, 1.0), on(0.254, 1.423333), on(1.254, 1.423333), on(1.254, 0.423333), on(1.0, 0.423333)]),
    solid(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0), on(0.0, 0.0)]),
];

/// Three offset wavy-footed pages, toward the top right.
pub(in crate::stencil::families::tables::family_business_process) static MULTI_DOCUMENT: [PathSpec; 3] = [
    open(&[
        to(0.508, 1.423333),
        on(0.508, 1.846666),
        on(1.508, 1.846666),
        on(1.508, 0.971666),
        Seg::Arc { to: (fw(1.254), fh(1.096636)), via: (fw(1.258), fh(1.096666)) },
    ]),
    open(&[
        to(0.254, 1.0),
        on(0.254, 1.423333),
        on(1.254, 1.423333),
        on(1.254, 0.548333),
        Seg::Arc { to: (fw(1.0), fh(0.673304)), via: (fw(1.004), fh(0.673333)) },
    ]),
    solid(&[
        to(0.0, 1.0),
        on(1.0, 1.0),
        on(1.0, 0.125),
        Seg::Arc { to: (fw(0.5), fh(0.125)), via: (fw(0.75), fh(0.25)) },
        Seg::Arc { to: (fw(0.0), fh(0.125)), via: (fw(0.25), fh(0.0)) },
        on(0.0, 1.0),
    ]),
];

/// A cylinder lying on its side, its rim at the right.
pub(in crate::stencil::families::tables::family_business_process) static DATABASE_SIDE: [PathSpec; 2] = [
    solid(&[to(0.075, 1.0), on(1.0, 1.0), arc((1.0, 0.0), (1.075, 0.5), 0.075, 0.5), on(0.075, 0.0), arc((0.075, 1.0), (0.0, 0.5), 0.075, 0.5)]),
    open(&[to(1.0, 1.0), arc((1.0, 0.0), (0.925, 0.5), 0.075, 0.5)]),
];
