//! What names a shape from outside it keeps naming that shape after a save into an `.odg`: a comment on it, an issue of Check Diagram and a link of a data set. The reader
//! numbers a page's shapes by their place, so a save that puts, takes away or moves a shape gives the named ones their `ID`s.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, open_drawing, rect};

const NAMES: [&str; 4] = ["one", "two", "three", "four"];
const WORDS_FLAT: &str = "1 comment on a group was saved as a comment of its page, because a flat file cannot name the group";

// ---------------------------------------------------------------------------------------------------------------------- links of a data set

const CSV: &str = "ID,Name\n1,Ann\n2,Bo\n3,Cy\n";

// ---------------------------------------------------------------------------------------------------------------------- the drawings and what they hold

/// The rectangle called `name` (which is its text too), `at` places down the page.
fn box_at(name: &str, at: u32) -> String {
    rect(name, (1.0, 1.0 + 3.0 * f64::from(at), 3.0, 2.0), name)
}

/// A drawing of another program, with no data of DiaCraft's, of the rectangles `one` to the `n`th.
fn foreign(n: usize) -> Drawing {
    Drawing::new().page(&(0..n).map(|k| box_at(NAMES[k], u32::try_from(k).unwrap())).collect::<String>())
}

/// A drawing of another program whose last shape is a group of the rectangles `three` and `four`, after `one` and `two`.
fn foreign_with_group() -> Drawing {
    let members = format!("{}{}", box_at("three", 2), box_at("four", 3));
    Drawing::new().page(&format!("{}{}<draw:g draw:name=\"G\">{members}</draw:g>", box_at("one", 0), box_at("two", 1)))
}

/// What a shape is called: its name, or for a group the names of its members.
fn called(shape: &Shape) -> String {
    if shape.children.is_empty() {
        return shape.name_u.as_deref().unwrap_or("?").to_owned();
    }
    let mut members: Vec<String> = shape.children.iter().map(|c| called(c)).collect();
    members.sort();
    format!("group of {}", members.join("+"))
}

fn find<'a>(shapes: impl Iterator<Item = &'a std::sync::Arc<Shape>>, id: u32) -> Option<&'a Shape> {
    let mut stack: Vec<&Shape> = shapes.map(|s| &**s).collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return Some(shape);
        }
        stack.extend(shape.children.iter().map(|c| &**c));
    }
    None
}

/// The shape of page `page` called `name`, members of groups too.
fn shape_named<'a>(doc: &'a Document, page: u32, name: &str) -> &'a Shape {
    let mut stack: Vec<&Shape> = doc.page(page).unwrap().shapes.iter().map(|s| &**s).collect();
    while let Some(shape) = stack.pop() {
        if called(shape) == name {
            return shape;
        }
        stack.extend(shape.children.iter().map(|c| &**c));
    }
    panic!("no shape {name}")
}

/// What the shape `id` of page `page` is called, or `nothing` for a number no shape of the page has.
fn called_at(doc: &Document, page: u32, id: u32) -> String {
    doc.page(page).and_then(|p| find(p.shapes.iter(), id)).map_or_else(|| "nothing".to_owned(), called)
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn id(s: &Session, name: &str) -> u32 {
    shape_named(s.document().unwrap(), page_of(s), name).id
}

/// The comments of the drawing, each as its text and what it is on: the shape's name, or `the page`.
fn comments(s: &Session) -> Vec<(String, String)> {
    let doc = s.document().unwrap();
    let mut out: Vec<(String, String)> =
        doc.comments.iter().map(|c| (c.text.to_string(), c.shape.map_or_else(|| "the page".to_owned(), |id| called_at(doc, c.page, id)))).collect();
    out.sort();
    out
}

fn comment(s: &mut Session, on: &str, text: &str) {
    let (page, id) = (page_of(s), id(s, on));
    run(s, "comment.add", json!({ "page": page, "id": id, "text": text }));
}

fn delete(s: &mut Session, name: &str) {
    let id = id(s, name);
    run(s, "shape.delete", json!({ "ids": [id] }));
}

fn group(s: &mut Session, names: &[&str]) {
    let ids: Vec<u32> = names.iter().map(|name| id(s, name)).collect();
    run(s, "shape.group", json!({ "ids": ids }));
}

/// A rectangle beneath the others, as a person draws one and sends it to the back.
fn add_below(s: &mut Session) {
    let page = page_of(s);
    let new = run(s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[6.0, 1.0], [7.0, 2.0]] }))["id"].clone();
    run(s, "shape.order", json!({ "ids": [new], "to": "back" }));
}

fn to_front(s: &mut Session, name: &str) {
    let id = id(s, name);
    run(s, "shape.order", json!({ "ids": [id], "to": "front" }));
}

/// `s` saved into its own file and `file` opened in a session of its own: the answer of the save, and that session.
fn save_and_open(s: &mut Session, dir: &Dir, file: &str) -> (Value, Session) {
    let saved = run(s, "file.save", json!({}));
    (saved, opened(&dir.path(file)))
}

fn assert_on(back: &Session, want: &[(&str, &str)], saved: &Value) {
    let mut want: Vec<(String, String)> = want.iter().map(|(text, on)| ((*text).to_owned(), (*on).to_owned())).collect();
    want.sort();
    assert_eq!(comments(back), want, "the save's warnings: {}", saved["warnings"]);
}

// ---------------------------------------------------------------------------------------------------------------------- comments on a shape

/// A comment stays on its shape when a shape before it is deleted, and again after another delete and save of the same session.
#[test]
fn a_comment_stays_on_its_shape_when_shapes_before_it_are_deleted() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign(4));
    comment(&mut s, "three", "on three");
    delete(&mut s, "one");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on three", "three")], &saved);
    delete(&mut s, "two");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on three", "three")], &saved);
}

#[test]
fn a_comment_stays_on_its_shape_when_a_shape_is_added_below_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign(3));
    comment(&mut s, "three", "on three");
    add_below(&mut s);
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on three", "three")], &saved);
}

#[test]
fn a_comment_stays_on_its_shape_when_the_order_of_the_shapes_changes() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign(3));
    comment(&mut s, "three", "on three");
    to_front(&mut s, "one");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on three", "three")], &saved);
}

/// Group puts shapes in a `draw:g`, which moves the place of the others, and moves a commented shape into it.
#[test]
fn a_comment_stays_on_its_shape_when_shapes_are_grouped() {
    for members in [["one", "two"], ["two", "three"]] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &foreign(4));
        comment(&mut s, "three", "on three");
        comment(&mut s, "four", "on four");
        group(&mut s, &members);
        let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
        assert_on(&back, &[("on three", "three"), ("on four", "four")], &saved);
    }
}

#[test]
fn a_comment_stays_on_a_group_of_the_file_when_a_shape_before_it_is_deleted() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign_with_group());
    comment(&mut s, "group of four+three", "on the group");
    delete(&mut s, "one");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on the group", "group of four+three")], &saved);
    delete(&mut s, "two");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on the group", "group of four+three")], &saved);
}

/// A group with no name is found by its place in the file, and keeps its comment.
#[test]
fn a_comment_stays_on_a_group_with_no_name_when_a_shape_before_it_is_deleted() {
    let dir = Dir::new();
    let members = format!("{}{}", box_at("three", 2), box_at("four", 3));
    let drawing = Drawing::new().page(&format!("{}{}<draw:g>{members}</draw:g>", box_at("one", 0), box_at("two", 1)));
    let mut s = open_drawing(&dir, &drawing);
    comment(&mut s, "group of four+three", "on the group");
    delete(&mut s, "one");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on the group", "group of four+three")], &saved);
}

/// A group made in the session has an `ID` no place gives it, and a save from the file writes it.
#[test]
fn a_comment_stays_on_a_group_made_after_the_file_was_opened() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign(4));
    delete(&mut s, "one");
    group(&mut s, &["two", "three"]);
    comment(&mut s, "group of three+two", "on the group");
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_on(&back, &[("on the group", "group of three+two")], &saved);
}

/// A drawing with no file is written whole, and the group's `ID` is written too.
#[test]
fn a_comment_stays_on_a_group_when_a_drawing_with_no_file_is_saved_as_odg() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let page = page_of(&s);
    for k in 0..4_u32 {
        let x = 1.0 + 1.5 * f64::from(k);
        let made = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 2.0]] }))["id"].clone();
        run(&mut s, "shape.rename", json!({ "id": made, "name": NAMES[usize::try_from(k).unwrap()] }));
    }
    delete(&mut s, "one");
    group(&mut s, &["two", "three"]);
    comment(&mut s, "group of three+two", "on the group");
    run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let back = opened(&dir.path("new.odg"));
    assert_eq!(comments(&back), [("on the group".to_owned(), "group of three+two".to_owned())]);
}

// ---------------------------------------------------------------------------------------------------------------------- a flat drawing

fn flat(dir: &Dir, drawing: &Drawing) -> Session {
    open_bytes_in(dir, "a.fodg", &drawing.flat_bytes())
}

#[test]
fn a_comment_stays_on_its_shape_when_a_flat_drawing_is_saved_after_a_delete() {
    let dir = Dir::new();
    let mut s = flat(&dir, &foreign(3));
    comment(&mut s, "three", "on three");
    delete(&mut s, "one");
    let (saved, back) = save_and_open(&mut s, &dir, "a.fodg");
    assert_on(&back, &[("on three", "three")], &saved);
    let warnings = saved["warnings"].to_string();
    assert!(!warnings.contains("comment on a group"), "{warnings}");
}

/// A flat drawing has no place for a group's `ID`: the comment is kept as one of the page, and the save says it.
#[test]
fn a_comment_on_a_group_of_a_flat_drawing_whose_shapes_move_is_saved_as_a_comment_of_the_page() {
    let dir = Dir::new();
    let mut s = flat(&dir, &foreign_with_group());
    comment(&mut s, "group of four+three", "on the group");
    delete(&mut s, "one");
    let (saved, back) = save_and_open(&mut s, &dir, "a.fodg");
    assert_on(&back, &[("on the group", "the page")], &saved);
    let warnings = saved["warnings"].to_string();
    assert!(warnings.contains(WORDS_FLAT), "{warnings}");
}

/// Nothing moves a place, so the group keeps its number and the comment stays on it.
#[test]
fn a_comment_on_a_group_of_a_flat_drawing_that_moves_nothing_stays_on_the_group() {
    let dir = Dir::new();
    let mut s = flat(&dir, &foreign_with_group());
    comment(&mut s, "group of four+three", "on the group");
    let (saved, back) = save_and_open(&mut s, &dir, "a.fodg");
    assert_on(&back, &[("on the group", "group of four+three")], &saved);
    let warnings = saved["warnings"].to_string();
    assert!(!warnings.contains("comment on a group"), "{warnings}");
}

// ---------------------------------------------------------------------------------------------------------------------- issues of Check Diagram

/// A drawing of another program of four rectangles that overlap one another in a row, and a connector that is glued to none of them.
fn foreign_checked() -> Drawing {
    let line = r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="line" svg:x1="8cm" svg:y1="20cm" svg:x2="12cm" svg:y2="22cm" svg:d="M 8000 20000 L 12000 22000" svg:viewBox="0 0 12001 22001"><text:p/></draw:connector>"#;
    let boxes: String = (0..4_u32).map(|k| rect(NAMES[k as usize], (1.0 + 2.0 * f64::from(k), 1.0, 3.0, 2.0), NAMES[k as usize])).collect();
    Drawing::new().page(&format!("{boxes}{line}"))
}

/// Each issue that names a shape, as its rule, the shape's name, and whether it is ignored.
fn issues(s: &mut Session) -> Vec<(String, String, bool)> {
    let listed = run(s, "process.issues", json!({ "show_ignored": true }))["issues"].as_array().unwrap().clone();
    let doc = s.document().unwrap();
    let mut out: Vec<(String, String, bool)> = listed
        .iter()
        .filter_map(|i| {
            let id = u32::try_from(i["shape"].as_u64()?).unwrap();
            let page = u32::try_from(i["page"].as_u64().unwrap()).unwrap();
            Some((i["name_u"].as_str().unwrap().to_owned(), called_at(doc, page, id), i["ignored"].as_bool().unwrap()))
        })
        .collect();
    out.sort();
    out
}

/// Check Diagram on a foreign drawing, saved and opened again in the same file, so that its issues are the file's.
fn checked(dir: &Dir) -> Session {
    let mut s = open_drawing(dir, &foreign_checked());
    run(&mut s, "process.check_diagram", json!({}));
    let listed = issues(&mut s);
    assert!(listed.len() >= 4, "the check raises an issue on each of the shapes: {listed:?}");
    run(&mut s, "file.save", json!({}));
    s
}

/// The session saved, opened again, shows each issue on the shape the session shows it on, and `issue_shapes` gives that shape.
fn assert_issues_stay(s: &mut Session, dir: &Dir) {
    let want = issues(s);
    let (saved, mut back) = save_and_open(s, dir, "a.odg");
    assert_eq!(issues(&mut back), want, "the save's warnings: {}", saved["warnings"]);
    let listed = run(&mut back, "process.issues", json!({ "show_ignored": true }))["issues"].as_array().unwrap().clone();
    let of_shape = listed.iter().find(|i| i["shape"].is_u64()).expect("an issue on a shape");
    let shapes = run(&mut back, "process.issue_shapes", json!({ "issue": of_shape["id"] }));
    assert_eq!(shapes["shape"], of_shape["shape"]);
}

#[test]
fn the_issues_stay_on_their_shapes_when_a_shape_is_deleted() {
    let dir = Dir::new();
    let mut s = checked(&dir);
    delete(&mut s, "one");
    assert_issues_stay(&mut s, &dir);
}

#[test]
fn the_issues_stay_on_their_shapes_when_a_shape_is_added_below_or_the_order_changes() {
    let dir = Dir::new();
    let mut s = checked(&dir);
    add_below(&mut s);
    assert_issues_stay(&mut s, &dir);
    to_front(&mut s, "two");
    assert_issues_stay(&mut s, &dir);
}

#[test]
fn an_ignored_issue_stays_ignored_for_the_same_shape() {
    let dir = Dir::new();
    let mut s = checked(&dir);
    let listed = run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().clone();
    let three = id(&s, "three");
    let ignored = listed.iter().find(|i| i["shape"] == three).expect("an issue on three");
    run(&mut s, "process.ignore_issue", json!({ "issue": ignored["id"] }));
    delete(&mut s, "one");
    assert_issues_stay(&mut s, &dir);
}

/// The table of names imported into the drawing, as its data set. A link gives a shape no data graphic, which would make a group of a shape of the file.
fn imported(s: &mut Session, dir: &Dir) -> Value {
    run(s, "data_graphic.after_link", json!({ "on": false }));
    let csv = dir.write("names.csv", CSV.as_bytes());
    run(s, "data.import", json!({ "kind": "csv", "path": csv, "key": ["ID"] }))["set"].clone()
}

/// A foreign drawing of the rectangles `one` and `two` and a group, with the rows of a table linked to the group and to `two`, which has no Shape Data of its own.
fn linked(dir: &Dir) -> Session {
    let mut s = open_drawing(dir, &foreign_with_group());
    let set = imported(&mut s, dir);
    for (row, name) in [(1, "group of four+three"), (2, "two")] {
        let shape = id(&s, name);
        run(&mut s, "data.link", json!({ "set": set, "row": row, "shapes": [shape] }));
    }
    s
}

/// The shapes linked to rows, by name.
fn links(s: &Session) -> Vec<(u32, String)> {
    let doc = s.document().unwrap();
    let mut out: Vec<(u32, String)> =
        doc.data_sets.iter().flat_map(|set| set.links()).map(|link| (link.row, called_at(doc, link.page, link.shape))).collect();
    out.sort();
    out
}

/// The values of the Shape Data rows of the shape called `name`.
fn data_of(s: &Session, name: &str) -> Vec<String> {
    let shape = shape_named(s.document().unwrap(), page_of(s), name);
    let sections = shape.sheet.sections.iter().filter(|x| x.name.as_str() == "Property");
    sections.flat_map(|x| x.rows.iter()).filter_map(|row| row.cells.get("Value")?.value.as_ref().map(|v| v.text().to_owned())).collect()
}

/// The links are the two the session made, and a refresh writes into those shapes.
fn assert_links_stay(back: &mut Session, dir: &Dir, saved: &Value) {
    let want = [(1, "group of four+three".to_owned()), (2, "two".to_owned())];
    assert_eq!(links(back), want, "the save's warnings: {}", saved["warnings"]);
    dir.write("names.csv", b"ID,Name\n1,Ann2\n2,Bo2\n3,Cy\n");
    run(back, "data.refresh", json!({ "trust": true }));
    for (name, value) in [("group of four+three", "Ann2"), ("two", "Bo2")] {
        assert!(data_of(back, name).iter().any(|v| v == value), "{name}: {:?}", data_of(back, name));
    }
}

#[test]
fn a_link_stays_on_its_group_and_shape_when_a_shape_before_them_is_deleted() {
    let dir = Dir::new();
    let mut s = linked(&dir);
    delete(&mut s, "one");
    let (saved, mut back) = save_and_open(&mut s, &dir, "a.odg");
    assert_links_stay(&mut back, &dir, &saved);
}

#[test]
fn a_link_stays_on_its_group_and_shape_when_a_shape_is_added_below_or_the_order_changes() {
    for change in [add_below as fn(&mut Session), |s: &mut Session| to_front(s, "one")] {
        let dir = Dir::new();
        let mut s = linked(&dir);
        change(&mut s);
        let (saved, mut back) = save_and_open(&mut s, &dir, "a.odg");
        assert_links_stay(&mut back, &dir, &saved);
    }
}

#[test]
fn a_link_stays_on_its_group_and_shape_when_the_drawing_is_saved_as_another_odg() {
    let dir = Dir::new();
    let mut s = linked(&dir);
    delete(&mut s, "one");
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let mut back = opened(&dir.path("b.odg"));
    assert_links_stay(&mut back, &dir, &saved);
}

/// A link added after a save that gave the shapes new places is written with the numbers the session has, so the save writes those numbers.
#[test]
fn a_link_added_after_a_save_that_moved_the_shapes_stays_on_its_shape() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign(3));
    delete(&mut s, "one");
    run(&mut s, "file.save", json!({}));
    let set = imported(&mut s, &dir);
    let shape = id(&s, "two");
    run(&mut s, "data.link", json!({ "set": set, "row": 2, "shapes": [shape] }));
    let (saved, back) = save_and_open(&mut s, &dir, "a.odg");
    assert_eq!(links(&back), [(2, "two".to_owned())], "the save's warnings: {}", saved["warnings"]);
}
