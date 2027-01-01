use super::*;

/// The scaling of two sides that have no scale, whose ratios are `master` and `page`: the range of eight counts for them.
fn of(master: f64, page: f64) -> Scaling {
    Scaling::of(SheetScale::factor(master), SheetScale::factor(page))
}

/// The edge: 8 is within and a hair above it is, but the tolerance ends there.
#[test]
fn the_range_is_eight_either_way_with_a_hair_of_tolerance_at_the_edge() {
    for within in [1.0, 2.0, 5.0, 8.0, 8.0 * (1.0 + 1.0e-12), 1.0 / 8.0, 0.5, 0.125 * (1.0 - 1.0e-12), 8.000_000_000_000_002] {
        assert_eq!(class_of(within), Class::Within, "{within}");
    }
    for beyond in [8.34, 8.333_333, 9.0, 10.0, 100.0, 1.0e300, 1.0 / 8.34, 0.1, 0.02, 1.0e-300, f64::MIN_POSITIVE, 5.0e-324] {
        assert_eq!(class_of(beyond), Class::Beyond, "{beyond}");
    }
    // The tolerance is a relative 1E-9 and no more.
    assert_eq!(class_of(8.0 * (1.0 + 1.0e-8)), Class::Beyond);
    assert_eq!(class_of(1.0 / (8.0 * (1.0 + 1.0e-8))), Class::Beyond);
}

/// A ratio that is not a finite number above 0 is within, for the planner to say so in words; nothing divides by it.
#[test]
fn a_ratio_that_is_not_a_usable_number_is_within() {
    for ratio in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0, -100.0, f64::MIN] {
        assert_eq!(class_of(ratio), Class::Within, "{ratio}");
    }
}

/// A scale cell that is absent, 0, negative or not a number reads as one inch, each by itself.
#[test]
fn a_scale_cell_that_cannot_be_used_reads_as_one_inch_each_by_itself() {
    for bad in [None, Some(0.0), Some(-3.0), Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY), Some(-0.0)] {
        assert_eq!(usable_length(bad), 1.0, "{bad:?}");
    }
    assert_eq!(usable_length(Some(0.5)), 0.5);
    assert_eq!(scale_of(Some(0.0), Some(1.0)), 1.0, "a master page of PageScale 0 and DrawingScale 1 is at 1:1");
    assert_eq!(scale_of(None, None), 1.0);
    assert_eq!(scale_of(Some(2.0), Some(f64::NAN)), 2.0, "the cell that is usable counts");
    assert_eq!(scale_of(Some(1.0), Some(100.0)), 0.01);
}

/// The ratios of the vectors: V1 (5), V2 (10), V5 (8), V6 (8.33), V7 (1/9 and 1/8) and the unusable ones.
#[test]
fn the_ratios_of_the_vectors_are_worked_out_as_they_say() {
    let at = |paper: f64, drawing: f64| paper / drawing;
    let beyond = |master: f64, page: f64| of(master, page).beyond();
    assert!(!beyond(at(0.5, 12.0), at(1.0, 120.0)), "r = 5");
    assert!(beyond(at(0.5, 12.0), at(1.0, 240.0)), "r = 10");
    assert!(!beyond(at(1.0, 12.0), at(0.125, 12.0)), "r = 8");
    assert!(beyond(at(1.0, 12.0), at(0.393_701, 39.3701)), "r = 8.33");
    assert!(beyond(1.0, 9.0), "a page at 9:1");
    assert!(!beyond(1.0, 8.0), "a page at 8:1");
    assert_eq!(of(at(0.5, 12.0), at(1.0, 240.0)).factor().map(|r| (r * 1.0e9).round() / 1.0e9), Some(10.0));
}

/// A ratio that overflows, underflows or is not a number makes no scaling and says why; a size past the cap does too.
#[test]
fn a_ratio_or_a_size_that_is_not_usable_is_said_in_words() {
    for (master, page) in [(1.0e300, 1.0e-300), (1.0e-300, 1.0e300), (f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 1.0), (1.0, 0.0), (0.0, 1.0)] {
        let s = of(master, page);
        assert!(!s.beyond() && s.factor().is_none(), "{master}/{page}");
        assert!(s.note().is_some_and(|n| n.contains("not scaled") && n.contains("not a number")), "{master}/{page}: {:?}", s.note());
    }
    let big = of(1.0e300, 1.0);
    assert!(big.beyond() && big.note().is_none());
    assert_eq!(big.scale(1.0e10), None, "an infinite width is not written");
    assert_eq!(big.scale(1.0e-300).map(|n| (n - 1.0).abs() < 1.0e-12), Some(true), "a width that fits is");
    let down = big.too_big();
    assert!(!down.beyond() && down.note().is_some_and(|n| n.contains("1e300")), "{:?}", down.note());
    assert_eq!(down.scale(7.0), Some(7.0), "dropped as within: nothing is scaled");
    assert_eq!(of(100.0, 1.0).scale(2.0e5), None, "past the cap for a length");
}

/// No drop follows the page when asked not to (Change Shape's trial instance), and an unscaled scaling changes no value.
#[test]
fn no_scale_is_followed_when_none_is_asked() {
    let none = Scaling::none();
    assert!(!none.beyond() && none.factor().is_none() && none.note().is_none());
    assert_eq!(none.scale(123.456), Some(123.456));
    assert_eq!(none.scale(f64::INFINITY), Some(f64::INFINITY), "a value that is not scaled is passed on as it is: the caller's own checks refuse it");
}

/// Two scales keep the real size however far apart they are, and the range counts only where one side has none.
#[test]
fn two_scales_scale_nothing_however_far_apart_they_are() {
    let scaled = |ratio: f64| SheetScale { ratio, scaled: true };
    for (master, page) in [(0.002, 0.02), (0.02, 0.002), (1.0, 0.01), (0.01, 1.0), (1.0e-3, 1.0e3)] {
        let s = Scaling::of(scaled(master), scaled(page));
        assert!(!s.beyond() && s.factor().is_none() && s.note().is_none(), "{master}/{page}");
        assert!(Scaling::of(SheetScale::factor(master), scaled(page)).beyond(), "{master} without a scale on {page}");
        assert!(Scaling::of(scaled(master), SheetScale::factor(page)).beyond(), "{master} on {page} without a scale");
    }
}

/// A page whose sheet holds `cells`.
fn paged(cells: &[(&str, &str)]) -> Document {
    let page = cells.iter().fold(diacraft_testkit::build::PageBuilder::new(), |page, (name, value)| page.cell(name, value));
    diacraft_testkit::build::DocBuilder::new().page(1, page).build()
}

/// The units a structure made by code is sized by are 1 on a page of no scale, and the page's own on any other.
#[test]
fn a_page_of_no_scale_has_one_drawing_unit_to_the_inch_for_a_drop() {
    let page = |kind: &str| paged(&[("PageScale", "0.25"), ("DrawingScale", "12"), ("DrawingScaleType", kind)]);
    assert_eq!(drop_units(&page("0"), 1), 1.0);
    assert!((drop_units(&page("1"), 1) - 48.0).abs() < 1.0e-9);
    assert_eq!(drop_units(&page("1"), 7), 1.0, "a page that is not there");
}

/// A paste follows the same range between two pages, and says in its own words why it was left unscaled.
#[test]
fn a_paste_follows_the_range_between_two_pages_and_scales_all_of_its_shapes_or_none() {
    let plain = paged(&[]);
    let at = |drawing: &str| paged(&[("PageScale", "1"), ("DrawingScale", drawing), ("DrawingScaleType", "3")]);
    let of = |from: &Document, to: &Document, reach: f64| Scaling::of_paste((from, 1), (to, 1), reach);
    assert_eq!(of(&plain, &at("10"), 5.0).factor(), Some(10.0));
    assert_eq!(of(&at("10"), &plain, 5.0).factor(), Some(0.1));
    for within in ["1", "2", "8", "0.125"] {
        assert_eq!(of(&plain, &at(within), 5.0), Scaling { ratio: 1.0, beyond: false, note: None }, "{within}");
    }
    let far = of(&plain, &at("1000"), 1_001.0);
    assert!(!far.beyond(), "one length would pass the cap, so nothing is scaled");
    let words = far.note().unwrap();
    assert!(words.contains("pasted at their own size") && words.contains("copied from") && !words.contains("master"), "{words}");
    assert!(of(&plain, &at("1000"), 1_000.0).beyond());
}
