//! What a read counts of the shapes it holds, and of the items that go with them.

mod kept_tables;
mod shared_formulas;

use crate::error::{LimitKind, OdgError};
use crate::limits::Limits;
use crate::read::Reader;
use crate::read::parts::Weight;

#[test]
fn what_an_element_cost_goes_with_it_less_what_is_held_for_the_ones_after_it() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    r.take_items(5).unwrap();
    let first = r.child_start();
    r.take_items(100).unwrap();
    r.holds_for_later(30);
    r.child_done(first);
    r.take_items(9).unwrap();
    let second = r.child_start();
    r.take_items(40).unwrap();
    r.child_done(second);
    let work = r.report.work;
    assert_eq!((work.shape_items, work.largest_shape_items), (70 + 40, 70), "the items taken between the elements are no shape's");
    assert_eq!(work.items, 5 + 100 + 9 + 40, "and the charges are what they are");
}

#[test]
fn an_element_that_holds_more_for_later_than_it_cost_lets_go_of_nothing_and_takes_nothing_from_the_next() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    for (cost, for_later) in [(3, 10), (7, 0)] {
        let start = r.child_start();
        r.take_items(cost).unwrap();
        r.holds_for_later(for_later);
        r.child_done(start);
    }
    assert_eq!((r.report.work.shape_items, r.report.work.largest_shape_items), (7, 7));
}

#[test]
fn a_formula_kept_for_sharing_is_held_and_one_parsed_for_its_cell_alone_goes_with_the_shape() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let shared = r.child_start();
    let _ = r.forms.cell("Width*0.5", 1.0, None);
    r.take_items(2).unwrap();
    r.child_done(shared);
    assert!(r.report.work.items > 2, "the parse is charged: {}", r.report.work.items);
    assert_eq!(r.report.work.shape_items, 2, "and is held for every cell of the same text");
    // A text past the longest that is kept: its parse is the cell's.
    let before = r.report.work.items;
    let own = r.child_start();
    let _ = r.forms.cell(&format!("{}1", "Width+".repeat(100)), 1.0, None);
    r.child_done(own);
    r.take_items(0).unwrap();
    let parse = r.report.work.items - before;
    assert!(parse > 100, "{parse}");
    assert_eq!(r.report.work.shape_items, 2 + parse, "a parse that no charge has paid for yet counts with the element it was made for");
}

/// A shape that is noted goes with its members once it was read, and does not go into the model while it is.
#[test]
fn a_shape_that_is_noted_is_held_until_it_was_noted_and_a_kept_one_stays() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    for (members, noted) in [(2, false), (5, true), (1, true), (1, false)] {
        let held = noted.then(|| r.begins_noted());
        assert_eq!(r.keeps_shapes(), !noted);
        for _ in 0..members {
            r.holds_shape();
        }
        if let Some(held) = held {
            r.let_go_of_noted(held);
        }
        assert!(r.keeps_shapes());
    }
    let work = r.report.work;
    assert_eq!((work.shapes_built, work.most_shapes_held), (9, 7), "the first two stay, and five are held beside them");
}

#[test]
fn a_read_that_keeps_its_shapes_holds_them_all_and_one_that_keeps_none_holds_those_of_one_element() {
    let limits = Limits::default();
    let most = |mut r: Reader<'_>| {
        for shapes in [1, 3, 2, 1] {
            let start = r.child_start();
            for _ in 0..shapes {
                r.holds_shape();
            }
            r.child_done(start);
        }
        r.report.work.most_shapes_held
    };
    let whole = Reader::new(&limits);
    assert!(whole.keeps_shapes());
    assert_eq!(most(whole), 7);
    let mut alone = Reader::new(&limits);
    alone.keep_no_shapes();
    assert!(!alone.keeps_shapes());
    assert_eq!(most(alone), 3);
}

/// The items a read may hold at once are those it took, less those of the shapes it let go of; the items it may take in all do not change.
#[test]
fn a_shape_that_was_let_go_of_makes_room_for_the_next_among_the_items_held_at_once() {
    let limits = Limits { max_items: 1000, max_held_items: 100, ..Limits::default() };
    let mut r = Reader::new(&limits);
    r.take_items(10).unwrap();
    for _ in 0..5 {
        r.take_items(90).unwrap();
        assert_eq!(r.take_items(1), Err(OdgError::Limit { kind: LimitKind::Items, max: 100 }), "no item more beside the shape");
        r.lets_go_of(Weight { items: 90, shapes: 1 }, 0);
    }
    assert_eq!(r.report.work.items, 460, "a refused charge is not taken, and one that was let go of is not given back");
    // What stays of a shape is held.
    r.take_items(90).unwrap();
    r.lets_go_of(Weight { items: 90, shapes: 1 }, 40);
    assert!(r.take_items(51).is_err());
    r.take_items(50).unwrap();
    assert_eq!((r.report.work.items, r.items_let_go()), (600, 500));
}
