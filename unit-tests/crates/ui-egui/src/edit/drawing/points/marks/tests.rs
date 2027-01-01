use diacraft_engine::draw::pen::vertices::{ListedRow, ListedSection, Listing};

use super::*;

/// A row with a vertex, a middle mark where `middle`, and `points` control points.
fn row(ix: u32, middle: bool, points: usize) -> ListedRow {
    ListedRow {
        row: ix,
        kind: "LineTo".to_owned(),
        at: (0.0, 0.0),
        control: middle.then_some((0.0, 0.0)),
        points: vec![(0.0, 0.0); points],
        editable: true,
        reason: None,
        ellipse: None,
    }
}

fn listing(rows: Vec<ListedRow>) -> Listing {
    let section = ListedSection { section: 0, closed: false, no_show: false, rows };
    Listing { id: 1, page: 1, editable: true, reason: None, vertex_lock: false, cut: false, sections: vec![section] }
}

/// How many vertices, middle marks and control points are shown.
fn shown(listing: &Listing) -> (usize, usize, usize) {
    marks(listing).fold((0, 0, 0), |(v, m, p), mark| (v + 1, m + usize::from(mark.control.is_some()), p + mark.points.len()))
}

#[test]
fn a_row_whose_control_points_do_not_fit_shows_its_vertex_alone() {
    let listing = listing(vec![row(1, false, 0), row(2, false, 5_000), row(3, false, 0)]);
    assert_eq!(shown(&listing), (3, 0, 0), "three vertices, and none of the 5,000 points");
    assert!(is_cut(&listing));
}

#[test]
fn the_marks_of_five_thousand_rows_stop_at_the_bound_together() {
    let rows = (1..=5_000).map(|ix| row(ix, ix > 1, 0)).collect();
    let listing = listing(rows);
    let (vertices, middles, points) = shown(&listing);
    assert_eq!((vertices, middles, points), (2_048, 2_047, 0), "4,095 marks: the next row's two do not fit");
    assert!(vertices + middles + points <= MOST_MARKS);
    assert!(is_cut(&listing));
}

#[test]
fn a_shape_within_the_bound_shows_every_mark_and_says_nothing_of_a_cut() {
    let listing = listing((1..=10).map(|ix| row(ix, ix > 1, 100)).collect());
    assert_eq!(shown(&listing), (10, 9, 1_000));
    assert!(!is_cut(&listing));
}

#[test]
fn a_listing_the_engine_cut_is_cut() {
    let mut cut = listing(vec![row(1, false, 0)]);
    cut.cut = true;
    assert!(is_cut(&cut));
}
