//! The moves draw.io's pen makes between the two sides of an orthogonal route (S-R64 point 5, its table).
//!
//! Adapted from draw.io's `mxEdgeStyle.routePatterns` (`src/main/webapp/mxgraph/src/view/mxEdgeStyle.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0,
//! Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use super::super::Way;

const LEFT_GAP: Move = (Way::Left, Stop::Gap);
const LEFT_SOURCE: Move = (Way::Left, Stop::Source);
const LEFT_TARGET: Move = (Way::Left, Stop::Target);
const LEFT_MIDDLE: Move = (Way::Left, Stop::Middle);
const UP_GAP: Move = (Way::Up, Stop::Gap);
const UP_SOURCE: Move = (Way::Up, Stop::Source);
const UP_TARGET: Move = (Way::Up, Stop::Target);
const UP_MIDDLE: Move = (Way::Up, Stop::Middle);
const RIGHT_TARGET: Move = (Way::Right, Stop::Target);
const RIGHT_MIDDLE: Move = (Way::Right, Stop::Middle);
const DOWN_TARGET: Move = (Way::Down, Stop::Target);
const DOWN_MIDDLE: Move = (Way::Down, Stop::Middle);

/// The moves for a target up and to the left of the source, by the source's side and then the target's, each in the order left, top, right, bottom.
pub(super) const MOVES: [[&[Move]; 4]; 4] = [
    // From the source's left side.
    [
        &[LEFT_GAP, DOWN_TARGET, LEFT_TARGET, UP_MIDDLE],
        &[LEFT_GAP, UP_SOURCE, UP_GAP, RIGHT_TARGET, UP_TARGET, LEFT_MIDDLE],
        &[LEFT_GAP, UP_SOURCE, UP_GAP, DOWN_MIDDLE, RIGHT_TARGET, UP_MIDDLE],
        &[LEFT_GAP, DOWN_TARGET, LEFT_MIDDLE, UP_SOURCE, UP_GAP, RIGHT_MIDDLE, DOWN_TARGET],
    ],
    // From its top.
    [
        &[UP_GAP, LEFT_SOURCE, LEFT_GAP, DOWN_TARGET, LEFT_TARGET, UP_MIDDLE],
        &[UP_GAP, RIGHT_TARGET, UP_TARGET, LEFT_MIDDLE],
        &[UP_GAP, RIGHT_TARGET, UP_MIDDLE, LEFT_SOURCE, LEFT_GAP, DOWN_MIDDLE, RIGHT_TARGET],
        &[UP_GAP, LEFT_SOURCE, LEFT_GAP, RIGHT_MIDDLE, DOWN_TARGET, LEFT_MIDDLE],
    ],
    // From its right side.
    [
        &[UP_SOURCE, UP_GAP, LEFT_SOURCE, LEFT_GAP, DOWN_TARGET, LEFT_TARGET, UP_MIDDLE],
        &[UP_TARGET, LEFT_MIDDLE],
        &[UP_SOURCE, UP_MIDDLE, LEFT_SOURCE, LEFT_GAP, DOWN_MIDDLE, RIGHT_TARGET],
        &[UP_SOURCE, UP_GAP, LEFT_SOURCE, LEFT_GAP, DOWN_TARGET, LEFT_MIDDLE, RIGHT_MIDDLE],
    ],
    // From its bottom.
    [
        &[LEFT_TARGET, UP_MIDDLE],
        &[LEFT_SOURCE, LEFT_GAP, UP_SOURCE, UP_GAP, RIGHT_TARGET, UP_TARGET, LEFT_MIDDLE],
        &[LEFT_SOURCE, LEFT_GAP, UP_SOURCE, UP_GAP, RIGHT_TARGET, UP_MIDDLE, DOWN_MIDDLE],
        &[LEFT_SOURCE, LEFT_MIDDLE, UP_SOURCE, UP_GAP, RIGHT_MIDDLE, DOWN_TARGET],
    ],
];

/// Where a move of the pen stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    /// Half the free way toward the move's side.
    Gap,
    /// The source's jetty line on that side.
    Source,
    /// The target's jetty line on that side.
    Target,
    /// In line with the target's middle.
    Middle,
}

/// One move: its way and where it stops.
type Move = (Way, Stop);
