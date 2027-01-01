use super::*;
use crate::formatting::TextFormat;

fn sized(size: Option<f64>) -> Span {
    Span::new(0, 1, TextFormat { size, ..TextFormat::default() })
}

/// The largest letters of a paste make the box up to eight times as large, and letters smaller than a text box's, of no size and of a size that is no number leave it as it is.
#[test]
fn the_growth_of_a_box_is_from_1_to_8_times_for_letters_of_any_size() {
    for (sizes, wanted) in [
        (vec![], 1.0),
        (vec![None, Some(6.0), Some(f64::NAN)], 1.0),
        (vec![Some(12.0), Some(24.0), Some(18.0)], 2.0),
        (vec![Some(1.0e300)], 8.0),
        (vec![Some(f64::INFINITY)], 8.0),
        (vec![Some(-5.0)], 1.0),
    ] {
        let spans: Vec<Span> = sizes.iter().copied().map(sized).collect();
        assert!((growth(&spans) - wanted).abs() < 1.0e-12, "{sizes:?}: {}", growth(&spans));
    }
}

/// A box is as wide as its longest line up to eight inches, a longer line goes on in the next, and it is as high as its lines up to four fifths of the page.
#[test]
fn a_box_is_as_wide_as_its_longest_line_and_as_high_as_its_lines() {
    let near = |got: (f64, f64), wanted: (f64, f64)| (got.0 - wanted.0).abs() < 1.0e-9 && (got.1 - wanted.1).abs() < 1.0e-9;
    let twenty = "x".repeat(20);
    assert!(near(box_of(&twenty, 11.0, 8.5, 1.0), (20.0 * LETTER + MARGIN, crate::stencil::TEXT_BOX_HEIGHT.max(LINE + MARGIN))));
    let two = box_of(&"x".repeat(100), 11.0, 8.5, 1.0);
    assert!(near(two, (8.0, 2.0 * LINE + MARGIN)), "{two:?}");
    let many = box_of(&"x\n".repeat(500), 11.0, 8.5, 1.0);
    assert!(near(many, (1.0, 0.8 * 8.5)), "{many:?}");
    let small_page = box_of(&twenty, 0.5, 0.1, 8.0);
    assert!(near(small_page, (1.0, crate::stencil::TEXT_BOX_HEIGHT)), "{small_page:?}");
}
