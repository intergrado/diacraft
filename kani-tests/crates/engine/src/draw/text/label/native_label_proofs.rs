//! Decisions used by `writes_for` on a native connector. Projection and rendering run in the native regression tests.

use super::angle::native_angle_on_reroute;
use super::{NativeAngle, P, native_position_on_reroute};

fn admitted_anchor() -> P {
    let (t, d): P = kani::any();
    kani::assume((0.0..=1.0).contains(&t) && d.is_finite());
    (t, d)
}

/// Once recorded, the exact fraction and signed offset win over any later projection. A connector
/// without a recorded anchor consults the old route and records a choice only when it has text.
#[kani::proof]
#[kani::unwind(2)]
fn native_position_preserves_the_saved_or_recovered_anchor() {
    let saved = kani::any::<bool>().then(admitted_anchor);
    let old = kani::any::<bool>().then(admitted_anchor);
    let has_text: bool = kani::any();
    let mut consulted = false;
    let (anchor, record) = native_position_on_reroute(saved, has_text, || {
        consulted = true;
        old
    });
    let needs_anchor = has_text && saved.is_none();
    assert_eq!(consulted, needs_anchor);
    assert_eq!(record, needs_anchor);
    let expected = saved.or(if has_text { old } else { None }).unwrap_or((0.5, 0.0));
    assert!(anchor.0.to_bits() == expected.0.to_bits() && anchor.1.to_bits() == expected.1.to_bits());
    kani::cover!(saved.is_some() & old.is_some() & (anchor.1 < 0.0), "saved negative offset takes precedence");
    kani::cover!(record & old.is_some() & (anchor.1 > 0.0), "recover a positive offset");
    kani::cover!(record & old.is_none(), "record the default midpoint");
    kani::cover!(!has_text & saved.is_none(), "empty connector does not record a midpoint");
}

/// A handle formula (either observed 30-degree turn) or the explicit local-angle marker protects
/// an authored angle. For an older numeric cell, the input is its wrapped difference from upright
/// in the pre-edit frame. This checks every finite wrapped difference at the write decision.
#[kani::proof]
#[kani::unwind(2)]
fn native_angle_keeps_handle_turns_and_recovers_old_numeric_turns() {
    let marker = kani::any::<bool>().then(|| f64::from_bits(kani::any()));
    let heading = if kani::any() { "IF(FlipX=FlipY,1,-1)*(30 deg-Angle)" } else { "IF(FlipX=FlipY,1,-1)*(-30 deg-Angle)" };
    let formula = kani::any::<bool>().then_some(heading);
    let delta = kani::any::<bool>().then(|| {
        let value: f64 = kani::any();
        kani::assume(value > -std::f64::consts::PI && value <= std::f64::consts::PI);
        value
    });
    let mut consulted = false;
    let policy = native_angle_on_reroute(marker, formula, || {
        consulted = true;
        delta
    });
    let authored = formula.is_some() || marker == Some(1.0);
    assert_eq!(consulted, !authored);
    assert_eq!(policy == NativeAngle::Authored, authored);
    let displaced = delta.is_some_and(|value| value < -1e-7 || value > 1e-7);
    assert_eq!(policy == NativeAngle::LegacyLocal, !authored && displaced);
    assert_eq!(policy == NativeAngle::Automatic, !authored && !displaced);
    kani::cover!(formula.is_some() & marker.is_none() & (delta == Some(0.0)), "handle rotation overrides the old upright value");
    kani::cover!(formula.is_none() & (marker == Some(1.0)) & (delta == Some(0.0)), "an explicitly local zero stays authored");
    kani::cover!((policy == NativeAngle::LegacyLocal) & (delta == Some(-std::f64::consts::FRAC_PI_6)), "recover a negative 30-degree turn");
    kani::cover!((policy == NativeAngle::Automatic) & (delta == Some(1e-7)), "a difference exactly at the tolerance stays automatic");
}
