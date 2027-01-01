//! What a save of a VSDX file lets go of to have its room, in a small address space: a session, files in memory, and the space set between what the save holds with something let go of and without.

#[cfg(target_os = "linux")]
mod measured;
mod plain_shapes;

use std::path::Path;

use diacraft_sheetxml::model::{HeldByPart, held_by_part};
use diacraft_vsdx::{ContentSize, RUN_SHAPES};
use serde_json::{Value, json};

use super::{FileSize, Needs, OpenFile, PROCESS_BYTES, ROUND_ALLOCATIONS, Room, SAVE_HAS_ROOM, STEPS_GONE, makes_room, save_peak};
use crate::session::let_go::LetGo;
use crate::tally::io::set_space_override;
use crate::{Session, memfs};

/// Files in memory for this thread; when the test ends, even by a failure, they are gone and the address space is the program's.
struct Small;

impl Small {
    fn on() -> Small {
        memfs::use_on_this_thread(true);
        Small
    }
}

impl Drop for Small {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
        set_space_override(None);
    }
}

/// The address space in which a save may hold `bytes` of model beside its fixed part.
fn space_of(bytes: u64) -> u64 {
    let most = bytes + PROCESS_BYTES;
    most + most.div_ceil(63)
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// Drops `n` rectangles in rows from the height `y`, and says their ids.
fn drop_boxes(s: &mut Session, n: u32, y: f64) -> Vec<u64> {
    (0..n)
        .map(|at| {
            let (x, y) = (f64::from(at % 20), y + f64::from(at / 20));
            run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": y }))["id"].as_u64().unwrap()
        })
        .collect()
}

/// A new drawing of `n` rectangles that was saved as the file `path`.
fn saved_drawing(n: u32, path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    drop_boxes(&mut s, n, 1.0);
    run(&mut s, "file.save_as", json!({ "path": path }));
    s
}

/// Moves every shape of the first page.
fn move_all(s: &mut Session, dx: f64) {
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(s, "shape.move", json!({ "ids": ids, "dx": dx, "dy": 0.0 }));
}

/// What a save of the drawing into its file holds beside the model that the session holds.
fn beside(s: &Session) -> u64 {
    let doc = s.document().unwrap();
    Needs::to_write(doc, doc, s.source(), None).least
}

/// A session with the file `bytes` open.
fn opened(bytes: Vec<u8>) -> Session {
    memfs::put(Path::new("/web/1/a.vsdx"), bytes, memfs::Keep::Once).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": "/web/1/a.vsdx" }));
    s
}

/// What the drawing in `s` would hold, and how large its file would be, with `times` as many of its shapes on each page. Its pages are then read a run of shapes at a time.
fn with_more_shapes(s: &Session, times: u64) -> (HeldByPart, FileSize) {
    let doc = s.document().unwrap();
    let mut held = held_by_part(doc, |_| Some(RUN_SHAPES));
    held.whole = held.but_shapes + (held.whole - held.but_shapes) * times;
    held.chars *= times;
    let mut size = FileSize::of(doc, s.source().map(OpenFile::bytes), None);
    size.stands_on *= times;
    size.before *= times;
    size.text *= times;
    for part in &mut size.parts {
        part.items *= times;
        part.bytes *= times;
    }
    (held, size)
}

/// What the session holds: all of it, without its steps, and the drawing alone.
fn held(s: &Session) -> [u64; 3] {
    let taken = s.save_inputs().unwrap();
    [s.model_held().unwrap(), taken.held_without(LetGo::Steps), taken.held_without(LetGo::AllButTheDrawing)]
}

fn warnings(answer: &Value) -> Vec<String> {
    answer["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect()
}

/// Where the shapes of the first page stand, by their ids, in the file the command wrote at `path`.
fn places_in(path: &str) -> Vec<(u32, [i64; 2])> {
    let bytes = memfs::take(Path::new(path)).expect("a file");
    memfs::put(Path::new("/web/2/again.vsdx"), bytes, memfs::Keep::Once).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": "/web/2/again.vsdx" }));
    places(&s)
}

/// Where the shapes of the first page stand, by their ids, in millionths of an inch.
fn places(s: &Session) -> Vec<(u32, [i64; 2])> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let millionths = |inches: f64| (inches * 1e6).round() as i64;
    page.shapes
        .iter()
        .map(|shape| {
            let frame = crate::draw::shape_frame(doc, page.id, shape.id).unwrap();
            (shape.id, [millionths(frame.pin_x), millionths(frame.pin_y)])
        })
        .collect()
}

#[test]
fn the_least_space_a_save_fits_is_the_sum_of_what_is_held_what_the_save_adds_and_the_fixed_part() {
    let _small = Small::on();
    set_space_override(Some(space_of(5_000_000)));
    assert_eq!(save_peak(2_000_000, 2_999_990), Ok(Room { beside: 2_999_990 + PROCESS_BYTES, spare: 11 }));
    assert_eq!(save_peak(2_000_000, 3_000_002), Err(5_000_002 + PROCESS_BYTES));
}

/// A drawing that opens is saved: 77,040 shapes of the kind a diagram has, over three equal pages, by the figures of a twentieth of them.
#[test]
fn seventy_seven_thousand_plain_shapes_on_three_equal_pages_have_the_room_of_a_save() {
    let _small = Small::on();
    let (held, size) = with_more_shapes(&opened(plain_shapes::file(3 * 1_284, 3)), 20);
    assert!((0..3).all(|page| size.by_shape(page)), "each page is read a shape at a time: {size:?}");
    assert!(held.whole > 1_300 << 20 && held.whole < 1_600 << 20, "{} MiB of model", held.whole >> 20);
    let needs = Needs::of(0, &held, &size);
    let room = save_peak(held.whole, needs.least).unwrap_or_else(|peak| panic!("refused: {} MiB", peak >> 20));
    // What no save is without: the program, the drawing, the file it stands on with its package, and the text of the new one. The figure is no less, and at the most 15 percent more.
    let stands = PROCESS_BYTES + held.whole + size.stands_on + size.before + size.text;
    let peak = held.whole + room.beside;
    assert!(peak >= stands && peak <= stands + stands / 100 * 15, "{} MiB said for {} MiB", peak >> 20, stands >> 20);
}

/// The two moments of a save follow each other: the figure is the larger of them, and not their sum.
#[test]
fn a_save_needs_what_it_holds_at_its_worst_moment() {
    let part = |bytes: u64| ContentSize { items: 100, bytes, row_items: 10, row_bytes: 100 };
    let size = FileSize { text: 30 << 20, parts: vec![part(20 << 20), part(9 << 20)], document_tree: 7, ..FileSize::default() };
    let held = HeldByPart { whole: 900 << 20, but_shapes: 5_000, chars: 0, at_once: vec![40_000, 90_000] };
    let of = |size: &FileSize| Needs::of(0, &held, size);
    let round = held.whole / ROUND_ALLOCATIONS;
    let file = size.packed(0);
    let whole = of(&size);
    assert_eq!(whole.file, file);
    // Written whole: the read-back is the worst, with the run of shapes of one page.
    assert_eq!(whole.least, round + file + size.text + held.but_shapes + size.tree(1) + 90_000);
    assert_eq!(whole.most, round + file + size.text + held.whole + size.tree(1), "the whole drawing as it is read");
    // A package that takes less than that beside the new text changes nothing, and one that takes more is the worst.
    assert_eq!(of(&FileSize { before: 1 << 20, ..size.clone() }).least, whole.least);
    assert_eq!(of(&FileSize { before: 50 << 20, ..size.clone() }).least, round + (50 << 20) + size.text + size.tree(1));
    // What stands from the first moment to the last is added to the worst: the copy of the drawing that is written, the file there is, and what the drawing keeps outside its model.
    let kept = FileSize { stands_on: 11 << 20, blobs: 13 << 20, ..size.clone() };
    assert_eq!(of(&kept).least, whole.least + (11 << 20) + 2 * (13 << 20), "the kept parts are in the drawing and in the file");
    assert_eq!(Needs::of(77, &held, &size).least, whole.least + 77);
    // Pictures are inflated once more as the file is read.
    assert_eq!(of(&FileSize { pictures: 13 << 20, ..kept.clone() }).least, of(&kept).least + (13 << 20));
}

#[test]
fn figures_past_every_number_are_the_largest_number() {
    let held = HeldByPart { whole: u64::MAX, but_shapes: u64::MAX, chars: u64::MAX, at_once: vec![u64::MAX; 2] };
    let part = ContentSize { items: u64::MAX, bytes: u64::MAX, row_items: u64::MAX, row_bytes: u64::MAX };
    let size = FileSize {
        stands_on: u64::MAX,
        before: u64::MAX,
        text: u64::MAX,
        blobs: u64::MAX,
        pictures: u64::MAX,
        parts: vec![part],
        document_tree: u64::MAX,
    };
    let needs = Needs::of(u64::MAX, &held, &size);
    assert_eq!((needs.least, needs.most), (u64::MAX, u64::MAX));
    assert_eq!(save_peak(0, needs.least), Err(u64::MAX));
}

/// Of two drawings, in an address space that has the room for the save of the smaller, that one is saved, and the larger is refused in words before a byte is written.
#[test]
fn the_largest_drawing_that_has_the_room_is_saved_and_the_next_is_refused_before_anything_is_written() {
    let _small = Small::on();
    let [mut fits, mut next] = [600, 660].map(|shapes| opened(plain_shapes::file(shapes, 3)));
    let [of_fits, of_next] = [&fits, &next].map(|s| held(s)[0] + beside(s));
    assert!(of_fits + 100_000 < of_next, "{of_fits} and {of_next}");
    set_space_override(Some(space_of(of_fits + (of_next - of_fits) / 2)));
    let said = warnings(&run(&mut fits, "file.save_as", json!({ "path": "/web/1/fits.vsdx" })));
    assert!(!said.iter().any(|w| w == STEPS_GONE), "{said:?}");
    let refused = next.execute("file.save_as", &json!({ "path": "/web/1/next.vsdx" })).expect_err("no room").to_string();
    assert!(refused.contains("the drawing could not be saved") && refused.contains("save it as .diacraft (Save As)"), "{refused}");
    assert!(memfs::contains(Path::new("/web/1/fits.vsdx")) && !memfs::contains(Path::new("/web/1/next.vsdx")));
}

#[test]
fn a_save_with_no_room_beside_the_undo_steps_lets_go_of_them_and_says_so() {
    let _small = Small::on();
    let mut s = saved_drawing(4, "/web/1/a.vsdx");
    // Shapes that only the steps hold: drawn after the save and taken away again.
    let ids = drop_boxes(&mut s, 60, 8.0);
    run(&mut s, "shape.delete", json!({ "ids": ids }));
    move_all(&mut s, 0.5);
    let [all, without, _] = held(&s);
    assert!(without + 50_000 < all, "the steps hold the sixty shapes: {all} bytes, and {without} without them");
    set_space_override(Some(space_of(without + beside(&s) + (all - without) / 2)));
    let answer = run(&mut s, "file.save", json!({}));
    let said = warnings(&answer);
    assert_eq!(said.first().map(String::as_str), Some(STEPS_GONE));
    assert!(!said.iter().any(|w| w.contains("written whole")), "the file is changed in place: {said:?}");
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.redo_len()), (0, 0));
    assert!(!s.is_dirty());
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
}

/// Only the session can let go of what it holds, so a save in three calls that has no room leaves its file to the last of them.
#[test]
fn a_save_in_three_calls_with_no_room_is_made_by_the_last_which_lets_go_of_the_steps() {
    let _small = Small::on();
    let mut s = saved_drawing(4, "/web/1/a.vsdx");
    let ids = drop_boxes(&mut s, 60, 8.0);
    run(&mut s, "shape.delete", json!({ "ids": ids }));
    move_all(&mut s, 0.5);
    let ([all, without, _], steps) = (held(&s), s.history().unwrap().undo_len());
    set_space_override(Some(space_of(without + beside(&s) + (all - without) / 2)));
    let mut made = s.begin_save("file.save", &json!({})).unwrap().make().unwrap();
    made.write().unwrap();
    assert!(s.is_dirty() && s.history().unwrap().undo_len() == steps, "nothing is let go of before the last call");
    let said = warnings(&s.finish_save(made).unwrap());
    assert_eq!(said.first().map(String::as_str), Some(STEPS_GONE));
    assert!(!s.is_dirty() && s.history().unwrap().undo_len() == 0);
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
}

#[test]
fn a_save_with_no_room_beside_the_model_of_its_file_writes_the_file_whole_and_says_so() {
    let _small = Small::on();
    let mut s = saved_drawing(60, "/web/1/a.vsdx");
    // Every shape is moved, so the drawing shares none with the model the last save kept.
    move_all(&mut s, 0.5);
    let [_, without, alone] = held(&s);
    assert!(alone + 50_000 < without, "the kept model holds shapes of its own: {without} bytes, and {alone} for the drawing alone");
    set_space_override(Some(space_of(alone + beside(&s) + (without - alone) / 2)));
    let said = warnings(&run(&mut s, "file.save", json!({})));
    assert_eq!(said.first().map(String::as_str), Some(STEPS_GONE));
    assert!(said.get(1).is_some_and(|w| w.contains("written whole from the drawing")), "{said:?}");
    assert!(!s.is_dirty());
    assert_eq!(s.path(), Some(Path::new("/web/1/a.vsdx")), "the drawing keeps its file");
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
    // The next save has a model to compare with again: it changes the file in place.
    set_space_override(None);
    move_all(&mut s, 0.25);
    let answer = run(&mut s, "file.save", json!({}));
    assert!(answer["parts"]["kept"].as_u64().unwrap() > 0, "{answer}");
    assert!(!warnings(&answer).iter().any(|w| w.contains("written whole")), "{answer}");
    assert_eq!(places_in("/web/1/a.vsdx"), places(&s));
}

#[test]
fn a_save_that_has_no_room_for_the_drawing_alone_lets_go_of_nothing() {
    let _small = Small::on();
    let mut s = saved_drawing(60, "/web/1/a.vsdx");
    move_all(&mut s, 0.5);
    let before = (s.document().cloned(), s.history().unwrap().undo_len(), held(&s));
    set_space_override(Some(space_of(beside(&s))));
    let refused = s.execute("file.save", &json!({})).expect_err("no room").to_string();
    assert!(refused.contains("holds a second copy of the largest page beside the drawing"), "{refused}");
    assert_eq!((s.document().cloned(), s.history().unwrap().undo_len(), held(&s)), before);
    assert!(s.is_dirty() && s.save_inputs().unwrap().baseline.is_some());
    // The steps are there to be undone, and the save is made when there is room.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    set_space_override(None);
    assert!(!warnings(&run(&mut s, "file.save", json!({}))).iter().any(|w| w == STEPS_GONE));
}

#[test]
fn a_check_before_a_save_lets_go_of_nothing_and_says_that_the_save_has_the_room() {
    let _small = Small::on();
    let mut s = saved_drawing(60, "/web/1/a.vsdx");
    move_all(&mut s, 0.5);
    let before = held(&s);
    set_space_override(Some(space_of(before[2] + beside(&s) + (before[1] - before[2]) / 2)));
    let refused = s.execute("file.check_compatibility", &json!({})).expect_err("no room for the check").to_string();
    assert!(refused.contains(SAVE_HAS_ROOM), "{refused}");
    assert_eq!(held(&s), before);
    assert!(s.is_dirty() && s.history().unwrap().undo_len() > 0);
    run(&mut s, "file.save", json!({}));
}

/// A stencil goes back to the document its file holds when its editing ends, and the package data of an `.odg` is judged by it.
#[test]
fn a_stencil_and_a_drawing_that_stands_on_an_odg_let_go_of_their_steps_alone() {
    let _small = Small::on();
    for (path, steps_alone) in [("/web/1/a.vsdx", false), ("/web/1/a.vssx", true), ("/web/1/a.odg", true)] {
        let mut s = saved_drawing(60, path);
        assert_eq!(s.is_stencil(), path.ends_with("vssx"), "{path}");
        move_all(&mut s, 0.5);
        let [_, without, alone] = held(&s);
        assert!(alone + 50_000 < without, "{path}: {without} bytes, and {alone} for the drawing alone");
        let more = beside(&s);
        set_space_override(Some(space_of(without + more)));
        assert_eq!(makes_room(&s.save_inputs().unwrap(), more), Some(LetGo::Steps), "{path}");
        set_space_override(Some(space_of(alone + more)));
        assert_eq!(makes_room(&s.save_inputs().unwrap(), more), (!steps_alone).then_some(LetGo::AllButTheDrawing), "{path}");
        set_space_override(None);
    }
}
