use super::*;

/// What the read that lets go of the shapes keeps of [`cost`].
const THIN: OldModel = OldModel::Thin { beside: 100 * ITEM_BYTES + 300, kept: 2_000, bare: 11, largest: 640 };

/// A read of 1,000 items, 100 of them beside the shapes, with a picture of 300 bytes, a tree and parts of 8,400 bytes.
fn cost() -> ReadCost {
    ReadCost {
        items: 1_000,
        media_bytes: 300,
        tree_nodes: 40,
        inflated_bytes: 1_600,
        shape_items: 900,
        largest_shape_items: 10,
        ..ReadCost::default()
    }
}

fn beside(old: OldModel) -> Beside {
    Beside { file: 100, part: 50, shapes: 2, grown: 7, old, weighed: None, written: 27 }
}

/// The sum has each part once, the file and its largest part three times.
#[test]
fn a_save_holds_the_sum_of_its_parts() {
    let gate = Gate::of(&cost(), &beside(THIN));
    let wanted = Gate { model: 64_300, grown: 7, old: 6_700 + 11 + 640, transient: 8_400, walks: 512, file: 100, part: 50, plan: 9 };
    assert_eq!(gate, wanted);
    assert_eq!(gate.bytes(), 64_300 + 7 + 7_351 + 8_400 + 512 + 300 + 150 + 9);
    assert_eq!(Gate::default().bytes(), 0);
}

/// **What the drawing itself weighs takes the place of what the read charged and of what it has grown by, where it is less.** A weight above them says nothing.
#[test]
fn a_drawing_that_was_weighed_is_held_at_its_weight() {
    let of = |weighed| Gate::of(&cost(), &Beside { weighed, ..beside(THIN) });
    let plain = of(None);
    assert_eq!(of(Some(20_147)), Gate { model: 20_147, grown: 0, ..plain });
    for more in [64_307, 64_308, u64::MAX] {
        assert_eq!(of(Some(more)), plain);
    }
    let lighter = Beside { weighed: Some(20_147), ..beside(THIN) };
    assert_eq!(beside(THIN).holds_after(&cost()) - lighter.holds_after(&cost()), 44_160, "it is held still when the save is made");
    // The read of a file that is held whole beside it has the room.
    let limits = Limits { max_write_memory: 200_000, ..Limits::default() };
    let items = |weighed| save_limits(&limits, &cost(), &Beside { weighed, ..beside(OldModel::Whole) });
    let (light, heavy) = (items(Some(20_147)).unwrap().max_items, items(None).unwrap().max_items);
    assert_eq!((light - heavy) as u64, 44_160 / ITEM_BYTES);
}

/// A file that is read whole is a second model. One whose shapes are let go of is not.
#[test]
fn a_file_read_whole_is_held_as_the_drawing_is() {
    let of = |old| Gate::of(&cost(), &beside(old));
    assert_eq!(of(OldModel::Whole).old, of(OldModel::Whole).model);
    assert_eq!(of(OldModel::Whole).bytes() - of(THIN).bytes(), 64_300 - 7_351);
}

/// A part past every sum refuses the save, and makes no gate that it passes.
#[test]
fn a_part_past_the_largest_number_stays_there() {
    let most = u64::MAX;
    for gate in [
        Gate { model: most, grown: 1, ..Gate::default() },
        Gate { old: most, transient: most, ..Gate::default() },
        Gate { file: most / 2, ..Gate::default() },
        Gate { part: most, walks: 3, ..Gate::default() },
    ] {
        assert_eq!(gate.bytes(), most, "{gate:?}");
    }
    let past = OldModel::Thin { beside: most, kept: most, bare: most, largest: 1 };
    assert!(check_memory(&cost(), &beside(past), &Limits::default()).is_err());
}

/// The items of a read that keeps the shapes are held to the room that is left. Those of one that lets go of them are the caller's, for each shape is charged though it is not kept.
#[test]
fn the_items_of_a_read_are_lowered_when_it_keeps_the_shapes() {
    let limits = Limits { max_write_memory: 200_000, ..Limits::default() };
    let items = |old| save_limits(&limits, &cost(), &beside(old)).map(|lowered| lowered.max_items).ok();
    assert_eq!(items(THIN), Some(limits.max_items));
    assert!(items(OldModel::Whole).is_some_and(|items| items < limits.max_items && items >= 1_000));
    let held = beside(THIN).holds(&cost());
    let at = |max_write_memory| save_limits(&Limits { max_write_memory, ..Limits::default() }, &cost(), &beside(THIN)).is_ok();
    assert!(at(held) && !at(held - 1), "a save of {held} bytes");
}

/// **A save is taken to hold its own peak, or what a check of the file it made holds where that is more**: the drawing and the two files, the trees, what the file inflates to twice, the drawing without its shapes
/// twice, once as much of it as stays of a read, with an outline of each twice, and three of the largest shape. A save that held a second model has let go of more than that.
#[test]
fn a_save_leaves_the_room_to_check_what_it_made() {
    let read = |shapes| ReadCost { figures: Figures { shapes, ..Figures::default() }, ..cost() };
    let outline = crate::read::parts::outliner::OUTLINE as u64 + 2;
    let after = 64_300 + 7 + 200;
    for shapes in [0, 30] {
        let stays = 2_000 + 27;
        let in_a_check = after + stays + (100 + 2 * shapes * outline + 30) * ITEM_BYTES + 8_400 + 1_600;
        assert!(in_a_check > Gate::of(&read(shapes), &beside(THIN)).bytes());
        assert_eq!(beside(THIN).holds(&read(shapes)), in_a_check);
    }
    let large = Beside { part: 1_000_000, ..beside(THIN) };
    let whole = beside(OldModel::Whole);
    assert_eq!(large.holds(&read(30)), Gate::of(&read(30), &large).bytes(), "the edit of a large part holds more than the check");
    assert_eq!(whole.holds(&read(30)), Gate::of(&read(30), &whole).bytes());
    let past = ReadCost { items: u64::MAX, ..cost() };
    assert_eq!(beside(THIN).holds(&past), u64::MAX);
}
