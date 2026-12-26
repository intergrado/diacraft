//! **A locked text** (`LockTextEdit`): a program's `shape.set_text` obeys the lock as a person's typing does,
//! while what writes texts as part of other work, such as an org chart made from a table, goes on.

use diacraft_doc::{CellAddr, CellEdit, Owner, ShapeRef, SheetRef, TextPart, Value as Cell, WriteOrigin};
use diacraft_engine::draw::{text_edit_refusal, text_view};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::protect::move_lock::lock;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

const EMPLOYEES: &str = "Identifier,Reports To,Name,Title\nA,,Mina,Director\nB,A,Jae,Manager\n";

fn parts(s: &Session, id: u32) -> Vec<TextPart> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().text.as_ref().map_or_else(Vec::new, |text| text.parts.clone())
}

fn chars(s: &Session, id: u32) -> String {
    text_view(doc(s), 1, id).unwrap().chars
}

/// The words a locked text refuses in.
fn locked_words(id: u32) -> String {
    format!("the text of shape {id} is locked (its LockTextEdit cell is on)")
}

fn set_lock(s: &mut Session, id: u32, on: bool) {
    run(s, "shape.protect", json!({"ids": [id], "locks": {"text_edit": on}}));
}

/// A rectangle that reads `Quillet` and has its text locked.
fn locked_quillet(s: &mut Session) -> u32 {
    let id = drop_shape(s, "rectangle", 2.0, 2.0);
    run(s, "shape.set_text", json!({"id": id, "text": "Quillet"}));
    set_lock(s, id, true);
    id
}

fn refused(s: &mut Session, params: &Value) -> String {
    s.execute("shape.set_text", params).unwrap_err().to_string()
}

#[test]
fn shape_set_text_refuses_a_locked_text_with_nothing_changed_and_works_once_the_lock_is_off() {
    let mut s = blank_session();
    let id = locked_quillet(&mut s);
    let before = snapshot(&s);
    for params in [
        json!({"id": id, "text": "Finch"}),
        json!({"id": id, "text": "Finch", "start": 0, "end": 7}),
        json!({"id": id, "text": "s", "start": 7, "end": 7}),
        json!({"id": id, "edits": [{"start": 0, "end": 1, "text": "q"}]}),
        // The text it has already is refused too, as typing on the shape is.
        json!({"id": id, "text": "Quillet"}),
        json!({"id": id, "text": ""}),
    ] {
        let message = refused(&mut s, &params);
        assert!(message.contains(&locked_words(id)), "{params}: {message}");
        assert_eq!(snapshot(&s), before, "{params}: nothing changed, and no undo step");
    }
    set_lock(&mut s, id, false);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Finch"}));
    assert_eq!(chars(&s, id), "Finch");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn text_insert_and_text_insert_field_refuse_a_locked_text_with_nothing_changed() {
    let mut s = blank_session();
    let id = locked_quillet(&mut s);
    let before = snapshot(&s);
    for (command, params) in [
        ("text.insert", json!({"id": id, "text": "s"})),
        ("text.insert", json!({"id": id, "text": "s", "at": 0})),
        ("text.insert", json!({"id": id, "text": "q", "at": 0, "to": 1})),
        ("text.insert_field", json!({"id": id, "category": "page", "field": "page_number"})),
    ] {
        let message = s.execute(command, &params).map(|answer| answer.to_string()).unwrap_or_else(|e| e.to_string());
        assert!(message.contains(&locked_words(id)), "{command} {params}: {message}");
        assert_eq!(snapshot(&s), before, "{command} {params}: nothing changed, and no undo step");
    }
    set_lock(&mut s, id, false);
    run(&mut s, "text.insert", json!({"id": id, "text": "s"}));
    assert_eq!(chars(&s, id), "Quillets");
}

#[test]
fn data_callout_fields_and_the_title_of_a_border_refuse_a_locked_text() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 5.0);
    run(&mut s, "shapedata.define", json!({"id": shape, "fields": [{"label": "Owner", "type": "string", "value": "Ada"}]}));
    let callout = drop_shape(&mut s, "callouts.custom-callout-1", 6.0, 8.0);
    run(&mut s, "callout.attach", json!({"id": callout, "target": shape}));
    set_lock(&mut s, callout, true);
    let before = snapshot(&s);
    let message = s.execute("callout.fields", &json!({"id": callout, "rows": ["Owner"]})).map(|a| a.to_string()).unwrap_or_else(|e| e.to_string());
    assert!(message.contains(&locked_words(callout)), "{message}");
    assert_eq!(snapshot(&s), before, "the callout keeps its words");

    let design = run(&mut s, "page.design_border", json!({"design": "harbor-docket", "page": 1}));
    let back = u32::try_from(design["background_page"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.design_title", json!({"text": "Quarterly plan", "page": 1}));
    let title = shape_reading(&s, back, "Quarterly plan");
    run(&mut s, "shape.protect", json!({"ids": [title], "page": back, "locks": {"text_edit": true}}));
    let before = snapshot(&s);
    let message = s.execute("page.design_title", &json!({"text": "Other", "page": 1})).map(|a| a.to_string()).unwrap_or_else(|e| e.to_string());
    assert!(message.contains(&locked_words(title)), "{message}");
    assert_eq!(snapshot(&s), before, "the title keeps its words");
}

/// The id of the shape on page `page`, at any depth, whose text reads `words`.
fn shape_reading(s: &Session, page: u32, words: &str) -> u32 {
    let mut lists = vec![&doc(s).page(page).unwrap().shapes];
    while let Some(list) = lists.pop() {
        for shape in list.iter() {
            if text_view(doc(s), page, shape.id).is_some_and(|view| view.chars == words) {
                return shape.id;
            }
            lists.push(&shape.children);
        }
    }
    panic!("no shape of page {page} reads {words}")
}

#[test]
fn the_formats_of_letters_are_not_the_text_lock_s_to_bar() {
    // Formatting is `LockFormat`'s.
    let mut s = blank_session();
    let id = locked_quillet(&mut s);
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shape.set_text", json!({"id": id, "edits": [], "formats": [{"start": 0, "end": 7, "bold": true}]}));
    assert_eq!(chars(&s, id), "Quillet");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
}

#[test]
fn a_member_of_a_group_with_a_formula_lock_of_its_own_is_refused_and_the_other_member_is_not() {
    let mut s = blank_session();
    let [first, second] = [1.0, 4.0].map(|y| drop_shape(&mut s, "rectangle", 2.0, y));
    run(&mut s, "shape.set_text", json!({"id": first, "text": "Quillet"}));
    lock(&mut s, first, "LockTextEdit", "IF(Width>0,1,0)");
    run(&mut s, "shape.group", json!({"page": 1, "ids": [first, second]}));
    let before = parts(&s, first);
    let message = refused(&mut s, &json!({"id": first, "text": "Finch"}));
    assert!(message.contains(&locked_words(first)), "{message}");
    assert_eq!(parts(&s, first), before);
    run(&mut s, "shape.set_text", json!({"id": second, "text": "Finch"}));
    assert_eq!(chars(&s, second), "Finch");
}

/// Locks the text of every shape of every master the drawing holds.
fn lock_the_masters(s: &mut Session) {
    s.edit("test: lock the masters' texts", |d| {
        let mut ats: Vec<ShapeRef> = Vec::new();
        for master in d.masters.iter() {
            let owner = Owner::Master(master.id);
            let tops = d.shapes_of(owner).map_or(0, |list| list.len());
            ats.extend((0..tops).filter_map(|index| u32::try_from(index).ok()).map(|index| ShapeRef::top(owner, index)));
        }
        let mut next = 0;
        while let Some(at) = ats.get(next).cloned() {
            next += 1;
            let members = d.shape(&at).map_or(0, |shape| shape.children.len());
            ats.extend((0..members).filter_map(|index| u32::try_from(index).ok()).map(|index| at.child(index)));
        }
        for at in ats {
            d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("LockTextEdit"), CellEdit::Value(Cell::from_text("1")), WriteOrigin::Drawing)
                .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })?;
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn an_org_chart_made_from_a_table_is_still_made_when_the_masters_lock_their_texts() {
    let dir = Dir::new();
    let path = dir.write("people.csv", EMPLOYEES.as_bytes());
    let input = json!({"path": path, "mapping": {"identifier": 0, "reports_to": 1, "name": 2, "title": 3, "properties": [0, 2, 3]}});
    let mut s = blank_session();
    // The first import brings the masters into the drawing, and the second makes its positions from those.
    run(&mut s, "orgchart.import", input.clone());
    let masters = doc(&s).masters.len();
    lock_the_masters(&mut s);
    let made = run(&mut s, "orgchart.import", input);
    assert_eq!((made["positions"].as_u64(), made["links"].as_u64()), (Some(2), Some(1)), "{made}");
    assert_eq!(doc(&s).masters.len(), masters, "the positions are of the locked masters");
    let d = doc(&s);
    for (row, name) in [(0, "Mina"), (1, "Jae")] {
        let made_row = made["rows"].as_array().unwrap().iter().find(|r| r["row"] == row).unwrap();
        let page = u32::try_from(made_row["page"].as_u64().unwrap()).unwrap();
        let id = u32::try_from(made_row["id"].as_u64().unwrap()).unwrap();
        assert!(text_edit_refusal(d, page, id).is_some_and(|why| why.contains("locked")), "the position of {name} holds the master's lock");
        let at = d.find_shape(Owner::Page(page), id).unwrap();
        let shown = |id: u32| text_view(d, page, id).map(|v| v.fields.into_iter().map(|f| f.text).collect::<Vec<_>>()).unwrap_or_default();
        let mut words = diacraft_engine::draw::relayout::org_group::parts(d, &at).name().map(|m| shown(m.id)).unwrap_or_default();
        words.extend(shown(id));
        assert!(words.iter().any(|word| word == name), "{name}: {words:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn change_all_of_the_spelling_leaves_a_locked_text_as_before() {
    let mut s = blank_session();
    let [locked, free] = [1.0, 4.0].map(|y| drop_shape(&mut s, "rectangle", 2.0, y));
    for id in [locked, free] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": "teh end"}));
    }
    set_lock(&mut s, locked, true);
    let done = run(&mut s, "spelling.change_all", json!({"word": "teh", "to": "the"}));
    assert_eq!((done["occurrences"].as_u64(), done["shapes"].as_u64(), done["locked"].as_u64()), (Some(1), Some(1), Some(0)), "{done}");
    assert_eq!((chars(&s, locked), chars(&s, free)), ("teh end".to_owned(), "the end".to_owned()));
}
