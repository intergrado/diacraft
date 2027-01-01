//! The numbers of one axis of an instance, against those of a drop of its master.

/// How near two numbers of places or sizes are the same one, inches: more than a file that is saved and opened again may round a length by (an `.odg` keeps hundredths of a millimeter), and
/// less than a step a person moves a shape by.
pub(in crate::master_window) const NEAR: f64 = 1.0e-3;

/// What a length of the drop, `old`, is times in the instance, which has `now`: 1 where the drop has no length to compare.
pub(super) fn scale_of(now: f64, old: f64) -> f64 {
    if old > NEAR { now / old } else { 1.0 }
}

/// Whether two numbers of places or sizes are the same one.
pub(in crate::master_window) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= NEAR
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/master_window/places/axis_rule/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/master_window/places/axis_rule/kani_proofs.rs"]
mod kani_proofs;
