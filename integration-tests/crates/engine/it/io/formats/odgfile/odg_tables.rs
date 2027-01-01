//! **A table of an `.odg` is one object with drawn cells**: it is moved, resized, copied, deleted, undone and saved as one thing, and the file keeps its own table whole. Its cells take words
//! and their looks, and every edit its file could not take back is refused in words.
//!
//! Every table here is read from the markup of a file. Each save is made twice, the second with no edit.

use diacraft_doc::{Document, MemberMark, Shape, ShapeType, TableMark};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{save, shift};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, part_bytes, rect};

const LINKS: &str = "xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"";
const PREVIEW: &str = "Pictures/TablePreview1.svm";

/// The styles of the columns, rows and cells of [`table_element`]: columns of 3 cm, rows of 1 cm, a black line round each cell and no fill.
const STYLES: &str = "<style:style style:name=\"col3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style><style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style><style:style style:name=\"cell\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\" fo:padding-top=\"0.05cm\" fo:padding-bottom=\"0.05cm\"/><style:paragraph-properties fo:border=\"1pt solid #000000\"/></style:style>";

/// What opens a table's element.
const TABLE: &str = "<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">";

/// A table of two columns and two rows.
fn table_element() -> String {
    let cell = |word: &str| format!("<table:table-cell table:style-name=\"cell\"><text:p>{word}</text:p></table:table-cell>");
    let row = |a: &str, b: &str| format!("<table:table-row table:style-name=\"row1\">{}{}</table:table-row>", cell(a), cell(b));
    let column = "<table:table-column table:style-name=\"col3\"/>";
    format!("{TABLE}{column}{column}{}{}</table:table>", row("a1", "b1"), row("a2", "b2"))
}

/// The frame `T` of the table `element`, with the picture that stands for it.
fn frame_of(element: &str) -> String {
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"6cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"9cm\">{element}<draw:image xlink:href=\"./{PREVIEW}\" {LINKS}/></draw:frame>"
    )
}

/// The frame of [`table_element`].
fn frame() -> String {
    frame_of(&table_element())
}

fn drawing(shapes: &str) -> Drawing {
    Drawing::new().common(STYLES).page(shapes).file(PREVIEW, b"VCLMTF-preview")
}

fn plain() -> Drawing {
    drawing(&format!("{}{}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"), frame()))
}

/// The `ID` of the shape called `name` on the first page, members of groups too.
fn id_anywhere(doc: &Document, name: &str) -> u32 {
    doc.pages.get(0).unwrap().shapes.walk().map(|(shape, _)| shape).find(|shape| shape.name_u.as_deref() == Some(name)).expect("the shape").id
}

/// Opens `bytes`. → the session and the `ID` of the table of its frame `T`.
fn open_table(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, u32) {
    let s = open_bytes_in(dir, name, bytes);
    let table = id_anywhere(s.document().unwrap(), "T");
    (s, table)
}

pub(crate) fn opened(dir: &Dir) -> (Session, u32) {
    open_table(dir, "t.odg", &plain().bytes())
}

/// How many tables the file holds, each as [`table_element`] has it.
#[track_caller]
fn whole_tables(content: &str) -> usize {
    let tables = content.matches("<table:table ").count();
    assert_eq!(content.matches(&table_element()).count(), tables, "a table of the file is not as it was: {content}");
    tables
}

/// Saves, then saves again with no edit, which writes the same bytes. → the content of the file.
#[track_caller]
fn saved_twice(s: &mut Session, dir: &Dir, name: &str) -> String {
    save(s);
    let first = dir.read(name);
    save(s);
    assert_eq!(dir.read(name), first, "a save with no edit changed the file");
    content_of(&first)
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

fn shape_of_on(s: &Session, page_id: u32, id: u32) -> Shape {
    s.document()
        .unwrap()
        .pages
        .iter()
        .find(|page| page.id == page_id)
        .unwrap()
        .shapes
        .walk()
        .map(|(shape, _)| shape)
        .find(|shape| shape.id == id)
        .map(|shape| Shape::clone(shape))
        .expect("the shape")
}

/// The colour of the lines of the cell `id` of `page`. (A cell draws no line, so what is painted says nothing of it.)
fn line_colour(s: &mut Session, page: u32, id: u32) -> Value {
    run(s, "sheet.cell", json!({ "id": id, "page": page, "cell": "LineColor" }))["value"].clone()
}

#[test]
fn a_table_opens_as_a_group_of_its_cells_and_saves_as_the_file_it_was() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let group = shape_of(&s, table);
    assert_eq!((group.kind.clone(), group.children.len()), (ShapeType::Group, 5), "four cells and the lines");
    assert!(group.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some());
    assert_eq!((s.is_dirty(), s.history().map(|h| h.undo_len())), (false, Some(0)), "opening is no edit");
    // A connector end let go on a cell, or on the lines, is glued to the table.
    let doc = s.document().unwrap();
    let (page, a) = (doc.pages.get(0).unwrap().id, id_of(doc, 0, "A"));
    for member in group.children.iter() {
        assert_eq!(diacraft_engine::draw::table_holding(doc, page, member.id), table);
    }
    // A text box opens on a cell, and not on the table or its lines.
    let refusal = |id: u32| diacraft_engine::draw::text_edit_refusal(doc, page, id);
    assert!(refusal(table).is_some_and(|why| why.contains("This is a table.")));
    for (at, member) in group.children.iter().enumerate() {
        assert_eq!(refusal(member.id).is_none(), at < 4, "{at}");
    }
    assert_eq!((diacraft_engine::draw::table_holding(doc, page, table), diacraft_engine::draw::table_holding(doc, page, a)), (table, a));
    save(&mut s);
    assert_eq!(dir.read("t.odg"), plain().bytes());
}

#[test]
fn a_save_after_another_edit_keeps_the_frame_of_the_table_as_the_file_has_it() {
    let dir = Dir::new();
    let (mut s, _) = opened(&dir);
    shift(&mut s, "A", 0.5, 0.0);
    let content = saved_twice(&mut s, &dir, "t.odg");
    assert!(content.contains(&frame()), "{content}");
    assert_eq!(part_bytes(&dir.read("t.odg"), PREVIEW).as_deref(), Some(&b"VCLMTF-preview"[..]));
}

#[test]
fn a_table_moved_and_resized_saves_as_the_same_table() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    run(&mut s, "shape.move", json!({ "ids": [table], "dx": 1.0, "dy": -0.5 }));
    let moved = saved_twice(&mut s, &dir, "t.odg");
    assert_eq!(whole_tables(&moved), 1);
    assert!(!moved.contains("svg:x=\"2cm\" svg:y=\"9cm\""), "{moved}");
    run(&mut s, "shape.resize", json!({ "id": table, "x": 1.0, "y": 1.0, "width": 4.0, "height": 2.0 }));
    let resized = saved_twice(&mut s, &dir, "t.odg");
    assert_eq!(whole_tables(&resized), 1);
    assert!(resized.contains("svg:width=\"10.16cm\""), "{resized}");
    let cells = &shape_of(&s, table).children;
    let first = cells.iter().next().unwrap().sheet.cell("Width").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    assert!(first.is_some_and(|w| (w - 2.0).abs() < 1e-6), "a cell follows the table: {first:?}");
    run(&mut s, "shape.rotate", json!({ "ids": [table], "by": 90.0 }));
    run(&mut s, "shape.flip", json!({ "ids": [table], "axis": "horizontal" }));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn an_ungrouped_table_leaves_ordinary_shapes_whose_words_can_be_changed() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    // The cells alone: a line shape goes when the cells draw all of it.
    let group = shape_of(&s, table);
    let cell = |member: &Shape| matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_)));
    let members: Vec<u32> = group.children.iter().filter(|member| cell(member)).map(|member| member.id).collect();
    run(&mut s, "shape.ungroup", json!({ "ids": [table] }));
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    for &id in &members {
        assert_eq!(diacraft_engine::draw::text_edit_refusal(doc, page, id), None, "{id}");
    }
    run(&mut s, "shape.set_text", json!({ "id": members[0], "text": "new words" }));
    let content = saved_twice(&mut s, &dir, "t.odg");
    assert_eq!(whole_tables(&content), 0);
    assert!(content.contains("new words"), "{content}");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn a_copy_a_deletion_and_an_undo_of_a_table_save_as_tables() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let copy = run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
    let copy = copy["ids"][0].as_u64().expect("the copy's ID");
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 2);
    run(&mut s, "shape.delete", json!({ "ids": [table] }));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 2);
    run(&mut s, "shape.delete", json!({ "ids": [table, copy] }));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 0);
    assert_eq!(part_bytes(&dir.read("t.odg"), PREVIEW), None, "the picture of a deleted table goes with it");
}

#[test]
fn a_flat_drawing_keeps_its_table() {
    let dir = Dir::new();
    let inline = frame().replace(
        &format!("<draw:image xlink:href=\"./{PREVIEW}\" {LINKS}/>"),
        "<draw:image><office:binary-data>VkNMTVRG</office:binary-data></draw:image>",
    );
    let bytes = Drawing::new().common(STYLES).page(&format!("{}{inline}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"))).flat_bytes();
    let (mut s, table) = open_table(&dir, "t.fodg", &bytes);
    run(&mut s, "shape.move", json!({ "ids": [table], "dx": 1.0, "dy": 0.0 }));
    save(&mut s);
    let first = dir.read("t.fodg");
    save(&mut s);
    assert_eq!(dir.read("t.fodg"), first);
    let content = String::from_utf8(first).unwrap();
    assert_eq!(whole_tables(&content), 1);
    assert!(content.contains("VkNMTVRG"), "{content}");
}

/// Runs the command, which must be refused in words that hold `words` and change nothing.
#[track_caller]
fn assert_refused(s: &mut Session, command: &str, params: Value, words: &str) {
    let before = (s.document().cloned(), s.history().map(|h| h.undo_len()));
    match s.execute(command, &params) {
        Err(EngineError::Failed { msg, .. }) => assert!(msg.contains(words), "{command} {params}: {msg}"),
        other => panic!("{command} {params} was not refused: {other:?}"),
    }
    assert_eq!((s.document().cloned(), s.history().map(|h| h.undo_len())), before, "{command} {params}");
}

#[test]
fn every_edit_a_table_cannot_take_is_refused_and_changes_nothing() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let group = shape_of(&s, table);
    let ids: Vec<u32> = group.children.iter().map(|member| member.id).collect();
    let (cell, lines) = (ids[0], ids[4]);
    let a = id_of(s.document().unwrap(), 0, "A");
    let set = |id: u32, name: &str, formula: &str| json!({ "id": id, "cell": name, "formula": formula });
    let looks = "A cell of a table takes words and their looks only.";
    let own = "keeps its own fills and lines.";
    let moved = "A cell cannot be moved, deleted or taken out of its table.";
    let named = "This is a table. Name the cell";
    assert_refused(&mut s, "sheet.set_cell", set(cell, "FillForegnd", "#ff0000"), looks);
    assert_refused(&mut s, "sheet.set_cell", set(cell, "PinX", "1"), moved);
    assert_refused(&mut s, "sheet.set_cell", set(cell, "Width", "1"), moved);
    assert_refused(&mut s, "shape.set_text", json!({ "id": table, "text": "new" }), named);
    // Rows of words on the table itself would be drawn nowhere.
    assert_refused(&mut s, "sheet.set_cell", set(table, "Char.Color", "#ff0000"), named);
    assert_refused(&mut s, "shape.delete", json!({ "ids": [cell] }), moved);
    assert_refused(&mut s, "shape.move", json!({ "ids": [cell], "dx": 1.0, "dy": 0.0 }), moved);
    assert_refused(&mut s, "sheet.set_cell", set(lines, "LineColor", "#ff0000"), own);
    assert_refused(&mut s, "sheet.set_cell", set(table, "FillForegnd", "#ff0000"), own);
    assert_refused(&mut s, "sheet.set_cell", set(table, "SelectMode", "1"), own);
    assert_refused(&mut s, "shape.add_to_group", json!({ "ids": [a], "group": table }), "Shapes cannot be added to a table.");
    let behavior = json!({ "ids": [table], "placement": "route_around" });
    assert_refused(&mut s, "shape.set_behavior", behavior, "keeps its own behavior.");
    // A table has no words of its own for a text block to place.
    assert_refused(&mut s, "text.block_resize", json!({ "id": table, "x": 1.0, "y": 1.0, "width": 1.0, "height": 1.0 }), named);
    assert_refused(&mut s, "text.block_move", json!({ "id": table, "dx": 1.0, "dy": 1.0 }), named);
    assert_refused(&mut s, "text.block_rotate", json!({ "id": table, "angle": 90.0 }), named);
    let of_a_cell = "This is a cell of a table. Use the whole table";
    assert_refused(&mut s, "comment.add", json!({ "id": cell, "text": "note" }), of_a_cell);
    run(&mut s, "layer.add", json!({ "name": "Notes" }));
    assert_refused(&mut s, "layer.assign", json!({ "ids": [cell], "layers": ["Notes"] }), of_a_cell);
}

#[test]
fn a_table_takes_a_layer_and_gives_it_to_its_cells() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    run(&mut s, "layer.add", json!({ "name": "Notes" }));
    run(&mut s, "layer.assign", json!({ "ids": [table], "layers": ["Notes"] }));
    let group = shape_of(&s, table);
    assert!(group.sheet.cell("LayerMember").is_some());
    for member in group.children.iter() {
        assert_eq!(member.sheet.cell("LayerMember"), group.sheet.cell("LayerMember"), "{}", member.id);
    }
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn a_diacraft_file_keeps_the_table_and_an_odg_saved_from_it_holds_one() {
    let dir = Dir::new();
    let (mut s, _) = opened(&dir);
    run(&mut s, "file.save_as", json!({ "path": dir.path("t.diacraft") }));
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("t.diacraft") }));
    let held =
        again.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).cloned().expect("the table");
    assert!(held.kind == ShapeType::Group && held.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "the .diacraft file holds the mark");
    run(&mut again, "file.save_as", json!({ "path": dir.path("back.odg") }));
    assert_eq!(whole_tables(&content_of(&dir.read("back.odg"))), 1);
    assert_eq!(part_bytes(&dir.read("back.odg"), PREVIEW).as_deref(), Some(&b"VCLMTF-preview"[..]));
}

#[test]
fn a_table_in_a_group_is_drawn_from_its_cells_and_moves_with_the_group() {
    let dir = Dir::new();
    let bytes = drawing(&format!("<draw:g draw:name=\"G\">{}{}</draw:g>", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"), frame())).bytes();
    let (mut s, table) = open_table(&dir, "t.odg", &bytes);
    assert_eq!(shape_of(&s, table).kind, ShapeType::Group);
    save(&mut s);
    assert_eq!(dir.read("t.odg"), bytes);
    shift(&mut s, "G", 0.5, 0.0);
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn a_table_that_is_grouped_and_ungrouped_stays_a_table() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let a = id_of(s.document().unwrap(), 0, "A");
    let group = run(&mut s, "shape.group", json!({ "ids": [a, table] }))["id"].as_u64().expect("the group");
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
    run(&mut s, "shape.ungroup", json!({ "ids": [group] }));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn a_table_on_a_master_page_is_written_whole_there() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let behind = run(&mut s, "page.add", json!({ "background": true }))["id"].clone();
    run(&mut s, "edit.copy", json!({ "ids": [table] }));
    run(&mut s, "edit.paste", json!({ "page": behind }));
    save(&mut s);
    let styles = String::from_utf8(part_bytes(&dir.read("t.odg"), "styles.xml").expect("styles.xml")).unwrap();
    assert_eq!(whole_tables(&styles), 1, "{styles}");
    assert_eq!(whole_tables(&content_of(&dir.read("t.odg"))), 1);
}

#[test]
fn a_table_on_a_scaled_page_saves_whole() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    run(&mut s, "page.scale", json!({ "preset": "metric_1_100" }));
    assert_eq!(shape_of(&s, table).kind, ShapeType::Group);
    run(&mut s, "shape.move", json!({ "ids": [table], "dx": 1.0, "dy": 0.0 }));
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

/// The frame `T` of a table of one row of `columns` empty cells.
fn wide(columns: u32) -> String {
    let column = format!("<table:table-column table:number-columns-repeated=\"{columns}\"/>");
    let row = format!("<table:table-row><table:table-cell table:number-columns-repeated=\"{columns}\"/></table:table-row>");
    frame_of(&format!("{TABLE}{column}{row}</table:table>"))
}

#[test]
fn a_table_of_more_than_5000_places_stays_the_object_of_its_file() {
    let dir = Dir::new();
    for (columns, kind) in [(5_000, ShapeType::Group), (5_001, ShapeType::Foreign)] {
        let name = format!("w{columns}.odg");
        let bytes = drawing(&wide(columns)).bytes();
        let (mut s, table) = open_table(&dir, &name, &bytes);
        let shape = shape_of(&s, table);
        assert_eq!((shape.kind == kind, shape.foreign.is_some()), (true, kind == ShapeType::Foreign), "{columns} places keep their picture");
        save(&mut s);
        assert_eq!(dir.read(&name), bytes, "{columns} places");
    }
}

#[test]
fn a_table_with_no_rows_stays_the_picture_of_its_file() {
    let dir = Dir::new();
    let bytes = drawing(&frame_of(&format!("{TABLE}<table:table-column table:style-name=\"col3\"/></table:table>"))).bytes();
    let (mut s, table) = open_table(&dir, "t.odg", &bytes);
    let shape = shape_of(&s, table);
    assert_eq!((shape.kind == ShapeType::Foreign, shape.foreign.is_some()), (true, true));
    save(&mut s);
    assert_eq!(dir.read("t.odg"), bytes);
    // Its picture is all it shows, and a VSDX file holds no picture of this kind.
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("t.vsdx") }));
    let said = json!("1 table with no picture that a .vsdx holds is an empty frame");
    assert!(saved["warnings"].as_array().unwrap().contains(&said), "{saved}");
}

#[test]
fn a_vsdx_file_keeps_the_table_for_a_later_odg() {
    let dir = Dir::new();
    let (mut s, _) = opened(&dir);
    run(&mut s, "file.save_as", json!({ "path": dir.path("t.vsdx") }));
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("t.vsdx") }));
    run(&mut again, "file.save_as", json!({ "path": dir.path("back.odg") }));
    assert_eq!(whole_tables(&content_of(&dir.read("back.odg"))), 1);
    assert_eq!(part_bytes(&dir.read("back.odg"), PREVIEW).as_deref(), Some(&b"VCLMTF-preview"[..]));
}

#[test]
fn a_theme_passes_a_table_by() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let before = shape_of(&s, table);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    assert_eq!(shape_of(&s, table), before, "the table keeps its own look");
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn replace_leaves_the_words_of_a_locked_table_and_says_why() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    run(&mut s, "sheet.set_cell", json!({ "id": table, "cell": "LockTextEdit", "formula": "1" }));
    let before = shape_of(&s, table);
    assert_refused(&mut s, "edit.replace", json!({ "what": "1", "with": "9", "scope": "all" }), "2 matches are in shapes whose text is locked");
    assert_eq!(shape_of(&s, table), before);
}

#[test]
fn a_data_graphic_is_refused_on_a_cell_of_a_table() {
    let dir = Dir::new();
    let (mut s, table) = opened(&dir);
    let cell = shape_of(&s, table)
        .children
        .iter()
        .find(|member| matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_))))
        .map(|member| member.id)
        .expect("a cell");
    let result = s.execute("data_graphic.apply", &json!({ "design": "reef-beads", "ids": [cell] }));
    assert!(result.is_err(), "a data graphic was put on a table cell: {result:?}");
    match result {
        Err(EngineError::Failed { msg, .. }) => assert!(msg.contains("cannot be put on a table"), "{msg}"),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
    assert_eq!(whole_tables(&saved_twice(&mut s, &dir, "t.odg")), 1);
}

#[test]
fn a_table_pasted_on_a_page_of_another_scale_takes_the_theme_in_its_cells() {
    let dir = Dir::new();
    let styles = STYLES.replace("draw:fill=\"none\"", "draw:fill=\"solid\" draw:fill-color=\"#e6eef5\"");
    let bytes = Drawing::new()
        .common(&styles)
        .page(&format!("{}{}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"), frame()))
        .file(PREVIEW, b"VCLMTF-preview")
        .bytes();
    let (mut s, table) = open_table(&dir, "t.odg", &bytes);
    let second = run(&mut s, "page.add", json!({ "name": "Second" }))["id"].as_u64().expect("the page");
    let second = u32::try_from(second).expect("a page id");
    run(&mut s, "page.scale", json!({ "preset": "metric_1_100", "page": second }));
    run(&mut s, "edit.copy", json!({ "ids": [table] }));
    let pasted = run(&mut s, "edit.paste", json!({ "page": second }))["ids"][0].as_u64().expect("the pasted table");
    let pasted = u32::try_from(pasted).expect("a shape id");
    let cell = shape_of_on(&s, second, pasted).children.iter().find(|member| member.text.is_some()).map(|member| member.id).expect("a cell");
    let original = shape_of(&s, table).children.iter().find(|member| member.text.is_some()).map(|member| member.id).expect("a cell");
    let first = s.document().unwrap().pages.get(0).unwrap().id;
    let before = line_colour(&mut s, second, cell);
    assert_eq!(before, line_colour(&mut s, first, original), "the copy has the colour of its cell");
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "scope": "all" }));
    assert_ne!(line_colour(&mut s, second, cell), before, "the theme passed the cell of the copy by");
    assert_eq!(line_colour(&mut s, first, original), before, "a table keeps the lines its file says");
}
