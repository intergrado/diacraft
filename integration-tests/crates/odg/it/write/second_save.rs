//! **A drawing opened from an `.odg` is saved into its file again and again, within memory that holds the drawing once**. The drawing is a page of outlines of many points, so
//! that one model of it is nearly all that a save holds. A save that reads the whole file beside the drawing holds two, and is refused.
//!
//! The tests that need the drawing held once save it within the memory that one model of it takes. The same edits are saved here with memory for two models, so that nothing but the memory can refuse
//! one of them. The other tests hold the two comparisons a save that reads less is judged by: the edits it finds, and what the index says of each shape.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, ShapeList};
use diacraft_odg::test_support::{edits, entries};
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, WriteWork, Written, write_counted, write_with};

use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, drawing_of, move_by, open, open_bytes, shape_mut};
use crate::write::shapes::write_groups::group;
use crate::write::shapes::write_new::{push_shape, rectangle};
use crate::write::splice::write_regroup::{refit_new, same_places, tree};

/// The outlines of the page, and the points of each.
const OUTLINES: usize = 200;
const POINTS: usize = 40;

/// The changes a person makes to the drawing between two saves, and what each is called.
pub(crate) const EDITS: [(&str, Edit); 5] = [
    ("one shape moved", |o| move_by(&mut o.doc, 0, 7, 1.0, 0.5)),
    ("every shape moved", |o| {
        for id in 1..=OUTLINES as u32 {
            move_by(&mut o.doc, 0, id, 0.5, 0.25);
        }
    }),
    ("a shape added", |o| {
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, rectangle(id, "added", (3.0, 3.0, 2.0, 1.0)));
    }),
    ("a shape deleted", |o| {
        Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.remove(4);
    }),
    ("two shapes put in a group", |o| {
        let id = o.index.next_id(0).unwrap();
        let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
        let members = vec![page.remove_shape(2).unwrap(), page.remove_shape(2).unwrap()];
        let mut made = group(id, (0.0, 0.0, 1.0, 1.0), Vec::new());
        made.children = ShapeList::from_vec(members);
        refit_new(&mut made);
        page.push_shape(Arc::new(made));
    }),
];

/// How much memory a save is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Memory {
    /// What a save may hold by default.
    Plenty,
    /// [`room_for_one_model`].
    OneModel,
}

pub(crate) type Edit = fn(&mut Open);

/// The drawing: outlines in rows, no two with the same points.
pub(crate) fn outlines() -> Drawing {
    let shape = |k: usize| {
        let points: String = (0..POINTS).map(|i| format!("L {} {} ", (i * 541 + k * 7) % 21_600, (i * i * 37 + k * 11) % 21_600)).collect();
        format!(
            r#"<draw:custom-shape draw:name="s{k}" svg:x="{}cm" svg:y="{}cm" svg:width="0.8cm" svg:height="0.8cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 {points}Z N"/></draw:custom-shape>"#,
            1 + k % 16,
            1 + k / 16
        )
    };
    Drawing::a4().page(&(1..=OUTLINES).map(shape).collect::<String>())
}

/// The memory that holds one model of the drawing of `o`, all that a save has beside it, and half of a model to spare: less than a save that holds two models takes, and more than one that holds the
/// drawing once does. The model is what a read of the file says it costs and what stands beside it is counted from the sizes of the file, and neither is taken from what a save says it holds.
fn room_for_one_model(o: &Open) -> u64 {
    let cost = *open_bytes(o.bytes.clone()).index.read_cost();
    let file = o.bytes.len() as u64;
    let parts = cost.inflated_bytes.max(file);
    let beside = cost.transient_bytes() + 3 * (parts + file) + 256 * OUTLINES as u64;
    assert!(cost.model_bytes() > 2 * beside, "one model is most of what a save holds: {} beside {beside}", cost.model_bytes());
    cost.model_bytes() / 2 * 3 + beside
}

fn options(memory: Memory, o: &Open) -> WriteOptions {
    let limits = match memory {
        Memory::Plenty => Limits::default(),
        Memory::OneModel => Limits { max_write_memory: room_for_one_model(o), ..Limits::default() },
    };
    WriteOptions { limits, ..WriteOptions::default() }
}

/// Saves the drawing of `o` into its file, and holds the file made to it: the same shapes, by name and place.
#[track_caller]
fn saved(what: &str, o: &Open, memory: Memory) -> Written {
    let written = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options(memory, o))
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(written.edited, "{what}: an edit");
    let back = open_bytes(written.bytes.clone());
    assert_eq!(tree(&back.doc), tree(&o.doc), "{what}");
    same_places(&o.doc, &back.doc);
    written
}

/// Opens the drawing in `bytes`, makes each of the edits that `which` takes, and saves each into the file as it was opened.
#[track_caller]
fn save_the_edits(bytes: &[u8], memory: Memory, which: impl Fn(&str) -> bool) {
    let mut made = 0;
    for (what, edit) in EDITS.iter().filter(|(what, _)| which(what)) {
        let mut o = open_bytes(bytes.to_vec());
        edit(&mut o);
        saved(what, &o, memory);
        made += 1;
    }
    assert!(made > 0, "an edit of that name");
}

/// Five saves into the file, each after another shape was moved, the drawing going on and the index of each save given to the next.
#[track_caller]
fn save_five_times(mut o: Open, memory: Memory) {
    for id in 1..=5u32 {
        move_by(&mut o.doc, 0, id * 9, 0.5, 0.5);
        let written = saved(&format!("save {id}"), &o, memory);
        o = Open { bytes: written.bytes, index: written.index, doc: o.doc };
    }
}

/// The drawing saved from the model alone, as a new drawing is, with the index of that save.
fn first_save() -> Open {
    let doc = open(&outlines()).doc;
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the first save: {e}"));
    Open { bytes: written.bytes, index: written.index, doc }
}

/// Gives the shape `holder` a cell whose formula names the shape `target`.
fn name(doc: &mut Document, holder: u32, target: u32) {
    let formula = Cell::read(Some(&format!("Sheet.{target}!Width")), Some("1"), None, None, &mut 1_000);
    let shape: &mut Shape = shape_mut(doc, 0, holder);
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), formula);
}

/// What a save of the drawing of `o` into its file cost.
#[track_caller]
fn cost(o: &Open) -> WriteWork {
    let mut work = WriteWork::default();
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_counted(&o.doc, Some(&original), &WriteOptions::default(), &mut work).unwrap_or_else(|e| panic!("not saved: {e}"));
    work
}

// ---------------------------------------------------------------------------------------------------------------- what a save that holds the drawing once does

#[test]
fn a_large_drawing_is_saved_again_with_one_shape_moved() {
    save_the_edits(&outlines().bytes(), Memory::OneModel, |what| what == "one shape moved");
}

#[test]
fn a_large_drawing_is_saved_again_with_every_shape_moved() {
    save_the_edits(&outlines().bytes(), Memory::OneModel, |what| what == "every shape moved");
}

#[test]
fn a_large_drawing_is_saved_again_with_a_shape_added_deleted_and_grouped() {
    save_the_edits(&outlines().bytes(), Memory::OneModel, |what| !what.ends_with("moved"));
}

#[test]
fn a_large_flat_drawing_is_saved_again() {
    save_the_edits(&Flat::of(&outlines()).bytes(), Memory::OneModel, |_| true);
}

#[test]
fn a_drawing_is_saved_five_times_in_a_session() {
    save_five_times(open(&outlines()), Memory::OneModel);
}

/// The same after a first save, whose index holds the pages as they were saved and no page that was read.
#[test]
fn a_drawing_saved_from_the_model_is_saved_again_after_a_change() {
    save_five_times(first_save(), Memory::OneModel);
}

/// The old file is read once, and of its shapes only the one that was moved is built. Nothing of the file made asks for a whole read.
#[test]
fn a_save_of_one_moved_shape_builds_one_shape_of_the_file() {
    let mut o = open(&outlines());
    move_by(&mut o.doc, 0, 7, 1.0, 0.5);
    let work = cost(&o);
    assert_eq!((work.old_reads, work.whole_reads_made), (1, 0), "reads of the old file, and whole reads of the file made");
    assert_eq!(work.shapes_from_the_file, 1, "shapes built while the old file was read");
    assert!(work.shapes_from_made <= 1, "shapes built from the file made: {}", work.shapes_from_made);
}

/// A save that is written twice, because the first writing moves the place of a shape that a formula names, reads the old file once for both.
#[test]
fn a_save_that_is_written_twice_reads_the_old_file_once() {
    let mut o = open(&drawing_of(4));
    name(&mut o.doc, 4, 2);
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.remove(0);
    let (work, found) = edits::of(|| cost(&o));
    assert_eq!(found.writings(), 2, "the save is written twice");
    assert_eq!(work.old_reads, 1, "reads of the old file");
}

// ------------------------------------------------------------------------------------------------------------------ what holds whatever the memory

/// Every edit of the tests above is saved where the memory holds both models: nothing but the memory refuses one of them.
#[test]
fn the_same_edits_are_saved_when_the_memory_holds_two_models() {
    save_the_edits(&outlines().bytes(), Memory::Plenty, |_| true);
}

#[test]
fn the_same_edits_of_a_flat_drawing_are_saved_when_the_memory_holds_two_models() {
    save_the_edits(&Flat::of(&outlines()).bytes(), Memory::Plenty, |_| true);
}

/// And so are the five saves, of a drawing that was opened and of one that was saved from the model first.
#[test]
fn the_same_five_saves_are_made_when_the_memory_holds_two_models() {
    save_five_times(open(&outlines()), Memory::Plenty);
    save_five_times(first_save(), Memory::Plenty);
}

/// The edits of two saves of one drawing are the same list, in a package and in a flat file, and one coordinate that is another is told with the shape it is of.
#[test]
fn two_saves_of_one_drawing_find_the_same_edits_and_another_drawing_finds_others() {
    for bytes in [drawing_of(12).bytes(), Flat::of(&drawing_of(12)).bytes()] {
        let found = |dx: f64| {
            let mut o = open_bytes(bytes.clone());
            for id in 1..=9 {
                move_by(&mut o.doc, 0, id, if id == 5 { dx } else { 1.0 }, 0.5);
            }
            push_shape(&mut o.doc, rectangle(40, "added", (3.0, 3.0, 2.0, 1.0)));
            edits::of(|| cost(&o)).1
        };
        let (one, again, other) = (found(1.0), found(1.0), found(2.0));
        assert!(one.writings() > 0, "the save was heard");
        assert_eq!(edits::same(&one, &again), Ok(()));
        let told = edits::same(&one, &other).expect_err("shape 5 is moved further");
        assert!(told.contains("dx") && told.contains("Translate"), "{told}");
    }
}

/// A save that nobody asks about keeps no list, and one asked about after it has its own alone.
#[test]
fn the_edits_kept_are_those_of_the_save_that_was_asked_about() {
    let mut o = open(&drawing_of(3));
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    cost(&o);
    let ((), none) = edits::of(|| ());
    assert_eq!(none.writings(), 0);
    assert_eq!(edits::of(|| cost(&o)).1.writings(), 1);
}

/// Two reads of one file give indexes that say the same of every shape. A shape that carries data of DiaCraft's in one of two files is told by its `ID`, and a page of fewer shapes by its place.
#[test]
fn two_reads_of_a_file_give_the_same_entries_and_a_difference_is_told_by_its_shape() {
    let mut o = open(&drawing_of(12));
    name(&mut o.doc, 9, 3);
    let written = saved("a formula", &o, Memory::Plenty);
    let (one, again) = (open_bytes(written.bytes.clone()), open_bytes(written.bytes));
    assert_eq!(entries::same(&one.index, &again.index), Ok(()));
    let told = entries::same(&one.index, &open(&drawing_of(12)).index).expect_err("shape 9 carries data of DiaCraft's");
    assert!(told.starts_with("shape 9 of page 0"), "{told}");
    let told = entries::same(&open(&drawing_of(12)).index, &open(&drawing_of(11)).index).expect_err("one shape fewer");
    assert!(told.starts_with("page 0, ") && told.contains("12") && told.contains("11"), "{told}");
}
