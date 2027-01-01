//! The guard of the drawing of a VSDX file: from the edit that makes a page too large for such a file, `.diacraft` is what is left to save it as.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, Sheet, VsdxHeld};
use diacraft_sheetxml::model::{OPEN_POOL_BYTES, SaveCaps, allocations_walked, save_figures, save_figures_in_full};
use diacraft_vsdx::WriteOptions;
use diacraft_vsdx::test_support::caps::with_part_items;
use serde_json::json;

use super::super::tests::{Numbers, least_pool};
use super::{Judgements, LargestPage, Room};
use crate::error::Result;
use crate::{Session, memfs};

/// Files in memory for this thread, until the test ends, even by a failure.
struct InMemory;

impl InMemory {
    fn on() -> InMemory {
        memfs::use_on_this_thread(true);
        InMemory
    }
}

impl Drop for InMemory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

/// A drawing of one rectangle that stands on a `.vsdx` file, and the items that its page has in a file.
fn vsdx_drawing() -> (Session, u64) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    draw_rectangle(&mut s).unwrap();
    s.execute("file.save_as", &json!({ "path": "/web/page.vsdx" })).unwrap();
    let (items, _) = diacraft_vsdx::largest_part(s.document().unwrap(), None).unwrap();
    (s, items)
}

fn draw_rectangle(s: &mut Session) -> Result<serde_json::Value> {
    s.execute("shape.draw", &json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [3.0, 3.0]] }))
}

/// Moves the shapes `ids` by an inch, to the right or back, so that no cell is longer or shorter for it.
fn nudge(s: &mut Session, ids: &[u32], right: bool) {
    s.execute("shape.move", &json!({ "ids": ids, "page": 1, "dx": if right { 1.0 } else { -1.0 }, "dy": 0.0 })).expect("a move");
}

/// What the guard has done: the drawings measured whole, the checks of the save and the pages made.
fn work(s: &Session) -> (u64, u64, u64) {
    (s.save_walks, s.save_checks, s.judged.pages_made)
}

/// A drawing of twenty rectangles on a `.vsdx` file, one of them more than its page may have.
fn page_too_large() -> Session {
    let (mut s, _) = vsdx_drawing();
    for _ in 0..18 {
        draw_rectangle(&mut s).unwrap();
    }
    s.save_room = Room { vsdx_page: (diacraft_vsdx::largest_part(s.document().unwrap(), None).unwrap().0, u64::MAX), ..Room::default() };
    draw_rectangle(&mut s).unwrap();
    s
}

fn shapes(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

#[test]
fn an_edit_that_makes_a_page_too_large_for_a_vsdx_file_is_refused_when_a_diacraft_file_has_no_room_for_the_drawing() {
    let _files = InMemory::on();
    let (mut s, items) = vsdx_drawing();
    let first = shapes(&s);
    // A `.diacraft` file whose open has next to no memory.
    s.save_room = Room { vsdx_page: (items, u64::MAX), threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..Room::default() };
    let refused = draw_rectangle(&mut s).unwrap_err().to_string();
    assert!(refused.contains("the page would be too large for a .vsdx file") && refused.contains("on another page"), "{refused}");
    assert_eq!(shapes(&s), first, "nothing was changed");
    s.execute("shape.delete", &json!({ "ids": first, "page": 1 })).expect("an edit that makes the page smaller");
}

#[test]
fn an_edit_that_makes_a_page_too_large_for_a_vsdx_file_is_made_when_a_diacraft_file_takes_the_drawing() {
    let _files = InMemory::on();
    let (mut s, items) = vsdx_drawing();
    s.save_room = Room { vsdx_page: (items, u64::MAX), ..Room::default() };
    draw_rectangle(&mut s).unwrap();
    assert_eq!(shapes(&s).len(), 2);
    s.execute("file.save_as", &json!({ "path": "/web/page.diacraft" })).unwrap();
}

/// The figures say more of a page than a file has of it, and a page that is refused for them would be one a save writes.
#[test]
fn an_edit_whose_page_a_vsdx_file_takes_is_made_though_the_figures_say_more_of_the_page_and_the_page_is_made_once() {
    let _files = InMemory::on();
    let (mut s, _) = vsdx_drawing();
    for _ in 0..20 {
        draw_rectangle(&mut s).unwrap();
    }
    let mut larger = s.document().unwrap().clone();
    let page = Arc::make_mut(larger.pages.get_mut(0).unwrap());
    let one = page.shapes.get(0).unwrap().clone();
    page.shapes.push(one);
    let (of_a_file, by_the_figures) = (diacraft_vsdx::largest_part(&larger, None).unwrap().0, save_figures(&larger).part_items);
    // Between the two, with room for a small edit after. A `.diacraft` file has next to no memory.
    let most = u64::midpoint(of_a_file, by_the_figures);
    assert!(of_a_file + 100 < most, "{of_a_file} items of a file, {by_the_figures} by the figures");
    s.save_room = Room { vsdx_page: (most, u64::MAX), threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..Room::default() };
    draw_rectangle(&mut s).expect("a page that a file takes");
    let made = s.judged.pages_made;
    let ids = shapes(&s);
    assert_eq!((ids.len(), made), (22, 1));
    s.execute("shape.move", &json!({ "ids": [ids[0]], "dx": 0.25, "dy": 0.0 })).expect("a small edit");
    assert_eq!(s.judged.pages_made, made, "what the page has is kept for the next edit");
}

/// A page has room for more items than one shape of it: a shape that may be too large by the figures is one the writer is asked about, however much room the page has.
#[test]
fn a_shape_too_large_by_the_figures_is_asked_of_the_writer_and_the_edit_is_made_when_a_file_takes_it() {
    let _files = InMemory::on();
    let (mut s, _) = vsdx_drawing();
    let of_a_shape = save_figures(s.document().unwrap()).child_items;
    // A `.diacraft` file has next to no memory, so an edit is made only when the page is one a file takes.
    s.save_room = Room { vsdx_shape: of_a_shape - 1, threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..Room::default() };
    draw_rectangle(&mut s).expect("a shape that a file takes");
    assert_eq!((shapes(&s).len(), s.judged.pages_made), (2, 1), "the page was made, and holds");
    s.save_room = Room { vsdx_shape: of_a_shape * 100, ..s.save_room };
    draw_rectangle(&mut s).expect("a shape within the room");
    assert_eq!(s.judged.pages_made, 1, "the figures say that the shapes are within it, so no page is made");
}

#[test]
fn the_pages_of_a_vsdx_drawing_are_measured_whole_for_its_first_edit_and_not_for_the_ones_after_it() {
    let _files = InMemory::on();
    let (mut s, _) = vsdx_drawing();
    draw_rectangle(&mut s).unwrap();
    let walked = s.save_walks;
    for _ in 0..5 {
        draw_rectangle(&mut s).unwrap();
    }
    assert_eq!((s.save_walks, s.save_checks), (walked, 0));
}

/// The figure of the walks is the one of a drawing whose page a file takes: none.
#[test]
fn an_edit_of_one_shape_of_a_page_too_large_for_a_vsdx_file_measures_nothing_whole() {
    let _files = InMemory::on();
    let mut s = page_too_large();
    let (before, ids) = (work(&s), shapes(&s));
    assert_eq!((ids.len(), before), (20, (before.0, 0, 1)), "the page was made, and is too large");
    for i in 0..6 {
        nudge(&mut s, &ids[..1], i % 2 == 0);
    }
    assert_eq!(work(&s), before, "drawings measured whole, checks of the save and pages made by six edits of one shape");
}

/// Every edit adds more than the check before it left room for, so each is checked: of a page that no VSDX file takes the guard measures as much as of a drawing that saves as `.diacraft`, one
/// walk of the drawing for each check, and not one for the page and another for the drawing.
#[test]
fn an_edit_of_all_shapes_of_a_page_too_large_for_a_vsdx_file_costs_what_it_costs_in_a_diacraft_drawing() {
    let _files = InMemory::on();
    let mut of_a_vsdx_file = page_too_large();
    let mut own = Session::new();
    own.execute("file.new", &json!({})).unwrap();
    for _ in 0..20 {
        draw_rectangle(&mut own).unwrap();
    }
    let mut did = Vec::new();
    for s in [&mut of_a_vsdx_file, &mut own] {
        let ids = shapes(s);
        nudge(s, &ids, true);
        // Next to no room is left once the drawing is in the pool of an open.
        let cut = OPEN_POOL_BYTES - least_pool(s.document().unwrap()) - 4096;
        let caps = SaveCaps { held_back: cut, ..SaveCaps::open() };
        s.save_room = Room { threshold: 1, step: 1, margin: cut, chunks: 0, caps, ..s.save_room };
        let before = work(s);
        for i in 1..7 {
            nudge(s, &ids, i % 2 == 0);
        }
        let after = work(s);
        did.push((after.0 - before.0, after.1 - before.1, after.2 - before.2));
    }
    assert_eq!(did[0], did[1], "walks, checks and pages made of the drawing of a VSDX file and of one that saves as `.diacraft`");
    assert_eq!(did[1].0, 6, "one walk for each edit");
}

/// Edits that took shapes away have made the page one a file takes, unmeasured, and an edit is not refused for the page it was.
#[test]
fn a_page_that_edits_made_small_enough_for_a_vsdx_file_again_is_measured_before_an_edit_of_it_is_refused() {
    let _files = InMemory::on();
    let mut s = page_too_large();
    let ids = shapes(&s);
    let before = work(&s);
    s.execute("shape.delete", &json!({ "ids": &ids[..15], "page": 1 })).unwrap();
    assert_eq!(work(&s), before, "nothing was measured for the shapes taken away");
    // A `.diacraft` file whose open has next to no memory.
    s.save_room = Room { threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..s.save_room };
    draw_rectangle(&mut s).expect("a page that a file takes");
    assert_eq!(shapes(&s).len(), 6);
    assert_eq!(s.save_checks, before.1, "and no `.diacraft` save was asked");
}

/// Another program's drawing of twenty straight lines, open from a `.vsdx` file that holds none of the cells that DiaCraft adds for other programs.
fn of_another_program() -> Session {
    let mut drawn = Session::new();
    drawn.execute("file.new", &json!({})).unwrap();
    for n in 0..20 {
        let y = 0.25 * f64::from(n) + 1.0;
        drawn.execute("shape.draw", &json!({ "page": 1, "tool": "line", "points": [[1.0, y], [4.0, y]] })).unwrap();
    }
    let mut doc = drawn.document().unwrap().clone();
    // A package that names no program is another program's.
    doc.vsdx = Some(Arc::new(VsdxHeld::default()));
    // Its lines do not say that they are not filled, so a file made whole has a cell to add to each.
    leave_out_no_fill(&mut doc);
    let options = WriteOptions { content_unchanged: true, ..WriteOptions::default() };
    let file = diacraft_vsdx::write_with(&doc, None, &options).unwrap().bytes;
    memfs::write(Path::new("/web/theirs.vsdx"), &file).unwrap();
    let mut s = Session::new();
    s.execute("file.open", &json!({ "path": "/web/theirs.vsdx" })).unwrap();
    assert!(!diacraft_doc::units_are_ours_to_state(s.document().unwrap()), "the drawing is another program's");
    s
}

fn leave_out_no_fill(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        for section in &mut Arc::make_mut(&mut shape.sheet).sections {
            Arc::make_mut(section).cells.remove("NoFill");
        }
    }
}

/// A save into the file adds the cells for other programs to the shapes it edits alone, so the guard does not count them for the others.
#[test]
fn an_edit_of_another_programs_drawing_that_its_save_takes_is_made_and_one_that_it_does_not_take_is_refused_at_the_edit() {
    let _files = InMemory::on();
    // What the page has after the edit: it is made once to learn it.
    let mut probe = of_another_program();
    draw_rectangle(&mut probe).unwrap();
    let edited = probe.document().unwrap();
    let (most, _) = diacraft_vsdx::largest_part(edited, None).unwrap();
    assert!(diacraft_vsdx::largest_part(edited, Some(false)).unwrap().0 > most, "a file made whole would hold a cell more for each line");
    let by_the_figures = save_figures_in_full(edited, diacraft_vsdx::allowance()).part_items;
    assert!(by_the_figures > most, "the guard's figures say more of the page, so the guard asks the writer");

    let mut s = of_another_program();
    // A `.diacraft` file whose open has next to no memory.
    s.save_room = Room { vsdx_page: (most, u64::MAX), threshold: 1, step: 1, margin: OPEN_POOL_BYTES - 1, ..Room::default() };
    draw_rectangle(&mut s).expect("an edit that the save takes");
    with_part_items(usize::try_from(most).unwrap(), || s.execute("file.save", &json!({}))).expect("the save of the edit");
    let held = shapes(&s);
    let refused = draw_rectangle(&mut s).unwrap_err().to_string();
    assert!(refused.contains("the page would be too large for a .vsdx file"), "{refused}");
    assert_eq!(shapes(&s), held, "nothing was changed");
}

/// What the guard looks at for an edit is what the edit changed, and not what the drawing has: on a page that a file takes, and on one that is too large for it.
#[test]
fn an_edit_of_one_shape_an_undo_and_a_redo_look_at_as_much_of_five_thousand_shapes_as_of_fifty() {
    let _files = InMemory::on();
    let looks = |shapes_of_it: u32, items_of_a_page: u64| {
        let (mut s, _) = vsdx_drawing();
        s.save_room = Room { vsdx_page: (items_of_a_page, u64::MAX), ..Room::default() };
        s.edit("many", |doc| {
            let shapes = &mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes;
            let one = Arc::clone(shapes.get(0).unwrap());
            for id in 1..shapes_of_it {
                shapes.push(Arc::new(Shape { id: one.id + id, sheet: Arc::new(Sheet::clone(&one.sheet)), ..Shape::clone(&one) }));
            }
            Ok(())
        })
        .unwrap();
        let ids = shapes(&s);
        nudge(&mut s, &ids[..1], true);
        let before = work(&s);
        let steps: [fn(&mut Session, &[u32]); 4] = [
            |s, ids| nudge(s, &ids[1..2], true),
            |s, _| drop(s.execute("edit.undo", &json!({})).unwrap()),
            |s, _| drop(s.execute("edit.redo", &json!({})).unwrap()),
            |s, ids| nudge(s, &ids[2..3], true),
        ];
        let looked = steps.map(|step| {
            let at = allocations_walked();
            step(&mut s, &ids);
            allocations_walked() - at
        });
        assert_eq!(work(&s), before, "drawings measured whole, checks of the save and pages made for {shapes_of_it} shapes");
        looked
    };
    for items_of_a_page in [u64::MAX, 1] {
        let (few, many) = (looks(50, items_of_a_page), looks(5_000, items_of_a_page));
        // The list of the shapes is held in pieces, and an edit looks at each piece.
        assert!(few.iter().zip(&many).all(|(few, many)| *many <= few + 1_000), "an edit, an undo, a redo and an edit looked at {few:?} and {many:?}");
    }
}

/// Moves of every shape of a page that has little room left. What the shapes had before the move is in the page already, so the pages are made for the first move, which learns what they have in a file, and
/// not again for the ones after it.
#[test]
fn twenty_moves_of_all_shapes_of_a_page_that_is_nearly_full_make_the_pages_once() {
    let _files = InMemory::on();
    let (mut s, _) = vsdx_drawing();
    // Each edit adds the head of the page, some twelve items, so the page is not one of a few shapes.
    for _ in 1..200 {
        draw_rectangle(&mut s).unwrap();
    }
    let ids = shapes(&s);
    s.save_room = nearly_full(s.document().unwrap());
    for i in 0..20 {
        nudge(&mut s, &ids, i % 2 == 0);
    }
    assert_eq!((ids.len(), s.judged.pages_made), (200, 1));
}

/// Room for an eighth more on a page than the largest of `doc` has in a file.
fn nearly_full(doc: &Document) -> Room {
    let (items, bytes) = diacraft_vsdx::largest_part(doc, None).unwrap();
    Room { vsdx_page: (items + items / 8, bytes + bytes / 8), ..Room::default() }
}

/// One edit of a chain, by the numbers `r`. One that finds nothing to do is refused by its command.
fn some_edit(s: &mut Session, r: &mut Numbers) {
    let all = shapes(s);
    let some: Vec<u32> = all.iter().copied().filter(|_| r.below(3) > 0).collect();
    let ids = if r.below(3) == 0 { &all } else { &some };
    let far = |r: &mut Numbers| (r.below(2_000) as f64 - 1_000.0) / [1.0, 8.0, 700.0, 1.0e7][r.below(4)];
    let (command, given) = match r.below(16) {
        // Undone to a page that has next to nothing.
        _ if all.len() < 3 => ("shape.drop", json!({ "master": "bpmn.task", "page": 1, "x": 4.0, "y": 5.0, "snap": false })),
        0..=6 => ("shape.move", json!({ "ids": ids, "page": 1, "dx": far(r), "dy": far(r) })),
        7 => ("shape.set_text", json!({ "page": 1, "id": all[r.below(all.len())], "text": "words ".repeat(r.below(9)) })),
        8 => ("shape.draw", json!({ "page": 1, "tool": "line", "points": [[2.0, 2.0], [far(r), 3.0]] })),
        9 => ("shape.drop", json!({ "master": "bpmn.task", "page": 1, "x": 4.0, "y": 5.0, "snap": false })),
        10 if all.len() > 12 => ("shape.delete", json!({ "ids": &all[..2], "page": 1 })),
        11 => ("shape.format", json!({ "ids": ids, "page": 1, "fill": "#336699" })),
        12 => ("shape.group", json!({ "ids": &all[all.len() - 2..], "page": 1 })),
        13 => ("connector.add", json!({ "page": 1, "from": { "id": all[0] }, "to": { "id": all[all.len() - 1] } })),
        14 => ("edit.redo", json!({})),
        _ => ("edit.undo", json!({})),
    };
    let _ = s.execute(command, &given);
}

/// The guard takes a page by what it keeps of it from one edit to the next, so that may never be less than what the writer makes of the page.
#[test]
fn what_is_kept_of_a_page_over_a_chain_of_edits_is_never_less_than_the_writer_makes_of_it() {
    let _files = InMemory::on();
    let (mut looked, mut made, mut too_large) = (0, 0, 0);
    for seed in 1..=8 {
        let mut r = Numbers(seed * 0x9e37_79b9);
        let mut s = if seed % 2 == 0 { of_another_program() } else { vsdx_drawing().0 };
        for edit in 0..40 {
            // The room is small, and moves with the drawing.
            s.save_room = nearly_full(s.document().unwrap());
            some_edit(&mut s, &mut r);
            let doc = Arc::clone(&s.drawing_state().unwrap().doc);
            match s.judged.page(&doc) {
                Some(LargestPage::Within(items, bytes)) => {
                    let (of_a_file, its_bytes) = diacraft_vsdx::largest_part(&doc, None).unwrap();
                    assert!(
                        items >= of_a_file && bytes >= its_bytes,
                        "chain {seed}, edit {edit}: {items} items and {bytes} bytes kept, {of_a_file} and {its_bytes} of a file"
                    );
                    looked += 1;
                }
                // It stays too large for as long as its own figures say so, whatever room the page has: what is known is let go, and the next edit finds the drawing as one just opened.
                Some(LargestPage::TooLarge(..)) => {
                    made += s.judged.pages_made;
                    s.judged = Judgements::default();
                    too_large += 1;
                }
                None => {}
            }
        }
        made += s.judged.pages_made;
    }
    assert!(looked > 200 && made > 20, "{looked} drawings looked at, {made} pages made, {too_large} too large");
}
