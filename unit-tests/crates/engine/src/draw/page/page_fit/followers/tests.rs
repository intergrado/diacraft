//! Which formulas a carry gives up, of those whose cells did not come out where the carry puts them.

use diacraft_doc::{Owner, ShapeRef, Value};

use super::*;

/// The pin across of shape `id`, whose formulas name the shapes `names`.
fn follower(id: u32, by_page: bool, names: &[u32]) -> Follower {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), id));
    Follower { id, sheet, name: "PinX", to: 0.0, by_page, names: names.iter().copied().collect() }
}

/// The shapes whose pins get a number, in order, when all the pins of `followers` missed.
fn loosened(followers: &[Follower], all: bool) -> Vec<u32> {
    let missed: Vec<usize> = (0..followers.len()).collect();
    let mut ids: Vec<u32> = loose(followers, &missed, all).into_iter().map(|(id, _)| id).collect();
    ids.sort_unstable();
    ids
}

#[test]
fn the_ones_that_others_wait_for_come_first() {
    let row = [follower(1, false, &[9]), follower(2, false, &[1]), follower(3, false, &[2]), follower(4, false, &[4])];
    assert_eq!(loosened(&row, false), [1, 4], "one that names only itself waits for none");
    assert_eq!(loosened(&row, true), [1, 2, 3, 4]);
    assert_eq!(loosened(&row[1..3], false), [2], "the first of the row followed");
}

#[test]
fn a_ring_is_given_up_whole() {
    assert_eq!(loosened(&[follower(1, false, &[2]), follower(2, false, &[1])], false), [1, 2]);
}

#[test]
fn a_place_of_the_page_and_what_hangs_on_it_are_not_given_up() {
    let row = [follower(1, true, &[]), follower(2, false, &[1]), follower(3, false, &[2]), follower(4, false, &[])];
    for all in [false, true] {
        assert_eq!(loosened(&row, all), [4]);
    }
    assert!(loosened(&row[..3], false).is_empty());
}

#[test]
fn only_a_formula_that_reads_the_size_of_its_own_page_is_the_pages() {
    let reads = |formula: &str| reads_page_size(&Cell::with_formula(formula, Value::from_number(1.0)));
    for formula in ["ThePage!PageWidth*0.5", "GUARD(thepage!pageheight-1 in)", "Sheet.4!PinX+ThePage!PageWidth"] {
        assert!(reads(formula), "{formula}");
    }
    for formula in ["Sheet.4!PinX", "PageWidth", "ThePage!PageScale", "Pages[Other]!ThePage!PageWidth", "3 in", "\"ThePage!PageWidth\""] {
        assert!(!reads(formula), "{formula}");
    }
}
