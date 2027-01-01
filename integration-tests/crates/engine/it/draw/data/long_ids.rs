//! An identifier of more digits than a 64-bit float keeps, from a text file or a workbook to the Shape Data of a linked shape, a formula, a text, a saved drawing and an exported table: it is
//! never another number. All values are invented.

use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use serde_json::{Value, json};

use crate::draw::data::shapedata::cell;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::io::import::data_import::workbook;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// Two pairs of neighbours that one float stands for.
const IDS: [&str; 4] = ["9007199254740992", "9007199254740993", "12345678901234567", "12345678901234568"];

/// The rows of a data set by their ids, with the value of the first column.
fn ids(s: &mut Session, set: &Value) -> Vec<(u64, String)> {
    let answer = run(s, "data.rows", json!({"set": set}));
    answer["rows"].as_array().unwrap().iter().map(|r| (r["id"].as_u64().unwrap(), r["values"][0].as_str().unwrap().to_owned())).collect()
}

/// The rows of a data set whose rows are numbered from 1 and hold these identifiers.
fn numbered(held: &[&str]) -> Vec<(u64, String)> {
    (1..).zip(held).map(|(id, text)| (id, (*text).to_owned())).collect()
}

/// The value of the field `ID` of `shape` and its unit.
fn id_field(s: &Session, shape: u32) -> (String, String) {
    let (_, value, unit) = cell(s, shape, "_VisDM_ID", "Value").unwrap();
    (value.unwrap(), unit.unwrap_or_default())
}

fn sources(dir: &Dir) -> [Value; 2] {
    let text: String = IDS.iter().map(|id| format!("{id},of {id}\n")).collect();
    let rows: String = IDS.iter().map(|id| format!(r#"<row><c><v>{id}</v></c><c t="str"><v>of {id}</v></c></row>"#)).collect();
    let rows = format!(r#"<row><c t="str"><v>ID</v></c><c t="str"><v>Name</v></c></row>{rows}"#);
    [
        json!({"kind": "csv", "path": dir.write("ids.csv", format!("ID,Name\n{text}").as_bytes())}),
        json!({"kind": "xlsx", "path": dir.write("ids.xlsx", &workbook(&rows))}),
    ]
}

#[test]
fn a_long_identifier_is_the_same_in_shape_data_a_formula_a_text_and_a_saved_drawing() {
    let dir = Dir::new();
    for source in sources(&dir) {
        let mut s = blank_session();
        let set = run(&mut s, "data.import", source.clone())["set"].clone();
        assert_eq!(ids(&mut s, &set), numbered(&IDS), "{source}");
        let shapes = [1, 2, 3, 4].map(|row| {
            let shape = drop_shape(&mut s, "rectangle", f64::from(row) * 2.0, 4.0);
            run(&mut s, "data.link", json!({"set": set, "row": row, "shapes": [shape]}));
            shape
        });
        for (&shape, id) in shapes.iter().zip(IDS) {
            assert_eq!(id_field(&s, shape), (id.to_owned(), "STR".to_owned()), "{source}");
            let label = run(&mut s, "sheet.evaluate", json!({"id": shape, "formula": "\"No. \"&Prop._VisDM_ID"}));
            assert_eq!(label["value"], format!("No. {id}"), "{source}: {label}");
            run(&mut s, "text.insert_field", json!({"id": shape, "category": "shape_data", "field": "_VisDM_ID"}));
            assert_eq!(text_view(doc(&s), 1, shape).unwrap().fields.last().unwrap().text, id, "{source}");
        }
        let saved = Dir::new();
        for name in ["ids.vsdx", "ids.odg", "ids.diacraft"] {
            let path = saved.path(name);
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = blank_session();
            run(&mut again, "file.open", json!({"path": path}));
            for (&shape, id) in shapes.iter().zip(IDS) {
                assert_eq!(id_field(&again, shape).0, id, "{name}");
            }
        }
    }
}

/// A number column holds an identifier that a float would change as its digits, so a shape linked to it does not show another one.
#[test]
fn a_column_made_a_number_column_keeps_the_digits_of_a_long_identifier() {
    let dir = Dir::new();
    let mut s = blank_session();
    let set = run(&mut s, "data.import", sources(&dir)[0].clone())["set"].clone();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "data.link", json!({"set": set, "row": 3, "shapes": [shape]}));
    run(&mut s, "data.columns", json!({"set": set, "column": "ID", "type": "number"}));
    assert_eq!(id_field(&s, shape), (IDS[2].to_owned(), "STR".to_owned()));
    // The rows change places in the file, and each keeps its id and its shape.
    let turned: String = IDS.iter().rev().map(|id| format!("{id},of {id}\n")).collect();
    dir.write("ids.csv", format!("ID,Name\n{turned}").as_bytes());
    run(&mut s, "data.refresh", json!({"sets": [set]}));
    let mut held = ids(&mut s, &set);
    held.sort();
    assert_eq!(held, numbered(&IDS));
    assert_eq!(id_field(&s, shape).0, IDS[2]);
}

/// A drawing of an earlier version holds an identifier rounded, in a number column. A refresh gives it the digits of the file, and the shape stays linked.
#[test]
fn a_refresh_mends_an_identifier_that_an_earlier_version_rounded() {
    let dir = Dir::new();
    let mut s = blank_session();
    let path = dir.write("ids.csv", b"ID,Name\n12345678901234568,Ann\n7,Bo\n");
    let set = run(&mut s, "data.import", json!({"kind": "csv", "path": path, "key": ["ID"]}))["set"].clone();
    run(&mut s, "data.columns", json!({"set": set, "column": "ID", "type": "number"}));
    let shape = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [shape]}));
    dir.write("ids.csv", b"ID,Name\n7,Bo\n12345678901234567,Ann\n");
    run(&mut s, "data.refresh", json!({"sets": [set]}));
    assert_eq!(ids(&mut s, &set), [(2, "7".to_owned()), (1, "12345678901234567".to_owned())]);
    assert_eq!(id_field(&s, shape).0, "12345678901234567");
}

/// Two people of a workbook whose numbers one float stands for are two people, and the exported chart has both numbers.
#[test]
fn an_organization_chart_of_long_employee_numbers_is_read_and_exported_with_them() {
    let dir = Dir::new();
    let rows = format!(
        r#"<row><c t="str"><v>Employee ID</v></c><c t="str"><v>Manager</v></c><c t="str"><v>Name</v></c></row>
<row><c><v>{one}</v></c><c/><c t="str"><v>Ann</v></c></row><row><c><v>{other}</v></c><c><v>{one}</v></c><c t="str"><v>Bo</v></c></row>"#,
        one = IDS[2],
        other = IDS[3]
    );
    let path = dir.write("people.xlsx", &workbook(&rows));
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "organization_chart_wizard"}));
    run(&mut s, "orgchart.import", json!({"path": path, "mapping": {"identifier": 0, "reports_to": 1, "name": 2, "properties": [0, 2]}}));
    let out = dir.path("people.csv");
    run(&mut s, "orgchart.export", json!({"path": out}));
    let written = diacraft_data::decode_text(&std::fs::read(&out).unwrap(), None, 1 << 20).unwrap().text.into_owned();
    for id in [IDS[2], IDS[3]] {
        assert!(written.contains(id), "{id} is not in {written}");
    }
}
