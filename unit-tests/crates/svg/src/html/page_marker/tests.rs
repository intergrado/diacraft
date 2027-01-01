use super::*;

/// The box of a shape 1 by 0.75 in whose pin is at (3.5, 8) in.
fn box_of(width: f64, height: f64) -> Rect {
    Rect::new(3.5 - width / 2.0, 8.0 - height / 2.0, 3.5 + width / 2.0, 8.0 + height / 2.0)
}

fn marker(around: Rect) -> PageMarker {
    PageMarker::new(7, around)
}

#[test]
fn the_square_stands_in_the_lower_right_corner_of_a_box_that_holds_it_and_right_of_one_that_does_not() {
    for (width, height, inside) in [(1.0, 0.75, true), (0.5, 0.3, true), (0.49, 0.75, false), (1.0, 0.29, false)] {
        let around = box_of(width, height);
        let square = marker(around).square();
        let left = if inside { around.x1 - 0.2 } else { around.x1 + 0.05 };
        assert!((square.x0 - left).abs() < 1e-12 && (square.y0 - around.y0 - 0.05).abs() < 1e-12, "{width} by {height}: {square:?}");
        assert!((square.width() - 0.15).abs() < 1e-12 && (square.height() - 0.15).abs() < 1e-12, "{square:?}");
    }
}

#[test]
fn the_link_names_the_page_and_holds_a_figure_of_the_square_in_output_units() {
    let to_px = Affine::new([96.0, 0.0, 0.0, -96.0, 0.0, 96.0 * 11.0]);
    let element = marker(box_of(1.0, 0.75)).element("Two", to_px).unwrap();
    assert!(
        element.starts_with("<a href=\"#page-7\" aria-label=\"Open page &quot;Two&quot;\">\n<title>Open page &quot;Two&quot;</title>\n"),
        "{element}"
    );
    assert!(element.contains("<rect x=\"364.8\" y=\"304.8\" width=\"14.4\" height=\"14.4\""), "{element}");
    assert!(element.contains("<path d=\"M") && element.ends_with("</a>\n"), "{element}");
}

#[test]
fn a_name_is_escaped_and_a_box_that_is_no_number_gives_no_link() {
    let to_px = Affine::scale(96.0);
    let element = PageMarker::new(2, box_of(1.0, 0.75)).element("<i>&", to_px).unwrap();
    assert!(element.contains("&lt;i&gt;&amp;") && !element.contains("<i>"), "{element}");
    assert_eq!(marker(Rect::new(f64::NAN, 0.0, 1.0, 1.0)).element("Two", to_px), None);
}
