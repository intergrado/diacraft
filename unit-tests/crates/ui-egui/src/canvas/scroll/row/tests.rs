use super::*;
use egui::{pos2, vec2};

fn row(width: f32) -> Rect {
    Rect::from_min_size(pos2(100.0, 500.0), vec2(width, 28.0))
}

#[test]
fn the_bar_stands_at_the_right_of_the_row_after_the_divider() {
    let parts = Row::split(row(1000.0), 16.0);
    let (divider, bar) = (parts.divider.unwrap(), parts.bar.unwrap());
    assert!(parts.tabs.right() < divider && divider < bar.left(), "{parts:?}");
    assert_eq!((parts.tabs.left(), bar.right(), bar.height(), bar.center().y), (100.0, 1096.0, 16.0, 514.0));
    assert_eq!(bar.width(), 320.0);
    let narrower = Row::split(row(400.0), 16.0).bar.unwrap();
    assert_eq!(narrower.width(), 140.0, "a share of a narrow row");
}

#[test]
fn a_row_too_narrow_has_no_bar_and_keeps_its_width_for_the_tabs() {
    for (width, thick) in [(200.0, 16.0), (1000.0, 0.0), (1000.0, f32::NAN)] {
        let parts = Row::split(row(width), thick);
        assert_eq!((parts.tabs, parts.divider, parts.bar), (row(width), None, None), "{width} {thick}");
    }
}
