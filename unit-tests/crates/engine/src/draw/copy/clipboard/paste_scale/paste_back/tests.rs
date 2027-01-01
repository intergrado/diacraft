use super::*;

/// A page that was two upright Letter sheets across when the shapes were copied and is one now.
const HALVED: Lost = Lost { was: 16.5, now: 8.5, sheet: 8.0 };

#[test]
fn copies_past_the_edge_go_back_by_whole_sheets_or_as_far_as_the_edge() {
    // From 11 to 13, a step of half an inch on: the same place on the sheet that is left.
    assert_eq!(back(&HALVED, (11.0, 13.0), 0.5), 8.0);
    // Over the line between the sheets, a sheet back is past the other edge: they end at this one.
    assert_eq!(back(&HALVED, (7.0, 9.0), 0.5), 1.0);
    assert_eq!(back(&HALVED, (3.0, 5.0), 0.5), 0.0, "on the page as it is");
    assert_eq!(back(&HALVED, (0.0, 12.0), 0.5), 0.0, "copies longer than the page go where they go, and the page grows");
}

#[test]
fn a_page_that_lost_nothing_and_shapes_that_were_off_it_bring_nothing_back() {
    assert_eq!(back(&Lost { was: 8.5, now: 8.5, sheet: 8.0 }, (7.0, 8.5), 0.5), 0.0);
    assert_eq!(back(&Lost { was: 8.5, now: 16.5, sheet: 8.0 }, (15.0, 16.5), 0.5), 0.0);
    assert_eq!(back(&HALVED, (29.0, 31.0), 0.5), 0.0);
}
