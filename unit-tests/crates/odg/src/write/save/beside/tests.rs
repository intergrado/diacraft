use super::*;

const OLD: OldModel = OldModel::Thin { beside: 5_000, kept: 3_000, bare: 11, largest: 640 };

fn cost() -> ReadCost {
    let figures = Figures { shapes: 10, cells: 100, text_bytes: 1_000, media_bytes: 50, ..Figures::default() };
    ReadCost {
        items: 1_000,
        media_bytes: 300,
        tree_nodes: 40,
        inflated_bytes: 1_600,
        shape_items: 900,
        largest_shape_items: 10,
        figures,
        ..ReadCost::default()
    }
}

fn beside() -> Beside {
    Beside { file: 100, part: 50, shapes: 2, grown: 7, old: OLD, weighed: None, written: 9 }
}

/// Before it is made, the edit is taken to hold a third of what the drawing has grown by, but for its pictures, which are charged as they are put in.
#[test]
fn the_edit_holds_a_third_of_what_is_new_at_the_least() {
    let doc = Document::empty();
    let then = cost().figures;
    let now = Figures { text_bytes: then.text_bytes + 400, media_bytes: then.media_bytes + 9_000, ..then };
    let of = |now: &Figures| beside().weighing((&doc, now), &cost());
    assert_eq!((of(&now).plan(), of(&then).plan(), of(&Figures::default()).plan()), (133, 0, 0));
    assert_eq!(of(&now), Beside { weighed: Some(figures::held_bytes(&doc)), written: 400, ..beside() });
}

/// What the edit holds is counted as it writes: nothing until that is more than it was taken to hold, then what is more, once. One that the memory does not hold is refused and takes nothing. All of it is
/// given back when the edit is done, and is in the most that was held.
#[test]
fn what_an_edit_holds_is_counted_as_it_writes() {
    let edit = TheEdit { taken: 1_800, ..TheEdit::default() };
    let mut work = WriteWork { memory_cap: 10_000, memory_room: 5_000, edit, ..WriteWork::default() };
    let mut after = |element: usize| (work.count_an_element(element).is_ok(), work.memory_room, work.edit.raised);
    assert_eq!(after(300), (true, 5_000, 0));
    assert_eq!(after(200), (true, 3_800, 1_200));
    assert_eq!(after(0), (true, 3_800, 1_200), "what was counted is not counted again");
    let mut after = |part| (work.count_the_edit(part).is_ok(), work.memory_room, work.edit.raised);
    assert_eq!(after(400), (true, 3_800, 1_200), "the elements are among the text of the part");
    assert_eq!(after(600), (true, 3_200, 1_800), "and the rest of it comes to them");
    assert_eq!(after(1_133), (true, 2, 4_998));
    assert_eq!(after(1_134), (false, 2, 4_998));
    assert_eq!(after(u64::MAX), (false, 2, 4_998));
    work.let_go_of_the_edit(0, 0);
    assert_eq!((work.memory_room, work.edit.raised, work.most_held), (5_000, 0, 9_998));
}

/// The text of each part that was made counts for the next one, and what a part had in the file for none: that is copied with it, and the gate has it.
#[test]
fn what_a_part_had_in_the_file_is_not_counted_for_the_edit() {
    let mut work = WriteWork { memory_cap: 10_000, memory_room: 5_000, ..WriteWork::default() };
    work.count_the_edit(50).unwrap();
    work.made_a_part(&[b' '; 4_050], 50);
    assert!(work.count_an_element(50).is_ok());
    assert_eq!((work.memory_room, work.edit.raised), (4_400, 600));
    work.made_a_part(&[b' '; 9_000], 0);
    assert!(work.count_the_edit(50).is_ok());
    assert_eq!((work.memory_room, work.edit.raised), (4_400, 600));
}

/// The characters of a picture in the markup have no plan beside them, so they count less than other text does.
#[test]
fn the_pictures_in_the_markup_count_less_than_its_other_text() {
    let holds = |pictures| {
        let edit = TheEdit { pictures, ..TheEdit::default() };
        let mut work = WriteWork { memory_cap: 10_000, memory_room: 10_000, edit, ..WriteWork::default() };
        work.count_the_edit(1_000).unwrap();
        work.edit.raised
    };
    assert_eq!([0, 400, 1_000, 2_000].map(holds), [6_000, 5_600, 5_000, 5_000]);
    let mut work = WriteWork::default();
    work.charge_picture_text(200, &Limits::default()).unwrap();
    assert_eq!((work.bytes_copied, work.edit.pictures), (300, 300));
}

/// The gate has the file and its largest part twice for the edit, which copies them once: an edit of a large file is within that and the plan, and takes nothing more. One that is small beside what the
/// cap leaves for the program takes nothing either.
#[test]
fn an_edit_within_what_the_gate_has_for_it_takes_nothing() {
    let large = Beside { file: 6 * SMALL_EDIT, part: 3 * SMALL_EDIT, written: 9 * SMALL_EDIT, ..beside() }.the_edit();
    assert_eq!(large, TheEdit { taken: 12 * SMALL_EDIT, ..TheEdit::default() });
    let small = beside().the_edit();
    assert_eq!(small, TheEdit { taken: SMALL_EDIT, ..TheEdit::default() });
    for (edit, most) in [(large, 2 * SMALL_EDIT), (small, SMALL_EDIT / EDIT_TIMES)] {
        let mut work = WriteWork { memory_cap: 10_000, memory_room: 0, edit, ..WriteWork::default() };
        assert!(work.count_the_edit(most).is_ok());
        assert!(work.count_the_edit(most + 1).is_err());
    }
}

/// The parts that a save wrote with no picture in their markup are told by their length, so that a read of them is not charged for any. One that is no text may be all pictures.
#[test]
fn a_part_made_with_no_picture_is_told() {
    let mut work = WriteWork::default();
    let parts: [(&[u8], u64); 4] =
        [(b"<a>text</a>", 11), (b"<office:binary-data>AAAA</office:binary-data>", 11), (b"\xff\xfe<\0a\0", 11), (b"<b/>", 15)];
    for (part, without) in parts {
        work.made_a_part(part, 0);
        assert_eq!(work.without_pictures, without);
    }
}

/// Once the package is made the save holds the drawing, what stays of the file's own model, the file and the walks: not what the read of the file took beside that, the shape that it built last, the edit
/// or its buffers.
#[test]
fn what_is_held_once_the_package_is_made() {
    let known = beside();
    assert_eq!(known.holds_once_made(&cost()), 64_300 + 7 + 3_011 + 100 + 2 * crate::write::WALK_BYTES);
    let whole = Beside { old: OldModel::Whole, weighed: Some(20_000), ..known };
    assert_eq!(whole.holds_once_made(&cost()), 20_000 + 64_300 + 100 + 2 * crate::write::WALK_BYTES);
    for old in [OLD, OldModel::Whole] {
        let known = Beside { old, ..known };
        assert!(known.holds_once_made(&cost()) <= known.holds(&cost()));
    }
}

/// The reads of the file made are given what the read of the old one and the edit took, less what is planned for the shapes that the save writes: three times their part of the markup. After them what is
/// left is as it was, but for what was taken for good.
#[test]
fn the_edit_gives_its_memory_to_the_reads_of_what_it_made() {
    let room = |written, planned| {
        let mut work = WriteWork { memory_cap: 100_000, memory_room: 30_000, room_let_go: 50_000, model_shapes: 40, ..WriteWork::default() };
        work.let_go_of_the_edit(written, planned);
        let given = work.memory_room;
        work.memory_room -= given.min(100);
        work.end_the_reads();
        assert_eq!(work.room_of_a_read(), given - given.min(100), "a read after the checks has the same");
        assert_eq!(work.memory_room, 30_000 - given.min(100));
        (given, work.most_held)
    };
    assert_eq!(room(10_000, 0), (80_000, 20_000));
    assert_eq!(room(10_000, 1), (80_000 - 750, 20_000 + 750));
    assert_eq!((room(10_000, 40), room(10_000, 400)), ((50_000, 50_000), (50_000, 50_000)), "no more than all of it");
    assert_eq!(room(25_000, 40), (5_000, 95_000), "the plan may hold more than was let go of");
    assert_eq!(room(30_000, 40), (0, 110_000), "more than there is leaves nothing for a read, and is counted");
    assert_eq!(room(u64::MAX, 40), (0, u64::MAX));
    let mut empty = WriteWork { memory_room: 10, model_shapes: 0, ..WriteWork::default() };
    empty.let_go_of_the_edit(1, 0);
    assert_eq!(empty.memory_room, 10);
}

/// A check of the file made in parts holds twice what stands beside the shapes: once as the first read leaves it, which is told where it is known, and once as the second takes it. The shapes at hand are a
/// quarter of the room that is left, as far as there are any, and never less than a few of the largest.
#[test]
fn a_check_in_parts_holds_what_stays_of_its_first_read() {
    let trees = 40 * crate::index::TREE_ALONE_BYTES + 2 * 1_600;
    let outlines = 2 * 10 * (OUTLINE as u64 + ITEMS_OF_A_NAME) * ITEM_BYTES;
    let of = |stays: u64, room: u64| read_in_parts(&cost(), 10, stays, room) - trees - outlines;
    assert_eq!((of(u64::MAX, 0), of(6_400, 0), of(1_000, 0)), (2 * 6_400 + 1_920, 2 * 6_400 + 1_920, 1_000 + 6_400 + 1_920));
    let beside = trees + outlines + 1_000 + 6_400;
    assert_eq!(of(1_000, beside + 4 * 3_000), 1_000 + 6_400 + 3_000 + 640);
    assert_eq!(of(1_000, u64::MAX), 1_000 + 6_400 + 900 * ITEM_BYTES + 640, "all the shapes there are");
    assert_eq!(read_in_parts(&ReadCost { items: u64::MAX, ..cost() }, u64::MAX, u64::MAX, u64::MAX), u64::MAX);
}

/// The save leaves the room for a check of what it made by what stayed of the file saved into, with the edit's share: of a file read whole, or of none, all that it held may stay.
#[test]
fn what_stays_of_the_file_made_is_told_by_the_one_before_it() {
    let known = Beside { written: 500, ..beside() };
    assert_eq!(known.stays_of_the_made(), 3_000 + 500);
    assert_eq!(Beside { old: OldModel::Whole, ..known }.stays_of_the_made(), u64::MAX);
    let checked = |kept| Beside { old: OldModel::Thin { beside: 6_400, kept, bare: 0, largest: 0 }, written: 0, ..known }.holds_in_a_check(&cost());
    assert_eq!(checked(6_400) - checked(1_000), 5_400);
    assert_eq!(checked(6_400), checked(u64::MAX));
}

/// The most that was held is the most of what each step held with what was held already.
#[test]
fn the_most_that_was_held_is_counted() {
    let mut work = WriteWork { memory_cap: 100_000, held_after: 6_000, model_shapes: 0, ..WriteWork::default() };
    work.note_held(30_000, 0);
    assert_eq!(work.most_held, 70_000);
    work.note_held(80_000, 49_000);
    assert_eq!(work.most_held, 70_000, "a step that held less changes nothing");
    work.note_held(80_000, 51_000);
    assert_eq!(work.most_held, 71_000);
    work.note_check(&cost());
    assert_eq!(work.most_held, 71_000);
    let beside = 2 * 100 * ITEM_BYTES + 40 * crate::index::TREE_ALONE_BYTES + 2 * 1_600;
    work.held_after = 71_000;
    work.note_check(&cost());
    assert_eq!(work.most_held, 71_000 + beside + (29_000 - beside) / 4 + 10 * ITEM_BYTES);
    work.note_held(0, u64::MAX);
    assert_eq!(work.most_held, u64::MAX);
}
