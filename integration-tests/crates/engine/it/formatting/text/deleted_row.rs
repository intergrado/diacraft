//! A part of a text is formatted on a shape that holds a row of its master as deleted (`Del`), as a shape with fewer formats than its master does in a file. The part gets a row of its own, numbered
//! after the deleted one, and the deleted one stays. A file has the rows in the order of the words, and nothing of the master shows there either.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Owner, RowKey, SectionKey, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::fixtures::{letter_looks, misnumbered_texts};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

/// The rows of a section, row 0 with `first` and the later ones with `later`.
fn section(name: &str, cell: &str, first: &str, later: &str, last: u32) -> String {
    let row = |ix: u32| format!(r#"<Row IX="{ix}"><Cell N="{cell}" V="{}"/></Row>"#, if ix == 0 { first } else { later });
    format!(r#"<Section N="{name}">{}</Section>"#, (0..=last).map(row).collect::<String>())
}

/// A drawing of one shape, whose master shows words in the formats 0 to `last`, each on a paragraph, and whose own words use the first alone: it holds the others deleted.
fn drawing(last: u32) -> Vec<u8> {
    let letters = section("Character", "Size", "0.1", "0.2", last);
    let paragraphs = section("Paragraph", "HorzAlign", "0", "2", last);
    let words: Vec<String> = (0..=last).map(|ix| format!(r#"<cp IX="{ix}"/><pp IX="{ix}"/>Role"#)).collect();
    let card = format!(
        r#"<Shape ID="5" Type="Shape"><Cell N="Width" V="2"/><Cell N="Height" V="1"/>{letters}{paragraphs}<Text>{}</Text></Shape>"#,
        words.join("\n")
    );
    let gone: String = (1..=last).map(|ix| format!(r#"<Row IX="{ix}" Del="1"/>"#)).collect();
    let shape = format!(
        concat!(
            r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="5"/>"#,
            r#"<Section N="Character">{gone}</Section><Section N="Paragraph">{gone}</Section>"#,
            "<Text><cp IX=\"0\"/><pp IX=\"0\"/>One\nTwo</Text></Shape>",
        ),
        gone = gone
    );
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shape);
    VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(&card)).page(page).build()
}

fn shape_of(d: &Document) -> &Shape {
    d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap()
}

/// The rows of `section` that the words of the shape name, and the ones that the shape holds deleted.
fn named_and_deleted(shape: &Shape, section: &str) -> (BTreeSet<u32>, BTreeSet<u32>) {
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    let named = parts.filter_map(|part| match part {
        TextPart::Cp(ix) if section == "Character" => Some(*ix),
        TextPart::Pp(ix) if section == "Paragraph" => Some(*ix),
        _ => None,
    });
    let rows = shape.sheet.section(&SectionKey::new(section, None)).unwrap();
    let deleted = rows.rows.iter().filter(|row| row.del).filter_map(|row| if let Some(RowKey::Ix(ix)) = row.key(section) { Some(ix) } else { None });
    (named.collect(), deleted.collect())
}

/// The file numbers the rows in the order of the words, so the new row stands there where the first deleted one stood and says every cell itself. **A row of the master that no word has a row for
/// stays deleted**, or a reader would show the words in the master's format.
#[test]
fn a_part_of_the_words_is_formatted_beside_a_deleted_row_of_the_master() {
    let cases = [("Character", "Paragraph", json!({"italic": true})), ("Paragraph", "Character", json!({"align": "right"}))];
    for (last, (section, other, change)) in [1u32, 2].into_iter().flat_map(|last| cases.clone().map(|case| (last, case))) {
        let dir = Dir::new();
        let path = dir.write("card.vsdx", &drawing(last));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let mut asked = json!({"ids": [1], "page": 1, "start": 0, "end": 3});
        asked.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        run(&mut s, "text.format", asked);
        let drawn = s.document().unwrap().clone();
        let (named, deleted) = named_and_deleted(shape_of(&drawn), section);
        assert_eq!(
            (named, &deleted),
            (BTreeSet::from([0, last + 1]), &(1..=last).collect()),
            "{section}: the new row is numbered after the deleted ones"
        );

        let saved = run(&mut s, "file.save", json!({}));
        assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{section}: {saved}");
        let file = diacraft_vsdx::read(&dir.read("card.vsdx"), &diacraft_vsdx::Limits::default()).unwrap().0;
        let still_deleted: BTreeSet<u32> = (2..=last).collect();
        assert_eq!(named_and_deleted(shape_of(&file), section), (BTreeSet::from([0, 1]), still_deleted), "{section}: a row for each run");
        assert_eq!(named_and_deleted(shape_of(&file), other), (BTreeSet::from([0]), deleted), "{other}: the file holds the same rows");
        // (The save leaves the words of the master as the file had them, with later rows of one cell.)
        let of_the_shape: Vec<String> = misnumbered_texts(&file).into_iter().filter(|fault| !fault.starts_with("Master")).collect();
        assert_eq!(of_the_shape, Vec::<String>::new(), "{section}: the new row says every cell itself");
        let looks = |d: &Document| letter_looks(d, &d.find_shape(Owner::Page(1), 1).unwrap());
        assert_eq!(looks(&file), looks(&drawn), "{section}: no character has the master's format, or lost its own");
    }
}
