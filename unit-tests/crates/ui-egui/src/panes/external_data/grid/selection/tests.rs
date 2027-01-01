use super::*;

/// The rows of the lines, top to bottom, as a grid arranged some way shows them.
const LINES: [u32; 5] = [3, 1, 5, 2, 4];

fn rows(s: &Selection) -> Vec<u32> {
    s.rows.iter().copied().collect()
}

#[test]
fn a_click_takes_one_row_and_ctrl_click_adds_and_takes_away() {
    let mut s = Selection::default();
    s.only(1);
    s.only(2);
    assert_eq!((rows(&s), s.focus), (vec![2], Some(2)));
    s.toggle(4);
    assert_eq!((rows(&s), s.focus), (vec![2, 4], Some(4)));
    s.toggle(2);
    assert_eq!((rows(&s), s.focus), (vec![4], Some(2)), "taken out, and still the focus row");
}

#[test]
fn shift_click_takes_the_run_from_the_focus_row_as_the_lines_show_it() {
    let mut s = Selection::default();
    s.only(1);
    s.run_to(&LINES, 2, false);
    assert_eq!((rows(&s), s.focus), (vec![1, 2, 5], Some(1)));
    // Another runs from the same row, upwards too.
    s.run_to(&LINES, 3, false);
    assert_eq!(rows(&s), [1, 3]);
    // With Ctrl the run joins what is selected.
    s.toggle(4);
    s.run_to(&LINES, 2, true);
    assert_eq!(rows(&s), [1, 2, 3, 4]);
    // With nothing to run from it is a click.
    let mut fresh = Selection::default();
    fresh.run_to(&LINES, 5, false);
    assert_eq!((rows(&fresh), fresh.focus), (vec![5], Some(5)));
}

#[test]
fn a_right_click_keeps_a_selection_that_holds_the_row() {
    let mut s = Selection::default();
    s.only(1);
    s.toggle(3);
    s.context(1);
    assert_eq!((rows(&s), s.focus), (vec![1, 3], Some(1)));
    s.context(5);
    assert_eq!((rows(&s), s.focus), (vec![5], Some(5)));
}

#[test]
fn shift_with_a_key_grows_and_shrinks_from_the_row_it_began_at() {
    let mut s = Selection::default();
    s.only(1);
    s.extend_to(&LINES, 1, 5, false);
    s.extend_to(&LINES, 5, 2, false);
    assert_eq!((rows(&s), s.focus), (vec![1, 2, 5], Some(2)));
    s.extend_to(&LINES, 2, 3, false);
    assert_eq!((rows(&s), s.focus), (vec![1, 3], Some(3)), "shrunk past the row it began at");
    // With nothing to begin at it begins at the current row.
    let mut fresh = Selection::default();
    fresh.extend_to(&LINES, 3, 1, false);
    assert_eq!((rows(&fresh), fresh.focus), (vec![1, 3], Some(1)));
}

#[test]
fn a_focus_row_that_is_gone_gives_way_to_the_row_on_its_line_or_the_last() {
    let mut s = Selection::default();
    s.only(2);
    s.place = Some((2, 3));
    s.keep(&[3, 1, 5, 4]);
    assert_eq!((rows(&s), s.focus), (vec![], Some(4)), "line 3 holds row 4 now");
    s.place = Some((4, 3));
    s.keep(&[3, 1]);
    assert_eq!(s.focus, Some(1), "the last row when there are fewer lines");
    // The line is the one it stands on in the order now.
    s.keep(&[1, 3]);
    s.keep(&[2, 3]);
    assert_eq!(s.focus, Some(2), "it stood on the first line");
    s.keep(&[]);
    assert_eq!((rows(&s), s.focus), (vec![], None));
}
