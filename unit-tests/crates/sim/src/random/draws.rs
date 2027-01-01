//! Every distribution, drawn: the same bits on every machine, the right mean and spread, nothing outside its limits, and few tries.

use crate::random::stream::Stream;
use crate::random::{TRIES, drawn, kept};
use crate::tally::steps_of;
use crate::{Distribution, Point};
use Distribution::{
    Beta, Binomial, Constant, Erlang, Exponential, Gamma, LogNormal, Normal, Points, Poisson, Triangular, TruncatedNormal, Uniform, Weibull,
};
use diacraft_testkit_base::rng::SplitMix;

/// How many values the tests of the shape draw.
const MANY: u32 = 100_000;

/// The positive numbers of the hostile scenarios, from the smallest there is to the largest.
const EDGES: [f64; 11] = [5e-324, f64::MIN_POSITIVE, 1e-300, 1e-9, 0.001, 1.0, 7.0, 1e6, 1e16, 1e300, f64::MAX];

/// What a distribution draws on average, how far from it, and the share of its values up to one of them: for most its median.
struct Shape {
    draws: Distribution,
    mean: f64,
    deviation: f64,
    up_to: (f64, f64),
}

/// The times of every element with the seed 42.
fn stream() -> Stream {
    Stream::new(42, 1)
}

/// The points.
fn points(between: bool) -> Distribution {
    let points = [(10.0, 0.2), (30.0, 0.3), (20.0, 0.5)].map(|(value, share)| Point { share, value }).to_vec();
    Points { points, between }
}

fn truncated(min: f64, max: f64) -> Distribution {
    TruncatedNormal { mean: 0.0, deviation: 1.0, min, max }
}

/// The first five draws of each distribution with the seed 42, as the bits of their floats: an ordinary one and an extreme one of each, and each
/// way of the methods that have several. A build that draws others changes people's results.
#[expect(clippy::too_many_lines, reason = "a table of test cases")]
fn pinned() -> Vec<(Distribution, [u64; 5])> {
    vec![
        (Constant(4.5), [0x4012_0000_0000_0000, 0x4012_0000_0000_0000, 0x4012_0000_0000_0000, 0x4012_0000_0000_0000, 0x4012_0000_0000_0000]),
        (Constant(1e300), [0x7e37_e43c_8800_759c, 0x7e37_e43c_8800_759c, 0x7e37_e43c_8800_759c, 0x7e37_e43c_8800_759c, 0x7e37_e43c_8800_759c]),
        (
            Uniform { min: 10.0, max: 30.0 },
            [0x4035_8ae2_528e_a2b2, 0x4028_3151_c2ae_5604, 0x4031_765a_1ee9_ee56, 0x4034_1df6_b784_cff8, 0x4037_631e_3354_1f13],
        ),
        (
            Uniform { min: f64::MIN, max: f64::MAX },
            [0x7fc3_be84_20bb_55b4, 0xffe9_4ab0_621c_432b, 0xffd0_3dbf_3a26_d774, 0x7f87_f892_d0a6_5f40, 0x7fd5_ad8e_154d_93aa],
        ),
        (
            Triangular { min: 5.0, mode: 20.0, max: 60.0 },
            [0x403d_7fb1_4ded_0800, 0x402c_9925_3700_3584, 0x4036_dcf7_69f8_7d2c, 0x403b_0746_a9e0_7066, 0x4040_83c5_3652_cff0],
        ),
        (
            Triangular { min: f64::MIN, mode: 1.0, max: f64::MAX },
            [0x7fb4_9217_a978_7e40, 0xffe1_593d_0f27_897e, 0xffc1_6d77_f88b_33e4, 0x7f78_0aa2_c85b_e280, 0x7fc7_e94e_e2bc_7c00],
        ),
        (
            Normal { mean: 20.0, deviation: 4.0 },
            [0x4034_b68f_bbe8_4cbc, 0x4025_4a60_1eb2_fd9e, 0x4037_ae19_8ab2_19a5, 0x403b_493e_d74f_5c95, 0x4035_e95e_cb17_7ea7],
        ),
        (
            Normal { mean: -1e300, deviation: 1e300 },
            [0xfe33_a1d1_4406_d4c5, 0xfe53_f10b_8324_ae80, 0xfdfe_92e4_9ffc_9630, 0x7e33_a0aa_0e62_56d4, 0xfe28_f290_dee8_d930],
        ),
        (
            LogNormal { mean: 20.0, deviation: 5.0 },
            [0x4034_4607_0ee6_f174, 0x4025_d167_bd35_a863, 0x4038_55f5_bfc1_1752, 0x403e_6251_8662_b931, 0x4035_d362_3d97_68a9],
        ),
        (
            LogNormal { mean: 0.001, deviation: 1e6 },
            [0x3d8b_b7bf_18a6_dbad, 0x3c15_5680_2ae6_5106, 0x3df9_ab28_7b4d_ecf0, 0x3e80_9f69_7532_ac2e, 0x3db7_d81e_eae7_ac3c],
        ),
        (
            Exponential { mean: 20.0 },
            [0x4031_36af_3016_1e59, 0x4001_b75a_41f8_6e24, 0x4022_ae02_974d_f422, 0x402c_3263_9757_6adf, 0x4036_226a_af8f_1980],
        ),
        (
            Exponential { mean: 1e300 },
            [0x7e34_9020_2a59_089d, 0x7e05_29d4_6f55_55d0, 0x7e26_507b_3afd_fd34, 0x7e30_d776_5a25_250f, 0x7e3a_70f9_3b13_bc8f],
        ),
        (
            Weibull { shape: 1.5, scale: 20.0 },
            [0x4032_18ab_4a4c_f41a, 0x4012_7269_e319_f8a9, 0x4028_13ae_e9f4_1848, 0x402f_aebb_fbab_6eff, 0x4035_6616_7f45_f070],
        ),
        (
            Weibull { shape: 0.001, scale: 1.0 },
            [0x3267_6bd3_636c_cc91, 0x0000_0000_0000_0000, 0x0000_0000_0000_0000, 0x2067_2701_7a61_4977, 0x4913_9a02_876e_82cf],
        ),
        (
            TruncatedNormal { mean: 12.5, deviation: 3.0, min: 5.0, max: 30.0 },
            [0x402a_11d7_99dc_731a, 0x4015_ef90_2e0c_7c6d, 0x402e_8526_500b_2677, 0x4031_f6ef_217b_8570, 0x402b_de0e_30a3_3dfb],
        ),
        (
            TruncatedNormal { mean: 20.0, deviation: 8.0, min: 15.0, max: 30.0 },
            [0x4037_a829_bdea_fa06, 0x4034_98c3_972f_72c0, 0x4039_0a56_a67f_174e, 0x4038_42da_918c_6750, 0x403c_8a3e_97c3_797e],
        ),
        (truncated(12.0, 13.0), [0x4028_2478_889c_63be, 0x4028_13c9_df41_b873, 0x4028_2ee5_8e0c_2c11, 0x4028_28b6_842f_8c24, 0x4028_62b7_6ea7_f361]),
        (
            truncated(-12.05, -12.0),
            [0xc028_0ec6_4069_ac56, 0xc028_098d_4027_91d5, 0xc028_0fce_41d2_db25, 0xc028_171b_b954_ee0a, 0xc028_0fb8_f09e_1fb4],
        ),
        (
            truncated(999_999.0, f64::MAX),
            [0x412e_847e_0000_1ce1, 0x412e_847e_0000_0fab, 0x412e_847e_0000_2523, 0x412e_847e_0000_203d, 0x412e_847e_0000_4e2b],
        ),
        (
            Gamma { shape: 2.5, scale: 8.0 },
            [0x4033_84c5_2505_64cb, 0x4032_3175_d43a_dd9d, 0x4048_6c7c_e1a2_2684, 0x4014_b985_193c_a975, 0x4030_1395_3887_e661],
        ),
        (
            Gamma { shape: 0.001, scale: 1.0 },
            [0x0276_c574_f60d_1075, 0x0f5b_2ce6_3553_8447, 0x0000_0000_0000_0000, 0x0000_0000_0000_0000, 0x0b70_8a3d_4fd5_4594],
        ),
        (
            Gamma { shape: 1e16, scale: 1.0 },
            [0x4341_c379_3868_84d5, 0x4341_c379_3817_505b, 0x4341_c379_3d4e_3758, 0x4341_c379_3384_13f3, 0x4341_c379_378d_04cd],
        ),
        (
            Erlang { mean: 20.0, k: 4 },
            [0x4034_1802_2223_07b8, 0x4033_07a3_b780_bdae, 0x4044_f19c_4083_c44a, 0x401e_5b12_bc8f_7578, 0x4031_4e37_d39b_680e],
        ),
        (
            Erlang { mean: 20.0, k: 1_000 },
            [0x4034_1b35_535f_13ef, 0x4034_09ee_c12b_46bc, 0x4035_2add_4241_f323, 0x4033_150b_7fd4_291c, 0x4033_ec99_bfb5_35ad],
        ),
        (
            Beta { shape: 2.0, scale: 5.0 },
            [0x3fd2_2326_24c7_5633, 0x3fe6_b6f1_ba3e_1419, 0x3fd0_eb1d_7d76_a531, 0x3fc0_465c_8c70_ba81, 0x3fd0_eaed_a934_0736],
        ),
        (
            Beta { shape: 0.001, scale: 0.001 },
            [0x330a_d065_5a43_f556, 0x3ff0_0000_0000_0000, 0x0000_0000_0000_0000, 0x3b41_fdea_a9ca_01c6, 0x2cb4_d0ce_bd2f_2d3a],
        ),
        (Poisson { mean: 3.5 }, [0x4000_0000_0000_0000, 0x4018_0000_0000_0000, 0x4000_0000_0000_0000, 0x0000_0000_0000_0000, 0x3ff0_0000_0000_0000]),
        (
            Poisson { mean: 1_000_000.0 },
            [0x412e_81d0_0000_0000, 0x412e_89d4_0000_0000, 0x412e_80ba_0000_0000, 0x412e_734e_0000_0000, 0x412e_7f46_0000_0000],
        ),
        (
            Binomial { trials: 20, probability: 0.3 },
            [0x4020_0000_0000_0000, 0x4018_0000_0000_0000, 0x4020_0000_0000_0000, 0x401c_0000_0000_0000, 0x4018_0000_0000_0000],
        ),
        (
            Binomial { trials: 1_000_000, probability: 0.3 },
            [0x4112_46fc_0000_0000, 0x4112_4c18_0000_0000, 0x4112_510c_0000_0000, 0x4112_54b4_0000_0000, 0x4112_51d8_0000_0000],
        ),
        (points(true), [0x4031_8ae2_528e_a2b2, 0x4024_0000_0000_0000, 0x402a_ecb4_3dd3_dcac, 0x4030_1df6_b784_cff7, 0x4033_631e_3354_1f13]),
        (points(false), [0x4034_0000_0000_0000, 0x4024_0000_0000_0000, 0x4034_0000_0000_0000, 0x4034_0000_0000_0000, 0x4034_0000_0000_0000]),
    ]
}

#[test]
fn every_machine_draws_the_same_bits() {
    let mut wrong = Vec::new();
    for (row, (distribution, wanted)) in pinned().into_iter().enumerate() {
        let mut stream = stream();
        let bits = [(); 5].map(|()| drawn(&mut stream, &distribution).to_bits());
        if bits != wanted {
            wrong.push(format!("row {row} {distribution:?}: {}", bits.map(|bits| format!("{bits:#018x}")).join(", ")));
        }
    }
    assert!(wrong.is_empty(), "these draws are not the pinned ones:\n{}", wrong.join("\n"));
}

/// Asserts that many draws have the shape: the mean and the deviation within five standard errors, the share up to the value within 1 %.
fn holds(shape: &Shape) {
    let mut stream = stream();
    let count = f64::from(MANY);
    let values: Vec<f64> = (0..MANY).map(|_| drawn(&mut stream, &shape.draws)).collect();
    let mean = values.iter().sum::<f64>() / count;
    let power = |exponent: i32| values.iter().map(|value| (value - mean).powi(exponent)).sum::<f64>() / count;
    let (deviation, fourth) = (power(2).sqrt(), power(4) / power(2).powi(2));
    let error_of_mean = shape.deviation / count.sqrt();
    let error_of_deviation = shape.deviation * ((fourth - 1.0) / (4.0 * count)).sqrt();
    let draws = &shape.draws;
    assert!((mean - shape.mean).abs() < 5.0 * error_of_mean, "{draws:?}: the mean is {mean}, not {}", shape.mean);
    assert!((deviation - shape.deviation).abs() < 5.0 * error_of_deviation, "{draws:?}: the deviation is {deviation}, not {}", shape.deviation);
    let (value, wanted) = shape.up_to;
    let share = f64::from(u32::try_from(values.iter().filter(|drawn| **drawn <= value).count()).unwrap()) / count;
    assert!((share - wanted).abs() < 0.01, "{draws:?}: {share} of the draws are up to {value}, not {wanted}");
}

#[test]
fn draws_by_a_formula_have_their_shape() {
    let ln2 = std::f64::consts::LN_2;
    let shapes = [
        // The deviation is the width by the root of 12.
        Shape { draws: Uniform { min: 10.0, max: 30.0 }, mean: 20.0, deviation: 20.0 / 12.0_f64.sqrt(), up_to: (20.0, 0.5) },
        // (a + b + c) / 3; the root of (a² + b² + c² - ab - ac - bc) / 18. The median is as far from the end that lies farther from the mode as the
        // root of half the width times the way from the mode to that end.
        Shape {
            draws: Triangular { min: 5.0, mode: 20.0, max: 60.0 },
            mean: 85.0 / 3.0,
            deviation: (2_425.0_f64 / 18.0).sqrt(),
            up_to: (60.0 - 1_100.0_f64.sqrt(), 0.5),
        },
        Shape {
            draws: Triangular { min: 5.0, mode: 50.0, max: 60.0 },
            mean: 115.0 / 3.0,
            deviation: (2_575.0_f64 / 18.0).sqrt(),
            up_to: (5.0 + 1_237.5_f64.sqrt(), 0.5),
        },
        Shape { draws: Exponential { mean: 20.0 }, mean: 20.0, deviation: 20.0, up_to: (20.0 * ln2, 0.5) },
        // scale (1/k)!; scale times the root of (2/k)! - (1/k)!²; scale (ln 2)^(1/k). The shape 2 has the factorials 1 and half the root of pi.
        Shape {
            draws: Weibull { shape: 2.0, scale: 20.0 },
            mean: 10.0 * std::f64::consts::PI.sqrt(),
            deviation: 20.0 * (1.0 - std::f64::consts::FRAC_PI_4).sqrt(),
            up_to: (20.0 * ln2.sqrt(), 0.5),
        },
        // The mean and the squares add up along the lines: 0.2 at 10, 0.5 from 10 to 20, 0.3 from 20 to 30. A line of 10 has the variance 100 / 12.
        Shape {
            draws: points(true),
            mean: 17.0,
            deviation: (0.2 * 100.0 + 0.5 * (225.0 + 100.0 / 12.0) + 0.3 * (625.0 + 100.0 / 12.0) - 289.0_f64).sqrt(),
            up_to: (16.0, 0.5),
        },
        Shape { draws: points(false), mean: 21.0, deviation: 7.0, up_to: (20.0, 0.7) },
    ];
    shapes.iter().for_each(holds);
}

#[test]
fn normal_draws_have_their_shape() {
    let shapes = [
        Shape { draws: Normal { mean: 20.0, deviation: 4.0 }, mean: 20.0, deviation: 4.0, up_to: (20.0, 0.5) },
        // The median is the mean by the root of 1 + (deviation / mean)².
        Shape { draws: LogNormal { mean: 20.0, deviation: 10.0 }, mean: 20.0, deviation: 10.0, up_to: (20.0 / 1.25_f64.sqrt(), 0.5) },
    ];
    shapes.iter().for_each(holds);
}

/// The figures are integrals of the normal density between the limits, worked out by Simpson's rule: the mean, the deviation and the median.
#[test]
fn truncated_normal_draws_have_their_shape() {
    let of = |mean, deviation, min, max| TruncatedNormal { mean, deviation, min, max };
    let shapes = [
        // Limits far apart around the mean, and close together around it.
        (of(20.0, 8.0, 5.0, 60.0), 20.567_529_301_501_406, 7.427_267_081_861_394, 20.304_840_400_321_257),
        (of(20.0, 8.0, 15.0, 30.0), 21.852_578_717_934_993, 4.052_680_060_519_538, 21.618_583_751_875_423),
        // Limits to one side of it, open or far apart, close together, and on the left.
        (of(0.0, 1.0, 2.0, 99.0), 2.373_215_532_822_81, 0.338_051_919_701_901_24, 2.277_604_838_809_461),
        (of(0.0, 1.0, 2.0, 2.25), 2.114_006_738_944_546_3, 0.071_590_768_636_357_42, 2.108_652_304_196_066_8),
        (of(50.0, 10.0, 0.0, 30.0), 26.268_199_150_468_625, 3.379_059_070_656_937_4, 27.223_999_680_306_37),
        (of(0.0, 1.0, 12.0, 13.0), 12.082_210_753_093_124, 0.081_653_711_376_332_04, 12.057_234_273_343_93),
    ];
    for (draws, mean, deviation, median) in shapes {
        holds(&Shape { draws, mean, deviation, up_to: (median, 0.5) });
    }
}

/// Gamma: shape times scale, and the root of the shape times scale. Beta: a / (a + b), and the root of ab / ((a + b)² (a + b + 1)). Each median
/// solves the integral of the density.
#[test]
fn gamma_and_beta_draws_have_their_shape() {
    let shapes = [
        Shape { draws: Gamma { shape: 2.5, scale: 8.0 }, mean: 20.0, deviation: 8.0 * 2.5_f64.sqrt(), up_to: (17.405_840_764_382_113, 0.5) },
        Shape { draws: Gamma { shape: 0.4, scale: 8.0 }, mean: 3.2, deviation: 8.0 * 0.4_f64.sqrt(), up_to: (1.160_625_133_147_482_8, 0.5) },
        Shape { draws: Gamma { shape: 1_000.0, scale: 1.0 }, mean: 1_000.0, deviation: 1_000.0_f64.sqrt(), up_to: (999.666_686_426_949_1, 0.5) },
        Shape { draws: Erlang { mean: 20.0, k: 4 }, mean: 20.0, deviation: 10.0, up_to: (18.360_303_744_254_484, 0.5) },
        Shape {
            draws: Beta { shape: 2.0, scale: 5.0 },
            mean: 2.0 / 7.0,
            deviation: (10.0_f64 / 392.0).sqrt(),
            up_to: (0.264_449_983_295_659_94, 0.5),
        },
        Shape { draws: Beta { shape: 0.5, scale: 0.5 }, mean: 0.5, deviation: 0.125_f64.sqrt(), up_to: (0.5, 0.5) },
        // Nearly every value is 0 or 1, and 1 with the chance 0.001 / 0.004.
        Shape { draws: Beta { shape: 0.001, scale: 0.003 }, mean: 0.25, deviation: (0.187_5_f64 / 1.004).sqrt(), up_to: (0.5, 0.75) },
    ];
    shapes.iter().for_each(holds);
}

/// Poisson: the mean, its root, and the sum of m^i e^-m / i! up to the mean. Binomial: np, the root of np (1 - p), and the sum of its terms up to np.
#[test]
fn whole_numbers_have_their_shape() {
    let shapes = [
        Shape { draws: Poisson { mean: 3.5 }, mean: 3.5, deviation: 3.5_f64.sqrt(), up_to: (4.0, 0.725_445) },
        Shape { draws: Poisson { mean: 200.0 }, mean: 200.0, deviation: 200.0_f64.sqrt(), up_to: (200.0, 0.518_794) },
        Shape { draws: Poisson { mean: 1e6 }, mean: 1e6, deviation: 1_000.0, up_to: (1e6, 0.500_266) },
        Shape { draws: Binomial { trials: 20, probability: 0.3 }, mean: 6.0, deviation: 4.2_f64.sqrt(), up_to: (6.0, 0.608_010) },
        Shape { draws: Binomial { trials: 1_000, probability: 0.3 }, mean: 300.0, deviation: 210.0_f64.sqrt(), up_to: (300.0, 0.515_594) },
        Shape { draws: Binomial { trials: 1_000_000, probability: 0.5 }, mean: 5e5, deviation: 500.0, up_to: (5e5, 0.500_399) },
    ];
    shapes.iter().for_each(holds);
}

/// The least and the most that a distribution may draw.
fn limits(distribution: &Distribution) -> (f64, f64) {
    match *distribution {
        Constant(value) => (value, value),
        Uniform { min, max } | Triangular { min, max, .. } | TruncatedNormal { min, max, .. } => (min, max),
        Normal { .. } => (f64::MIN, f64::MAX),
        Beta { .. } => (0.0, 1.0),
        Binomial { trials, .. } => (0.0, f64::from(trials)),
        Points { ref points, .. } => {
            let values = || points.iter().map(|point| point.value);
            (values().fold(f64::MAX, f64::min), values().fold(f64::MIN, f64::max))
        }
        LogNormal { .. } | Exponential { .. } | Erlang { .. } | Gamma { .. } | Weibull { .. } | Poisson { .. } => (0.0, f64::MAX),
    }
}

/// Draws from `distribution` when it has no fault, and says whether it has none. Each draw is a number within the limits, and the middle is a number.
fn stays_within(stream: &mut Stream, distribution: &Distribution) -> bool {
    if distribution.fault().is_some() {
        return false;
    }
    let (least, most) = limits(distribution);
    assert!(distribution.about().is_finite(), "{distribution:?}: about {}", distribution.about());
    for _ in 0..3 {
        let value = drawn(stream, distribution);
        assert!((least..=most).contains(&value), "{distribution:?}: {value}");
        assert!(distribution.most().is_none_or(|most| value <= most), "{distribution:?}: {value}");
        assert!(!matches!(distribution, Poisson { .. } | Binomial { .. }) || value.fract() == 0.0, "{distribution:?}: {value}");
    }
    true
}

/// Every distribution of up to three numbers that can be made from `a`, `b` and `c`.
fn made_of(a: f64, b: f64, c: f64) -> [Distribution; 13] {
    let trials = u32::try_from(SplitMix(a.to_bits()).below(1_000_001)).unwrap();
    let share = b.abs().min(1.0);
    let pair = [Point { share, value: a }, Point { share: 1.0 - share, value: c }].to_vec();
    [
        Uniform { min: a, max: b },
        Triangular { min: a, mode: b, max: c },
        Normal { mean: a, deviation: b },
        LogNormal { mean: a, deviation: b },
        Exponential { mean: a },
        Erlang { mean: a, k: trials % 1_000 + 1 },
        Gamma { shape: a, scale: b },
        Beta { shape: a, scale: b },
        Weibull { shape: a, scale: b },
        Poisson { mean: a },
        Binomial { trials, probability: share },
        Points { points: pair.clone(), between: true },
        Points { points: pair, between: false },
    ]
}

/// The edges, their negatives and 0.
fn signed_edges() -> Vec<f64> {
    EDGES.iter().flat_map(|edge| [*edge, -edge]).chain([0.0]).collect()
}

#[test]
fn no_numbers_at_the_edges_draw_outside_the_limits() {
    let (mut stream, edges, mut sound) = (stream(), signed_edges(), 0);
    for a in &edges {
        for b in &edges {
            for c in &edges {
                sound += made_of(*a, *b, *c).iter().filter(|distribution| stays_within(&mut stream, distribution)).count();
            }
        }
    }
    assert!(sound > 50_000, "{sound} distributions without a fault");
}

#[test]
fn no_truncated_normal_at_the_edges_draws_outside_its_limits() {
    let (mut stream, edges, mut sound) = (stream(), signed_edges(), 0);
    for mean in &edges {
        for deviation in EDGES.iter().chain(&[0.0]) {
            for min in &edges {
                for max in &edges {
                    let distribution = TruncatedNormal { mean: *mean, deviation: *deviation, min: *min, max: *max };
                    sound += usize::from(stays_within(&mut stream, &distribution));
                }
            }
        }
    }
    assert!(sound > 50_000, "{sound} distributions without a fault");
}

/// The cases are fixed: any 64 bits as a float, or a number of an ordinary size.
#[test]
fn no_numbers_at_all_draw_outside_the_limits() {
    let (mut stream, mut numbers, mut sound) = (stream(), SplitMix(42), 0);
    let mut number = || {
        let word = numbers.next();
        if word % 3 == 0 { f64::from_bits(numbers.next()) } else { f64::from(u32::try_from(word >> 32).unwrap()) / 1e7 - 200.0 }
    };
    for _ in 0..20_000 {
        let (a, b, c, d) = (number(), number(), number(), number());
        sound += made_of(a, b, c).iter().filter(|distribution| stays_within(&mut stream, distribution)).count();
        let truncated = TruncatedNormal { mean: a, deviation: b.abs(), min: c.min(d), max: c.max(d) };
        sound += usize::from(stays_within(&mut stream, &truncated));
    }
    assert!(sound > 50_000, "{sound} distributions without a fault");
}

/// The hardest numbers of each method that refuses values. A beta draw has two such methods in it.
#[test]
fn a_method_that_refuses_values_keeps_a_third_of_them() {
    let gammas = [5e-324, 0.001, 0.999, 1.0, 1.5, 1e6, 1e16, 1e30, 1e300, f64::MAX].map(|shape| Gamma { shape, scale: 1.0 });
    let limits = [
        (0.0, 2.5),
        (0.0, 2.500_001),
        (-1.25, 1.25),
        (1e-9, 0.99),
        (1e-9, 1.01),
        (0.001, f64::MAX),
        (12.0, 13.0),
        (-13.0, -12.0),
        (999_999.0, 1e6),
        (999_999.0, f64::MAX),
    ];
    let mut single = vec![Normal { mean: 0.0, deviation: 1.0 }, LogNormal { mean: 0.001, deviation: 1e6 }];
    single.extend(gammas);
    single.extend(limits.map(|(min, max)| truncated(min, max)));
    let double = [Beta { shape: 0.001, scale: 0.001 }, Beta { shape: 1.0, scale: 1e300 }];
    let cases = single.into_iter().map(|draws| (draws, 1_u64)).chain(double.map(|draws| (draws, 2)));
    for (distribution, methods) in cases {
        let mut stream = stream();
        let tries = steps_of(|| (0..10_000).for_each(|_| assert!(drawn(&mut stream, &distribution).is_finite())));
        assert!((10_000 * methods..30_000 * methods).contains(&tries), "{distribution:?}: {tries} tries for 10,000 draws");
    }
}

#[test]
fn a_method_that_refuses_everything_ends_with_the_value_nearest_the_mean() {
    let mut value = 0.0;
    let tries = steps_of(|| value = kept(7.0, || None));
    assert_eq!((value, tries), (7.0, u64::from(TRIES)));
    assert_eq!(TRIES, 256);
    let mut left = TRIES;
    let last = kept(7.0, || {
        left -= 1;
        (left == 0).then_some(1.0)
    });
    assert_eq!(last, 1.0);
}
