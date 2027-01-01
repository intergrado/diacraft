use super::{Distribution, Point};
use Distribution::{
    Beta, Binomial, Constant, Erlang, Exponential, Gamma, LogNormal, Normal, Points, Poisson, Triangular, TruncatedNormal, Uniform, Weibull,
};

fn points(shares: &[f64]) -> Distribution {
    let points = shares.iter().map(|share| Point { share: *share, value: 5.0 }).collect();
    Points { points, between: true }
}

/// What is wrong with a distribution, in words; empty when nothing is.
fn words(distribution: &Distribution) -> String {
    distribution.fault().map(|fault| fault.to_string()).unwrap_or_default()
}

/// The last column.
#[test]
fn numbers_at_the_edge_of_their_range_make_a_distribution() {
    let tiny = f64::MIN_POSITIVE;
    let sound = [
        Constant(0.0),
        Uniform { min: 3.0, max: 3.0 },
        Uniform { min: -5.0, max: -4.0 },
        Triangular { min: 2.0, mode: 2.0, max: 2.0 },
        Triangular { min: 1.0, mode: 1.0, max: 2.0 },
        Triangular { min: 1.0, mode: 2.0, max: 2.0 },
        Normal { mean: -3.0, deviation: 0.0 },
        TruncatedNormal { mean: 100.0, deviation: 0.0, min: 1.0, max: 1.0 },
        LogNormal { mean: tiny, deviation: 0.0 },
        Exponential { mean: tiny },
        Erlang { mean: tiny, k: 1 },
        Erlang { mean: 1.0, k: 1_000 },
        Gamma { shape: tiny, scale: tiny },
        Beta { shape: tiny, scale: tiny },
        Weibull { shape: tiny, scale: tiny },
        Poisson { mean: 0.0 },
        Poisson { mean: 1_000_000.0 },
        Binomial { trials: 0, probability: 0.0 },
        Binomial { trials: 1_000_000, probability: 1.0 },
        points(&[1.0]),
        points(&[0.999]),
        points(&[1.001]),
        points(&[0.0, 1.0]),
        points(&[0.001; 1_000]),
    ];
    for distribution in sound {
        assert_eq!(distribution.fault(), None, "{distribution:?}");
    }
}

#[test]
fn numbers_past_their_range_are_a_fault_with_its_words() {
    const LOWEST: &str = "The lowest value is above the highest.";
    const DEVIATION: &str = "The standard deviation is below zero.";
    const MEAN: &str = "The mean must be above zero.";
    const SHAPE: &str = "The shape must be above zero.";
    const SCALE: &str = "The scale must be above zero.";
    const MODE: &str = "The most likely value is not between the lowest and the highest.";
    const PROBABILITY: &str = "A probability is from 0 to 1.";
    let cases = [
        (Constant(-0.1), "It is below zero."),
        (Uniform { min: 3.1, max: 3.0 }, LOWEST),
        (Triangular { min: 3.0, mode: 2.0, max: 1.0 }, LOWEST),
        (Triangular { min: 1.0, mode: 0.9, max: 2.0 }, MODE),
        (Triangular { min: 1.0, mode: 2.1, max: 2.0 }, MODE),
        (Normal { mean: 1.0, deviation: -0.1 }, DEVIATION),
        (TruncatedNormal { mean: 1.0, deviation: -0.1, min: 0.0, max: 2.0 }, DEVIATION),
        (TruncatedNormal { mean: 1.0, deviation: 0.1, min: 2.1, max: 2.0 }, LOWEST),
        (LogNormal { mean: 0.0, deviation: 1.0 }, MEAN),
        (LogNormal { mean: 1.0, deviation: -0.1 }, DEVIATION),
        (Exponential { mean: 0.0 }, MEAN),
        (Erlang { mean: 0.0, k: 1 }, MEAN),
        (Erlang { mean: 1.0, k: 0 }, "The number of parts must be from 1 to 1,000."),
        (Erlang { mean: 1.0, k: 1_001 }, "The number of parts must be from 1 to 1,000."),
        (Gamma { shape: 0.0, scale: 1.0 }, SHAPE),
        (Gamma { shape: 1.0, scale: 0.0 }, SCALE),
        (Beta { shape: 0.0, scale: 1.0 }, SHAPE),
        (Beta { shape: 1.0, scale: -1.0 }, SCALE),
        (Weibull { shape: -1.0, scale: 1.0 }, SHAPE),
        (Weibull { shape: 1.0, scale: 0.0 }, SCALE),
        (Poisson { mean: -0.1 }, "The mean must be from 0 to 1,000,000."),
        (Poisson { mean: 1_000_000.1 }, "The mean must be from 0 to 1,000,000."),
        (Binomial { trials: 1_000_001, probability: 0.5 }, "The number of trials must be from 0 to 1,000,000."),
        (Binomial { trials: 1, probability: -0.1 }, PROBABILITY),
        (Binomial { trials: 1, probability: 1.1 }, PROBABILITY),
        (points(&[]), "It has no points."),
        (points(&[0.000_999; 1_001]), "It has 1,001 points. It may have up to 1,000."),
        (points(&[1.5, -0.5]), "The share of a point is below zero."),
        (points(&[0.5, 0.4]), "The shares of the points add up to 90 %, not 100 %."),
        (points(&[0.998]), "The shares of the points add up to 99.8 %, not 100 %."),
        (points(&[1.002]), "The shares of the points add up to 100.2 %, not 100 %."),
        (points(&[1e308; 10]), "The shares of the points add up to over 100,000,000 %, not 100 %."),
    ];
    for (distribution, wanted) in cases {
        assert_eq!(words(&distribution), wanted, "{distribution:?}");
    }
}

#[test]
fn a_number_that_is_none_is_a_fault_in_every_place() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let broken = [
            Constant(bad),
            Uniform { min: bad, max: 1.0 },
            Uniform { min: 1.0, max: bad },
            Triangular { min: bad, mode: 1.0, max: 1.0 },
            Triangular { min: 1.0, mode: bad, max: 1.0 },
            Triangular { min: 1.0, mode: 1.0, max: bad },
            Normal { mean: bad, deviation: 1.0 },
            Normal { mean: 1.0, deviation: bad },
            TruncatedNormal { mean: bad, deviation: 1.0, min: 1.0, max: 1.0 },
            TruncatedNormal { mean: 1.0, deviation: bad, min: 1.0, max: 1.0 },
            TruncatedNormal { mean: 1.0, deviation: 1.0, min: bad, max: 1.0 },
            TruncatedNormal { mean: 1.0, deviation: 1.0, min: 1.0, max: bad },
            LogNormal { mean: bad, deviation: 1.0 },
            LogNormal { mean: 1.0, deviation: bad },
            Exponential { mean: bad },
            Erlang { mean: bad, k: 1 },
            Gamma { shape: bad, scale: 1.0 },
            Gamma { shape: 1.0, scale: bad },
            Beta { shape: bad, scale: 1.0 },
            Beta { shape: 1.0, scale: bad },
            Weibull { shape: bad, scale: 1.0 },
            Weibull { shape: 1.0, scale: bad },
            Poisson { mean: bad },
            Binomial { trials: 1, probability: bad },
            points(&[0.5, bad]),
            Points { points: vec![Point { share: 1.0, value: bad }], between: false },
        ];
        for distribution in broken {
            assert_eq!(words(&distribution), "One of its values is not a number.", "{distribution:?}");
        }
    }
}

#[test]
fn the_middle_of_a_constant_is_the_constant() {
    assert_eq!(Constant(4.5).about(), 4.5);
}

/// The mean of each distribution by its formula.
#[test]
fn the_middle_of_a_distribution_is_its_mean() {
    let pi = std::f64::consts::PI;
    let cases = [
        (Uniform { min: 10.0, max: 30.0 }, 20.0),
        (Triangular { min: 5.0, mode: 20.0, max: 65.0 }, 30.0),
        (Normal { mean: 20.0, deviation: 4.0 }, 20.0),
        (Normal { mean: -3.0, deviation: 4.0 }, -3.0),
        (LogNormal { mean: 20.0, deviation: 4.0 }, 20.0),
        (Exponential { mean: 20.0 }, 20.0),
        (Erlang { mean: 20.0, k: 4 }, 20.0),
        (Gamma { shape: 2.5, scale: 8.0 }, 20.0),
        (Beta { shape: 2.0, scale: 6.0 }, 0.25),
        // scale * (1 / shape)!, where (1/2)! is half the root of pi.
        (Weibull { shape: 1.0, scale: 20.0 }, 20.0),
        (Weibull { shape: 2.0, scale: 20.0 }, 10.0 * pi.sqrt()),
        (Weibull { shape: 0.2, scale: 1.0 }, 120.0),
        (Weibull { shape: 0.05, scale: 1.0 }, 2_432_902_008_176_640_000.0),
        (Poisson { mean: 3.5 }, 3.5),
        (Binomial { trials: 20, probability: 0.25 }, 5.0),
    ];
    for (distribution, mean) in cases {
        let about = distribution.about();
        assert!((about / mean - 1.0).abs() < 1e-9, "{distribution:?}: {about}");
    }
}

#[test]
fn the_middle_of_points_goes_by_their_shares_and_by_the_lines_between_them() {
    let points = |between| {
        let points = [(10.0, 0.2), (30.0, 0.3), (20.0, 0.5)].map(|(value, share)| Point { share, value }).to_vec();
        Points { points, between }
    };
    assert!((points(false).about() - 21.0).abs() < 1e-12);
    assert!((points(true).about() - 17.0).abs() < 1e-12);
}

#[test]
fn the_middle_of_a_truncated_normal_is_within_its_limits() {
    let about = |mean: f64| TruncatedNormal { mean, deviation: 3.0, min: 5.0, max: 30.0 }.about();
    assert_eq!([about(1.0), about(12.5), about(40.0)], [5.0, 12.5, 30.0]);
}
