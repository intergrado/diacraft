//! The cells of a whole row of letters or paragraphs.

use std::collections::BTreeMap;

use super::{Unsaid, is_whole_row, make_whole_row, names_no_face, whole_row_cells};
use crate::parts::document::Document;
use crate::sheet::cell::Cell;
use crate::sheet::name::CellName;
use crate::sheet::value::Value;

const FRENCH: Unsaid<'static> = Unsaid { face: "Calibri", language: "fr-FR" };

fn value(cells: &BTreeMap<CellName, Cell>, name: &str) -> String {
    cells.get(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}

#[test]
fn a_whole_row_has_the_seventeen_cells_of_letters_and_the_thirteen_of_a_paragraph() {
    let names = |section: &str| whole_row_cells(section, &FRENCH).map(|(name, _)| name).collect::<std::collections::BTreeSet<_>>();
    assert_eq!((names("Character").len(), names("Paragraph").len(), names("Tabs").len()), (17, 13, 0));
    for name in ["Font", "AsianFont", "ComplexScriptFont", "ColorTrans", "LangID", "FontScale"] {
        assert!(names("Character").contains(name), "{name}");
    }
    assert!(names("Paragraph").contains("TextPosAfterBullet"));
}

#[test]
fn a_row_is_given_each_cell_it_lacks_and_keeps_the_ones_it_has() {
    let mut cells = BTreeMap::from([
        (CellName::new("Size"), Cell::with_formula("Height*0.2", Some(Value::from_text("0.2")))),
        (CellName::new("Font"), Cell::constant(Value::from_text("Arial"))),
    ]);
    assert!(!is_whole_row("Character", &FRENCH, &cells));
    assert_eq!(make_whole_row("Character", &FRENCH, &mut cells), 15);
    assert!(is_whole_row("Character", &FRENCH, &cells));
    assert_eq!(cells.get("Size").and_then(|cell| cell.formula.text()), Some("Height*0.2"));
    assert_eq!([value(&cells, "Font"), value(&cells, "LangID"), value(&cells, "FontScale")], ["Arial", "fr-FR", "1"]);
    assert_eq!(make_whole_row("Character", &Unsaid { language: "de-DE", ..FRENCH }, &mut cells), 0, "a whole row is given nothing");
}

#[test]
fn a_face_that_names_none_is_the_default_face() {
    for none in ["0", ""] {
        let mut cells = BTreeMap::from([(CellName::new("Font"), Cell::constant(Value::from_text(none)))]);
        assert!(names_no_face("Font", &cells["Font"]) && !names_no_face("AsianFont", &cells["Font"]));
        make_whole_row("Character", &FRENCH, &mut cells);
        assert_eq!(value(&cells, "Font"), "Calibri");
    }
    let of_the_theme = Cell::with_formula("THEMEVAL()", Some(Value::from_text("0")));
    assert!(!names_no_face("Font", &of_the_theme), "a face that the theme gives");
}

/// The root style of a drawing made here names the default face in the file, and that of another program's file stays as it is.
#[test]
fn words_with_no_face_have_the_one_of_the_root_as_the_file_has_it() {
    let mut doc = Document::new_blank();
    assert_eq!(Unsaid::of(&doc, "fr-FR").face, "Calibri");
    doc.vsdx = Some(std::sync::Arc::default());
    let foreign = Unsaid::of(&doc, "fr-FR");
    assert_eq!((foreign.face, foreign.language), ("0", "fr-FR"));
    let mut cells = BTreeMap::from([(CellName::new("Font"), Cell::constant(Value::from_text("0")))]);
    assert_eq!(make_whole_row("Character", &foreign, &mut cells), 16, "the face that names none stays");
    assert_eq!(value(&cells, "Font"), "0");
    assert!(is_whole_row("Character", &foreign, &cells) && !is_whole_row("Character", &FRENCH, &cells));
}

#[test]
fn a_section_whose_rows_need_not_be_whole_is_given_nothing() {
    let mut cells = BTreeMap::new();
    assert_eq!(make_whole_row("Tabs", &FRENCH, &mut cells), 0);
    assert!(is_whole_row("Tabs", &FRENCH, &cells) && cells.is_empty());
}
