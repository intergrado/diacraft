use super::*;

#[test]
fn a_number_has_the_digits_a_person_wrote() {
    for (number, whole, fraction) in [(0.0, 0, ""), (12.5, 12, "5"), (0.07, 0, "07"), (3e20, 300_000_000_000_000_000_000, ""), (1e-9, 0, "000000001")]
    {
        assert_eq!(Decimal::of(number).unwrap().parts(), (whole, fraction.to_owned()), "{number}");
        assert_eq!(Decimal::of(number).unwrap().number(), number);
    }
    for number in [-1.0, f64::NAN, f64::INFINITY, 1e300] {
        assert_eq!(Decimal::of(number), None, "{number}");
    }
}

#[test]
fn a_very_small_number_keeps_its_digits_after_the_point() {
    let (whole, fraction) = Decimal::of(1.25e-50).unwrap().parts();
    assert_eq!((whole, fraction.len()), (0, 52));
    assert!(fraction.ends_with("0125"));
}

#[test]
fn a_product_is_exact_or_none() {
    assert_eq!(Decimal::of(0.07).unwrap().times(60).unwrap().parts(), (4, "2".to_owned()));
    assert_eq!(Decimal::of(1e37).unwrap().times(1_000), None);
}
