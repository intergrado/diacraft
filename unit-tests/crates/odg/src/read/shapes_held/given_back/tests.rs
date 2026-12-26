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
