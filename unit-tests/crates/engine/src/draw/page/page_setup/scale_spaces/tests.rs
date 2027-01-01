use super::*;
use crate::draw::paper::SCALES;

/// How many drawing units a paper inch stands for on every scale of the lists, and on the least and the largest there may be.
fn ratios() -> Vec<f64> {
    let listed = SCALES.iter().map(|scale| scale.drawing.1.to_internal(scale.drawing.0) / scale.paper.1.to_internal(scale.paper.0));
    listed.chain([1.0e-3, 1.0, 1.0e6]).collect()
}

/// From every scale of the lists to every other and back, for every space in sixteenths of an inch up to 20 inches that a cell takes on the way.
#[test]
fn a_space_comes_back_from_every_scale_of_the_lists() {
    let ratios = ratios();
    let mut seen = 0;
    for old in &ratios {
        for new in &ratios {
            let (there, back) = (scale_factor(*old, *new), scale_factor(*new, *old));
            for sixteenths in 1..=320_u32 {
                let space = f64::from(sixteenths) / 16.0;
                let Some(scaled) = scaled_value(space, there) else {
                    assert!(space * new / old > MAX_COORD * 0.999_999, "{space} from {old} to {new} was refused");
                    continue;
                };
                assert!((scaled / space - new / old).abs() <= new / old * 1.0e-6, "{space} from {old} to {new}: {scaled}");
                let again = scaled_value(scaled, back).unwrap();
                assert!((again - space).abs() <= space * 1.0e-6, "{space} from {old} to {new} and back: {again}");
                seen += 1;
            }
        }
    }
    assert!(seen > 100_000, "{seen} spaces");
}

#[test]
fn a_number_that_is_no_scale_scales_nothing() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0, f64::MIN] {
        assert_eq!((scale_factor(bad, 48.0), scale_factor(48.0, bad)), (1.0, 1.0), "{bad}");
        assert_eq!(scaled_value(bad, 48.0), None, "{bad}");
    }
    assert_eq!(scale_factor(f64::MIN_POSITIVE, f64::MAX), 1.0, "a ratio past the largest number");
    assert_eq!(scale_factor(f64::MAX, f64::MIN_POSITIVE), 1.0, "and one that is nothing");
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
        assert_eq!(scaled_value(0.5, bad), None, "{bad}");
    }
    assert_eq!((scaled_value(0.5, 2.0 * MAX_COORD), scaled_value(0.5, 2.000_001 * MAX_COORD)), (Some(MAX_COORD), None), "the most a cell takes");
}
