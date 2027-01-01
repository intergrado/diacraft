use kurbo::Rect;

use super::*;

#[test]
fn an_address_is_written_in_seven_bits() {
    assert_eq!(ascii("https://example.org/a?b=1&c=%41"), "https://example.org/a?b=1&c=%41");
    assert_eq!(ascii("https://exämple.org/é"), "https://ex%C3%A4mple.org/%C3%A9");
    assert_eq!(ascii("mailto:a b\u{7f}"), "mailto:a%20b%7F");
}

#[test]
fn a_rectangle_that_covers_nothing_is_no_link() {
    for nothing in
        [Rect::new(1.0, 1.0, 1.0, 2.0), Rect::new(1.0, 2.0, 3.0, 2.0), Rect::new(f64::NAN, 0.0, 1.0, 1.0), Rect::new(0.0, 0.0, f64::INFINITY, 1.0)]
    {
        assert!(boxed(&nothing).is_none(), "{nothing:?}");
    }
    let found = boxed(&Rect::new(1.0, 2.0, 3.0, 4.0)).expect("a box");
    assert_eq!((found.left(), found.top(), found.right(), found.bottom()), (72.0, 144.0, 216.0, 288.0), "in points");
}
