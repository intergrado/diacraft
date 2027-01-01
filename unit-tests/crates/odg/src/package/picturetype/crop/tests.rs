use super::*;

/// The crop of the lengths given in centimeters.
fn cut(top: f64, right: f64, bottom: f64, left: f64) -> Crop {
    Crop { top: top * 10_000.0, right: right * 10_000.0, bottom: bottom * 10_000.0, left: left * 10_000.0 }
}

#[test]
fn the_attribute_reads_four_lengths_with_commas_or_blanks() {
    for said in ["rect(1cm, 2cm, 3cm, 4cm)", "rect(1cm 2cm 3cm 4cm)", " rect(10mm,2cm, 3cm ,4cm) "] {
        let Clip::Cut(crop) = Crop::parse(said) else { panic!("{said}") };
        let wanted = cut(1.0, 2.0, 3.0, 4.0);
        for (got, wanted) in [(crop.top, wanted.top), (crop.right, wanted.right), (crop.bottom, wanted.bottom), (crop.left, wanted.left)] {
            assert!((got - wanted).abs() < 1e-6, "{said}: {got}");
        }
    }
    for said in [
        "rect(1cm, 2cm, 3cm)",
        "rect(1cm, 2cm, 3cm, 4cm, 5cm)",
        "rect(1cm, 2cm, 3cm, thin)",
        "rect(1cm, 2cm, 3cm, +4cm)",
        "rect(1cm, 2cm, 3cm, 4cm",
        "rect()",
    ] {
        assert_eq!(Crop::parse(said), Clip::Nothing, "{said}");
    }
    for said in ["rect(1cm, 2cm, 3cm, -cm)", "rect(1cm, 2cm, 3cm, 4e3mm)", "rect(.cm, 2cm, 3cm, 4cm)"] {
        assert_eq!(Crop::parse(said), Clip::Unreadable, "{said}");
    }
}

/// The box made of a crop gives the crop back.
#[test]
fn the_shares_of_a_crop_and_the_crop_of_shares_are_each_others_inverse() {
    let size = [25_400, 12_700];
    for crop in [cut(0.1, 0.5, 0.2, 0.3), cut(-0.1, -0.5, -0.2, -0.3), cut(0.0, 1.0, 0.0, 0.0)] {
        let back = Crop::of_shares(crop.shares(size).unwrap(), size).unwrap();
        for (got, wanted) in [(back.top, crop.top), (back.right, crop.right), (back.bottom, crop.bottom), (back.left, crop.left)] {
            assert!((got - wanted).abs() < 1e-6, "{crop:?}: {back:?}");
        }
    }
}

#[test]
fn a_crop_that_leaves_nothing_and_a_box_of_no_width_give_none() {
    let size = [25_400, 12_700];
    assert_eq!(cut(0.0, 1.27, 0.0, 1.27).shares(size), None);
    assert_eq!(cut(1.0, 0.0, 1.0, 0.0).shares(size), None);
    assert_eq!(Crop::of_shares([0.0, 0.0, 1.0, 0.0], size), None);
    assert_eq!(Crop::of_shares([1.0, 0.0, -1.0, 0.0], size), None);
    assert_eq!(Crop::of_shares([f64::NAN, 0.0, 1.0, 0.0], size), None);
}
