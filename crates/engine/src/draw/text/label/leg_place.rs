//! The place that is a share of the way along a leg of a route.

use crate::draw::route::P;

/// The place `share` of the way from `a` to `b`: in the box round the two for a share from 0 to 1, but for the last digit.
pub(super) fn leg_place(a: P, b: P, share: f64) -> P {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/text/label/leg_place/kani_proofs.rs"]
mod kani_proofs;
