use super::properties;
use crate::{Dress, Tint};

/// The properties in their order, the letters lower case, and two more digits for a transparency.
#[test]
fn the_properties_of_a_node_and_of_a_link() {
    let all = Dress {
        fill: Some(Tint::Color([0xAB, 0xCD, 0xEF, 0x80])),
        stroke: Some(Tint::Nothing),
        stroke_width: Some(1.0),
        is_dashed: true,
        color: Some([1, 2, 3, 255]),
        is_bold: true,
        is_italic: true,
    };
    let node = "fill:#abcdef80,stroke:none,stroke-width:1.33px,stroke-dasharray:5 5,color:#010203,font-weight:bold,font-style:italic";
    assert_eq!(properties(&all, true).as_deref(), Some(node));
    assert_eq!(properties(&all, false).as_deref(), Some("stroke:none,color:#010203,font-weight:bold,font-style:italic"));
    assert_eq!(properties(&Dress::default(), true), None);
    assert_eq!(properties(&Dress { fill: Some(Tint::Nothing), ..Dress::default() }, false), None);
}

#[test]
fn a_width_is_in_pixels_with_at_most_two_decimals_and_a_number_that_is_none_is_left_out() {
    for (points, written) in [(0.75, "1px"), (2.5, "3.33px"), (3.0, "4px"), (0.0, "0px")] {
        let style = Dress { stroke_width: Some(points), ..Dress::default() };
        assert_eq!(properties(&style, true), Some(format!("stroke-width:{written}")), "{points}");
    }
    for points in [f64::NAN, f64::INFINITY, -1.0, 1.0e300] {
        assert_eq!(properties(&Dress { stroke_width: Some(points), ..Dress::default() }, true), None, "{points}");
    }
}
