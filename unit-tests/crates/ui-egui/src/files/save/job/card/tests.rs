use egui::pos2;

use super::*;

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
}

#[test]
fn the_shade_leaves_the_row_of_tabs_free() {
    let (window, row) = (rect(0.0, 38.0, 1_000.0, 700.0), rect(200.0, 150.0, 800.0, 180.0));
    let parts = around(window, row);
    let area = |rect: &Rect| rect.width() * rect.height();
    assert_eq!(parts.len(), 4);
    assert!(parts.iter().all(|part| !part.intersect(row).is_positive()), "{parts:?}");
    assert_eq!(parts.iter().map(area).sum::<f32>(), area(&window) - area(&row), "and covers all the rest");
}

#[test]
fn a_row_as_wide_as_the_window_has_nothing_beside_it() {
    let window = rect(0.0, 38.0, 1_000.0, 700.0);
    assert_eq!(around(window, rect(0.0, 150.0, 1_000.0, 180.0)), [rect(0.0, 38.0, 1_000.0, 150.0), rect(0.0, 180.0, 1_000.0, 700.0)]);
    assert_eq!(around(window, rect(0.0, 0.0, 1_000.0, 20.0)), [window], "nor has one outside it anything to leave free");
}

#[test]
fn the_card_counts_the_seconds_from_the_second_on() {
    assert_eq!(words("plan.vsdx", 1), "Saving plan.vsdx...");
    assert_eq!(words("plan.vsdx", 12), "Saving plan.vsdx... 12 s");
}
