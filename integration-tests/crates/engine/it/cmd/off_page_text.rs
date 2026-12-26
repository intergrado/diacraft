//! The text of a pair of off-page references: whatever command changes the text of one, the other shows the same characters in the same undo
//! step, in its own look; what a lock does; what becomes of the pair when a shape is copied, moved, changed or deleted; the pair of a file; and rows that make no pair.

use diacraft_engine::Session;
use diacraft_engine::doc::{CellAddr, CellEdit, CellWrite, Owner, RowKey, SheetRef, TextPart, Value as Held, WriteOrigin};
use diacraft_testkit::build::package::{MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, shape_with};
use serde_json::{Value, json};

use super::off_page::{doc, drop_at, link, number, text, twin, with_reference};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The words about a locked reference on the page `Page-2`.
const LOCKED: &str = "The matching reference on Page-2 is locked, so its text was not changed.";

/// The formula by which a master of the compared application asks for the texts to be brought into step.
const CALL: &str = r#"RUNADDONWARGS("OPC","/CMD=3")"#;

/// The `UniqueID` of a shape or of a page's sheet, and the rows of a shape of the file.
const PAGE_IDS: [&str; 2] = ["{11111111-0000-4000-8000-0000000000AA}", "{11111111-0000-4000-8000-0000000000BB}"];
const SHAPE_IDS: [&str; 2] = ["{22222222-0000-4000-8000-0000000000AA}", "{22222222-0000-4000-8000-0000000000BB}"];

/// Two references that are a pair, each a page and an `ID`: the first on `Page-1`, its partner on `Page-2`.
struct Pair {
    s: Session,
    first: (u32, u32),
    second: (u32, u32),
}

impl Pair {
    fn new() -> Pair {
        let (mut s, id) = with_reference();
        let out = link(&mut s, json!({"id": id, "new_page": "Page-2"}));
        let second = (number(&out, "to"), number(&out, "partner"));
        Pair { s, first: (1, id), second }
    }

    /// A pair that shows `words`.
    fn showing(words: &str) -> Pair {
        let mut pair = Pair::new();
        pair.set(pair.first, words);
        pair
    }

    fn run(&mut self, id: &str, params: Value) -> Value {
        run(&mut self.s, id, params)
    }

    fn set(&mut self, at: (u32, u32), words: &str) -> Value {
        self.run("shape.set_text", json!({"page": at.0, "id": at.1, "text": words}))
    }

    /// The texts of the two.
    fn texts(&self) -> [String; 2] {
        [self.first, self.second].map(|at| shown(&self.s, at))
    }

    #[track_caller]
    fn expect(&self, words: &str) {
        assert_eq!(self.texts(), [words, words]);
    }

    fn steps(&self) -> usize {
        self.s.history().unwrap().undo_len()
    }

    /// Runs one command on the first, and holds that both show `words` after it, in one step that Undo and Redo change both with.
    #[track_caller]
    fn follows(&mut self, id: &str, params: Value, words: &str) -> Value {
        let (before, steps) = (self.texts(), self.steps());
        let answer = self.run(id, params);
        self.expect(words);
        assert_eq!(self.steps(), steps + 1, "{id}: one step");
        self.run("edit.undo", json!({}));
        assert_eq!(self.texts(), before, "{id}: Undo");
        self.run("edit.redo", json!({}));
        self.expect(words);
        answer
    }
}

/// The parts of the text of the shape `at`, its own.
fn parts(s: &Session, at: (u32, u32)) -> Vec<TextPart> {
    let found = doc(s).find_shape(Owner::Page(at.0), at.1).unwrap();
    doc(s).shape(&found).unwrap().text.as_ref().map(|text| text.parts.clone()).unwrap_or_default()
}

/// The characters the shape `at` shows, each field as its result.
fn shown(s: &Session, at: (u32, u32)) -> String {
    let mut out = String::new();
    for part in parts(s, at) {
        match part {
            TextPart::Chars(chars) => out.push_str(&chars),
            TextPart::Fld { text, .. } => out.push_str(&text),
            _ => {}
        }
    }
    out
}

fn first_id(answer: &Value) -> u32 {
    u32::try_from(answer["ids"][0].as_u64().unwrap_or_else(|| panic!("no `ids` in {answer}"))).unwrap()
}

fn set_cell(s: &mut Session, at: (u32, u32), cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": at.0, "id": at.1, "cell": cell, "formula": formula}));
}

/// Gives the shape `at` a `User` row `name` that holds `formula`.
fn add_user_row(s: &mut Session, at: (u32, u32), name: &str, formula: &str) {
    run(s, "sheet.add_row", json!({"page": at.0, "id": at.1, "section": "User", "name": name}));
    set_cell(s, at, &format!("User.{name}"), formula);
}

/// Writes the constant text `named` in the row `User.DiaCraftTwin` of the shape `at`, as a file holds it.
fn name_twin(s: &mut Session, at: (u32, u32), named: &str) {
    s.edit("name the twin", |doc| {
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(at.0), at.1).unwrap());
        let addr = CellAddr::in_row("User", None, RowKey::name("DiaCraftTwin"), "Value");
        let write = CellWrite { addr, edit: CellEdit::Value(Held::from_text(named)), origin: WriteOrigin::Drawing };
        doc.write_batch(vec![(sheet, write)]).unwrap();
        Ok(())
    })
    .unwrap();
}

// ------------------------------------------------------------------------------------------------------------------------------ the vectors

#[test]
fn v1_a_text_set_on_either_is_the_text_of_both_in_one_step_and_after_a_save_in_each_format() {
    let mut pair = Pair::new();
    let (first, second) = (pair.first, pair.second);
    assert_eq!(twin(&pair.s, first.0, first.1), Some(format!("{}/{}", second.0, second.1)));
    pair.set(first, "A");
    pair.expect("A");
    assert_eq!(pair.s.history().unwrap().next_undo_label(), Some("Set Text"));
    pair.set(second, "B");
    pair.expect("B");
    pair.run("edit.undo", json!({}));
    pair.run("edit.undo", json!({}));
    pair.expect("");
    pair.set(first, "kept");
    for file in ["pair.diacraft", "pair.vsdx", "pair.odg"] {
        let dir = Dir::new();
        pair.run("file.save_as", json!({"path": dir.path(file)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(file)}));
        let at: Vec<(u32, u32)> = doc(&again).pages.iter().map(|page| (page.id, page.shapes.get(0).unwrap().id)).collect();
        for (edited, words) in [(at[0], "C"), (at[1], "D")] {
            run(&mut again, "shape.set_text", json!({"page": edited.0, "id": edited.1, "text": words}));
            assert_eq!([shown(&again, at[0]), shown(&again, at[1])], [words, words], "{file}");
        }
    }
}

#[test]
fn v1_without_the_same_text_each_has_its_own() {
    let (mut s, id) = with_reference();
    let out = link(&mut s, json!({"id": id, "new_page": "Page-2", "same_text": false}));
    let other = (number(&out, "to"), number(&out, "partner"));
    run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "A"}));
    assert_eq!([shown(&s, (1, id)), shown(&s, other)], ["A", ""]);
}

#[test]
fn v2_a_field_goes_over_as_its_result_and_the_other_keeps_its_look() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    pair.run("text.format", json!({"page": second.0, "ids": [second.1], "size": 14, "color": "#FF0000"}));
    let look: Vec<TextPart> = parts(&pair.s, second).into_iter().filter(|part| !matches!(part, TextPart::Chars(_))).collect();
    let row = |s: &Session, cell: &str| {
        let found = doc(s).find_shape(Owner::Page(second.0), second.1).unwrap();
        let rows = doc(s).shape(&found).unwrap().sheet.sections.iter().find(|section| section.name.as_str() == "Character").cloned();
        rows.and_then(|section| section.rows.iter().find_map(|row| row.cells.get(cell)?.value.as_ref().map(|value| value.text().to_owned())))
    };
    let (size, colour) = (row(&pair.s, "Size"), row(&pair.s, "Color"));
    assert!(size.is_some() && colour.is_some(), "the control: the second has a look of its own");
    add_user_row(&mut pair.s, first, "Seven", "\"7\"");
    pair.set(first, "Go to ");
    pair.run("text.insert_field", json!({"page": first.0, "id": first.1, "category": "user_cell", "field": "Seven"}));
    pair.expect("Go to 7");
    assert!(parts(&pair.s, first).iter().any(|part| matches!(part, TextPart::Fld { .. })));
    let mut expected = look.clone();
    expected.push(TextPart::Chars("Go to 7".into()));
    assert_eq!(parts(&pair.s, second), expected, "plain characters in the look the text had");
    assert_eq!((row(&pair.s, "Size"), row(&pair.s, "Color")), (size, colour));
    pair.follows("edit.replace", json!({"what": "Go", "with": "Turn", "scope": "all"}), "Turn to 7");
    let before = parts(&pair.s, second);
    pair.run("text.format", json!({"page": first.0, "ids": [first.1], "bold": true}));
    assert_eq!(parts(&pair.s, second), before, "a format is not taken over");
}

#[test]
fn v3_a_locked_partner_keeps_its_text_the_answer_says_so_and_the_next_edit_tries_again() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    set_cell(&mut pair.s, second, "LockTextEdit", "1");
    let answer = pair.set(first, "X");
    assert_eq!(pair.texts(), ["X", "old"]);
    assert_eq!((&answer["says"], &answer["follow_notes"]), (&json!(LOCKED), &json!([LOCKED])), "{answer}");
    set_cell(&mut pair.s, second, "LockTextEdit", "0");
    let answer = pair.set(first, "Y");
    pair.expect("Y");
    assert!(answer.get("says").is_none() && answer.get("follow_notes").is_none(), "{answer}");
}

#[test]
fn v3_a_partner_on_a_locked_layer_keeps_its_text_too() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    pair.run("layer.add", json!({"page": second.0, "name": "Held"}));
    pair.run("layer.assign", json!({"page": second.0, "ids": [second.1], "layers": ["Held"]}));
    pair.run("layer.set", json!({"page": second.0, "layer": "Held", "lock": true}));
    let answer = pair.set(first, "X");
    assert_eq!(pair.texts(), ["X", "old"]);
    assert_eq!(answer["says"], LOCKED, "{answer}");
    pair.run("layer.set", json!({"page": second.0, "layer": "Held", "lock": false}));
    pair.set(first, "Y");
    pair.expect("Y");
}

#[test]
fn v4_a_copy_is_in_no_pair_whichever_way_it_was_made() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    let duplicate = (1, first_id(&pair.run("shape.duplicate", json!({"page": 1, "ids": [first.1]}))));
    pair.run("edit.copy", json!({"page": 1, "ids": [first.1]}));
    let pasted = (1, first_id(&pair.run("edit.paste", json!({"page": 1}))));
    let across = (second.0, first_id(&pair.run("shape.transfer_page", json!({"page": 1, "to": second.0, "ids": [first.1], "copy": true}))));
    let page = number(&pair.run("page.duplicate", json!({"id": second.0})), "id");
    let on_the_copied_page = (page, doc(&pair.s).page(page).unwrap().shapes.get(0).unwrap().id);
    for copy in [duplicate, pasted, across, on_the_copied_page] {
        pair.set(copy, "Z");
        pair.expect("old");
    }
    pair.set(first, "W");
    pair.expect("W");
    for copy in [duplicate, pasted, across, on_the_copied_page] {
        assert_eq!(shown(&pair.s, copy), "Z", "{copy:?}");
    }
}

#[test]
fn v4_a_shape_that_was_cut_and_pasted_is_in_no_pair() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    pair.run("edit.cut", json!({"page": 1, "ids": [first.1]}));
    let pasted = (1, first_id(&pair.run("edit.paste", json!({"page": 1}))));
    pair.set(pasted, "Z");
    assert_eq!([shown(&pair.s, pasted), shown(&pair.s, second)], ["Z", "old"]);
}

#[test]
fn v4_a_deleted_partner_ends_the_pair_with_no_words_and_undo_brings_it_back() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    pair.run("shape.delete", json!({"page": second.0, "ids": [second.1]}));
    let answer = pair.set(first, "V");
    assert_eq!(shown(&pair.s, first), "V");
    assert!(answer.get("says").is_none() && answer.get("follow_notes").is_none(), "{answer}");
    pair.run("edit.undo", json!({}));
    pair.run("edit.undo", json!({}));
    pair.set(first, "U");
    pair.expect("U");
    pair.run("page.delete", json!({"id": second.0}));
    pair.set(first, "alone");
    assert_eq!(shown(&pair.s, first), "alone");
}

#[test]
fn v4_a_shape_dropped_on_the_tab_of_another_page_takes_the_pair_along_in_one_step() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    let third = number(&pair.run("page.add", json!({"name": "Page-3"})), "id");
    let steps = pair.steps();
    let moved = (third, first_id(&pair.run("shape.transfer_page", json!({"page": second.0, "to": third, "ids": [second.1]}))));
    assert_eq!(pair.steps(), steps + 1);
    assert_eq!(twin(&pair.s, first.0, first.1), Some(format!("{}/{}", moved.0, moved.1)));
    assert_eq!(twin(&pair.s, moved.0, moved.1), Some(format!("{}/{}", first.0, first.1)));
    pair.set(first, "T");
    assert_eq!([shown(&pair.s, first), shown(&pair.s, moved)], ["T", "T"]);
    pair.set(moved, "S");
    assert_eq!([shown(&pair.s, first), shown(&pair.s, moved)], ["S", "S"]);
    for _ in 0..3 {
        pair.run("edit.undo", json!({}));
    }
    pair.expect("old");
    pair.set(first, "back");
    pair.expect("back");
}

/// A drawing with a pair by unique ids: the shape 1 of the page 1 and the shape 2 of the page 2, of a master whose `TheText` cell has the call. `own` is put in the first shape, and
/// `other` is what its row `OPCDShapeID` holds.
fn file_with_a_pair(own: &str, other: &str) -> Vec<u8> {
    let user = |row: &str, value: &str| format!("<Row N=\"{row}\">{}</Row>", cell("Value", value));
    let reference = |id: u32, at: usize, other_page: &str, other: &str, own: &str| {
        let rows = user("OPCShapeID", SHAPE_IDS[at]) + &user("OPCDPageID", other_page) + &user("OPCDShapeID", other);
        let frame = cell("PinX", "2") + &cell("PinY", "2");
        let attrs = format!(" Master=\"5\" Type=\"Shape\" UniqueID=\"{}\"", SHAPE_IDS[at]);
        shape_with(id, &attrs, &format!("{frame}{own}<Section N=\"User\">{rows}</Section>"))
    };
    let frame = [("PinX", "0.5"), ("PinY", "0.5"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let frame: String = frame.iter().map(|(name, value)| cell(name, value)).collect();
    let master = MasterSpec::new(5, "Reference").shapes(&shape_with(1, " Type=\"Shape\"", &(frame + &cell_f("TheText", "0", CALL))));
    let sheet = cell("PageWidth", "8.5") + &cell("PageHeight", "11") + &cell("PageScale", "1") + &cell("DrawingScale", "1");
    VsdxBuilder::new()
        .master(master)
        .page(PageSpec::new(1, "One").sheet(&sheet).shapes(&reference(1, 0, PAGE_IDS[1], other, own)))
        .page(PageSpec::new(2, "Two").sheet(&sheet).shapes(&reference(2, 1, PAGE_IDS[0], SHAPE_IDS[0], "")))
        .pkg()
        .map_parts(|name, bytes| {
            if name.ends_with("pages.xml") {
                let mut xml = String::from_utf8(bytes.clone()).unwrap();
                for id in PAGE_IDS {
                    xml = xml.replacen("<PageSheet>", &format!("<PageSheet UniqueID=\"{id}\">"), 1);
                }
                *bytes = xml.into_bytes();
            }
        })
        .build()
}

/// The drawing of [`file_with_a_pair`], opened.
fn opened(dir: &Dir, own: &str, other: &str) -> Session {
    let path = dir.write("pair.vsdx", &file_with_a_pair(own, other));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// What the file says of the two shapes: the unique ids of their pages and their own, and the rows of each.
fn held(s: &Session) -> Vec<Vec<String>> {
    let of = |page: &diacraft_engine::doc::Page| {
        let shape = page.shapes.get(0).unwrap();
        let mut out: Vec<String> = [page.sheet.raw.get("UniqueID"), shape.raw.get("UniqueID")].map(|id| id.unwrap_or("none").to_owned()).into();
        let user = shape.sheet.sections.iter().find(|section| section.name.as_str() == "User").unwrap();
        for row in user.rows.iter() {
            let value = row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map_or("", |value| value.text());
            out.push(format!("{}={value}", row.name.as_deref().unwrap_or("")));
        }
        out
    };
    doc(s).pages.iter().map(|page| of(page)).collect()
}

#[test]
fn v5_a_pair_of_a_file_by_unique_ids_is_followed_and_kept_as_it_is() {
    let dir = Dir::new();
    let mut s = opened(&dir, "", SHAPE_IDS[1]);
    let as_read = held(&s);
    let ids = [PAGE_IDS[0].to_owned(), SHAPE_IDS[0].to_owned(), format!("OPCShapeID={}", SHAPE_IDS[0])];
    assert_eq!(as_read[0][..3], ids, "the control: the ids are read");
    let answer = run(&mut s, "shape.set_text", json!({"page": 1, "id": 1, "text": "A"}));
    assert_eq!([shown(&s, (1, 1)), shown(&s, (2, 2))], ["A", "A"]);
    assert!(["says", "notes", "follow_notes"].iter().all(|key| answer.get(*key).is_none()), "{answer}");
    run(&mut s, "shape.set_text", json!({"page": 2, "id": 2, "text": "B"}));
    assert_eq!([shown(&s, (1, 1)), shown(&s, (2, 2))], ["B", "B"]);
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("saved.vsdx")}));
    assert_eq!(held(&again), as_read, "the rows and the ids are as they were, with no row of DiaCraft's");
    let master = doc(&again).master(5).unwrap().shapes.get(0).unwrap().clone();
    let formula = match &master.sheet.cell("TheText").unwrap().formula {
        diacraft_engine::doc::FormulaSlot::Local(formula) => formula.source.to_string(),
        other => panic!("no formula: {other:?}"),
    };
    assert_eq!(formula, CALL);
    run(&mut again, "shape.set_text", json!({"page": 1, "id": 1, "text": "C"}));
    assert_eq!([shown(&again, (1, 1)), shown(&again, (2, 2))], ["C", "C"]);
}

#[test]
fn v5_without_the_call_on_the_edited_shape_the_texts_are_left_apart() {
    let dir = Dir::new();
    let mut s = opened(&dir, &cell("TheText", "0"), SHAPE_IDS[1]);
    run(&mut s, "shape.set_text", json!({"page": 1, "id": 1, "text": "A"}));
    assert_eq!([shown(&s, (1, 1)), shown(&s, (2, 2))], ["A", ""]);
}

#[test]
fn v5_an_id_in_small_letters_is_the_same_id_and_the_id_of_a_third_shape_is_no_pair() {
    for (other, expected) in [(SHAPE_IDS[1].to_ascii_lowercase(), "A"), ("{22222222-0000-4000-8000-0000000000CC}".to_owned(), "")] {
        let dir = Dir::new();
        let mut s = opened(&dir, "", &other);
        run(&mut s, "shape.set_text", json!({"page": 1, "id": 1, "text": "A"}));
        assert_eq!([shown(&s, (1, 1)), shown(&s, (2, 2))], ["A", expected], "{other}");
    }
}

#[test]
fn v5_a_pair_of_a_file_gets_diacrafts_rows_when_one_goes_to_another_page() {
    let dir = Dir::new();
    let mut s = opened(&dir, "", SHAPE_IDS[1]);
    let third = number(&run(&mut s, "page.add", json!({"name": "Three"})), "id");
    let moved = first_id(&run(&mut s, "shape.transfer_page", json!({"page": 2, "to": third, "ids": [2]})));
    assert_eq!((twin(&s, 1, 1), twin(&s, third, moved)), (Some(format!("{third}/{moved}")), Some("1/1".to_owned())));
    run(&mut s, "shape.set_text", json!({"page": 1, "id": 1, "text": "A"}));
    assert_eq!([shown(&s, (1, 1)), shown(&s, (third, moved))], ["A", "A"]);
}

/// Types on each of the two of a pair whose first shape names no pair any more, and holds that each has its own text and that nothing is said.
#[track_caller]
fn each_has_its_own(mut pair: Pair, what: &str) {
    let (first, second) = (pair.first, pair.second);
    let answer = pair.set(first, "A");
    assert_eq!(pair.texts(), ["A", "old"], "{what}");
    assert!(answer.get("says").is_none() && answer.get("follow_notes").is_none(), "{what}: {answer}");
    pair.set(second, "B");
    assert_eq!(pair.texts(), ["A", "B"], "{what}");
}

#[test]
fn v6_rows_that_make_no_pair_leave_each_text_its_own_and_refuse_nothing() {
    let long = "9".repeat(1 << 20);
    for named in ["1/1", "99/7", "x", "", long.as_str()] {
        let mut pair = Pair::showing("old");
        let first = pair.first;
        name_twin(&mut pair.s, first, named);
        each_has_its_own(pair, &named[..named.len().min(20)]);
    }
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    set_cell(&mut pair.s, first, "User.DiaCraftTwin", &format!("\"{}/{}\"", second.0, second.1));
    each_has_its_own(pair, "a formula");
}

#[test]
fn v6_a_ring_of_three_is_no_pair() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    let third_page = number(&pair.run("page.add", json!({"name": "Page-3"})), "id");
    let third = (third_page, drop_at(&mut pair.s, "off_page_reference", third_page, 2.0, 3.0));
    for (at, next) in [(first, second), (second, third), (third, first)] {
        name_twin(&mut pair.s, at, &format!("{}/{}", next.0, next.1));
    }
    for (at, words) in [(first, "one"), (second, "two"), (third, "three")] {
        pair.set(at, words);
    }
    assert_eq!([first, second, third].map(|at| shown(&pair.s, at)), ["one", "two", "three"]);
}

// ---------------------------------------------------------------------------------------------------------------- each way a text changes

#[test]
fn a_range_typed_a_symbol_and_a_spelling_correction_go_over() {
    let mut pair = Pair::showing("teh door");
    let (page, id) = pair.first;
    pair.follows("spelling.change", json!({"page": page, "id": id, "start": 0, "end": 3, "word": "teh", "to": "the"}), "the door");
    pair.follows("text.insert", json!({"page": page, "id": id, "text": "\u{3a9}", "at": 0}), "\u{3a9}the door");
    pair.follows("shape.set_text", json!({"page": page, "id": id, "text": "gate", "start": 5, "end": 9}), "\u{3a9}the gate");
    pair.follows("edit.replace", json!({"what": "gate", "with": "wall", "scope": "all"}), "\u{3a9}the wall");
}

#[test]
fn a_text_from_linked_data_goes_over_when_the_data_is_refreshed() {
    let dir = Dir::new();
    let mut pair = Pair::showing("Costs ");
    let (page, id) = pair.first;
    let path = dir.write("costs.csv", b"ID,Cost\n1,12\n");
    let set = pair.run("data.import", json!({"kind": "csv", "path": path, "key": ["ID"]}))["set"].clone();
    pair.run("data.link", json!({"page": page, "set": set, "row": 1, "shapes": [id]}));
    pair.run("text.insert_field", json!({"page": page, "id": id, "category": "shape_data", "field": "_VisDM_Cost"}));
    let was = shown(&pair.s, pair.first);
    pair.expect(&was);
    assert!(was.contains("12"), "the control: the field shows the cost: {was}");
    dir.write("costs.csv", b"ID,Cost\n1,34\n");
    pair.run("data.refresh", json!({}));
    let now = shown(&pair.s, pair.first);
    assert!(now.contains("34"), "the control: the data was refreshed: {now}");
    pair.expect(&now);
}

#[test]
fn a_cell_that_a_field_reads_written_in_the_shapesheet_goes_over_and_a_page_renamed_does_not() {
    let mut pair = Pair::showing("No ");
    let (page, id) = pair.first;
    add_user_row(&mut pair.s, (page, id), "Seven", "\"7\"");
    pair.run("text.insert_field", json!({"page": page, "id": id, "category": "user_cell", "field": "Seven"}));
    pair.expect("No 7");
    pair.follows("sheet.set_cell", json!({"page": page, "id": id, "cell": "User.Seven", "formula": "\"8\""}), "No 8");
    pair.set((page, id), "On ");
    pair.run("text.insert_field", json!({"page": page, "id": id, "category": "page", "field": "name"}));
    pair.expect("On Page-1");
    pair.run("page.rename", json!({"id": page, "name": "First"}));
    pair.run("text.update_fields", json!({}));
    assert_eq!(pair.texts(), ["On First", "On Page-1"], "the name of the page changes by itself");
}

#[test]
fn commands_in_one_step_leave_both_with_the_last_text_and_one_undo_takes_them_back() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    let set = |at: (u32, u32), words: &str| json!({"command": "shape.set_text", "params": {"page": at.0, "id": at.1, "text": words}});
    pair.follows("command.batch", json!({"commands": [set(first, "one"), set(second, "two")]}), "two");
    pair.run("edit.undo", json!({}));
    pair.expect("old");
    let steps = pair.steps();
    let failing = json!({"commands": [set(first, "one"), set((99, 1), "x")]});
    assert!(pair.s.execute("command.batch", &failing).is_err());
    pair.expect("old");
    assert_eq!(pair.steps(), steps);
}

#[test]
fn an_edit_that_is_refused_changes_neither() {
    let mut pair = Pair::showing("old");
    let (page, id) = pair.first;
    assert!(pair.s.execute("shape.set_text", &json!({"page": page, "id": id, "text": "a\u{1}b"})).is_err());
    set_cell(&mut pair.s, (page, id), "LockTextEdit", "1");
    assert!(pair.s.execute("shape.set_text", &json!({"page": page, "id": id, "text": "new"})).is_err());
    pair.expect("old");
}

#[test]
fn where_one_step_changes_both_to_other_texts_the_first_page_gives_its_text() {
    let mut pair = Pair::showing("Go one");
    let (first, second) = (pair.first, pair.second);
    set_cell(&mut pair.s, second, "LockTextEdit", "1");
    pair.set(first, "Go two");
    set_cell(&mut pair.s, second, "LockTextEdit", "0");
    assert_eq!(pair.texts(), ["Go two", "Go one"], "the control: they differ");
    pair.follows("edit.replace", json!({"what": "Go", "with": "Turn", "scope": "all"}), "Turn two");
}

// ------------------------------------------------------------------------------------------------------------------- the life of the pair

#[test]
fn a_page_renamed_or_moved_a_group_another_form_and_another_shape_keep_the_pair() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    pair.run("page.rename", json!({"id": second.0, "name": "Renamed"}));
    pair.run("page.move", json!({"id": second.0, "to": 0}));
    pair.set(first, "a");
    pair.expect("a");
    pair.run("shape.run_action", json!({"page": second.0, "id": second.1, "row": "Row_3"}));
    pair.set(first, "b");
    pair.expect("b");
    let beside = drop_at(&mut pair.s, "process", first.0, 5.0, 3.0);
    pair.run("shape.group", json!({"page": first.0, "ids": [first.1, beside]}));
    pair.set(first, "c");
    pair.expect("c");
    pair.set(second, "d");
    pair.expect("d");
    let changed = pair.run("shape.change", json!({"page": second.0, "ids": [second.1], "master": "decision"}));
    let now = (second.0, u32::try_from(changed["changed"][0].as_u64().unwrap()).unwrap());
    pair.set(first, "e");
    assert_eq!([shown(&pair.s, first), shown(&pair.s, now)], ["e", "e"]);
    pair.set(now, "f");
    assert_eq!([shown(&pair.s, first), shown(&pair.s, now)], ["f", "f"]);
}

#[test]
fn a_person_parts_the_pair_by_deleting_the_row_on_one_of_them() {
    let mut pair = Pair::showing("old");
    let (first, second) = (pair.first, pair.second);
    pair.run("sheet.delete_row", json!({"page": second.0, "id": second.1, "section": "User", "row": "DiaCraftTwin"}));
    pair.set(first, "A");
    pair.set(second, "B");
    assert_eq!(pair.texts(), ["A", "B"]);
}

#[test]
fn both_shapes_of_a_pair_moved_together_stay_a_pair() {
    let mut s = blank_session();
    let (a, b) = (drop_at(&mut s, "off_page_reference", 1, 2.0, 3.0), drop_at(&mut s, "off_page_reference", 1, 5.0, 3.0));
    name_twin(&mut s, (1, a), &format!("1/{b}"));
    name_twin(&mut s, (1, b), &format!("1/{a}"));
    let to = number(&run(&mut s, "page.add", json!({"name": "Two"})), "id");
    let moved = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": to, "ids": [a, b]}));
    let [a, b] = [0_usize, 1].map(|at| (to, u32::try_from(moved["ids"][at].as_u64().unwrap()).unwrap()));
    run(&mut s, "shape.set_text", json!({"page": to, "id": a.1, "text": "A"}));
    assert_eq!([text(&s, a.0, a.1), text(&s, b.0, b.1)], ["A", "A"]);
}
