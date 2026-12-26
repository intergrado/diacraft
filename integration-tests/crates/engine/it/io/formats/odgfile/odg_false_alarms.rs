//! A good save as an `.odg` is not called changed: the trips on which the check after the save named a difference that was none, each with a loss of the same kind that it still tells.
//!
//! Every trip is one a person makes: a drawing made here or by another program, kept as a `.vsdx`, a `.drawio` or a `.diacraft`, changed in one place and saved as an `.odg`, then saved again with no
//! edit. The files of the other program are written by hand from the OASIS ODF standard (`odg_build`).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Section, Shape, Value as CellValue};
use diacraft_engine::{Session, check};
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::io::check::save_check_misses::named;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};
use crate::{blank_session, run};

/// The styles of the labels: a run made bold and one underlined as LibreOffice writes them, and a paragraph that states its alignment and its letters.
const LABEL_STYLES: &str = concat!(
    r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#0000ff" fo:font-size="14pt" fo:font-weight="bold" style:font-size-asian="14pt" style:font-weight-asian="bold" style:font-size-complex="14pt" style:font-weight-complex="bold"/></style:style>"##,
    r#"<style:style style:name="T2" style:family="text"><style:text-properties style:text-underline-style="solid" style:text-underline-width="auto" style:text-underline-color="font-color"/></style:style>"#,
    r#"<style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:text-align="start"/><style:text-properties fo:font-size="18pt" fo:font-weight="bold"/></style:style>"#
);

/// The paragraphs of a label, by what is written in it.
const LABELS: [(&str, &str); 5] = [
    ("one look", r#"<text:p text:style-name="P1">label</text:p>"#),
    ("a bold word", r#"<text:p text:style-name="P1">a <text:span text:style-name="T1">bold</text:span> label</text:p>"#),
    ("underlined", r#"<text:p text:style-name="P1"><text:span text:style-name="T2">label</text:span></text:p>"#),
    ("a style of its own", r#"<text:p text:style-name="P2">label</text:p>"#),
    (
        "two paragraphs",
        r#"<text:p text:style-name="P2">first</text:p><text:p text:style-name="P1">the <text:span text:style-name="T1">second</text:span></text:p>"#,
    ),
];

/// What a person does to a label.
const LABEL_CHANGES: [Change; 7] = [
    ("text.format", |id, page| json!({ "ids": [id], "page": page, "color": "#C00000" })),
    ("text.format", |id, page| json!({ "ids": [id], "page": page, "start": 1, "end": 3, "color": "#C00000" })),
    ("text.format", |id, page| json!({ "ids": [id], "page": page, "size": 30 })),
    ("text.format", |id, page| json!({ "ids": [id], "page": page, "align": "right" })),
    ("shape.set_text", |id, page| json!({ "id": id, "page": page, "text": "other words" })),
    ("text.insert", |id, page| json!({ "id": id, "page": page, "at": 0, "text": "X" })),
    ("text.insert", |id, page| json!({ "id": id, "page": page, "at": 0, "text": "X\n" })),
];

/// What a person types in the ShapeSheet of a shape: a number equal to the cell's, other numbers and formulas.
const TYPED: [(&str, &str); 12] = [
    ("Width", "4 cm"),
    ("Width", "1 in"),
    ("Width", "Height*2"),
    ("LocPinX", "Width*0.25"),
    ("LocPinX", "1 cm"),
    ("PinX", "3 in"),
    ("Angle", "30 deg"),
    ("FlipX", "1"),
    ("FlipY", "1"),
    ("Geometry1.NoFill", "0"),
    ("Geometry1.NoLine", "1"),
    ("Geometry1.X1", "1 cm"),
];

/// The elements of another program's shape, each called `A`.
const ELEMENTS: [(&str, &str); 6] = [
    (
        "a custom shape",
        r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#,
    ),
    (
        "a turned custom shape",
        r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" draw:transform="rotate (0.5235987755983) translate (3cm 6cm)"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="right-triangle" draw:glue-points="10800 0 5400 10800 0 21600 10800 21600 21600 21600 16200 10800" draw:text-areas="1900 12700 12700 19700" draw:enhanced-path="M 0 0 L 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#,
    ),
    (
        "a rectangle",
        r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm"><text:p/></draw:rect>"#,
    ),
    (
        "a polygon",
        r#"<draw:polygon draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm" svg:viewBox="0 0 4000 2000" draw:points="0,0 4000,500 2000,2000"><text:p/></draw:polygon>"#,
    ),
    (
        "a line",
        r#"<draw:line draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:x1="3cm" svg:y1="4cm" svg:x2="8cm" svg:y2="6cm"><text:p/></draw:line>"#,
    ),
    (
        "a connector",
        r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:x1="3cm" svg:y1="4cm" svg:x2="9cm" svg:y2="7cm" svg:d="M3000 4000h3000v3000h3000" svg:viewBox="0 0 6001 3001"><text:p/></draw:connector>"#,
    ),
];

/// How a person moves and turns a shape.
const MOVES: [Change; 4] = [
    ("shape.move", |id, page| json!({ "ids": [id], "page": page, "dx": 0.5, "dy": 0.25 })),
    ("shape.rotate", |id, page| json!({ "ids": [id], "page": page, "angle": 30 })),
    ("shape.flip", |id, page| json!({ "ids": [id], "page": page, "axis": "horizontal" })),
    ("shape.flip", |id, page| json!({ "ids": [id], "page": page, "axis": "vertical" })),
];

/// The routes by which a drawing of another program comes to the save: kept as a `.diacraft` and saved as a new `.odg` or `.otg`, saved into its own `.odg`, and into its own flat file.
const ROUTES: [&str; 4] = ["b.diacraft", "t.diacraft", "a.odg", "a.fodg"];

/// A fill that is taken off, which leaves the gradient of the shape in the drawing, where nothing shows it.
const NO_FILL: Change = ("shape.format", |id, page| json!({ "ids": [id], "page": page, "fill": "none" }));

/// Another colour of the line, which leaves the fill as it was.
const LINE: Change = ("shape.format", |id, page| json!({ "ids": [id], "page": page, "line": "#C00000" }));

/// The shape brought to the front of the others.
const FRONT: Change = ("shape.order", |id, page| json!({ "ids": [id], "page": page, "to": "front" }));

/// The shape copied beside itself.
const COPY: Change = ("shape.duplicate", |id, page| json!({ "ids": [id], "page": page }));

/// A group, called `A`, of a rectangle with words and a triangle.
const GROUP: &str = concat!(
    r#"<draw:g draw:name="A"><draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="M1" svg:x="3cm" svg:y="4cm" svg:width="4cm" svg:height="2cm"><text:p>one</text:p></draw:rect>"#,
    r#"<draw:polygon draw:style-name="gr2" draw:layer="layout" draw:name="M2" svg:x="8cm" svg:y="7cm" svg:width="4cm" svg:height="2cm" svg:viewBox="0 0 4000 2000" draw:points="0,0 4000,500 2000,2000"><text:p/></draw:polygon></draw:g>"#
);

/// Shapes of the stencils, a group of them among these, with corners or parts that keep their size when the shape is resized: the `.odg` holds the outline in DiaCraft's data, and another size draws another
/// path. The last is a share of its size throughout.
const PARTS_OF_ONE_SIZE: [&str; 6] = ["rounded_rectangle", "snip_corner_rectangle", "plaque", "cube", "bpmn.task", "gear"];

/// How a person sizes the first shape of the page.
const SIZE: Change = ("shape.resize", |id, page| json!({ "id": id, "page": page, "x": 2.0, "y": 0.5, "width": 3.0, "height": 1.25 }));

/// A change made to the shape of a page: the command, and its parameters from the shape and the page.
type Change = (&'static str, fn(u32, u32) -> Value);

/// A loss that the check still tells, by its name.
type Loss = (&'static str, fn(&mut Document));

/// The first page of the drawing.
fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// What is wrong with the save `command` of `s` as `path`: the check that was not made, or what it named, with the places that differ. Nothing for a good save.
fn fault(s: &mut Session, command: &str, path: &str) -> Option<String> {
    let params = if command == "file.save_as" { json!({ "path": path }) } else { json!({}) };
    let said = run(s, command, params);
    let (done, names) = (said["checked"]["done"] == true, named(&said));
    if done && names.is_empty() {
        return None;
    }
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    Some(format!("{command}: {names:?} {}: {:?}", said["checked"]["reason"], check::explain_odg(s.document().unwrap(), back.document().unwrap())))
}

/// The faults of the saves of `s` by the route `route`: the save, and two more with no edit.
fn faults(dir: &Dir, s: &mut Session, route: &str) -> Vec<String> {
    let (first, path) = match route {
        "b.diacraft" => ("file.save_as", dir.path("c.odg")),
        "t.diacraft" => ("file.save_as", dir.path("c.otg")),
        own => ("file.save", dir.path(own)),
    };
    [first, "file.save", "file.save"].into_iter().filter_map(|command| fault(s, command, &path)).collect()
}

/// A session on `drawing`, as the route `route` has it before the change.
fn on_route(dir: &Dir, drawing: &Drawing, route: &str) -> Session {
    if route == "a.fodg" {
        return open_bytes_in(dir, route, &drawing.flat_bytes());
    }
    let mut s = open_bytes_in(dir, "a.odg", &drawing.bytes());
    if route == "a.odg" {
        return s;
    }
    let path = dir.path(route);
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut kept = Session::isolated();
    run(&mut kept, "file.open", json!({ "path": path }));
    kept
}

/// A drawing of another program: a label called `A` of `paragraphs`, beside another shape.
fn labelled(paragraphs: &str) -> Drawing {
    let label = rect("A", (3.0, 4.0, 4.0, 2.0), "").replace("<text:p/>", paragraphs);
    let mut drawing = Drawing::new().page(&[label, rect("B", (12.0, 14.0, 3.0, 2.0), "other")].concat());
    drawing.auto.push_str(LABEL_STYLES);
    drawing
}

/// A drawing of another program: the shape `element`, called `A`, beside another shape.
fn beside(element: &str) -> Drawing {
    Drawing::new().page(&[element.to_owned(), rect("B", (12.0, 14.0, 3.0, 2.0), "other")].concat())
}

/// Draws a rectangle, an ellipse and a connector glued to both, with `word` on it.
fn draw_three(s: &mut Session, word: &str) {
    let page = first_page(s);
    let before: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] }));
    run(s, "shape.draw", json!({ "page": page, "tool": "ellipse", "points": [[5.0, 4.0], [7.0, 6.0]] }));
    let made = |s: &Session| -> Vec<u32> {
        s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| !before.contains(id)).collect()
    };
    let ends = made(s);
    run(s, "connector.add", json!({ "page": page, "from": { "id": ends[0] }, "to": { "id": ends[1] } }));
    if !word.is_empty() {
        let connector = made(s)[2];
        run(s, "shape.set_text", json!({ "id": connector, "page": page, "text": word }));
    }
}

/// Fails with every fault found, each with what it was found on.
#[track_caller]
fn none_of(found: &[String]) {
    assert!(found.is_empty(), "{} saves were called changed:\n{}", found.len(), found.join("\n"));
}

/// The faults of the saves after `change` on the shape `A` of `drawing`, by each of `routes`, told as `what`.
fn after_a_change(drawing: &Drawing, routes: &[&str], what: &str, (command, params): Change) -> Vec<String> {
    let mut found = Vec::new();
    for route in routes {
        let dir = Dir::new();
        let mut s = on_route(&dir, drawing, route);
        let (id, page) = (id_of(s.document().unwrap(), 0, "A"), first_page(&s));
        let params = params(id, page);
        run(&mut s, command, params.clone());
        found.extend(faults(&dir, &mut s, route).into_iter().map(|fault| format!("{what}, {route}, {command} {params}: {fault}")));
    }
    found
}

/// A drawing made here, opened again from the file of another format and saved as an `.odg` and as an `.otg`.
#[test]
fn a_drawing_by_way_of_a_vsdx_or_a_drawio_file_is_saved_as_an_odg_with_no_difference() {
    let mut found = Vec::new();
    for (from, word) in [("a.vsdx", ""), ("a.vsdx", "word"), ("a.drawio", ""), ("a.drawio", "word")] {
        for to in ["c.odg", "c.otg"] {
            let dir = Dir::new();
            let mut made = blank_session();
            draw_three(&mut made, word);
            run(&mut made, "file.save_as", json!({ "path": dir.path(from) }));
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": dir.path(from) }));
            for command in ["file.save_as", "file.save"] {
                found.extend(fault(&mut s, command, &dir.path(to)).map(|fault| format!("{from} {word:?} as {to}: {fault}")));
            }
        }
    }
    none_of(&found);
}

/// The same three shapes drawn in an opened drawing of another program, a package and a flat file, which is saved in place.
#[test]
fn shapes_drawn_in_an_opened_drawing_are_saved_with_no_difference() {
    let mut found = Vec::new();
    for route in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = on_route(&dir, &labelled(LABELS[1].1), route);
        draw_three(&mut s, "word");
        found.extend(faults(&dir, &mut s, route).into_iter().map(|fault| format!("{route}: {fault}")));
    }
    none_of(&found);
}

/// **A label given another look, or other words**: the save writes the letters from the cells, and what the file said of them before is no loss.
fn a_label_given_another_look_or_other_words_is_saved_with_no_difference(part: Part) {
    let mut found = Vec::new();
    let cases = LABELS.into_iter().flat_map(|label| LABEL_CHANGES.map(|change| (label, change)));
    for ((what, paragraphs), change) in part.of(cases) {
        found.extend(after_a_change(&labelled(paragraphs), &ROUTES, what, change));
    }
    none_of(&found);
}

diacraft_testkit_base::in_parts!(a_label_given_another_look_or_other_words_is_saved_with_no_difference: part_1, part_2, part_3, part_4);

/// A drawing of another program kept as a `.diacraft` and saved as an `.odg` with no change at all: the second paragraph names a style that says nothing, for which the save makes none.
#[test]
fn a_label_that_nobody_changed_is_saved_with_no_difference() {
    let mut found = Vec::new();
    for (what, paragraphs) in LABELS {
        for route in ROUTES {
            let dir = Dir::new();
            let mut s = on_route(&dir, &labelled(paragraphs), route);
            found.extend(faults(&dir, &mut s, route).into_iter().map(|fault| format!("{what}, {route}: {fault}")));
        }
    }
    none_of(&found);
}

/// Words typed over a page number, a date or a time, whose field is gone with them, and a letter typed before it, which moves it.
#[test]
fn words_typed_over_a_field_or_before_it_are_saved_with_no_difference() {
    let mut found = Vec::new();
    for (what, field) in [
        ("a page number", "<text:page-number>1</text:page-number>"),
        ("a date", r#"<text:date text:date-value="2026-03-04">4 March 2026</text:date>"#),
        ("a time", r#"<text:time text:time-value="15:28:00">3:28 PM</text:time>"#),
    ] {
        let drawing = labelled(&format!(r#"<text:p text:style-name="P1">page {field}</text:p>"#));
        for change in [LABEL_CHANGES[4], LABEL_CHANGES[5]] {
            found.extend(after_a_change(&drawing, &ROUTES, what, change));
        }
    }
    none_of(&found);
}

/// **A cell typed in the ShapeSheet**, a number equal to its value among them, by way of a `.diacraft`: the save writes the frame and the outline from the cells, and what the first file said of them is
/// not asked for, in this save and in the ones after it.
#[test]
fn a_cell_typed_in_the_shapesheet_is_saved_with_no_difference_now_and_later() {
    let mut found = Vec::new();
    for (what, element) in &ELEMENTS[..4] {
        for (cell, formula) in TYPED {
            let dir = Dir::new();
            let mut s = on_route(&dir, &beside(element), "b.diacraft");
            let (id, page) = (id_of(s.document().unwrap(), 0, "A"), first_page(&s));
            run(&mut s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": cell, "formula": formula }));
            found.extend(faults(&dir, &mut s, "b.diacraft").into_iter().map(|fault| format!("{what}, {cell} = {formula}: {fault}")));
        }
    }
    none_of(&found);
}

#[test]
fn a_shape_moved_or_turned_is_saved_with_no_difference_now_and_later() {
    let mut found = Vec::new();
    for (what, element) in ELEMENTS {
        for change in MOVES {
            found.extend(after_a_change(&beside(element), &["b.diacraft", "a.odg"], what, change));
        }
    }
    none_of(&found);
}

/// A copy holds the markup of the shape it was made of in every save, and not in the first alone.
#[test]
fn a_copy_is_saved_with_no_difference_now_and_later() {
    let copy: Change = ("shape.duplicate", |id, page| json!({ "ids": [id], "page": page }));
    let words = ELEMENTS[2].1.replace("<text:p/>", LABELS[1].1);
    let mut drawing = beside(&words);
    drawing.auto.push_str(LABEL_STYLES);
    none_of(&after_a_change(&drawing, &ROUTES, "a rectangle", copy));
}

/// `change` made to the shape called `name` of the first page of `doc`.
fn edit(doc: &mut Document, name: &str, change: impl Fn(&mut Shape)) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = page.shapes.get_mut(at).unwrap();
        if shape.name_u.as_deref() == Some(name) {
            change(Arc::make_mut(shape));
        }
    }
}

/// Sets the cell `cell` of each row of the shape's section `section` that holds one to `value`.
fn set_in_rows(shape: &mut Shape, section: &str, cell: &str, value: &str) {
    for held in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|held| held.name.as_str() == section) {
        for row in Arc::make_mut(held).rows.iter_mut().filter(|row| row.cells.contains_key(cell)) {
            Arc::make_mut(row).cells.insert(CellName::new(cell), Cell::constant(CellValue::from_text(value)));
        }
    }
}

/// What the save `command` by the route `route` names where the file read back is changed by `lose`, after `change` on the shape `A` of `drawing` and `saves` saves with no loss.
fn told(drawing: &Drawing, route: &str, change: Option<Change>, saves: usize, lose: fn(&mut Document)) -> Vec<String> {
    let dir = Dir::new();
    let mut s = on_route(&dir, drawing, route);
    if let Some((command, params)) = change {
        let (id, page) = (id_of(s.document().unwrap(), 0, "A"), first_page(&s));
        run(&mut s, command, params(id, page));
    }
    let save = |s: &mut Session, first: bool| match (first, route) {
        (true, "b.diacraft") => run(s, "file.save_as", json!({ "path": dir.path("c.odg") })),
        _ => run(s, "file.save", json!({})),
    };
    for at in 0..saves {
        assert_eq!(named(&save(&mut s, at == 0)), Vec::<String>::new(), "a save with no loss");
    }
    named(&check::seams::with_tamper(lose, || save(&mut s, saves == 0)))
}

/// The look of the letters that the person changed is asked for by its cells, and what the file said of a label nobody changed is asked for as it was.
#[test]
fn a_look_of_the_letters_that_is_lost_is_told() {
    let bold = labelled(LABELS[1].1);
    let underlined = labelled(LABELS[2].1);
    let formatting = vec!["text-formatting".to_owned()];
    for saves in 0..2 {
        let black = |doc: &mut Document| edit(doc, "A", |shape| set_in_rows(shape, "Character", "Color", "#000000"));
        let lost = told(&bold, "b.diacraft", Some(LABEL_CHANGES[0]), saves, black);
        assert_eq!(lost, ["text-formatting", "formulas"], "the colour picked, and that it was picked, after {saves} saves");
        let thin = |doc: &mut Document| edit(doc, "A", |shape| set_in_rows(shape, "Character", "Style", "0"));
        assert_eq!(told(&bold, "b.diacraft", Some(LABEL_CHANGES[0]), saves, thin), formatting, "the weight beside it, after {saves} saves");
        let forget = |doc: &mut Document| {
            edit(doc, "A", |shape| {
                let text = Arc::make_mut(shape.text.as_mut().unwrap());
                for run in text.ext.make_mut().odf.paragraphs.iter_mut().flat_map(|paragraph| paragraph.runs.iter_mut()) {
                    run.style.held.clear();
                }
            });
        };
        assert_eq!(told(&underlined, "b.diacraft", None, saves, forget), formatting, "the width of a line nobody changed, after {saves} saves");
    }
}

/// The alignment and the letters that the style of an unchanged paragraph states are asked for: a file whose paragraph names no style has lost them.
#[test]
fn a_style_of_a_paragraph_that_is_lost_is_told() {
    let forget = |doc: &mut Document| {
        edit(doc, "A", |shape| {
            for paragraph in Arc::make_mut(shape.text.as_mut().unwrap()).ext.make_mut().odf.paragraphs.iter_mut() {
                (paragraph.style.name, paragraph.style.held) = (None, Vec::new());
            }
        });
    };
    for saves in 0..2 {
        assert_eq!(told(&labelled(LABELS[4].1), "b.diacraft", None, saves, forget), ["text-formatting"], "after {saves} saves");
    }
}

/// A row that letters of the text are on is no row that nothing names: a file without it is told, in a save into the file of another program.
#[test]
fn a_row_that_letters_are_on_and_that_is_lost_is_told() {
    let lose = |doc: &mut Document| {
        edit(doc, "A", |shape| {
            Arc::make_mut(&mut shape.sheet).remove_sections(|section| section.name.as_str() == "Character");
        });
    };
    let lost = told(&labelled(LABELS[1].1), "a.odg", Some(LABEL_CHANGES[5]), 0, lose);
    assert_eq!(lost, ["text-formatting"]);
}

/// A row that has another number in the file is no difference, and letters that have the look of others are: a file whose rows changed places, the marks of the text left where they were.
#[test]
fn letters_that_take_the_look_of_others_are_told() {
    let swap = |doc: &mut Document| {
        edit(doc, "A", |shape| {
            for held in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|held| held.name.as_str() == "Character") {
                let rows = &mut Arc::make_mut(held).rows;
                let (one, other) = (rows[1].cells.clone(), rows[2].cells.clone());
                Arc::make_mut(&mut rows[1]).cells = other;
                Arc::make_mut(&mut rows[2]).cells = one;
            }
        });
    };
    let colour: Change = ("text.format", |id, page| json!({ "ids": [id], "page": page, "start": 0, "end": 5, "color": "#C00000" }));
    for change in [colour, LABEL_CHANGES[6]] {
        assert_eq!(told(&labelled(LABELS[4].1), "a.odg", Some(change), 0, swap), ["text-formatting"], "{}", change.0);
    }
}

/// The frame, the outline and what a shape keeps are asked for in the first save and in the ones after it.
#[test]
fn a_place_an_outline_or_a_kept_attribute_that_is_lost_is_told() {
    let typed: Change = ("sheet.set_cell", |id, page| json!({ "id": id, "page": page, "cell": "Width", "formula": "1 in" }));
    let outline: Change = ("sheet.set_cell", |id, page| json!({ "id": id, "page": page, "cell": "Geometry1.NoFill", "formula": "0" }));
    let copy: Change = ("shape.duplicate", |id, page| json!({ "ids": [id], "page": page }));
    let drawing = beside(&ELEMENTS[0].1.replacen("<draw:custom-shape ", "<draw:custom-shape ext:note=\"kept\" ", 1));
    for saves in 0..2 {
        let lost = told(&drawing, "b.diacraft", Some(typed), saves, |doc| {
            edit(doc, "A", |shape| {
                Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Width"), Cell::constant(CellValue::from_text("3")));
            });
        });
        assert_eq!(lost, ["geometry"], "the width typed, after {saves} saves");
        let lost = told(&drawing, "b.diacraft", Some(outline), saves, |doc| edit(doc, "A", |shape| set_in_rows(shape, "Geometry", "X", "0.7")));
        assert!(lost.contains(&"geometry".to_owned()), "the outline, after {saves} saves: {lost:?}");
        let lost = told(&drawing, "b.diacraft", Some(typed), saves, |doc| {
            edit(doc, "A", |shape| {
                let kept = &mut shape.ext.make_mut().odf.kept;
                kept.raw = diacraft_doc::RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| *name != "ext:note"));
            });
        });
        assert_eq!(lost, ["kept-data"], "an attribute of another program, after {saves} saves");
    }
    let copied = beside(ELEMENTS[2].1);
    for saves in 0..2 {
        let lost = told(&copied, "a.odg", Some(copy), saves, |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let last = page.shapes.len() - 1;
            let shape = Arc::make_mut(page.shapes.get_mut(last).unwrap());
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Width"), Cell::constant(CellValue::from_text("3")));
        });
        assert_eq!(lost, ["geometry"], "the width of a copy, after {saves} saves");
    }
}

/// A drawing of another program: a rectangle and a custom shape of a triangle, called `A` and `C`, that show a gradient.
fn in_a_gradient(element: &str) -> Drawing {
    let mut drawing = beside(&element.replace("gr1", "grG"))
        .common(r##"<draw:gradient draw:name="G1" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="300" draw:border="0%"/>"##);
    drawing.auto.push_str(r#"<style:style style:name="grG" style:family="graphic"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="G1" draw:stroke="solid"/></style:style>"#);
    drawing
}

#[test]
fn a_shape_whose_gradient_is_taken_off_is_saved_with_no_difference() {
    let mut found = Vec::new();
    for (what, element) in &ELEMENTS[..4] {
        found.extend(after_a_change(&in_a_gradient(element), &ROUTES, what, NO_FILL));
    }
    none_of(&found);
}

/// A shape brought to the front of others, which an `.odg` numbers by where they stand.
#[test]
pub(crate) fn a_shape_brought_to_the_front_is_saved_with_no_difference() {
    let mut found = Vec::new();
    for (what, element) in ELEMENTS {
        found.extend(after_a_change(&beside(element), &ROUTES, what, FRONT));
    }
    none_of(&found);
}

/// The words of a label or of a connector that are deleted: the look and the angle of a label that has none are no loss.
#[test]
fn words_that_are_deleted_are_saved_with_no_difference() {
    let deleted: Change = ("shape.set_text", |id, page| json!({ "id": id, "page": page, "text": "" }));
    let mut found = Vec::new();
    for (what, element) in ELEMENTS {
        for words in [LABELS[0].1, LABELS[4].1] {
            let mut drawing = beside(&element.replace("<text:p/>", words));
            drawing.auto.push_str(LABEL_STYLES);
            found.extend(after_a_change(&drawing, &ROUTES, what, deleted));
        }
    }
    none_of(&found);
}

#[test]
pub(crate) fn a_group_moved_or_turned_is_saved_with_no_difference_now_and_later() {
    let mut found = Vec::new();
    for change in MOVES {
        found.extend(after_a_change(&beside(GROUP), &ROUTES, "a group", change));
    }
    none_of(&found);
}

/// A copy of a shape whose geometry is its program's own, and of one that a connector is glued to.
#[test]
fn a_copy_of_a_custom_shape_is_saved_with_no_difference() {
    let copy = COPY;
    let mut found = Vec::new();
    for (what, element) in &ELEMENTS[..2] {
        found.extend(after_a_change(&beside(element), &ROUTES, what, copy));
        let glued = concat!(
            r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="K" draw:start-shape="i1" draw:start-glue-point="4" svg:x1="5cm" svg:y1="4cm" svg:x2="12cm" svg:y2="9cm" "#,
            r#"svg:d="M5000 4000h3000v5000h4000" svg:viewBox="0 0 7001 5001"><text:p/></draw:connector>"#
        );
        let named = element.replacen(r#"draw:name="A""#, r#"xml:id="i1" draw:id="i1" draw:name="A""#, 1);
        found.extend(after_a_change(&beside(&[&named, glued].concat()), &ROUTES, &format!("{what} with a connector"), copy));
    }
    none_of(&found);
}

/// A drawing whose shape `A`, the element `element`, has a glue point of its own beside those of its geometry, or on none.
fn with_a_point(element: &str) -> Drawing {
    beside(&element.replacen("<text:p/>", r#"<draw:glue-point draw:id="4" svg:x="-3cm" svg:y="1cm"/><text:p/>"#, 1))
}

/// A copy of a shape that has a glue point of its own.
#[test]
fn a_copy_of_a_shape_with_a_glue_point_of_its_own_is_saved_with_no_difference() {
    let mut found = Vec::new();
    for (what, element) in &ELEMENTS[..4] {
        found.extend(after_a_change(&with_a_point(element), &ROUTES, what, COPY));
    }
    none_of(&found);
}

/// The glue point of a copy is in the markup, where every program finds it: an element of its own beside the geometry of a custom shape, and one of the list of the geometry that the copy of another
/// element is written with.
#[test]
fn the_glue_point_of_a_copy_is_in_the_markup_of_the_file() {
    for (what, element) in &ELEMENTS[..4] {
        let dir = Dir::new();
        let mut s = on_route(&dir, &with_a_point(element), "a.odg");
        let (id, page) = (id_of(s.document().unwrap(), 0, "A"), first_page(&s));
        run(&mut s, COPY.0, COPY.1(id, page));
        run(&mut s, "file.save", json!({}));
        let content = content_of(&dir.read("a.odg"));
        let (points, lists) = (content.matches("<draw:glue-point ").count(), content.matches(" draw:glue-points=").count());
        let held = if element.starts_with("<draw:custom-shape ") { points == 2 } else { (points, lists) == (1, 1) };
        assert!(held, "{what}: {points} points and {lists} lists in {content}");
    }
}

/// The glue point of a copy is asked for by where it is, in the save that writes the copy and in the ones after it: a file that lacks it is told, and so is one that holds it elsewhere.
#[test]
fn a_glue_point_of_a_copy_that_is_lost_or_moved_is_told() {
    /// Makes `change` to the `Connection` section of the copy, which stands last on the page.
    fn in_the_copy(doc: &mut Document, change: impl Fn(&mut Section)) {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let last = page.shapes.len() - 1;
        let copy = Arc::make_mut(page.shapes.get_mut(last).unwrap());
        let sections = &mut Arc::make_mut(&mut copy.sheet).sections;
        change(Arc::make_mut(sections.iter_mut().find(|section| section.name.as_str() == "Connection").unwrap()));
    }
    let lost = |doc: &mut Document| in_the_copy(doc, |section| drop(section.rows.pop().unwrap()));
    let moved = |doc: &mut Document| {
        in_the_copy(doc, |section| {
            let row = Arc::make_mut(section.rows.last_mut().unwrap());
            row.cells.insert(CellName::new("X"), Cell::constant(CellValue::from_text("0.1")));
        });
    };
    let losses: [Loss; 2] = [("lost", lost), ("moved", moved)];
    for (what, element) in &ELEMENTS[..4] {
        for saves in 0..2 {
            for (loss, lose) in losses {
                let said = told(&with_a_point(element), "a.odg", Some(COPY), saves, lose);
                assert!(said.contains(&"connections".to_owned()), "{what}, {loss} after {saves} saves: {said:?}");
            }
        }
    }
}

/// The geometry that a program gave its custom shape is the copy's too: its type and its handles, in the file and after it is opened again.
#[test]
fn a_copy_of_a_custom_shape_keeps_the_geometry_of_its_program() {
    let shape = concat!(
        r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm"><text:p/>"#,
        r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="round-rectangle" draw:modifiers="3600" draw:enhanced-path="M ?f0 0 L 21600 0 21600 21600 0 21600 0 ?f0 Z N">"#,
        r#"<draw:equation draw:name="f0" draw:formula="$0"/><draw:handle draw:handle-position="$0 top" draw:handle-range-x-minimum="0" draw:handle-range-x-maximum="10800"/>"#,
        r#"</draw:enhanced-geometry></draw:custom-shape>"#
    );
    for route in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = on_route(&dir, &beside(shape), route);
        let (id, page) = (id_of(s.document().unwrap(), 0, "A"), first_page(&s));
        run(&mut s, COPY.0, COPY.1(id, page));
        none_of(&faults(&dir, &mut s, route));
        let bytes = dir.read(route);
        let content = if route == "a.odg" { content_of(&bytes) } else { String::from_utf8(bytes).unwrap() };
        for held in [r#"draw:type="round-rectangle""#, r#"draw:handle-position="$0 top""#, r#"draw:formula="$0""#] {
            assert_eq!(content.matches(held).count(), 2, "{route}: {held} in {content}");
        }
    }
}

/// A shape turned in a flat file, which is opened again and saved as a package.
#[test]
fn a_shape_turned_in_a_flat_file_is_saved_as_a_package_with_no_difference() {
    let mut found = Vec::new();
    for (what, element) in ELEMENTS {
        for (command, params) in MOVES {
            let dir = Dir::new();
            let mut s = on_route(&dir, &beside(element), "a.fodg");
            let (id, page) = (id_of(s.document().unwrap(), 0, "A"), first_page(&s));
            run(&mut s, command, params(id, page));
            run(&mut s, "file.save", json!({}));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path("a.fodg") }));
            for save in ["file.save_as", "file.save"] {
                found.extend(fault(&mut again, save, &dir.path("c.odg")).map(|fault| format!("{what}, {command}: {fault}")));
            }
        }
    }
    none_of(&found);
}

/// Only a gradient that nothing shows is no loss: one that the shape shows is asked for, and so is what takes its place.
#[test]
fn a_gradient_that_is_shown_and_a_gradient_that_the_file_shows_instead_are_told() {
    let drawing = in_a_gradient(ELEMENTS[2].1);
    for saves in 0..2 {
        let lost = told(&drawing, "b.diacraft", Some(LINE), saves, |doc| {
            edit(doc, "A", |shape| {
                Arc::make_mut(&mut shape.sheet).remove_sections(|section| section.name.as_str() == "FillGradient");
            });
        });
        assert!(lost.contains(&"gradients".to_owned()), "a gradient that is shown, after {saves} saves: {lost:?}");
        let lost = told(&drawing, "b.diacraft", Some(NO_FILL), saves, |doc| {
            edit(doc, "A", |shape| {
                let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
                cells.insert(CellName::new("FillPattern"), Cell::constant(CellValue::from_text("1")));
                cells.insert(CellName::new("FillGradientEnabled"), Cell::constant(CellValue::from_text("1")));
            });
        });
        assert!(lost.contains(&"style-content".to_owned()), "a fill that was taken off, after {saves} saves: {lost:?}");
        assert!(lost.contains(&"gradients".to_owned()), "a gradient that was taken off, after {saves} saves: {lost:?}");
    }
}

/// The order that the shapes are drawn in is asked for: a file that holds them as they stood before is told.
#[test]
pub(crate) fn a_shape_that_is_not_at_the_front_in_the_file_is_told() {
    let swap = |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let first = page.shapes.remove(0).unwrap();
        page.shapes.push(first);
    };
    for saves in 0..2 {
        let lost = told(&beside(ELEMENTS[2].1), "b.diacraft", Some(FRONT), saves, swap);
        assert!(lost.contains(&"geometry".to_owned()) && lost.contains(&"shape-attributes".to_owned()), "after {saves} saves: {lost:?}");
    }
}

/// The number of a shape that a formula names is asked for: the file whose shape has another number is told, and the one whose shape has its own is not.
#[test]
pub(crate) fn a_number_that_a_formula_names_and_that_is_lost_is_told() {
    let dir = Dir::new();
    let mut s = on_route(&dir, &beside(ELEMENTS[2].1), "b.diacraft");
    let (a, b, page) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"), first_page(&s));
    run(&mut s, "sheet.set_cell", json!({ "id": b, "page": page, "cell": "Width", "formula": format!("Sheet.{a}!Width*2") }));
    run(&mut s, FRONT.0, FRONT.1(a, page));
    none_of(&faults(&dir, &mut s, "b.diacraft"));
    let mut read = Session::isolated();
    run(&mut read, "file.open", json!({ "path": dir.path("c.odg") }));
    assert_eq!(id_of(read.document().unwrap(), 0, "A"), a, "the formula names the shape in the file too");
    let mut kept = Session::isolated();
    run(&mut kept, "file.open", json!({ "path": dir.path("b.diacraft") }));
    run(&mut kept, "sheet.set_cell", json!({ "id": b, "page": page, "cell": "Width", "formula": format!("Sheet.{a}!Width*2") }));
    run(&mut kept, FRONT.0, FRONT.1(a, page));
    let renumber = |doc: &mut Document| edit(doc, "A", |shape| shape.id = 40);
    let said = check::seams::with_tamper(renumber, || run(&mut kept, "file.save_as", json!({ "path": dir.path("d.odg") })));
    assert_eq!(named(&said), ["shape-numbers"]);
}

/// The turn of a label is asked for while the label has words: only that of a label that has none is no content.
#[test]
fn the_turn_of_a_label_that_has_words_is_told() {
    let turned: Change = ("sheet.set_cell", |id, page| json!({ "id": id, "page": page, "cell": "TxtAngle", "formula": "30 deg" }));
    let level = |doc: &mut Document| {
        edit(doc, "A", |shape| {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("TxtAngle"), Cell::constant(CellValue::from_text("0")));
        });
    };
    for element in [ELEMENTS[2].1, ELEMENTS[5].1] {
        let drawing = beside(&element.replace("<text:p/>", LABELS[0].1));
        for saves in 0..2 {
            let lost = told(&drawing, "b.diacraft", Some(turned), saves, level);
            assert!(lost.contains(&"text-formatting".to_owned()), "after {saves} saves: {lost:?}");
        }
    }
}

/// A member of a group that was turned or flipped is asked for by where it stands on the page: a file that holds it elsewhere is told.
#[test]
pub(crate) fn a_member_that_stands_elsewhere_in_the_file_is_told() {
    let shift = |doc: &mut Document| {
        edit(doc, "A", |group| {
            let member = Arc::make_mut(group.children.get_mut(0).unwrap());
            Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("PinX"), Cell::constant(CellValue::from_text("5")));
        });
    };
    for change in &MOVES[1..] {
        for saves in 0..2 {
            let lost = told(&beside(GROUP), "a.fodg", Some(*change), saves, shift);
            assert!(lost.contains(&"geometry".to_owned()), "{} after {saves} saves: {lost:?}", change.0);
        }
    }
}

/// The shape `master` dropped on a new page and saved as `a.odg`. → its bytes, its `ID` and the page's.
fn dropped(dir: &Dir, master: &str) -> (Vec<u8>, u32, u32) {
    let mut s = blank_session();
    let page = first_page(&s);
    run(&mut s, "shape.drop", json!({ "master": master, "page": page, "x": 3.0, "y": 3.0 }));
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    assert_eq!(fault(&mut s, "file.save_as", &dir.path("a.odg")), None, "{master}");
    (dir.read("a.odg"), id, page)
}

/// **A shape resized in an opened `.odg`** and saved as another type first: the `.odg` written from the drawing then, in that session and in one that opens the other file, has the path of the new size, and the
/// path that the first file had is no loss. Nor is it after another resize, in a save into the new file.
fn a_shape_resized_by_way_of_another_format_is_saved_with_no_difference(part: Part) {
    let mut found = Vec::new();
    let cases =
        PARTS_OF_ONE_SIZE.into_iter().flat_map(|master| [("b.diacraft", false), ("b.diacraft", true), ("b.vsdx", false)].map(|by| (master, by)));
    for (master, (by, reopened)) in part.of(cases) {
        let dir = Dir::new();
        let (bytes, id, page) = dropped(&dir, master);
        let mut s = open_bytes_in(&dir, "a.odg", &bytes);
        run(&mut s, SIZE.0, SIZE.1(id, page));
        run(&mut s, "file.save_as", json!({ "path": dir.path(by) }));
        if reopened {
            s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": dir.path(by) }));
        }
        let mut told = faults(&dir, &mut s, "b.diacraft");
        run(&mut s, SIZE.0, json!({ "id": id, "page": page, "x": 1.0, "y": 1.0, "width": 1.5, "height": 2.0 }));
        told.extend(fault(&mut s, "file.save", &dir.path("c.odg")));
        run(&mut s, "file.save_as", json!({ "path": dir.path(by) }));
        told.extend(fault(&mut s, "file.save_as", &dir.path("d.odg")));
        found.extend(told.into_iter().map(|fault| format!("{master}, {by}, opened again {reopened}: {fault}")));
    }
    none_of(&found);
}

diacraft_testkit_base::in_parts!(a_shape_resized_by_way_of_another_format_is_saved_with_no_difference: part_1, part_2);

/// What another program added to the element of such a shape, which no cell says, is told when the save leaves it out, and so are an outline and a size that are lost.
#[test]
fn what_is_lost_beside_a_path_that_is_drawn_anew_is_told() {
    fn first(doc: &mut Document) -> &mut Shape {
        Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap())
    }
    let dir = Dir::new();
    let (bytes, id, page) = dropped(&dir, "rounded_rectangle");
    let content = content_of(&bytes);
    let added = content.replacen(" draw:enhanced-path=", " draw:concentric-gradient-fill-allowed=\"true\" draw:enhanced-path=", 1);
    assert_ne!(added, content);
    let saved = |content: &str, lose: fn(&mut Document)| {
        let mut s = open_bytes_in(&dir, "e.odg", &with_content(&bytes, content));
        run(&mut s, SIZE.0, SIZE.1(id, page));
        run(&mut s, "file.save_as", json!({ "path": dir.path("e.diacraft") }));
        named(&check::seams::with_tamper(lose, || run(&mut s, "file.save_as", json!({ "path": dir.path("f.odg") }))))
    };
    assert_eq!(saved(&content, |_| {}), Vec::<String>::new());
    assert_eq!(saved(&added, |_| {}), ["kept-data"], "an attribute of another program");
    let outline = saved(&content, |doc| set_in_rows(first(doc), "Geometry", "X", "0.7"));
    assert!(outline.contains(&"geometry".to_owned()), "{outline:?}");
    let width = saved(&content, |doc| {
        Arc::make_mut(&mut first(doc).sheet).cells.insert(CellName::new("Width"), Cell::constant(CellValue::from_text("2")));
    });
    assert!(width.contains(&"geometry".to_owned()), "{width:?}");
}
