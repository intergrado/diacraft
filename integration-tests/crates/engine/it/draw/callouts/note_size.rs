//! A BPMN Text Annotation keeps the `BOUND` that its height is through a resize of several shapes, and through a drop or a paste on a page of another drawing scale
//! (`docs/commands/containers.md`, `docs/commands/stencils.md`).

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

const NOTE: &str = "bpmn.text-annotation";
/// The height of a note on a drop, in inches of paper.
const HEIGHT: f64 = 0.3125;
/// Words that take several lines in a note of the width it is dropped with.
const LONG: &str = "a run of words long enough to take several lines of the note, and more of them when the note is narrower than as dropped";

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

/// A number as a window sends it.
fn sent(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

fn words(s: &mut Session, id: u32, page: u32, text: &str) {
    run(s, "shape.set_text", json!({"page": page, "id": id, "text": text}));
}

/// What `sheet.cell` says of the cell `name` of shape `id` of `page`: its formula and its number.
fn cell(s: &mut Session, id: u32, page: u32, name: &str) -> (String, f64) {
    let said = run(s, "sheet.cell", json!({"page": page, "id": id, "cell": name}));
    (said["formula"].as_str().unwrap_or_default().to_owned(), said["value"].as_f64().unwrap())
}

/// The drawing saved as `ext` and opened again.
fn reopened(s: &mut Session, ext: &str) -> Session {
    let dir = Dir::new();
    let path = dir.path(&format!("drawing.{ext}"));
    run(s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    back
}

#[test]
fn a_resize_of_several_shapes_in_a_windows_numbers_leaves_a_notes_height_to_its_words() {
    let mut s = blank_session();
    let note = drop_shape(&mut s, NOTE, 4.0, 4.0);
    words(&mut s, note, 1, LONG);
    let other = drop_shape(&mut s, "rectangle", 7.0, 4.0);
    let (formula, held) = cell(&mut s, note, 1, "Height");
    assert!(formula.starts_with("BOUND(") && held > HEIGHT + 0.2, "{formula} {held}");
    let (left, low) = (num(doc(&s), note, "PinX") - 0.5, num(doc(&s), note, "PinY") - held / 2.0);
    let right = num(doc(&s), other, "PinX") + num(doc(&s), other, "Width") / 2.0;
    let joint = json!({"page": 1, "ids": [note, other], "x": sent(left), "y": sent(low), "width": sent(right - left + 1.0), "height": sent(held)});
    run(&mut s, "shape.resize", joint);
    check_session(&s).unwrap();
    let (kept, wider) = cell(&mut s, note, 1, "Height");
    assert_eq!(kept, formula, "the height given was the one it had: none of its own");
    assert!(wider < held - 0.05, "a wider note is lower: {held} then {wider}");
    words(&mut s, note, 1, "word");
    assert!(near(cell(&mut s, note, 1, "Height").1, HEIGHT));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(cell(&mut s, note, 1, "Height"), (formula.clone(), held), "undone");
    run(&mut s, "edit.redo", json!({}));
    for ext in ["diacraft", "vsdx"] {
        let mut back = reopened(&mut s, ext);
        words(&mut back, note, 1, "word");
        assert!(near(cell(&mut back, note, 1, "Height").1, HEIGHT), "{ext}: {:?}", cell(&mut back, note, 1, "Height"));
    }
}

/// The height, in inches of paper, of a note on a plain page that holds `LONG`.
fn plain_height() -> f64 {
    let mut s = blank_session();
    let note = drop_shape(&mut s, NOTE, 4.0, 4.0);
    words(&mut s, note, 1, LONG);
    num(doc(&s), note, "Height")
}

#[test]
fn a_note_dropped_on_a_scaled_page_grows_with_its_words() {
    let plain = plain_height();
    for scale in [100.0, 0.05] {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": scale}));
        let note = drop_shape(&mut s, NOTE, 4.0, 4.0);
        check_session(&s).unwrap();
        let (formula, dropped) = cell(&mut s, note, 1, "Height");
        assert!(formula.starts_with("BOUND(") && near(dropped / scale, HEIGHT), "{scale}: {formula} {dropped}");
        words(&mut s, note, 1, LONG);
        let grown = cell(&mut s, note, 1, "Height").1 / scale;
        assert!(near(grown, plain), "{scale}: {grown} is not {plain} of paper");
        words(&mut s, note, 1, "word");
        assert!(near(cell(&mut s, note, 1, "Height").1 / scale, HEIGHT), "{scale}: one word");
        run(&mut s, "edit.undo", json!({}));
        assert!(near(cell(&mut s, note, 1, "Height").1 / scale, plain), "{scale}: undone");
        for ext in ["diacraft", "vsdx"] {
            let mut back = reopened(&mut s, ext);
            assert!(cell(&mut back, note, 1, "Height").0.starts_with("BOUND("), "{scale} {ext}");
            words(&mut back, note, 1, "word");
            assert!(near(cell(&mut back, note, 1, "Height").1 / scale, HEIGHT), "{scale} {ext}: one word");
        }
        for _ in 0..3 {
            run(&mut s, "edit.undo", json!({}));
        }
        assert!(doc(&s).page(1).unwrap().shapes.is_empty(), "{scale}: the drop undone");
    }
}

/// The same master dropped from the Document Stencil, which is the drop of a stencil file's master too.
#[test]
fn a_note_dropped_from_the_document_stencil_on_a_scaled_page_grows_with_its_words() {
    let plain = plain_height();
    let mut s = blank_session();
    drop_shape(&mut s, NOTE, 4.0, 4.0);
    let page = id_of(&run(&mut s, "page.add", json!({})));
    run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": 100.0}));
    let note = id_of(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Text Annotation", "page": page, "x": 4.0, "y": 4.0})));
    check_session(&s).unwrap();
    let (formula, dropped) = cell(&mut s, note, page, "Height");
    assert!(formula.starts_with("BOUND(") && near(dropped / 100.0, HEIGHT), "{formula} {dropped}");
    words(&mut s, note, page, LONG);
    let grown = cell(&mut s, note, page, "Height").1 / 100.0;
    assert!(near(grown, plain), "{grown} is not {plain} of paper");
    for ext in ["diacraft", "vsdx"] {
        let mut back = reopened(&mut s, ext);
        words(&mut back, note, page, "word");
        assert!(near(cell(&mut back, note, page, "Height").1 / 100.0, HEIGHT), "{ext}: one word");
    }
    for _ in 0..2 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(doc(&s).page(page).unwrap().shapes.is_empty(), "the drop undone");
}

#[test]
fn a_note_with_a_height_of_its_own_keeps_it_on_the_paper_when_pasted_on_a_scaled_page() {
    let mut s = blank_session();
    let note = drop_shape(&mut s, NOTE, 4.0, 4.0);
    run(&mut s, "shape.resize", json!({"page": 1, "id": note, "x": 3.5, "y": 3.5, "width": 1.0, "height": 1.0}));
    let page = id_of(&run(&mut s, "page.add", json!({})));
    run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": 100.0}));
    run(&mut s, "edit.copy", json!({"ids": [note], "page": 1}));
    let pasted = run(&mut s, "edit.paste", json!({"page": page}))["ids"][0].as_u64().unwrap() as u32;
    check_session(&s).unwrap();
    let (formula, held) = cell(&mut s, pasted, page, "Height");
    assert!(formula.starts_with("BOUND(") && near(held / 100.0, 1.0), "{formula} {held}");
    words(&mut s, pasted, page, LONG);
    assert!(near(cell(&mut s, pasted, page, "Height").1 / 100.0, plain_height()), "its words need more");
    words(&mut s, pasted, page, "word");
    assert!(near(cell(&mut s, pasted, page, "Height").1 / 100.0, 1.0), "the height a person gave stays the least");
}
