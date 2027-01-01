use diacraft_engine::draw::pen::{Settings, Tool, outline};

use super::{TOLERANCE_POINTS, freeform_tolerance_points};

#[test]
fn the_freeform_tolerance_is_three_points_at_five_and_grows_a_step_at_a_time() {
    let expected = [
        0.75,
        0.9896309330796706,
        1.305825844944186,
        1.7230475324955523,
        2.273574849765597,
        3.0,
        3.9585237323186826,
        5.223303379776745,
        6.892190129982211,
        9.09429939906239,
        12.0,
    ];
    for (step, want) in expected.into_iter().enumerate() {
        let step = u8::try_from(step).unwrap();
        let got = freeform_tolerance_points(step);
        assert!(got.is_finite() && got > 0.0, "step {step}: {got}");
        assert!((got - want).abs() <= 1.0e-12 * want.max(1.0), "step {step}: {got}, want {want}");
    }
    assert_eq!(freeform_tolerance_points(0), 0.75);
    assert_eq!(freeform_tolerance_points(5), TOLERANCE_POINTS);
    assert_eq!(freeform_tolerance_points(5).to_bits(), TOLERANCE_POINTS.to_bits());
    assert_eq!(freeform_tolerance_points(10), 12.0);
}

#[test]
fn the_same_wavy_stroke_at_five_is_the_curve_of_the_base_to_the_last_bit() {
    let wave: Vec<(f64, f64)> = (0..=80_u32)
        .map(|i| {
            let along = f64::from(i) * 0.075;
            (2.0 + along, 4.0 + 0.12 * (along * std::f64::consts::TAU / 0.6).sin())
        })
        .collect();
    let scale = 96.0;
    let base = (TOLERANCE_POINTS / scale).clamp(0.002, 0.5);
    let at_five = (freeform_tolerance_points(5) / scale).clamp(0.002, 0.5);
    assert_eq!(at_five.to_bits(), base.to_bits());
    let settings = |tolerance| Settings { shift: false, tolerance, smoothing: 0.5 };
    assert_eq!(outline(Tool::Freeform, &wave, &settings(at_five)), outline(Tool::Freeform, &wave, &settings(base)));
}
