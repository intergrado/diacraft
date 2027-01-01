//! Where Home, End, Page Up and Page Down take the focus among the rows of a list.

use egui::{Id, Key, Rect, pos2, vec2};

use super::target;

/// `n` rows of 24 points, one under the other.
fn rows(n: usize) -> Vec<(Id, Rect)> {
    (0..n).map(|i| (Id::unique(("row", i)), Rect::from_min_size(pos2(0.0, f32::from(u16::try_from(i).unwrap()) * 24.0), vec2(100.0, 24.0)))).collect()
}

#[test]
fn home_and_end_go_to_the_first_and_the_last_row() {
    let rows = rows(30);
    assert_eq!(target(&rows, 12, Key::Home, 240.0), Some(0));
    assert_eq!(target(&rows, 12, Key::End, 240.0), Some(29));
}

#[test]
fn a_page_down_goes_the_rows_a_view_holds_and_stops_at_the_last() {
    let rows = rows(30);
    assert_eq!(target(&rows, 0, Key::PageDown, 240.0), Some(10));
    assert_eq!(target(&rows, 25, Key::PageDown, 240.0), Some(29));
    assert_eq!(target(&rows, 29, Key::PageDown, 240.0), Some(29));
}

#[test]
fn a_page_up_comes_back_and_stops_at_the_first() {
    let rows = rows(30);
    assert_eq!(target(&rows, 10, Key::PageUp, 240.0), Some(0));
    assert_eq!(target(&rows, 29, Key::PageUp, 240.0), Some(19));
    assert_eq!(target(&rows, 0, Key::PageUp, 240.0), Some(0));
}

#[test]
fn a_page_shorter_than_a_row_still_moves_one() {
    let rows = rows(5);
    assert_eq!(target(&rows, 2, Key::PageDown, 1.0), Some(3));
    assert_eq!(target(&rows, 2, Key::PageUp, 1.0), Some(1));
}

#[test]
fn a_list_with_no_rows_or_a_place_past_its_end_takes_the_focus_nowhere() {
    assert_eq!(target(&[], 0, Key::End, 240.0), None);
    assert_eq!(target(&rows(3), 7, Key::PageDown, 240.0), None);
    assert_eq!(target(&rows(3), 1, Key::Enter, 240.0), None);
}
