//! A shape of a drawing opened from an `.odg` that is renamed, moved or worked out from another is saved as the session shows it: its own element says the new name, the new curve and the new
//! outline. The drawings are written by hand from the standard (`odg_build.rs`), and every edit is a command.

use diacraft_doc::{Document, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

/// A page of `shapes` opened from the file `a.odg` of `dir`.
fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The shape called `name` of the first page, at the top level or in a group of it.
fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let page = doc.pages.get(0).unwrap();
    let members = page.shapes.iter().flat_map(|s| s.children.iter());
    page.shapes.iter().chain(members).find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The number the cell of a row of the first `Geometry` section holds, by the row's place (0 for the section's own cells).
fn geometry(shape: &Shape, row: usize, cell: &str) -> Option<f64> {
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(0)))?;
    let cells = if row == 0 { &section.cells } else { &section.rows.get(row - 1)?.cells };
    cells.get(cell)?.value.as_ref()?.number()
}

/// The drawing read again from the file called `name`.
fn again(dir: &Dir, name: &str) -> Session {
    open_bytes_in(dir, "again.odg", &dir.read(name))
}

/// The warnings of a save.
fn warnings(said: &Value) -> Vec<String> {
    said["warnings"].as_array().map_or_else(Vec::new, |list| list.iter().map(|w| w.as_str().unwrap_or_default().to_owned()).collect())
}

/// A shape of the file renamed by the command is saved, and the file's own name attribute says the new name (`draw:name` is written again when the name is edited).
#[test]
fn a_renamed_shape_is_saved_with_its_new_name_in_the_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, &rect("Box A", (1.0, 1.0, 3.0, 2.0), "A"));
    let id = id_of(s.document().unwrap(), 0, "Box A");
    run(&mut s, "shape.rename", json!({ "id": id, "name": "Box B" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save of a renamed shape: {}", said.unwrap_err());
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"draw:name="Box B""#) && !content.contains("Box A"), "{content}");
}

/// A curved connector of the file that is moved has its curve written where it is now, as every other route is.
#[test]
fn a_moved_curved_connector_is_saved_with_its_curve_at_the_new_place() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:connector draw:style-name="gr1" draw:name="k" draw:type="curve" svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="6cm" svg:d="M2000 2000c2500 0 2500 4000 5000 4000" svg:viewBox="0 0 5001 4001"/>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "k");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": 0.0 }));
    let said = run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:x1="4.54cm""#), "the end moved an inch: {content}");
    assert_eq!(warnings(&said), Vec::<String>::new(), "{content}");
    assert!(!content.contains("M2000 2000"), "the curve is where it was: {content}");
}

/// A shape whose outline is worked out from another shape is written as it is drawn once the other shape changes: its own element is not left as it was.
#[test]
fn an_outline_worked_out_from_another_shape_is_saved_as_it_is_drawn_after_that_shape_changes() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
    run(&mut s, "sheet.set_cell", json!({ "id": b, "cell": "Geometry1.X2", "formula": format!("Sheet.{a}!Width*0.5") }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "sheet.set_cell", json!({ "id": a, "cell": "Width", "formula": "6 cm" }));
    let drawn = |doc: &Document| geometry(shape(doc, "B"), 2, "X").unwrap();
    let session = drawn(s.document().unwrap());
    assert!((session - 3.0 / 2.54).abs() < 1.0e-6, "the outline follows the other shape in the session: {session}");
    run(&mut s, "file.save", json!({}));
    let read = drawn(again(&dir, "a.odg").document().unwrap());
    assert!((read - session).abs() < 1.0e-3, "the outline read again is {read} in wide, and {session} in the session");
}

/// The text of the first `draw:enhanced-path` of the file called `name`.
fn path_of(dir: &Dir, name: &str) -> String {
    let content = content_of(&dir.read(name));
    let (_, rest) = content.split_once("draw:enhanced-path=\"").unwrap_or_else(|| panic!("no path: {content}"));
    rest.split_once('"').unwrap().0.to_owned()
}

/// A drawing of one shape of the stencil master `master`, saved, made 5 cm wide and saved again: the session, the shape's number and the paths of the two saves.
fn dropped_and_resized(dir: &Dir, master: &str) -> (Session, u32, [String; 2]) {
    let mut s = opened(dir, "");
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let id = u32::try_from(run(&mut s, "shape.drop", json!({ "master": master, "page": page, "x": 4.0, "y": 4.0 }))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "file.save", json!({}));
    let first = path_of(dir, "a.odg");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "5 cm" }));
    run(&mut s, "file.save", json!({}));
    let second = path_of(dir, "a.odg");
    (s, id, [first, second])
}

/// **A resized shape is saved with the outline it shows**: the round ends of a Start/End shape (25 mm by 10 mm) are as wide as half its height, so they are 20% of its width in the file and 10% once the
/// shape is twice as wide. The file read again draws them so, still by their formulas, and a save with no edit writes nothing.
#[test]
fn a_resized_shape_with_round_ends_is_saved_with_the_ends_it_shows() {
    let dir = Dir::new();
    let (mut s, id, paths) = dropped_and_resized(&dir, "terminator");
    let begins = paths.map(|path| path.split_ascii_whitespace().nth(1).unwrap().parse::<f64>().unwrap());
    assert!((begins[0] - 4320.0).abs() < 0.01 && (begins[1] - 2160.0).abs() < 0.01, "the straight side begins at {begins:?} of 21600");
    let saved = dir.read("a.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), saved, "a save with no edit");
    let mut read = again(&dir, "a.odg");
    let begin = |s: &Session| geometry(s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap(), 1, "X").unwrap();
    assert!((begin(&read) - 0.5 / 2.54).abs() < 1.0e-6, "the end read again is {} in wide", begin(&read));
    run(&mut read, "sheet.set_cell", json!({ "id": id, "cell": "Height", "formula": "2 cm" }));
    assert!((begin(&read) - 1.0 / 2.54).abs() < 1.0e-6, "the end follows the height: {} in", begin(&read));
}

/// A rectangle is a share of its frame, and a resize leaves its path as the file has it.
#[test]
fn a_resized_rectangle_keeps_its_path_in_the_file() {
    let (_, _, [first, second]) = dropped_and_resized(&Dir::new(), "legacy.rectangle");
    assert_eq!(first, second);
}

/// **A size of letters and a line weight that a formula works out from the height of the shape grow with it in the file**: no frame stretches them.
#[test]
fn a_look_worked_out_from_the_height_is_saved_as_the_resized_shape_shows_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, &rect("A", (1.0, 1.0, 4.0, 2.0), "words"));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Char.Size", "formula": "Height*0.25" }));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "LineWeight", "formula": "Height*0.05" }));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "LeftMargin", "formula": "Height*0.1" }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Height", "formula": "4 cm" }));
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    let lengths = |name: &str| -> Vec<f64> {
        let begin = format!("{name}=\"");
        let texts = content.split(begin.as_str()).skip(1).filter_map(|rest| rest.split_once('"'));
        texts
            .filter_map(|(text, _)| text.strip_suffix("pt").map(|n| (n, 1.0)).or_else(|| Some((text.strip_suffix("cm")?, 72.0 / 2.54))))
            .map(|(n, unit)| n.parse::<f64>().unwrap() * unit)
            .collect()
    };
    let is_said = |name: &str, points: f64| lengths(name).iter().any(|n| (n - points).abs() < 0.05);
    assert!(is_said("fo:font-size", 72.0 / 2.54), "letters of 1 cm: {content}");
    assert!(is_said("svg:stroke-width", 0.2 * 72.0 / 2.54), "a line of 2 mm: {content}");
    assert!(is_said("fo:padding-left", 0.4 * 72.0 / 2.54), "a margin of 4 mm: {content}");
    let read = again(&dir, "a.odg");
    for (cell, formula) in [("LineWeight", "Height*0.05"), ("LeftMargin", "Height*0.1")] {
        assert_eq!(shape(read.document().unwrap(), "A").sheet.cell(cell).unwrap().formula.text(), Some(formula), "the formula stays");
    }
}

/// A custom shape whose outline is worked out from its own equations is stretched by its frame: a resize writes the frame and leaves the equations in the file.
#[test]
fn a_resized_custom_shape_keeps_the_equations_of_its_outline() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:custom-shape draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:modifiers="5400" draw:enhanced-path="M 0 0 L ?f0 0 21600 21600 0 21600 Z N"><draw:equation draw:name="f0" draw:formula="$0 *2"/></draw:enhanced-geometry></draw:custom-shape>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:width="8cm""#), "the frame is as wide as the shape: {content}");
    assert!(content.contains("?f0 0") && content.contains("draw:equation"), "the outline keeps its equations: {content}");
}

/// A save with no edit writes nothing, though the outline of one shape is worked out from another.
#[test]
fn a_drawing_with_an_outline_worked_out_from_another_shape_saves_again_as_the_same_bytes() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
    run(&mut s, "sheet.set_cell", json!({ "id": b, "cell": "Geometry1.X2", "formula": format!("Sheet.{a}!Width*0.5") }));
    run(&mut s, "file.save", json!({}));
    let saved = dir.read("a.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), saved, "the session saves again");
    let mut opened_again = again(&dir, "a.odg");
    run(&mut opened_again, "file.save", json!({}));
    assert_eq!(dir.read("again.odg"), saved, "the file opened again saves as it was");
}

/// The shape `id` of the first page and how many shapes it holds, at any depth.
fn held_by(s: &Session, id: u32) -> usize {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let mut stack: Vec<_> = page.shapes.iter().find(|shape| shape.id == id).unwrap().children.iter().collect();
    let mut held = 0;
    while let Some(shape) = stack.pop() {
        held += 1;
        stack.extend(shape.children.iter());
    }
    held
}

/// The ends of the connectors of the first page, each as the shape it is glued to.
fn glued(s: &Session) -> Vec<(u32, u32)> {
    let mut ends: Vec<_> = s.document().unwrap().pages.get(0).unwrap().connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect();
    ends.sort_unstable();
    ends
}

/// A data graphic of items given to a shape of the file makes the shape a group that holds them. The save writes the group where the shape stood, with the words of the shape, the graphic and the
/// connector that is glued to it; the next save with no edit leaves the file as it is, in both sessions; and an undo gives the file the plain shape back.
#[test]
fn a_data_graphic_given_to_a_shape_of_the_file_is_saved_as_the_group_it_makes() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    let mut dropped = |master: &str, x: f64| {
        let made = run(&mut s, "shape.drop", json!({ "master": master, "stencil": "flowchart", "page": 1, "x": x, "y": 5.0 }));
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (a, b) = (dropped("process", 3.0), dropped("decision", 6.0));
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "Box" }));
    run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b }, "page": 1 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let plain = dir.read("a.odg");
    run(&mut s, "shapedata.define", json!({ "id": a, "fields": [{ "label": "Cost", "type": "number", "value": "3" }] }));
    run(&mut s, "data_graphic.define", json!({ "name": "Price", "items": [{ "type": "text", "field": "{Cost}" }] }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "data_graphic.apply", json!({ "graphic": "Price", "ids": [a] }));
    assert!(held_by(&s, a) > 0, "the graphic makes members");
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!((said["edited"].clone(), said["checked"]["classes"].clone()), (json!(true), json!([])), "{said}");
    let made = dir.read("a.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), made, "the session saves again");
    let mut opened_again = again(&dir, "a.odg");
    run(&mut opened_again, "file.save", json!({}));
    assert_eq!(dir.read("again.odg"), made, "the file opened again saves as it was");
    assert_eq!((held_by(&opened_again, a), glued(&opened_again)), (held_by(&s, a), glued(&s)));
    let words = |s: &Session| {
        s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == a).unwrap().text.clone().unwrap().parts.clone()
    };
    assert_eq!(words(&opened_again), words(&s), "the words of the shape");
    // The shape is moved in the file opened again, with all it holds.
    run(&mut opened_again, "shape.move", json!({ "ids": [a], "dx": 0.5, "dy": 0.25 }));
    let said = run(&mut opened_again, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    // The graphic is taken back: the shape is plain in the file again.
    run(&mut s, "edit.undo", json!({}));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let opened_plain = again(&dir, "a.odg");
    assert_eq!((held_by(&opened_plain, a), glued(&opened_plain)), (0, glued(&s)));
    let groups = |bytes: &[u8]| content_of(bytes).matches("<draw:g ").count();
    assert_eq!(groups(&dir.read("a.odg")), groups(&plain), "no group is left in the file");
}

/// The same for a member of a group of the file: the group in the group is written in its place.
#[test]
fn a_data_graphic_given_to_a_member_of_a_group_of_the_file_is_saved_in_the_group() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 3.0, 2.0), "a"), rect("B", (6.0, 1.0, 3.0, 2.0), "b")].concat());
    let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
    let group = u32::try_from(run(&mut s, "shape.group", json!({ "ids": [a, b] }))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "file.save", json!({}));
    let mut s = again(&dir, "a.odg");
    let member = {
        let doc = s.document().unwrap();
        let held = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == group).unwrap();
        held.children.iter().find(|shape| shape.name_u.as_deref() == Some("B")).unwrap().id
    };
    run(&mut s, "shapedata.define", json!({ "id": member, "fields": [{ "label": "Cost", "type": "number", "value": "3" }] }));
    run(&mut s, "data_graphic.define", json!({ "name": "Price", "items": [{ "type": "text", "field": "{Cost}" }] }));
    run(&mut s, "data_graphic.apply", json!({ "graphic": "Price", "ids": [member] }));
    let held = held_by(&s, group);
    assert!(held > 2, "the graphic makes members of the member");
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!((said["edited"].clone(), said["checked"]["classes"].clone()), (json!(true), json!([])), "{said}");
    let made = dir.read("again.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("again.odg"), made, "the session saves again");
    let mut last = Session::isolated();
    run(&mut last, "file.open", json!({ "path": dir.path("again.odg") }));
    assert_eq!(held_by(&last, group), held);
}
