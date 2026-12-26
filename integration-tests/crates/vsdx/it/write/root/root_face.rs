//! The face and language cells a written file holds on its root style. The reference application draws words whose root names no face in a serif face of the
//! machine's own, so every file written from the model names all four (`Font`, `AsianFont`, `ComplexScriptFont`, `LangID`). They are the file's and not the drawing's: a
//! file that DiaCraft wrote reads back without the three face cells, so that nothing this program draws, lists or reports changes.
//!
//! Every input is built in code.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::lang::parse;
use diacraft_doc::{Cell, CellAddr, Document, FaceName, RawAttrs, RowKey, SharedVec, Sheet, Style, Value};
use diacraft_opc::xml::El;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use super::root_style::{NOW, document_part, root_of, row0, write_new};
use crate::read_ok;

const ROOT_WITH_FACES: &str = r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="EnableLineProps" V="1"/><Cell N="EnableFillProps" V="1"/><Cell N="EnableTextProps" V="1"/><Section N="Character"><Row IX="0"><Cell N="Font" V="Calibri"/><Cell N="AsianFont" V="0"/><Cell N="ComplexScriptFont" V="0"/><Cell N="LangID" V="en-US"/></Row></Section></StyleSheet>"#;

/// The three face cells of the root that a file written from the model holds.
const FACE_CELLS: [(&str, &str); 3] = [("Font", "Calibri"), ("AsianFont", "0"), ("ComplexScriptFont", "0")];

/// The text of the cell `name` in row 0 of the root's `Character` section of the written file.
fn written_cell(bytes: &[u8], name: &str) -> Option<String> {
    row0(&root_of(bytes), "Character")?.get(name).cloned()
}

/// The `NameU` of every face of the written file's table.
fn faces_of(bytes: &[u8]) -> Vec<String> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|name| name.ends_with("/document.xml")).expect("a document part").to_owned();
    let document = diacraft_opc::xml::parse(package.part(&name).expect("listed")).unwrap();
    let table: Option<&El> = document.child("FaceNames");
    table.map_or_else(Vec::new, |table| table.children_named("FaceName").filter_map(|face| face.attr("NameU").map(str::to_owned)).collect())
}

/// What the root of `doc` holds in row 0 of `Character` for `name`, as text.
fn model_cell(doc: &Document, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), name);
    let cell = match doc.style(0)?.sheet.lookup(&addr) {
        diacraft_doc::Lookup::Found(cell) => cell,
        _ => return None,
    };
    cell.value.as_ref().map(|value| value.text().to_owned())
}

/// The blank drawing whose root holds `cells` in row 0 of `Character`.
fn with_root_cells(cells: &[(&str, &str)]) -> Document {
    let mut doc = Document::new_blank();
    let mut style = Style::clone(doc.styles.get(0).expect("a root"));
    let mut sheet = Sheet::clone(&style.sheet);
    for (name, value) in cells {
        sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), name), Cell::constant(Value::from_text(value))).unwrap();
    }
    style.sheet = Arc::new(sheet);
    doc.styles = SharedVec::from_vec(vec![Arc::new(style)]);
    doc
}

fn with_language(mut doc: Document, tag: &str) -> Document {
    let cell = Cell::constant(Value::from_text(tag));
    Arc::make_mut(&mut doc.sheet).set_cell(&CellAddr::direct("DocLangID"), cell).unwrap();
    doc
}

/// Every cell of the root style of `doc` with its text, by its section, row and name: to hold two drawings' roots together.
fn root_values(doc: &Document) -> BTreeMap<String, String> {
    let sheet = &doc.style(0).expect("a root").sheet;
    let text = |cell: &Cell| cell.value.as_ref().map_or_else(String::new, |value| value.text().to_owned());
    let mut values: BTreeMap<String, String> = sheet.cells.iter().map(|(name, cell)| (name.as_str().to_owned(), text(cell))).collect();
    for section in &sheet.sections {
        for row in &section.rows {
            let at = |name: &str| format!("{}.{:?}.{name}", section.name.as_str(), row.ix);
            values.extend(row.cells.iter().map(|(name, cell)| (at(name.as_str()), text(cell))));
        }
    }
    values
}

// ----------------------------------------------------------------------------------------------------------------------- what the file holds

#[test]
fn a_new_drawing_names_a_face_three_times_and_a_language_on_its_root_style() {
    let written = write_new(&Document::new_blank());
    for (name, value) in [("Font", "Calibri"), ("AsianFont", "0"), ("ComplexScriptFont", "0"), ("LangID", "en-US")] {
        assert_eq!(written_cell(&written.bytes, name).as_deref(), Some(value), "{name}");
    }
    assert_eq!(faces_of(&written.bytes), ["Calibri"], "a Font cell names a face of the table");
}

#[test]
fn the_language_the_drawing_states_is_the_one_its_root_names() {
    let doc = with_language(Document::new_blank(), "de-DE");
    assert_eq!(written_cell(&write_new(&doc).bytes, "LangID").as_deref(), Some("de-DE"));
}

#[test]
fn a_drawing_with_no_language_takes_the_one_the_caller_gives_a_new_drawing() {
    let options = WriteOptions { now: Some(NOW), language: Some(parse("fi-FI").unwrap()), ..WriteOptions::default() };
    let written = write_with(&Document::new_blank(), None, &options).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(written_cell(&written.bytes, "LangID").as_deref(), Some("fi-FI"));
    // The drawing states no language of its own, so it reads back without one: its words go on following the person's.
    assert_eq!(model_cell(&read_ok(&written.bytes).0, "LangID"), None);
}

#[test]
fn a_face_the_root_names_of_its_own_is_kept_and_the_other_two_are_added() {
    let doc = with_root_cells(&[("Font", "Liberation Sans")]);
    let written = write_new(&doc);
    assert_eq!(written_cell(&written.bytes, "Font").as_deref(), Some("Liberation Sans"));
    assert_eq!(written_cell(&written.bytes, "AsianFont").as_deref(), Some("0"));
    assert_eq!(written_cell(&written.bytes, "ComplexScriptFont").as_deref(), Some("0"));
    let (read_back, _) = read_ok(&written.bytes);
    assert_eq!(model_cell(&read_back, "Font").as_deref(), Some("Liberation Sans"), "a face of the root's own is not the writer's");
}

#[test]
fn a_root_whose_face_is_the_number_0_is_written_with_a_face_of_a_name() {
    let written = write_new(&with_root_cells(&[("Font", "0")]));
    assert_eq!(written_cell(&written.bytes, "Font").as_deref(), Some("Calibri"));
}

// ----------------------------------------------------------------------------------------------------------------------- what DiaCraft reads

#[test]
fn a_new_drawing_written_and_read_back_holds_the_root_it_had() {
    let doc = Document::new_blank();
    let written = write_new(&doc);
    assert_eq!(root_values(&written.document), root_values(&doc), "the model handed back");
    assert_eq!(written.document.fonts, doc.fonts, "and its faces");
    let (read_back, _) = read_ok(&written.bytes);
    assert_eq!(root_values(&read_back), root_values(&doc), "the drawing as the file opens");
}

#[test]
fn a_second_save_into_the_file_that_was_read_leaves_its_document_part_as_it_was() {
    let written = write_new(&Document::new_blank());
    let (read_back, _) = read_ok(&written.bytes);
    let original = OriginalBytes { bytes: &written.bytes, baseline: Some(&read_back) };
    let saved: Written =
        write_with(&read_back, Some(&original), &WriteOptions { now: Some(NOW), ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(document_part(&saved.bytes), document_part(&written.bytes));
}

#[test]
fn a_drawing_of_a_file_of_diacrafts_written_from_the_model_again_names_the_four_cells() {
    let (read_back, _) = read_ok(&write_new(&Document::new_blank()).bytes);
    assert!(read_back.vsdx.is_some(), "the drawing holds a package");
    let written = write_new(&read_back);
    for (name, value) in [("Font", "Calibri"), ("AsianFont", "0"), ("ComplexScriptFont", "0"), ("LangID", "en-US")] {
        assert_eq!(written_cell(&written.bytes, name).as_deref(), Some(value), "{name}");
    }
    assert!(faces_of(&written.bytes).contains(&"Calibri".to_owned()), "{:?}", faces_of(&written.bytes));
}

// ----------------------------------------------------------------------------------------------------------------------- what came from another program

#[test]
fn a_drawing_of_another_program_written_twice_from_the_model_is_given_no_cell() {
    // The first write names DiaCraft as the application; its font table tells no more of a face than the other program's did.
    let sparse = VsdxBuilder::new().page(PageSpec::new(1, "Page-1")).build();
    let (doc, _) = read_ok(&sparse);
    let (again, _) = read_ok(&write_new(&doc).bytes);
    let written = write_new(&again);
    assert_eq!(written_cell(&written.bytes, "Font"), None);
    assert!(!faces_of(&written.bytes).contains(&"Calibri".to_owned()), "{:?}", faces_of(&written.bytes));
}

/// A package of one page whose root names the four cells and whose table holds `faces`; `app` is its `Application`.
fn package_with_faces(faces: &str, app: &str) -> Vec<u8> {
    let app = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>{app}</Application></Properties>"#
    );
    VsdxBuilder::new()
        .face_names(faces)
        .styles(ROOT_WITH_FACES)
        .app(&app)
        .page(PageSpec::new(1, "Page-1").shapes(&shape(1, r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/>"#)))
        .build()
}

#[test]
fn a_file_of_another_program_keeps_the_cells_of_its_root() {
    let (doc, _) = read_ok(&package_with_faces(r#"<FaceName NameU="Calibri"/>"#, "Test Writer"));
    for (name, value) in [("Font", "Calibri"), ("AsianFont", "0"), ("ComplexScriptFont", "0"), ("LangID", "en-US")] {
        assert_eq!(model_cell(&doc, name).as_deref(), Some(value), "{name}");
    }
}

#[test]
fn a_file_of_another_program_that_diacraft_has_saved_keeps_the_cells_of_its_root() {
    // The table of a program's own file tells more of a face than its name: a file DiaCraft saved into it names DiaCraft, and its cells are its own.
    let (doc, _) = read_ok(&package_with_faces(r#"<FaceName NameU="Calibri" UnicodeRanges="-536859905 -1073711013 9 0"/>"#, "DiaCraft"));
    assert_eq!(model_cell(&doc, "Font").as_deref(), Some("Calibri"));
    assert_eq!(model_cell(&doc, "LangID").as_deref(), Some("en-US"));
}

#[test]
fn a_drawing_of_another_program_written_from_the_model_is_given_no_cell() {
    let sparse = VsdxBuilder::new().page(PageSpec::new(1, "Page-1")).build();
    let (doc, _) = read_ok(&sparse);
    assert_eq!(written_cell(&write_new(&doc).bytes, "Font"), None);
}

// ----------------------------------------------------------------------------------------------------------------------- saves into the file

/// A save of `doc` into the file `bytes`, whose baseline is `baseline`.
fn save_into(bytes: &[u8], baseline: &Document, doc: &Document) -> Written {
    let original = OriginalBytes { bytes, baseline: Some(baseline) };
    write_with(doc, Some(&original), &WriteOptions { now: Some(NOW), ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"))
}

fn face(name: &str) -> FaceName {
    FaceName { name_u: Arc::from(name), raw: RawAttrs::new(), ext: Default::default() }
}

/// `doc` with `faces` as its font table.
fn with_faces(mut doc: Document, faces: &[FaceName]) -> Document {
    doc.fonts = Arc::new(faces.to_vec());
    doc
}

/// The file of `written` states the three face cells on its root, and the model handed back holds the root `drawing` has, so a later save takes none of them out.
fn assert_the_root_keeps_its_faces(written: &Written, drawing: &Document) {
    for (name, value) in FACE_CELLS {
        assert_eq!(written_cell(&written.bytes, name).as_deref(), Some(value), "{name}");
    }
    assert_eq!(root_values(&written.document), root_values(drawing), "the model handed back is no edit");
}

#[test]
fn a_save_that_replaces_the_table_keeps_the_row_of_the_default_face_and_the_root() {
    let new = Document::new_blank();
    let first = write_new(&new);
    let faced = with_faces(new.clone(), &[face("Carlito")]);
    let second = save_into(&first.bytes, &first.document, &faced);
    assert_eq!(faces_of(&second.bytes), ["Calibri", "Carlito"], "the row stays at the place it had");
    assert_the_root_keeps_its_faces(&second, &faced);
    let third = save_into(&second.bytes, &second.document, &faced);
    assert_the_root_keeps_its_faces(&third, &faced);
    assert_eq!(faces_of(&third.bytes), ["Calibri", "Carlito"]);
    let (read_back, _) = read_ok(&third.bytes);
    for (name, _) in FACE_CELLS {
        assert_eq!(model_cell(&read_back, name), None, "{name}: the file opens as before");
    }
}

#[test]
fn the_row_of_the_default_face_keeps_its_place_in_the_table() {
    let first = write_new(&with_faces(Document::new_blank(), &[face("Carlito")]));
    assert_eq!(faces_of(&first.bytes), ["Carlito", "Calibri"]);
    let wider = with_faces(Document::new_blank(), &[face("Carlito"), face("Arimo")]);
    let second = save_into(&first.bytes, &first.document, &wider);
    assert_eq!(faces_of(&second.bytes), ["Carlito", "Calibri", "Arimo"]);
    assert_the_root_keeps_its_faces(&second, &wider);
    let none = with_faces(Document::new_blank(), &[]);
    let third = save_into(&second.bytes, &second.document, &none);
    assert_eq!(faces_of(&third.bytes), ["Calibri"], "a table with no face of the drawing's still lists the face the root names");
    assert_the_root_keeps_its_faces(&third, &none);
}

#[test]
fn a_table_of_the_drawing_that_names_the_default_face_gets_no_second_row() {
    let first = write_new(&Document::new_blank());
    for name in ["Calibri", "calibri"] {
        let named = with_faces(Document::new_blank(), &[face("Carlito"), face(name)]);
        let second = save_into(&first.bytes, &first.document, &named);
        assert_eq!(faces_of(&second.bytes), ["Carlito", name], "{name}");
        let third = save_into(&second.bytes, &second.document, &named);
        assert_the_root_keeps_its_faces(&third, &named);
    }
}

#[test]
fn a_row_of_the_drawing_that_tells_more_of_the_default_face_keeps_the_root_at_every_save() {
    let first = write_new(&Document::new_blank());
    let more = FaceName { raw: RawAttrs::from_pairs([("UnicodeRanges", "-536859905 -1073711013 9 0")]), ..face("Calibri") };
    let pasted = with_faces(Document::new_blank(), &[more]);
    let second = save_into(&first.bytes, &first.document, &pasted);
    assert_eq!(faces_of(&second.bytes), ["Calibri"]);
    let third = save_into(&second.bytes, &second.document, &pasted);
    assert_the_root_keeps_its_faces(&third, &pasted);
}

#[test]
fn a_drawing_that_states_a_language_keeps_the_language_of_its_root_at_every_save() {
    let german = with_language(Document::new_blank(), "de-DE");
    let first = write_new(&german);
    let second = save_into(&first.bytes, &first.document, &german);
    let third = save_into(&second.bytes, &second.document, &german);
    assert_eq!(written_cell(&third.bytes, "LangID").as_deref(), Some("de-DE"));
    assert_the_root_keeps_its_faces(&third, &german);
}

#[test]
fn a_file_of_another_program_is_given_no_row_and_loses_none() {
    for (held, expected) in [(r#"<FaceName NameU="Calibri"/>"#, ["Calibri", "Carlito"]), (r#"<FaceName NameU="Arial"/>"#, ["Arial", "Carlito"])] {
        let bytes = package_with_faces(held, "Test Writer");
        let (read, _) = read_ok(&bytes);
        let mut faces = read.fonts.to_vec();
        faces.push(face("Carlito"));
        let saved = save_into(&bytes, &read, &with_faces(read.clone(), &faces));
        assert_eq!(faces_of(&saved.bytes), expected, "{held}");
        assert_eq!(written_cell(&saved.bytes, "Font").as_deref(), Some("Calibri"), "{held}");
    }
}
