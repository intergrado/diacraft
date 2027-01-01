use super::*;
use egui::{Rect, pos2, vec2};

use crate::canvas::view::Fit;

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// A drop at a window point goes to the page point under it, held to the page; with none, to the middle of what the window shows of the page.
#[test]
fn a_drop_goes_under_the_pointer_or_to_the_middle_of_what_is_shown_held_to_the_page() {
    let page = (11.0, 8.5);
    // 96 points to the inch at 100%: the area's middle shows the page point (2, 3).
    let area = Rect::from_min_size(pos2(100.0, 50.0), vec2(960.0, 960.0));
    let view = View { zoom: 1.0, center: (2.0, 3.0), fit: Fit::None, top: 10.0 };
    let middle = area.center();
    assert!(near(drop_place(&view, area, page, Some(middle)), (2.0, 3.0)));
    assert!(near(drop_place(&view, area, page, Some(pos2(middle.x + 96.0, middle.y - 192.0))), (3.0, 5.0)), "right and up");
    assert!(near(drop_place(&view, area, page, Some(pos2(-10_000.0, 10_000.0))), (0.0, 0.0)), "held to the page");
    // The area shows x from -3 to 7 and y from -2 to 8: of the page, x from 0 to 7 and y from 0 to 8.
    assert!(near(drop_place(&view, area, page, None), (3.5, 4.0)));
    // A view that shows none of the page along a side goes to the nearest edge.
    let away = View { center: (40.0, 3.0), ..view };
    assert!(near(drop_place(&away, area, page, None), (11.0, 4.0)));
    let hostile = View { center: (f64::NAN, 3.0), ..view };
    assert!(near(drop_place(&hostile, area, page, None), (5.5, 4.0)));
}
