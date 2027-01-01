use super::*;
use diacraft_doc::Shape;

#[test]
fn a_scratch_claim_never_wraps_or_exceeds_the_import_allowance() {
    assert_eq!(scratch_room(0, 0, 0), Some((0, 0)));
    assert_eq!(scratch_room(9, 5, 4), Some((9, 0)));
    assert_eq!(scratch_room(8, 5, 4), None);
    assert_eq!(scratch_room(u64::MAX, u64::MAX - 1, 1), Some((u64::MAX, 0)));
    assert_eq!(scratch_room(u64::MAX, u64::MAX, 1), None);
}

#[test]
fn a_route_snapshot_pays_only_for_allocations_distinct_from_the_current_model() {
    let original = Document::new_blank();
    let mut changed = original.clone();
    crate::draw::page_mut(&mut changed, 1).unwrap().push_shape(Arc::new(Shape::new(3)));
    let both = held_bytes_of([&original, &changed], u64::MAX);
    let only_changed = held_bytes_of([&changed], u64::MAX);
    assert!(both > only_changed);
    let room = Room::new(&original, both + 8).unwrap();
    room.enter(|| {
        let before = snapshot(&original);
        let nested = snapshot(&original);
        observe(&changed).unwrap();
        assert!(room.try_hold(8));
        assert!(!room.try_hold(1));
        drop(nested);
        assert!(!room.try_hold(1), "the original version is still in use");
        drop(before);
        assert!(room.try_hold(both - only_changed), "the old version's allocations are available");
        assert!(!room.try_hold(1));
        room.release(8 + both - only_changed);
        assert!(room.try_hold(1), "a failed charge consumed nothing");
        room.release(1);
    });
    assert!(!room.accepted(&changed), "a hard shortfall refuses this import even after its transient scratch is released");
}

#[test]
fn a_part_of_a_page_is_a_quarter_of_the_room_and_no_less_than_the_least_that_is_worth_a_part() {
    assert_eq!(part_in(0), LEAST_AT_ONCE);
    assert_eq!(part_in(4 * LEAST_AT_ONCE + 3), LEAST_AT_ONCE);
    assert_eq!(part_in(40 * LEAST_AT_ONCE), 10 * LEAST_AT_ONCE);
    assert_eq!(part_in(u64::MAX), u64::MAX / 4);
}

#[test]
fn what_is_worked_out_at_once_is_a_part_of_what_the_model_and_the_scratch_leave() {
    let doc = Document::new_blank();
    let model = held_bytes_of([&doc], u64::MAX);
    let room = Room::new(&doc, model + 80 * LEAST_AT_ONCE).unwrap();
    assert_eq!(room.at_once(), 20 * LEAST_AT_ONCE);
    assert!(room.try_hold(40 * LEAST_AT_ONCE));
    assert_eq!(room.at_once(), 10 * LEAST_AT_ONCE);
    assert!(room.try_hold(40 * LEAST_AT_ONCE));
    assert_eq!(room.at_once(), LEAST_AT_ONCE);
}

/// A page in parts needs the room of its largest part, which is one shape where that alone is more than a part.
#[test]
fn a_finish_fits_where_the_largest_part_of_a_page_does() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let shape = |id: u32, cells: u32| {
        (0..cells).fold(ShapeBuilder::new(id), |made, cell| {
            made.row_formula("User", None, diacraft_doc::RowKey::name(&format!("U{cell}")), "Value", "1+1", "2")
        })
    };
    let page = PageBuilder::new().shape(shape(1, 2)).shape(shape(2, 2)).shape(shape(3, 7)).shape(shape(4, 1));
    let doc = DocBuilder::new().page(1, page).build();
    let cells = |cells: u64| cells * (KEY_BYTES + MEMO_ENTRY_BYTES);
    let model = held_bytes_of([&doc], u64::MAX);
    for (at_once, needs) in [(u64::MAX, 12), (cells(12), 12), (cells(11), 11), (cells(4), 7), (0, 7)] {
        let fits = |left: u64| Room::new(&doc, model + left).unwrap().finish_fits(&doc, at_once);
        assert!(fits(cells(needs)), "{at_once} bytes at once");
        assert!(!fits(cells(needs) - 1), "{at_once} bytes at once");
    }
}
