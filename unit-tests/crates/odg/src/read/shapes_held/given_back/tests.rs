mod any_sequence;

use crate::limits::Limits;
use crate::read::Reader;

/// The items that a read may take are those that it had left before it took what it gave back.
#[test]
fn what_is_given_back_can_be_taken_again() {
    let limits = Limits { max_items: 100, ..Limits::default() };
    let mut r = Reader::new(&limits);
    r.take_items(40).unwrap();
    r.take_items(60).unwrap();
    assert!(r.take_items(1).is_err());
    r.give_back(60);
    assert_eq!((r.report.work.items, r.items_room()), (40, 60));
    r.take_items(60).unwrap();
    assert!(r.take_items(1).is_err());
}

/// The most that was given back at once is what the read held beside the model.
#[test]
fn the_most_given_back_at_once_is_a_figure_of_the_read() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    r.take_items(100).unwrap();
    for n in [10, 30, 0, 20] {
        r.give_back(n);
    }
    assert_eq!((r.report.work.items, r.report.work.most_items_given_back), (40, 30));
}

/// No more than was taken comes back, whatever the caller says.
#[test]
fn a_read_never_has_more_room_than_it_began_with() {
    let limits = Limits { max_items: 100, ..Limits::default() };
    let mut r = Reader::new(&limits);
    r.take_items(30).unwrap();
    r.give_back(usize::MAX);
    assert_eq!((r.report.work.items, r.items_room()), (0, 100));
}

/// The items hold the work of a read: what is made and let go of again and again stops being free.
#[test]
fn a_read_gives_back_no_more_than_it_may_take() {
    let limits = Limits { max_items: 100, ..Limits::default() };
    let mut r = Reader::new(&limits);
    let mut rounds = 0;
    while r.take_items(40).is_ok() {
        r.give_back(40);
        rounds += 1;
    }
    assert_eq!(rounds, 5, "100 items given back and 100 taken for good");
}

/// What is read aside is paid for while it is read and leaves the read as it was: its items, cells and bytes of text, and what the report says is kept.
#[test]
fn what_is_read_aside_leaves_nothing_behind() {
    let limits = Limits { max_items: 1000, max_cells: 10, max_text_bytes: 50, ..Limits::default() };
    let mut r = Reader::new(&limits);
    r.take_items(100).unwrap();
    r.keep("list_level");
    let left = |r: &Reader| (r.report.work.items, r.items_room(), r.cells_left, r.text_left, r.report.stats.cells, r.report.kept.clone());
    let before = left(&r);
    for _ in 0..3 {
        let made = r.aside(|r| {
            r.take_cells(6)?;
            r.take_text(40)?;
            r.keep("list_level");
            r.keep("dash");
            Ok(7)
        });
        assert_eq!((made, left(&r)), (Some(7), before.clone()));
    }
}

/// A read that has no room for it goes on without it, as it was.
#[test]
fn what_there_is_no_room_for_is_not_read_aside() {
    let limits = Limits { max_items: 1000, max_cells: 10, ..Limits::default() };
    let mut r = Reader::new(&limits);
    let made = r.aside(|r| {
        r.take_cells(6)?;
        r.take_cells(6)
    });
    assert_eq!((made, r.report.work.items, r.items_room(), r.cells_left, r.report.stats.cells), (None, 0, 1000, 10, 0));
    r.take_cells(10).unwrap();
}
