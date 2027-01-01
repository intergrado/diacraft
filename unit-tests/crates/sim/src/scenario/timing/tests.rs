use super::Timing;
use crate::{Distribution, Fault, Point, TimeUnit};
use Distribution::{Beta, Binomial, Constant, Exponential, LogNormal, Normal, Points, Poisson, Triangular, TruncatedNormal, Uniform};

fn days(draw: Distribution) -> Timing {
    Timing { draw, unit: TimeUnit::Day }
}

/// A time is from 0 to 36,500 days.
#[test]
fn a_constant_time_is_at_most_a_hundred_years() {
    assert_eq!(days(Constant(36_500.0)).fault(), None);
    assert_eq!(days(Constant(36_500.001)).fault(), Some(Fault::TooLong));
    assert_eq!(Timing { draw: Constant(100.0), unit: TimeUnit::Year }.fault(), None);
    assert_eq!(
        Timing { draw: Constant(100.01), unit: TimeUnit::Year }.fault().map(|fault| fault.to_string()).unwrap(),
        "It is longer than 36,500 days."
    );
    assert_eq!(days(Constant(-1.0)).fault(), Some(Fault::Negative));
    assert_eq!(days(Constant(f64::NAN)).fault(), Some(Fault::NoNumber));
}

#[test]
fn a_distribution_has_its_own_fault_and_no_longest_time() {
    assert_eq!(days(Uniform { min: 2.0, max: 1.0 }).fault(), Some(Fault::LowestAboveHighest));
    assert_eq!(days(Uniform { min: 0.0, max: 1e9 }).fault(), None);
}

#[test]
fn a_time_that_is_always_nothing_is_known() {
    let points = |last: f64| Points { points: vec![Point { share: 1.0, value: 0.0 }, Point { share: last, value: 5.0 }], between: false };
    let nothing = [
        Constant(0.0),
        Constant(1e-15),
        Uniform { min: -2.0, max: 0.0 },
        Triangular { min: -2.0, mode: -1.0, max: 0.0 },
        Normal { mean: -1.0, deviation: 0.0 },
        TruncatedNormal { mean: 5.0, deviation: 1.0, min: -1.0, max: 0.0 },
        TruncatedNormal { mean: -5.0, deviation: 0.0, min: 0.0, max: 9.0 },
        Poisson { mean: 0.0 },
        Binomial { trials: 0, probability: 1.0 },
        Binomial { trials: 9, probability: 0.0 },
        points(0.0),
    ];
    for draw in nothing {
        assert!(days(draw.clone()).is_never_any_time(), "{draw:?}");
    }
    let something = [
        Constant(1.0),
        Uniform { min: 0.0, max: 0.1 },
        Triangular { min: 0.0, mode: 0.0, max: 0.1 },
        Normal { mean: 0.0, deviation: 0.1 },
        TruncatedNormal { mean: 5.0, deviation: 0.0, min: 0.0, max: 9.0 },
        LogNormal { mean: 1.0, deviation: 0.0 },
        Exponential { mean: 0.1 },
        Beta { shape: 0.1, scale: 9.0 },
        Poisson { mean: 0.1 },
        Binomial { trials: 1, probability: 0.1 },
        points(0.001),
    ];
    for draw in something {
        assert!(!days(draw.clone()).is_never_any_time(), "{draw:?}");
    }
}
