//! **A shape a command makes shows the values of its fields at once**: a drop, a paste, a duplicate, a copy of a page, a change of shape and a builder work the fields
//! of the shapes they made out, in their own undo step, with the session's clock. A field that shows the time and already has a text of its own keeps it, and no other shape is touched.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeList, ShapeRef, TextPart, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::draw::worked::Worked;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::container::container::add_container;
use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::doc;
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, run, snapshot};

/// 2030-04-05 12:00 UTC.
const NOW: i64 = 1_901_620_800;
/// Three days later.
const LATER: i64 = NOW + 3 * 86_400;
/// What the Title/Date card shows on [`NOW`] (its picture is `FIELDPICTURE(202)`).
const DATE: &str = "April 5, 2030";

/// The stale texts the box is given: no date yet, a date written long ago, another shape's `ID` and another page's name.
const STALE: [&str; 4] = ["", "May 1, 2001", "99", "Elsewhere"];

/// A drawing whose clock stands at [`NOW`], in UTC.
fn session() -> Session {
    at_noon(blank_session())
}

fn at_noon(mut s: Session) -> Session {
    s.pin_clock(Some(NOW));
    s.pin_zone(None);
    s
}

/// Drops `master` of the Organization Chart stencil at (`x`, `y`) of page 1.
fn drop_org(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let made = run(s, "shape.drop", json!({"master": master, "stencil": "orgchart", "page": 1, "x": x, "y": y}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// The texts of the fields that the shapes of `list` and of what is inside them show, in document order.
fn texts_below(d: &Document, page: u32, list: &ShapeList, path: &mut Vec<u32>, out: &mut Vec<String>) {
    let cells = Worked::new(d);
    for (k, shape) in list.iter().enumerate() {
        path.push(u32::try_from(k).unwrap());
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        out.extend(
            shown_parts_with(&cells, &at).iter().filter_map(|p| if let TextPart::Fld { text, .. } = p { Some(text.to_string()) } else { None }),
        );
        texts_below(d, page, &shape.children, path, out);
        path.pop();
    }
}

/// The texts of the fields of the top-level shape `id` of `page`, its members' included.
fn fields_of(d: &Document, page: u32, id: u32) -> Vec<String> {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("shape {id} is on page {page}"));
    let cells = Worked::new(d);
    let mut out: Vec<String> =
        shown_parts_with(&cells, &at).iter().filter_map(|p| if let TextPart::Fld { text, .. } = p { Some(text.to_string()) } else { None }).collect();
    texts_below(d, page, &d.shape(&at).unwrap().children, &mut at.path.clone(), &mut out);
    out
}

/// The texts of every field on `page`.
fn fields_on(d: &Document, page: u32) -> Vec<String> {
    let mut out = Vec::new();
    texts_below(d, page, &d.page(page).unwrap().shapes, &mut Vec::new(), &mut out);
    out
}

/// What `text.update_fields` finds to change on the drawing: none where every field already shows its value.
fn stale(s: &mut Session) -> Json {
    run(s, "text.update_fields", json!({}))["updated"].clone()
}

#[test]
fn a_dropped_title_date_shows_the_date_at_once() {
    let mut s = session();
    let id = drop_org(&mut s, "orgchart.title-date", 4.0, 5.0);
    assert_eq!(fields_of(doc(&s), 1, id), [DATE]);
    assert_eq!(stale(&mut s), 0, "nothing is left to update");
}

#[test]
fn a_drop_of_another_family_shows_the_date_too() {
    let mut s = session();
    for (family, x) in [("orgchart-raised", 2.0), ("orgchart-tab", 5.0), ("orgchart-underline", 8.0)] {
        let made = run(&mut s, "shape.drop", json!({"master": format!("{family}.title-date"), "stencil": family, "page": 1, "x": x, "y": 4.0}));
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        assert_eq!(fields_of(doc(&s), 1, id), [DATE], "{family}");
    }
}

#[test]
fn undo_takes_the_dropped_shape_and_redo_gives_the_same_date() {
    let mut s = session();
    let before = snapshot(&s);
    let id = drop_org(&mut s, "orgchart.title-date", 4.0, 5.0);
    assert_eq!(s.history().unwrap().undo_len(), before.undo_steps + 1, "one undo step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "undo leaves no trace");
    s.pin_clock(Some(LATER));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(fields_of(doc(&s), 1, id), [DATE], "redo gives the date of the drop");
}

#[test]
fn a_dropped_date_is_held_by_every_file_type_and_a_second_save_is_no_edit() {
    for kind in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let mut s = session();
        drop_org(&mut s, "orgchart.title-date", 4.0, 5.0);
        let path = dir.path(&format!("card.{kind}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let revision = s.revision();
        run(&mut s, "file.save", json!({}));
        assert_eq!(s.revision(), revision, "{kind}: the second save is no edit");
        assert!(!s.is_dirty(), "{kind}: the second save leaves nothing unsaved");
        let mut read = at_noon(blank_session());
        read.pin_clock(Some(LATER));
        run(&mut read, "file.open", json!({"path": path}));
        let page = doc(&read).first_foreground_page().unwrap().id;
        assert_eq!(fields_on(doc(&read), page), [DATE], "{kind}: the file holds the shown text");
    }
}

/// A box with four fields: the current date with no text yet, one with a text of its own, the shape's `ID` and the page's name.
fn labelled(id: u32) -> ShapeBuilder {
    let row = |b: ShapeBuilder, ix: u32, formula: &str, format: &str, kind: &str| {
        let field = |cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(ix), cell);
        b.set(field("Value"), Cell::with_formula(formula, Some(Value::from_text(""))).with_unit("STR"))
            .set(field("Format"), Cell::constant(Value::from_text(format)).with_unit("STR"))
            .set(field("Type"), Cell::constant(Value::from_text(kind)))
    };
    let mut shape =
        ShapeBuilder::new(id).cell("PinX", "3").cell("PinY", "4").cell("Width", "2").cell("Height", "1").cell("LocPinX", "1").cell("LocPinY", "0.5");
    shape = row(shape, 0, "NOW()", "{<202>}", "5");
    shape = row(shape, 1, "NOW()", "{<202>}", "5");
    shape = row(shape, 2, "ID()", "0", "2");
    row(shape, 3, "PAGENAME()", "@", "0")
}

/// The fields of [`labelled`] with the texts `texts`, one on a line.
fn parts(texts: [&str; 4]) -> Vec<TextPart> {
    let mut out = Vec::new();
    for (ix, text) in (0_u32..).zip(texts) {
        if ix > 0 {
            out.push(TextPart::Chars(Arc::from("\n")));
        }
        out.push(TextPart::Fld { ix, text: Arc::from(text) });
    }
    out
}

/// A drawing with the box `1`, its texts stale as a file may hold them: put in by an edit that no command made, so nothing works its fields out.
fn with_box() -> Session {
    let built = DocBuilder::new().page(1, PageBuilder::new().shape(labelled(1).text_parts(parts(STALE)))).build();
    let mut s = session();
    let shape = built.pages.get(0).unwrap().shapes.iter().next().unwrap().clone();
    s.edit("test: the box", |d| {
        Arc::make_mut(d.pages.get_mut(0).unwrap()).shapes.push(shape);
        Ok(())
    })
    .unwrap();
    assert_eq!(fields_of(doc(&s), 1, 1), STALE, "the box starts stale");
    s
}

/// What a copy of the box shows: the date it had none of, the date it had, its own `ID` and its page's name.
fn copy_shows(d: &Document, page: u32, id: u32) -> Vec<String> {
    let name = d.page(page).unwrap().name.clone();
    assert_eq!(fields_of(d, page, id), [DATE.to_owned(), "May 1, 2001".to_owned(), id.to_string(), name.to_string()]);
    fields_of(d, page, id)
}

fn first_id(answer: &Json) -> u32 {
    u32::try_from(answer["ids"][0].as_u64().unwrap_or_else(|| panic!("no ids in {answer}"))).unwrap()
}

#[test]
fn a_duplicate_works_out_the_fields_of_its_copy_and_leaves_the_original() {
    let mut s = with_box();
    let copy = first_id(&run(&mut s, "shape.duplicate", json!({"ids": [1]})));
    copy_shows(doc(&s), 1, copy);
    assert_eq!(fields_of(doc(&s), 1, 1), STALE, "the original is no shape the command made");
}

#[test]
fn a_drag_with_the_control_key_works_out_the_fields_of_its_copy() {
    let mut s = with_box();
    let copy = first_id(&run(&mut s, "shape.duplicate", json!({"ids": [1], "dx": 3.0, "dy": 1.0})));
    copy_shows(doc(&s), 1, copy);
}

#[test]
fn a_paste_works_out_the_fields_of_what_it_pastes() {
    let mut s = with_box();
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let copy = first_id(&run(&mut s, "edit.paste", json!({})));
    copy_shows(doc(&s), 1, copy);
}

#[test]
fn a_shape_brought_from_another_drawing_shows_the_fields_of_where_it_lands() {
    let mut s = with_box();
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let bytes = fragment_of(&s);
    let mut dest = session();
    let other = drop_org(&mut dest, "orgchart.title", 6.0, 6.0);
    let answer = paste_from(&mut dest, &bytes);
    let copy = first_id(&answer);
    assert_ne!(copy, other);
    copy_shows(doc(&dest), 1, copy);
}

#[test]
fn a_copy_of_a_page_works_out_its_fields_against_the_new_page() {
    let mut s = with_box();
    let answer = run(&mut s, "page.duplicate", json!({"id": 1}));
    let page = u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id in {answer}"))).unwrap();
    assert_ne!(page, 1);
    let copy = doc(&s).page(page).unwrap().shapes.iter().next().unwrap().id;
    copy_shows(doc(&s), page, copy);
    // The page rule of an added page works every page's fields out with no clock: the first page's box shows its own `ID` and page, and keeps its dates.
    assert_eq!(fields_of(doc(&s), 1, 1), ["", "May 1, 2001", "1", "Page-1"], "the first page's box keeps its dates");
}

#[test]
fn a_change_of_shape_shows_the_fields_of_the_shape_it_makes() {
    let mut s = session();
    let id = drop_org(&mut s, "orgchart.title", 4.0, 5.0);
    let answer = run(&mut s, "shape.change", json!({"ids": [id], "master": "orgchart.title-date", "stencil": "orgchart"}));
    let changed = u32::try_from(answer["changed"][0].as_u64().unwrap_or_else(|| panic!("nothing changed in {answer}"))).unwrap();
    assert_eq!(fields_of(doc(&s), 1, changed), [DATE]);
}

#[test]
fn a_drop_into_a_container_and_onto_a_connector_shows_the_date() {
    let mut s = session();
    add_container(&mut s, json!({"x": 3.0, "y": 5.0, "width": 4.0, "height": 3.0}));
    let inside = drop_org(&mut s, "orgchart.title-date", 3.0, 5.0);
    assert_eq!(fields_of(doc(&s), 1, inside), [DATE]);
    run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 2.0}, "to": {"x": 9.0, "y": 2.0}, "page": 1}));
    let on_line = drop_org(&mut s, "orgchart.title-date", 5.0, 2.0);
    assert_eq!(fields_of(doc(&s), 1, on_line), [DATE]);
}

#[test]
fn a_drawing_made_from_a_template_shows_the_date_of_its_making() {
    let dir = Dir::new();
    let mut s = session();
    drop_org(&mut s, "orgchart.title-date", 4.0, 5.0);
    let path = dir.path("card.diacraft-template");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut made = session();
    made.pin_clock(Some(LATER));
    run(&mut made, "file.open", json!({"path": path}));
    assert_eq!(fields_on(doc(&made), 1), ["April 8, 2030"]);
}

#[test]
fn a_file_that_is_opened_shows_what_it_holds() {
    let dir = Dir::new();
    let mut s = with_box();
    let path = dir.path("stale.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut read = session();
    run(&mut read, "file.open", json!({"path": path}));
    let page = doc(&read).first_foreground_page().unwrap().id;
    assert_eq!(fields_on(doc(&read), page), STALE);
}

#[test]
fn an_imported_organization_chart_holds_every_field() {
    let dir = Dir::new();
    let path = dir.path("people.csv");
    std::fs::write(&path, "Unique_ID,Reports_To,Name,Title\n1,,Ada,Director\n2,1,Ben,Manager\n").unwrap();
    let mut s = session();
    run(&mut s, "orgchart.import", json!({"path": path}));
    assert!(!fields_on(doc(&s), 1).is_empty(), "the positions hold fields");
    assert_eq!(stale(&mut s), 0);
}

#[test]
fn a_schedule_builder_holds_every_field() {
    let mut s = session();
    for (master, x) in [("calendar.month", 3.0), ("gantt.gantt-chart-frame", 8.0)] {
        let stencil = master.split_once('.').map(|(stencil, _)| stencil).unwrap();
        run(&mut s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": 4.0}));
    }
    assert_eq!(stale(&mut s), 0);
}
