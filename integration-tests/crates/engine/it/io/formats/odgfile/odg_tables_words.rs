//! **The words of a table of an `.odg`**: typed, found, replaced and formatted in its cells, and the row that grows when the new words need the room.
//!
//! Every table here is read from the markup of a file, with letters of 10 points in the bundled face, so that the heights the words need are the same on every machine.

use diacraft_doc::{SectionKey, Shape, ShapeType, TableMark, TextPart, Value as SheetValue};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, rect};
use crate::{run, share_the_bundled_faces};

/// Columns of 3 cm, rows of 1 cm, letters of 10 points and paddings of 0.05 cm at the top and bottom.
const STYLES: &str = "<style:style style:name=\"col3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style><style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style><style:style style:name=\"cell\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\" fo:padding-top=\"0.05cm\" fo:padding-bottom=\"0.05cm\"/><style:text-properties fo:font-size=\"10pt\"/><style:paragraph-properties fo:border=\"1pt solid #000000\"/></style:style>";

const TABLE: &str = "<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">";

/// One cell of the markup.
fn cell(word: &str) -> String {
    format!("<table:table-cell table:style-name=\"cell\"><text:p>{word}</text:p></table:table-cell>")
}

/// A table of the rows of words `rows`, with the columns they need.
fn table_of(rows: &[&[&str]]) -> String {
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let columns = column.repeat(rows.iter().map(|row| row.len()).max().unwrap_or(1));
    let rows: String = rows
        .iter()
        .map(|row| format!("<table:table-row table:style-name=\"row1\">{}</table:table-row>", row.iter().map(|word| cell(word)).collect::<String>()))
        .collect();
    format!("{TABLE}{columns}{rows}</table:table>")
}

/// The frame `T` of the table `element`, of `width` by `height` centimetres, at (2, 9) cm from the top left corner of the page.
fn frame(element: &str, width: u32, height: u32) -> String {
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"{width}cm\" svg:height=\"{height}cm\" svg:x=\"2cm\" svg:y=\"9cm\">{element}</draw:frame>"
    )
}

/// A table of 2 by 2 cells: `a1`, `b1`, `a2`, `b2`, of 6 by 2 cm, and a rectangle `A` to its left.
fn two_by_two() -> Drawing {
    let table = frame(&table_of(&[&["a1", "b1"], &["a2", "b2"]]), 6, 2);
    Drawing::new().common(STYLES).page(&format!("{}{table}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello")))
}

/// Opens `drawing`. → the session, the `ID` of the table of the frame `T` and the `ID`s of its cells, in the order of their places.
fn open(dir: &Dir, drawing: &Drawing) -> (Session, u32, Vec<u32>) {
    share_the_bundled_faces();
    let s = open_bytes_in(dir, "t.odg", &drawing.bytes());
    let doc = s.document().unwrap();
    let table =
        doc.pages.get(0).unwrap().shapes.walk().map(|(shape, _)| shape).find(|shape| shape.name_u.as_deref() == Some("T")).expect("the table").id;
    let group = shape_of(&s, table);
    assert_eq!(group.kind, ShapeType::Group);
    let cells = group.children.iter().filter(|member| member.text.is_some()).map(|member| member.id).collect();
    (s, table, cells)
}

fn opened(dir: &Dir) -> (Session, u32, Vec<u32>) {
    open(dir, &two_by_two())
}

fn shape_of(s: &Session, id: u32) -> Shape {
    s.document()
        .unwrap()
        .pages
        .get(0)
        .unwrap()
        .shapes
        .walk()
        .map(|(shape, _)| shape)
        .find(|shape| shape.id == id)
        .map(|shape| Shape::clone(shape))
        .expect("the shape")
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(SheetValue::number).unwrap_or(0.0)
}

/// The height of the group of the table, in inches.
fn height_of(s: &Session, table: u32) -> f64 {
    number(&shape_of(s, table), "Height")
}

/// The top edge of the table on the page, in inches from the bottom of the page.
fn top_of(s: &Session, table: u32) -> f64 {
    let group = shape_of(s, table);
    number(&group, "PinY") - number(&group, "LocPinY") + number(&group, "Height")
}

/// The top and bottom edge of the cell `id`, measured from the top of its table, in inches.
fn edges(s: &Session, table: u32, id: u32) -> (f64, f64) {
    let group = shape_of(s, table);
    let member = group.children.iter().find(|member| member.id == id).expect("a member");
    let bottom = number(member, "PinY") - number(member, "LocPinY");
    let height = number(&group, "Height");
    (height - bottom - number(member, "Height"), height - bottom)
}

fn words_of(s: &Session, id: u32) -> String {
    let shape = shape_of(s, id);
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
}

fn shown_of(s: &Session, id: u32) -> String {
    let shape = shape_of(s, id);
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts
        .iter()
        .map(|part| match part {
            TextPart::Chars(chars) => chars.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => String::new(),
        })
        .collect()
}

fn set_text(s: &mut Session, id: u32, text: &str) {
    run(s, "shape.set_text", json!({ "id": id, "text": text }));
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |history| history.undo_len())
}

#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} is not {b}");
}

#[test]
fn a_cell_takes_new_words_and_a_corrected_letter_moves_nothing() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    let before = shape_of(&s, table);
    set_text(&mut s, cells[0], "a2");
    assert_eq!((words_of(&s, cells[0]), undo_len(&s)), ("a2".to_owned(), 1));
    let after = shape_of(&s, table);
    assert!(after.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "it is still a table");
    for (was, now) in before.children.iter().zip(after.children.iter()) {
        for name in ["PinX", "PinY", "Width", "Height"] {
            assert_eq!(number(was, name).to_bits(), number(now, name).to_bits(), "{name} of {}", now.id);
        }
    }
    near(height_of(&s, table), number(&before, "Height"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shape_of(&s, table), before);
}

#[test]
fn words_that_need_more_room_grow_their_row_and_what_is_below_follows() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    let a = id_of(s.document().unwrap(), 0, "A");
    let line = run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": table } }))["id"].as_u64().expect("the connector");
    let line = u32::try_from(line).unwrap();
    let before = s.document().cloned().unwrap();
    let (height, top, routed) = (height_of(&s, table), top_of(&s, table), shape_of(&s, line));
    let (second_top, _) = edges(&s, table, cells[2]);
    set_text(&mut s, cells[0], "a\nb\nc\nd\ne");
    let grown = height_of(&s, table) - height;
    assert!(grown > 0.1, "five lines need more than 1 cm: {grown}");
    near(top_of(&s, table), top);
    let (first_top, first_bottom) = edges(&s, table, cells[0]);
    near(first_top, 0.0);
    near(first_bottom - first_top, height / 2.0 + grown);
    let (lower_top, lower_bottom) = edges(&s, table, cells[2]);
    near(lower_top, second_top + grown);
    near(lower_bottom - lower_top, height / 2.0);
    let (_, right_bottom) = edges(&s, table, cells[1]);
    near(right_bottom, first_bottom);
    assert_eq!(shape_of(&s, a), before.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == a).map(|shape| Shape::clone(shape)).unwrap());
    assert_ne!(shape_of(&s, line), routed, "the connector glued to the table follows it");
    assert!(shape_of(&s, table).ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "it is still a table");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), Some(&before));
}

#[test]
fn a_row_grows_by_one_line_for_each_more_line_and_shrinks_no_lower_than_its_file() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    let file_height = height_of(&s, table);
    set_text(&mut s, cells[0], "a\nb\nc\nd");
    let four = height_of(&s, table);
    set_text(&mut s, cells[0], "a\nb\nc\nd\ne");
    let five = height_of(&s, table);
    let line = five - four;
    assert!(line > 0.1 && line < 0.25, "one line of 10 points is about 4 mm: {line} in");
    // A second cell of the same row asks for less: the row keeps the larger of the two.
    set_text(&mut s, cells[1], "x\ny\nz");
    near(height_of(&s, table), five);
    set_text(&mut s, cells[0], "a1");
    set_text(&mut s, cells[1], "b1");
    near(height_of(&s, table), file_height);
}

#[test]
fn a_row_that_grew_stays_as_high_as_the_new_size_made_it() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    set_text(&mut s, cells[0], "a\nb\nc\nd\ne");
    let (x, width) = (number(&shape_of(&s, table), "PinX"), number(&shape_of(&s, table), "Width"));
    let height = height_of(&s, table);
    run(&mut s, "shape.resize", json!({ "id": table, "x": x - width / 2.0, "y": 1.0, "width": width, "height": height * 2.0 }));
    near(height_of(&s, table), height * 2.0);
    let (top, bottom) = edges(&s, table, cells[0]);
    let sized = bottom - top;
    set_text(&mut s, cells[0], "a1");
    let (top, bottom) = edges(&s, table, cells[0]);
    near(bottom - top, sized);
    near(height_of(&s, table), height * 2.0);
}

#[test]
fn a_narrower_table_keeps_its_changed_words_in_their_rows() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    set_text(&mut s, cells[0], "one two three four five six seven eight nine ten");
    let wide = height_of(&s, table);
    let (x, width) = (number(&shape_of(&s, table), "PinX"), number(&shape_of(&s, table), "Width"));
    run(&mut s, "shape.resize", json!({ "id": table, "x": x - width / 2.0, "y": 1.0, "width": width / 2.0, "height": wide }));
    assert!(height_of(&s, table) > wide + 0.1, "half the width asks for more lines: {} is not above {wide}", height_of(&s, table));
}

#[test]
fn a_cell_over_two_rows_gives_what_it_lacks_to_the_last() {
    let dir = Dir::new();
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let spanning = "<table:table-cell table:style-name=\"cell\" table:number-rows-spanned=\"2\"><text:p>s</text:p></table:table-cell>";
    let row = |first: &str, second: &str| format!("<table:table-row table:style-name=\"row1\">{first}{second}</table:table-row>");
    let element = format!(
        "{TABLE}{column}{column}{}{}{}</table:table>",
        row(&cell("a"), &cell("b")),
        row(spanning, &cell("c")),
        row("<table:covered-table-cell/>", &cell("d")),
    );
    let drawing = Drawing::new().common(STYLES).page(&frame(&element, 6, 3));
    let (mut s, table, cells) = open(&dir, &drawing);
    let spans: Vec<u32> = cells.iter().copied().filter(|id| words_of(&s, *id) == "s").collect();
    let spanning_id = spans[0];
    let height = height_of(&s, table);
    set_text(&mut s, spanning_id, "1\n2\n3\n4\n5\n6");
    let grown = height_of(&s, table) - height;
    assert!(grown > 0.1, "six lines need more than 2 cm: {grown}");
    let (_, span_bottom) = edges(&s, table, spanning_id);
    near(span_bottom, height + grown);
    // The middle row keeps its height: only the last takes what lacks.
    let middle = cells.iter().copied().find(|id| words_of(&s, *id) == "c").unwrap();
    let (top, bottom) = edges(&s, table, middle);
    near(bottom - top, height / 3.0);
}

#[test]
fn words_on_a_table_that_is_turned_flipped_and_in_a_group_grow_from_the_same_corner() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    run(&mut s, "shape.rotate", json!({ "ids": [table], "by": 30.0 }));
    run(&mut s, "shape.flip", json!({ "ids": [table], "axis": "vertical" }));
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.group", json!({ "ids": [a, table] }));
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let corner = |s: &Session| diacraft_engine::draw::shape_corners(s.document().unwrap(), page, table).expect("corners")[3];
    let before = corner(&s);
    set_text(&mut s, cells[0], "a\nb\nc\nd\ne");
    let after = corner(&s);
    near(after.0, before.0);
    near(after.1, before.1);
}

#[test]
fn a_locked_table_takes_no_words() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    run(&mut s, "sheet.set_cell", json!({ "id": table, "cell": "LockTextEdit", "formula": "1" }));
    let before = shape_of(&s, table);
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    assert!(diacraft_engine::draw::text_edit_refusal(doc, page, cells[0]).is_some_and(|why| why.contains("locked")));
    let refused = s.execute("shape.set_text", &json!({ "id": cells[0], "text": "new" }));
    assert!(matches!(refused, Err(EngineError::Failed { .. })), "{refused:?}");
    assert_eq!(shape_of(&s, table), before);
    let refused = s.execute("edit.replace", &json!({ "what": "a", "with": "z" }));
    assert!(matches!(&refused, Err(EngineError::Failed { msg, .. }) if msg.contains("text is locked")), "{refused:?}");
    assert_eq!(shape_of(&s, table), before);
}

#[test]
fn a_text_box_opens_on_a_cell_and_not_on_the_table_or_its_lines() {
    let dir = Dir::new();
    let (s, table, cells) = opened(&dir);
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let group = shape_of(&s, table);
    let lines = group.children.iter().find(|member| member.text.is_none()).expect("the lines").id;
    for id in &cells {
        assert_eq!(diacraft_engine::draw::text_edit_refusal(doc, page, *id), None, "{id}");
    }
    assert!(diacraft_engine::draw::text_edit_refusal(doc, page, table).is_some_and(|why| why.starts_with("This is a table. Name the cell")));
    assert!(diacraft_engine::draw::text_edit_refusal(doc, page, lines).is_some_and(|why| why.contains("keeps its own fills and lines")));
}

#[test]
fn the_members_of_a_table_say_their_places_and_spans() {
    let dir = Dir::new();
    let span = "<table:table-cell table:style-name=\"cell\" table:number-columns-spanned=\"2\"><text:p>m</text:p></table:table-cell>";
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let element = format!(
        "{TABLE}{column}{column}<table:table-row table:style-name=\"row1\">{span}<table:covered-table-cell/></table:table-row><table:table-row table:style-name=\"row1\">{}{}</table:table-row></table:table>",
        cell("c"),
        cell("d"),
    );
    let (mut s, table, cells) = open(&dir, &Drawing::new().common(STYLES).page(&frame(&element, 6, 2)));
    let answer = run(&mut s, "shape.members", json!({ "id": table }));
    let members = answer["members"].as_array().expect("members");
    let of = |id: u32| members.iter().find(|member| member["id"].as_u64() == Some(u64::from(id))).cloned().expect("the member");
    let merged = of(cells[0]);
    assert_eq!(
        (merged["row"].as_u64(), merged["column"].as_u64(), merged["rows_spanned"].as_u64(), merged["columns_spanned"].as_u64()),
        (Some(1), Some(1), Some(1), Some(2)),
        "{merged}"
    );
    let last = of(cells[2]);
    assert_eq!((last["row"].as_u64(), last["column"].as_u64()), (Some(2), Some(2)), "{last}");
    let lines =
        members.iter().find(|member| member["id"].as_u64().is_some_and(|id| !cells.contains(&u32::try_from(id).unwrap()))).expect("the lines");
    assert!(lines.get("row").is_none(), "the lines are no cell: {lines}");
}

#[test]
fn bold_on_a_table_reaches_every_cell_in_one_undo_step() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    let before = shape_of(&s, table);
    run(&mut s, "text.format", json!({ "ids": [table], "bold": true }));
    assert_eq!(undo_len(&s), 1);
    let after = shape_of(&s, table);
    let lines = |group: &Shape| group.children.iter().find(|member| member.text.is_none()).map(|member| Shape::clone(member)).expect("the lines");
    assert_eq!(lines(&after), lines(&before), "the lines have no words to format");
    for id in &cells {
        let shape = shape_of(&s, *id);
        let row = shape.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.rows.first());
        let style = row.and_then(|row| row.cells.get("Style")).and_then(|cell| cell.value.as_ref()).and_then(SheetValue::number);
        assert!(style.is_some_and(|style| (style as u32) & 1 == 1), "cell {id} is bold: {style:?}");
    }
    assert!(after.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "it is still a table");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shape_of(&s, table), before);
}

#[test]
fn larger_letters_on_a_table_grow_its_rows() {
    let dir = Dir::new();
    let (mut s, table, _) = opened(&dir);
    let height = height_of(&s, table);
    run(&mut s, "text.format", json!({ "ids": [table], "size": 36.0 }));
    assert_eq!(undo_len(&s), 1);
    assert!(height_of(&s, table) > height + 0.1, "letters of 36 points need more than 1 cm: {}", height_of(&s, table));
}

#[test]
fn replace_over_cells_is_one_undo_step() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    let before = shape_of(&s, table);
    let done = run(&mut s, "edit.replace", json!({ "what": "1", "with": "9", "scope": "all" }));
    assert_eq!((done["replaced"].as_u64(), done["skipped_total"].as_u64(), undo_len(&s)), (Some(2), Some(0), 1), "{done}");
    assert_eq!((words_of(&s, cells[0]), words_of(&s, cells[1]), words_of(&s, cells[2])), ("a9".to_owned(), "b9".to_owned(), "a2".to_owned()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shape_of(&s, table), before);
}

#[test]
fn replace_over_300_cells_is_one_undo_step() {
    let dir = Dir::new();
    let words = ["x"; 15];
    let rows: Vec<&[&str]> = vec![&words[..]; 20];
    let drawing = Drawing::new().common(STYLES).page(&frame(&table_of(&rows), 45, 20));
    let (mut s, table, cells) = open(&dir, &drawing);
    assert_eq!(cells.len(), 300);
    let done = run(&mut s, "edit.replace", json!({ "what": "x", "with": "y", "scope": "all" }));
    assert_eq!((done["replaced"].as_u64(), undo_len(&s)), (Some(300), 1), "{done}");
    assert_eq!(words_of(&s, cells[299]), "y");
    assert!(shape_of(&s, table).ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "it is still a table");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(words_of(&s, cells[299]), "x");
}

#[test]
fn find_and_spelling_work_in_cells_and_a_change_over_all_is_one_step() {
    let dir = Dir::new();
    let drawing = Drawing::new().common(STYLES).page(&frame(&table_of(&[&["teh", "teh"], &["end", "teh"]]), 6, 2));
    let (mut s, _, cells) = open(&dir, &drawing);
    let found = run(&mut s, "edit.find", json!({ "what": "end" }));
    assert_eq!(found["matches"][0]["id"].as_u64(), Some(u64::from(cells[2])), "{found}");
    run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the" }));
    assert_eq!(undo_len(&s), 1);
    assert_eq!((words_of(&s, cells[0]), words_of(&s, cells[3])), ("the".to_owned(), "the".to_owned()));
}

#[test]
fn the_cell_under_a_point_is_found_in_a_turned_flipped_grouped_and_merged_table() {
    let dir = Dir::new();
    let span = "<table:table-cell table:style-name=\"cell\" table:number-columns-spanned=\"2\"><text:p>m</text:p></table:table-cell>";
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let element = format!(
        "{TABLE}{column}{column}<table:table-row table:style-name=\"row1\">{span}<table:covered-table-cell/></table:table-row><table:table-row table:style-name=\"row1\">{}{}</table:table-row></table:table>",
        cell("c"),
        cell("d"),
    );
    let drawing = Drawing::new().common(STYLES).page(&format!("{}{}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"), frame(&element, 6, 2)));
    let (mut s, table, cells) = open(&dir, &drawing);
    let check = |s: &Session, what: &str| {
        let doc = s.document().unwrap();
        let page = doc.pages.get(0).unwrap().id;
        for &id in &cells {
            let corners = diacraft_engine::draw::shape_corners(doc, page, id).expect("corners");
            let at = |u: f64, v: f64| {
                let mix = |a: (f64, f64), b: (f64, f64), t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                mix(mix(corners[0], corners[1], u), mix(corners[3], corners[2], u), v)
            };
            for point in [at(0.5, 0.5), at(0.95, 0.9), at(0.05, 0.1)] {
                assert_eq!(diacraft_engine::draw::table_cell_at(doc, page, table, point), Some(id), "{what}: cell {id} at {point:?}");
            }
        }
        let outside = {
            let corners = diacraft_engine::draw::shape_corners(doc, page, table).expect("corners");
            (corners[0].0 - 0.5, corners[0].1 - 0.5)
        };
        assert_eq!(diacraft_engine::draw::table_cell_at(doc, page, table, outside), None, "{what}");
    };
    check(&s, "as opened");
    run(&mut s, "shape.rotate", json!({ "ids": [table], "by": 30.0 }));
    check(&s, "turned");
    run(&mut s, "shape.flip", json!({ "ids": [table], "axis": "horizontal" }));
    check(&s, "flipped");
    let a = id_of(s.document().unwrap(), 0, "A");
    let group = run(&mut s, "shape.group", json!({ "ids": [a, table] }))["id"].as_u64().expect("the group");
    run(&mut s, "shape.rotate", json!({ "ids": [group], "by": 45.0 }));
    check(&s, "in a turned group");
}

#[test]
fn a_cell_keeps_its_fill_and_place_and_the_lines_their_pen() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    set_text(&mut s, cells[0], "new");
    let before: Value = json!(format!("{:?}", shape_of(&s, table)));
    for (id, name) in [(cells[0], "FillForegnd"), (cells[0], "PinX"), (cells[0], "Width")] {
        let refused = s.execute("sheet.set_cell", &json!({ "id": id, "cell": name, "formula": "1" }));
        assert!(matches!(refused, Err(EngineError::Failed { .. })), "{name}: {refused:?}");
    }
    assert_eq!(json!(format!("{:?}", shape_of(&s, table))), before);
}

#[test]
fn a_field_of_a_cell_that_reads_another_shape_lays_its_table_out_again() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    set_text(&mut s, cells[0], "");
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shapedata.define", json!({ "id": a, "fields": [{"label": "Note", "name": "Note", "type": "string"}] }));
    run(&mut s, "shapedata.set", json!({ "id": a, "row": "Note", "value": "short" }));
    let inserted = run(&mut s, "text.insert_field", json!({ "id": cells[0], "category": "custom", "formula": format!("Sheet.{a}!Prop.Note") }));
    assert_eq!(inserted["shown"], "short", "{inserted}");
    let opened_height = height_of(&s, table);
    let opened_cell = number(&shape_of(&s, cells[0]), "Height");
    let long = "word ".repeat(60);
    run(&mut s, "shapedata.set", json!({ "id": a, "row": "Note", "value": long }));
    assert_eq!(shown_of(&s, cells[0]), long, "the field shows what the other shape holds");
    let grown = height_of(&s, table);
    assert!(grown > opened_height + 0.1, "the table did not grow for the field: {opened_height} -> {grown}");
    assert!(number(&shape_of(&s, cells[0]), "Height") > opened_cell + 0.1, "the row of the field did not grow");
}

#[test]
fn a_cell_whose_field_takes_another_formula_lays_its_table_out_again() {
    let dir = Dir::new();
    let (mut s, table, cells) = opened(&dir);
    set_text(&mut s, cells[0], "");
    let inserted = run(&mut s, "text.insert_field", json!({ "id": cells[0], "category": "custom", "formula": "\"short\"" }));
    assert_eq!(inserted["shown"], "short", "{inserted}");
    let opened_height = height_of(&s, table);
    let opened_cell = number(&shape_of(&s, cells[0]), "Height");
    let long = "word ".repeat(60);
    run(&mut s, "sheet.set_cell", json!({ "id": cells[0], "cell": "Fields.Value", "formula": format!("\"{long}\"") }));
    assert_eq!(shown_of(&s, cells[0]), long, "the field shows its new formula's words");
    let grown = height_of(&s, table);
    assert!(grown > opened_height + 0.1, "the table did not grow for the new formula: {opened_height} -> {grown}");
    assert!(number(&shape_of(&s, cells[0]), "Height") > opened_cell + 0.1, "the row of the field did not grow");
}
