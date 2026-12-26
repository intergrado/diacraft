//! The guard of the drawing of a VSDX file: from the edit that makes a page too large for such a file, `.diacraft` is what is left to save it as.

use std::sync::Arc;

use diacraft_sheetxml::model::{OPEN_POOL_BYTES, SaveCaps, save_figures};
use serde_json::json;

use super::super::tests::least_pool;
use super::Room;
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
    let (items, _) = diacraft_vsdx::largest_part(s.document().unwrap()).unwrap();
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
    s.save_room = Room { vsdx_page: (diacraft_vsdx::largest_part(s.document().unwrap()).unwrap().0, u64::MAX), ..Room::default() };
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
    let (of_a_file, by_the_figures) = (diacraft_vsdx::largest_part(&larger).unwrap().0, save_figures(&larger).part_items);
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
