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
    Beside { file: 100, part: 50, shapes: 2, grown: 7, old: OLD, weighed: None, plan: 9 }
}

/// The edit is taken to hold a quarter more than what the drawing has grown by, but for its pictures, which are charged as they are put in.
#[test]
fn the_edit_holds_a_quarter_more_than_what_is_new() {
    let doc = Document::empty();
    let then = cost().figures;
    let now = Figures { text_bytes: then.text_bytes + 400, media_bytes: then.media_bytes + 9_000, ..then };
    let of = |now: &Figures| beside().weighing((&doc, now), &cost());
    assert_eq!((of(&now).plan, of(&then).plan, of(&Figures::default()).plan), (500, 0, 0));
    assert_eq!(of(&now), Beside { weighed: Some(figures::held_bytes(&doc)), plan: 500, ..beside() });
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
    let read = (2 * 100 + 30) * ITEM_BYTES + 40 * crate::index::TREE_NODE_BYTES + 2 * 1_600;
    work.held_after = 71_000;
    work.note_check(&cost());
    assert_eq!(work.most_held, 71_000 + read);
    work.note_held(0, u64::MAX);
    assert_eq!(work.most_held, u64::MAX);
}
