//! `orgchart.export` writes the people of a chart as a workbook or a CSV table with the columns `orgchart.import` recognises by their headings
//! (the vectors). The text file is UTF-16 little-endian with its mark.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_data::{Cell as Read, Encoding, Format, Source, unguarded_in};
use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, ShapeType, Sheet, Value as DocValue};
use diacraft_engine::Session;
use diacraft_engine::file_access::{self, AutomationRoots};
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

const BOM: &str = "\u{feff}";

const V18: &str = "Employee ID,Boss,Full Name,Job,Phone\nE1,,Ana Silva,Director,+351 21 000\nE2,E1,\"Costa, Rui\",Manager,x2\nE3,E2,\"Eva \"\"Lia\"\" Lima\",Analyst,\n";

/// The nine headings every file has, in their order.
const NINE: [&str; 9] = ["Unique_ID", "Calendar", "Department", "E-Mail", "Name", "Telephone", "Title", "Reports_To", "Master_Shape"];

/// Where each of the nine stands in a record.
const ID: usize = 0;
const NAME: usize = 4;
const TITLE: usize = 6;
const MANAGER: usize = 7;
const KIND: usize = 8;

const V18_FILE: &str = "Unique_ID,Calendar,Department,E-Mail,Name,Telephone,Title,Reports_To,Master_Shape,Phone\r\nE1,,,,Ana Silva,,Director,,0,'+351 21 000\r\nE2,,,,\"Costa, Rui\",,Manager,E1,1,x2\r\nE3,,,,\"Eva \"\"Lia\"\" Lima\",,Analyst,E2,2,\r\n";

/// A file of the nine headings: a manager and one who reports to them, whose Department is the word the card starts with.
const NINE_FILE: &str = "Unique_ID,Calendar,Department,E-Mail,Name,Telephone,Title,Reports_To,Master_Shape\r\nID1,,Sales,bo@example.test,Bo Park,555-0100,Director,,0\r\nID2,,Department,ann@example.test,Ann Lee,555-0101,Analyst,ID1,2\r\n";

/// Three people whose words every reader takes whole: accents, characters outside the basic plane, a comma, quotes and a line break.
const WORDS: &str =
    "Id,Boss,Name,Title\nA,,Zo\u{eb} M\u{fc}ller,Director\nB,A,\"Costa, Rui\",\"\"\"Lead\"\"\"\nC,A,\u{1d49c}lice \u{1f600},\"Team\nlead\"\n";

/// The identifier, manager's identifier, name and title of each record of [`WORDS`].
const WORDS_PEOPLE: [[&str; 4]; 3] =
    [["A", "", "Zo\u{eb} M\u{fc}ller", "Director"], ["B", "A", "Costa, Rui", "\"Lead\""], ["C", "A", "\u{1d49c}lice \u{1f600}", "Team\nlead"]];

/// The seven kinds, at the places of their numbers in `Master_Shape`.
const KINDS: [&str; 7] = ["Executive", "Manager", "Position", "Consultant", "Vacancy", "Assistant", "Staff"];

/// A file of one card of each number under the first: the kinds do not follow from the places.
const SEVEN: &str = "Unique_ID,Name,Reports_To,Master_Shape\nk0,A,,0\nk1,B,k0,1\nk2,C,k1,2\nk3,D,k1,3\nk4,E,k0,4\nk5,F,k1,5\nk6,G,k0,6\n";

const HARD_WORDS: [&str; 14] = [
    "Ana",
    "Costa, Rui",
    "Eva \"Lia\" Lima",
    "Jo\nRose",
    "Tab\there",
    "  lead",
    "=1+2",
    "+351 21 000",
    "-minus",
    "@home",
    "'quoted'",
    "\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{5e2}\u{5d5}\u{5dc}\u{5dd}",
    "'",
    "-5",
];

/// Names a spreadsheet would run part of, when it splits a UTF-16 file at tabs and line ends: a formula after a tab, after a line break, after several of
/// them, and behind a quote of the name's own. With each, what the file holds.
const FORMULA_NAMES: [(&str, &str); 5] = [
    ("Ana\t=1+2", "Ana\t'=1+2"),
    ("Bo\n@cmd", "\"Bo\n'@cmd\""),
    ("Cy\t=1\n+A1()\n-B2()", "\"Cy\t'=1\n'+A1()\n'-B2()\""),
    ("Dee\t'=1+2", "Dee\t''=1+2"),
    ("'=3+4", "''=3+4"),
];

fn v18_mapping() -> Value {
    json!({"identifier":0,"reports_to":1,"name":2,"title":3,"properties":[2,3,4]})
}

/// A new organization chart drawing.
fn new_chart() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template":"organization_chart_wizard"}));
    s
}

/// The answer of an import of `csv` with `mapping` into `s`.
fn import(s: &mut Session, dir: &Dir, file: &str, csv: &str, mapping: &Value) -> Value {
    let path = dir.write(file, csv.as_bytes());
    run(s, "orgchart.import", json!({"path":path,"mapping":mapping}))
}

/// A drawing with the chart of V18.
fn v18_chart(dir: &Dir) -> (Session, Value) {
    let mut s = new_chart();
    let made = import(&mut s, dir, "v18.csv", V18, &v18_mapping());
    (s, made)
}

/// The shape of the row `row` of an import.
fn shape_of(made: &Value, row: u64) -> u64 {
    made["rows"].as_array().unwrap().iter().find(|r| r["row"] == row).unwrap()["id"].as_u64().unwrap()
}

/// The answer of `orgchart.export` to `file`, `more` among the parameters, and the path.
fn export(s: &mut Session, dir: &Dir, file: &str, more: Value) -> (Value, String) {
    let path = dir.path(file);
    let mut params = json!({"path": path});
    if let (Some(map), Value::Object(more)) = (params.as_object_mut(), more) {
        map.extend(more);
    }
    (run(s, "orgchart.export", params), path)
}

fn bytes_of(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

/// The text of the text file, which is UTF-16 little-endian after its mark, `FF FE`.
fn file_text(path: &str) -> String {
    let bytes = bytes_of(path);
    let units = bytes.strip_prefix(&[0xff, 0xfe]).unwrap_or_else(|| panic!("no UTF-16 mark: {:?}", bytes.get(..4)));
    let (pairs, rest) = units.as_chunks::<2>();
    assert!(rest.is_empty(), "an odd byte at the end");
    String::from_utf16(&pairs.iter().map(|&pair| u16::from_le_bytes(pair)).collect::<Vec<_>>()).unwrap()
}

/// The headings of a file: the nine, then `more`.
fn headings(more: &[&str]) -> Vec<String> {
    NINE.iter().chain(more).map(|h| (*h).to_owned()).collect()
}

/// The cells of `record` in the places `at`.
fn pick(record: &[String], at: &[usize]) -> Vec<String> {
    at.iter().map(|&i| record[i].clone()).collect()
}

/// The records of the file as an import reads them, the heading first: the guard's quote taken off.
fn records(path: &str) -> Vec<Vec<String>> {
    let table = Source::open(Format::Csv, &bytes_of(path)).unwrap().table(0, false).unwrap();
    let plain = |cell: &Read| unguarded_in(&cell.display(), Encoding::Utf16).into_owned();
    table.rows.iter().map(|row| row.iter().map(plain).collect()).collect()
}

fn strings(values: &Value) -> Vec<String> {
    values.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect()
}

fn notes(answer: &Value) -> Vec<String> {
    strings(&answer["notes"])
}

fn fails(s: &mut Session, params: Value, words: &str) {
    let before = snapshot(s);
    let err = s.execute("orgchart.export", &params).unwrap_err().to_string();
    assert!(err.contains(words), "{params}: {err}");
    let after = snapshot(s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
}

// ------------------------------------------------------------------------------------------------------------------------------- hand-built positions

fn text_cell(text: &str) -> Cell {
    Cell::constant(DocValue::from_text(text)).with_unit("STR")
}

/// A position made by hand, at `x` inches: its fields are (row name, label, value, hidden).
fn position(id: u32, x: f64, fields: &[(&str, &str, &str, bool)]) -> Shape {
    let mut user = Section::new("User", None);
    user.append_row(Arc::new(Row {
        name: Some(Arc::from("DiaCraftOrgPosition")),
        cells: std::iter::once((CellName::new("Value"), text_cell("Position"))).collect(),
        ..Row::default()
    }));
    let mut property = Section::new("Property", None);
    for (name, label, value, hidden) in fields {
        let invisible = Cell::constant(DocValue::from_number(f64::from(u8::from(*hidden))).unwrap());
        property.append_row(Arc::new(Row {
            name: Some(Arc::from(*name)),
            cells: [(CellName::new("Value"), text_cell(value)), (CellName::new("Label"), text_cell(label)), (CellName::new("Invisible"), invisible)]
                .into_iter()
                .collect(),
            ..Row::default()
        }));
    }
    let cells = [("PinX", x), ("PinY", 5.0), ("Width", 1.0), ("Height", 0.5), ("LocPinX", 0.5), ("LocPinY", 0.25)]
        .into_iter()
        .map(|(name, n)| (CellName::new(name), Cell::constant(DocValue::from_number(n).unwrap()).with_unit("IN")))
        .collect();
    let sheet = Sheet { cells, sections: vec![Arc::new(user), Arc::new(property)], ..Sheet::default() };
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// A session whose drawing is one page of `shapes`.
fn hand_built(shapes: Vec<Shape>) -> Session {
    let mut doc: Document = diacraft_engine::snap::blank_drawing();
    if let Some(page) = doc.pages.get_mut(0) {
        let page = Arc::make_mut(page);
        for shape in shapes {
            page.push_shape(Arc::new(shape));
        }
    }
    Session::with_test_document(doc).unwrap()
}

// ------------------------------------------------------------------------------------------------------------------------------- V18

#[test]
fn v18_the_export_is_the_specified_file_and_an_import_of_it_gives_the_same_chart() {
    let dir = Dir::new();
    let (mut s, _) = v18_chart(&dir);
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    assert_eq!(file_text(&path), V18_FILE);
    assert_eq!(answer["mapping"], json!({"identifier":0,"reports_to":7,"name":4,"title":6,"properties":[1,2,3,4,5,6,9],"master_shape":8}));
    assert_eq!(
        (&answer["scope"], &answer["pages"], &answer["positions"], &answer["cut"], &answer["bytes"]),
        (&json!("all"), &json!(1), &json!(3), &json!(false), &json!(bytes_of(&path).len()))
    );
    assert_eq!(strings(&answer["columns"]), headings(&["Phone"]));
    assert!(notes(&answer).iter().any(|n| n.contains("1 field was given a quote")), "{answer}");
    assert_eq!(s.history().unwrap().undo_len(), 1, "an export is no undo step");

    let mut back = new_chart();
    let made = run(&mut back, "orgchart.import", json!({"path":path}));
    assert_eq!((&made["positions"], &made["links"]), (&json!(3), &json!(2)), "{made}");
    let phone = back.execute("shapedata.list", &json!({"id":shape_of(&made, 0)})).unwrap();
    let phone = phone["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Phone").unwrap().clone();
    assert_eq!(phone["value"], "+351 21 000", "the guard's quote is gone");
    let (_, again) = export(&mut back, &dir, "again.csv", json!({}));
    assert_eq!(bytes_of(&again), bytes_of(&path), "the second file is the first");
}

#[test]
fn v18_saved_and_reopened_in_each_format_exports_the_same_bytes() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let (mut s, _) = v18_chart(&dir);
        let (_, first) = export(&mut s, &dir, "out.csv", json!({}));
        let file = dir.path(&format!("chart.{ext}"));
        run(&mut s, "file.save_as", json!({"path":file}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path":file}));
        let (_, second) = export(&mut back, &dir, "back.csv", json!({}));
        assert_eq!(file_text(&second), file_text(&first), "{ext}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- V19

#[test]
fn v19_hand_dropped_positions_are_listed_left_to_right_with_made_identifiers() {
    let dir = Dir::new();
    let mut s = new_chart();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    let put = |s: &mut Session, master: &str, x: f64, y: f64| {
        run(s, "shape.drop", json!({"master":master,"page":page,"x":x,"y":y}))["id"].as_u64().unwrap()
    };
    let boss = put(&mut s, "orgchart.executive", 4.0, 7.0);
    let right = put(&mut s, "orgchart.position", 6.5, 3.0);
    run(&mut s, "connector.add", json!({"from":{"id":boss},"to":{"id":right}}));
    let left = put(&mut s, "orgchart.position", 1.5, 3.0);
    run(&mut s, "connector.add", json!({"from":{"id":boss},"to":{"id":left}}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    let identifiers: Vec<_> = rows.iter().skip(1).map(|r| r[ID].clone()).collect();
    assert_eq!(identifiers, ["ID1", "ID2", "ID3"]);
    let managers: Vec<_> = rows.iter().skip(1).map(|r| r[MANAGER].clone()).collect();
    assert_eq!(managers, ["", "ID1", "ID1"]);
    let kinds: Vec<_> = rows.iter().skip(1).map(|r| r[KIND].clone()).collect();
    assert_eq!(kinds, ["0", "2", "2"], "an Executive is 0, a Position 2");
}

#[test]
fn v19_a_copy_of_a_position_is_written_with_a_made_identifier() {
    let dir = Dir::new();
    let (mut s, made) = v18_chart(&dir);
    run(&mut s, "edit.copy", json!({"ids":[shape_of(&made, 1)]}));
    run(&mut s, "edit.paste", json!({}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!(rows.len(), 5, "the heading, three people and the copy");
    let identifiers: Vec<_> = rows.iter().skip(1).map(|r| r[ID].clone()).collect();
    assert_eq!(identifiers, ["E1", "E2", "E3", "ID1"]);
    assert_eq!(rows[4][MANAGER], "", "a copy has no manager");
}

#[test]
fn v19_a_chart_on_two_pages_is_written_whole_unless_a_page_is_named() {
    let dir = Dir::new();
    let (mut s, _) = v18_chart(&dir);
    import(&mut s, &dir, "v18b.csv", V18, &v18_mapping());
    let pages: Vec<u32> = s.document().unwrap().pages.iter().map(|p| p.id).collect();
    assert_eq!(pages.len(), 2);
    for more in [json!({}), json!({"scope":"all"})] {
        let (answer, path) = export(&mut s, &dir, "out.csv", more);
        assert_eq!((&answer["scope"], &answer["pages"], &answer["positions"]), (&json!("all"), &json!(2), &json!(6)), "{answer}");
        let rows = records(&path);
        assert_eq!(rows[0], headings(&["Phone"]));
        let identifiers: HashSet<_> = rows.iter().skip(1).map(|r| r[ID].clone()).collect();
        assert_eq!(identifiers.len(), 6, "{identifiers:?}");
        for record in rows.iter().skip(1).filter(|r| !r[MANAGER].is_empty()) {
            assert!(identifiers.contains(&record[MANAGER]), "{record:?}");
        }
    }
    for more in [json!({"page":pages[1]}), json!({"scope":"page"}), json!({"scope":"page","page":pages[0]})] {
        let (answer, path) = export(&mut s, &dir, "one.csv", more.clone());
        assert_eq!((&answer["scope"], &answer["pages"], records(&path).len()), (&json!("page"), &json!(1), 4), "{more}: {answer}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- V20

#[test]
fn v20_a_page_with_no_position_leaves_the_file_that_is_there() {
    let dir = Dir::new();
    let mut s = new_chart();
    let path = dir.write("mine.csv", b"mine");
    let (answer, _) = export(&mut s, &dir, "mine.csv", json!({}));
    assert_eq!((&answer["positions"], &answer["bytes"]), (&json!(0), &json!(0)), "{answer}");
    assert!(answer["message"].as_str().unwrap().contains("No page holds a position"), "{answer}");
    assert_eq!(std::fs::read(&path).unwrap(), b"mine");
}

#[test]
fn v20_513_positions_are_written_and_a_note_says_what_an_import_takes() {
    let shapes = (1..=513).map(|i| position(i, f64::from(i), &[("Name", "Name", "A", false), ("Title", "Title", "B", false)])).collect();
    let mut s = hand_built(shapes);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    assert_eq!(answer["positions"], 513);
    assert_eq!(records(&path).len(), 514);
    let said = notes(&answer);
    assert!(said.iter().any(|n| n.contains("513") && n.contains("at most 512")), "{said:?}");
    assert!(said.iter().any(|n| n.contains("no manager") && n.contains("64")), "{said:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------- it reads back

/// The next number of a fixed sequence.
fn next(seed: &mut u64) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    usize::try_from(*seed >> 40).unwrap()
}

/// A CSV field as a person's program writes it: in quotes, a quote doubled.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// Forty people, each but the first reporting to one before it, their names, titles and three fields taken from the hard words.
fn forty_people(seed: &mut u64) -> Vec<[String; 7]> {
    let long = "x".repeat(5_000);
    let pick = |seed: &mut u64| {
        let at = next(seed) % (HARD_WORDS.len() + 1);
        HARD_WORDS.get(at).map_or_else(|| long.clone(), |w| (*w).to_owned())
    };
    (0..40)
        .map(|i| {
            let manager = if i == 0 { String::new() } else { format!("E{}", next(seed) % i) };
            let name = pick(seed);
            let title = pick(seed);
            let team = pick(seed);
            let phone = pick(seed);
            let note = if i % 3 == 0 { String::new() } else { pick(seed) };
            [format!("E{i}"), manager, name, title, team, phone, note]
        })
        .collect()
}

#[test]
fn an_export_reads_back() {
    let mut seed = 31;
    let people = forty_people(&mut seed);
    let mut csv = String::from("Id,Boss,Name,Title,Team,Phone,Note\n");
    for person in &people {
        let line: Vec<String> = person.iter().map(|f| quoted(f)).collect();
        csv.push_str(&line.join(","));
        csv.push('\n');
    }
    let dir = Dir::new();
    let mut s = new_chart();
    let mapping = json!({"identifier":0,"reports_to":1,"name":2,"title":3,"properties":[2,3,4,5,6]});
    let made = import(&mut s, &dir, "people.csv", &csv, &mapping);
    assert_eq!(made["positions"], 40);
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!(rows[0], headings(&["Team", "Phone", "Note"]));
    let exported: HashMap<String, Vec<String>> =
        rows.iter().skip(1).map(|r| (r[ID].clone(), pick(r, &[ID, MANAGER, NAME, TITLE, 9, 10, 11]))).collect();
    for person in &people {
        assert_eq!(exported[&person[0]], person.to_vec(), "the people, their data and their managers are the file's");
    }
    let mut back = new_chart();
    let again = run(&mut back, "orgchart.import", json!({"path":path,"mapping":answer["mapping"]}));
    assert_eq!((&again["positions"], &again["links"]), (&json!(40), &json!(39)));
    let (_, second) = export(&mut back, &dir, "second.csv", json!({}));
    assert_eq!(file_text(&second), file_text(&path));
}

#[test]
fn a_chart_of_the_compact_family_reads_back() {
    let dir = Dir::new();
    let csv = "Id,Boss,Name,Title,Team\nA,,\"Mina, M.\",Director,Design\nB,A,=Jae,\"Say \"\"hi\"\"\",Print\nC,A,Lou,+Analyst,Print\n";
    let mapping = json!({"identifier":0,"reports_to":1,"name":2,"title":3,"properties":[2,3,4]});
    let compact = |s: &mut Session| run(s, "orgchart.change_family", json!({"family":"compact","layout":false}));
    let mut s = new_chart();
    compact(&mut s);
    import(&mut s, &dir, "c.csv", csv, &mapping);
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    assert_eq!(pick(&records(&path)[2], &[ID, MANAGER, NAME, TITLE, 9]), ["B", "A", "=Jae", "Say \"hi\"", "Print"]);
    let mut back = new_chart();
    compact(&mut back);
    run(&mut back, "orgchart.import", json!({"path":path,"mapping":answer["mapping"]}));
    let (_, second) = export(&mut back, &dir, "second.csv", json!({}));
    assert_eq!(bytes_of(&second), bytes_of(&path));
}

/// The rows of the preview of a data file, each cell as a text.
fn preview_rows(preview: &Value) -> Vec<Vec<String>> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    preview["rows"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(text).collect()).collect()
}

/// The organization chart's import, `data.import` and the Data Selector's preview read the text file whole.
#[test]
fn every_reader_takes_the_text_file_whole() {
    let dir = Dir::new();
    let mut s = new_chart();
    import(&mut s, &dir, "words.csv", WORDS, &json!({"identifier":0,"reports_to":1,"name":2,"title":3}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    assert_eq!(bytes_of(&path).get(..2), Some(&[0xff, 0xfe][..]), "the mark of UTF-16 little-endian");
    let people: Vec<_> = records(&path).iter().skip(1).map(|r| pick(r, &[ID, MANAGER, NAME, TITLE])).collect();
    assert_eq!(people, WORDS_PEOPLE.map(|person| person.map(str::to_owned).to_vec()));

    let mut chart = new_chart();
    let made = run(&mut chart, "orgchart.import", json!({"path":path}));
    assert_eq!((&made["positions"], &made["links"]), (&json!(3), &json!(2)), "{made}");
    for (row, person) in (0..).zip(WORDS_PEOPLE) {
        let fields = fields_of(&mut chart, &made, row);
        assert_eq!((fields["Name"].as_str(), fields["Title"].as_str()), (person[2], person[3]), "{fields:?}");
    }

    let mut data = blank_session();
    let preview = run(&mut data, "data.preview", json!({"kind":"csv","path":path}));
    assert_eq!((&preview["encoding"], &preview["refusal"]), (&json!("utf-16"), &Value::Null), "{preview}");
    let headings: Vec<_> = preview["columns"].as_array().unwrap().iter().map(|c| c["heading"].as_str().unwrap()).collect();
    assert_eq!(headings, NINE);
    let shown: Vec<_> = preview_rows(&preview).iter().map(|r| pick(r, &[NAME, TITLE])).collect();
    assert_eq!(shown, WORDS_PEOPLE.map(|person| vec![person[2].to_owned(), person[3].to_owned()]));

    let set = run(&mut data, "data.import", json!({"kind":"csv","path":path}))["sets"][0].clone();
    let model = data.document().unwrap().data_sets.get(u32::try_from(set["id"].as_u64().unwrap()).unwrap()).unwrap();
    let names: Vec<_> = model.rows().iter().map(|r| r.values[NAME].as_deref().unwrap_or_default().to_owned()).collect();
    assert_eq!(names, WORDS_PEOPLE.map(|person| person[2].to_owned()));
}

/// The formulas are guarded in the file and an import gives each name back whole.
#[test]
fn a_formula_after_a_tab_or_a_break_inside_a_name_is_guarded_and_comes_back() {
    let shapes =
        (1..).zip(FORMULA_NAMES).map(|(i, (name, _))| position(i, f64::from(i), &[("Name", "Name", name, false), ("Title", "Title", "t", false)]));
    let mut s = hand_built(shapes.collect());
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    let text = file_text(&path);
    for (name, written) in FORMULA_NAMES {
        assert!(text.contains(&format!(",{written},")), "{name:?}: {text:?}");
    }
    assert!(notes(&answer).iter().any(|n| n.starts_with("5 fields were given a quote")), "{answer}");
    let mut back = new_chart();
    let made = run(&mut back, "orgchart.import", json!({"path":path}));
    // Nobody has a manager, so each card has a page of its own.
    for (row, (name, _)) in (0..).zip(FORMULA_NAMES) {
        let card = made["rows"].as_array().unwrap().iter().find(|r| r["row"] == row).unwrap();
        let listed = run(&mut back, "shapedata.list", json!({"page":card["page"],"id":card["id"]}));
        let field = listed["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Name").unwrap();
        assert_eq!(field["value"], name, "row {row}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- identifiers and links

#[test]
fn an_identifier_that_is_the_name_follows_a_rename() {
    let dir = Dir::new();
    let mut s = new_chart();
    let mapping = json!({"identifier":0,"reports_to":1,"name":0,"title":2});
    let made = import(&mut s, &dir, "n.csv", "Name,Manager,Title\nAna,,CEO\nBo,Ana,Dev\nCy,Ana,QA\n", &mapping);
    run(&mut s, "shapedata.set", json!({"id":shape_of(&made, 0),"row":"Name","value":"Anna"}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!(pick(&rows[1], &[ID, MANAGER, NAME]), ["Anna", "", "Anna"]);
    assert_eq!(pick(&rows[2], &[ID, MANAGER, NAME]), ["Bo", "Anna", "Bo"]);
    assert_eq!(pick(&rows[3], &[ID, MANAGER, NAME]), ["Cy", "Anna", "Cy"]);
}

#[test]
fn an_identifier_that_is_a_chosen_field_follows_the_field() {
    let dir = Dir::new();
    let mut s = new_chart();
    let mapping = json!({"identifier":0,"reports_to":1,"name":2,"properties":[0]});
    let made = import(&mut s, &dir, "p.csv", "Badge,Manager,Name\nb1,,Ana\nb2,b1,Bo\n", &mapping);
    let fields = run(&mut s, "shapedata.list", json!({"id":shape_of(&made, 0)}));
    let row = fields["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Badge").unwrap()["row"].clone();
    run(&mut s, "shapedata.set", json!({"id":shape_of(&made, 0),"row":row,"value":"b9"}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!(pick(&rows[1], &[ID, MANAGER, NAME]), ["b9", "", "Ana"]);
    assert_eq!(pick(&rows[2], &[ID, MANAGER, NAME]), ["b2", "b9", "Bo"]);
}

#[test]
fn a_position_moved_to_another_manager_is_written_under_it() {
    let dir = Dir::new();
    let (mut s, made) = v18_chart(&dir);
    run(&mut s, "orgchart.link", json!({"id":shape_of(&made, 2),"manager":shape_of(&made, 0)}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    let pairs: Vec<_> = rows.iter().skip(1).map(|r| (r[ID].as_str(), r[MANAGER].as_str())).collect();
    assert_eq!(pairs, [("E1", ""), ("E2", "E1"), ("E3", "E1")]);
}

#[test]
fn a_loop_is_written_last_and_a_note_counts_it() {
    let dir = Dir::new();
    let (mut s, made) = v18_chart(&dir);
    run(&mut s, "connector.add", json!({"from":{"id":shape_of(&made, 2)},"to":{"id":shape_of(&made, 0)}}));
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    let pairs: Vec<_> = rows.iter().skip(1).map(|r| (r[ID].as_str(), r[MANAGER].as_str())).collect();
    assert_eq!(pairs, [("E1", "E3"), ("E2", "E1"), ("E3", "E2")], "a loop is in the page's order");
    let said = notes(&answer);
    assert!(said.iter().any(|n| n.starts_with("3 people are in a loop")), "{said:?}");
}

#[test]
fn a_second_manager_is_left_out_and_a_note_counts_it() {
    let dir = Dir::new();
    let mut s = new_chart();
    let mapping = json!({"identifier":0,"reports_to":1,"name":2});
    let made = import(&mut s, &dir, "t.csv", "Id,Boss,Name\nA,,Ana\nB,A,Bo\nC,A,Cy\n", &mapping);
    run(&mut s, "connector.add", json!({"from":{"id":shape_of(&made, 2)},"to":{"id":shape_of(&made, 1)}}));
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    let b = records(&path).into_iter().find(|r| r[ID] == "B").unwrap();
    assert_eq!(b[MANAGER], "A", "the first connector's manager");
    let said = notes(&answer);
    assert!(said.iter().any(|n| n.starts_with("1 person has a second manager")), "{said:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------- columns

/// A hidden field is left out and counted; with `hidden` it is written after the shown ones.
#[test]
fn v26_a_hidden_field_is_left_out_unless_it_is_asked_for() {
    let fields = [
        ("Name", "Name", "Ana Silva", false),
        ("Title", "Title", "Director", false),
        ("Salary", "Salary", "100", true),
        ("Phone", "Phone", "x1", false),
    ];
    let mut s = hand_built(vec![position(1, 1.0, &fields)]);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "shown.csv", json!({}));
    let rows = records(&path);
    assert_eq!(rows[0], headings(&["Phone"]));
    assert_eq!(rows[1].last().unwrap(), "x1");
    assert!(!file_text(&path).contains("100"));
    let said = notes(&answer);
    assert!(said.iter().any(|n| n.starts_with("1 hidden Shape Data field was left out")), "{said:?}");

    let (answer, path) = export(&mut s, &dir, "all.csv", json!({"hidden":true}));
    let rows = records(&path);
    assert_eq!(rows[0], headings(&["Phone", "Salary"]));
    assert_eq!(rows[1][9..], ["x1", "100"]);
    assert!(!notes(&answer).iter().any(|n| n.contains("hidden")), "{answer}");
}

#[test]
fn a_hidden_field_with_the_label_of_a_shown_one_takes_a_column_of_its_own() {
    let fields = [("Name", "Name", "Ana", false), ("Phone", "Phone", "shown", false), ("Phone2", "Phone", "secret", true)];
    let mut s = hand_built(vec![position(1, 1.0, &fields)]);
    let dir = Dir::new();
    let (_, path) = export(&mut s, &dir, "shown.csv", json!({}));
    assert_eq!(records(&path)[0], headings(&["Phone"]));
    let (_, path) = export(&mut s, &dir, "all.csv", json!({"hidden":true}));
    let rows = records(&path);
    assert_eq!(rows[0], headings(&["Phone", "Phone 2"]));
    assert_eq!(rows[1][9..], ["shown", "secret"]);
}

#[test]
fn two_fields_of_one_label_take_two_columns_and_a_position_that_lacks_one_is_blank() {
    let first = position(1, 1.0, &[("Name", "Name", "Ana", false), ("A", "Dept", "x", false), ("B", "Dept", "y", false)]);
    let second = position(2, 3.0, &[("Name", "Name", "Bo", false), ("C", "Room", "7", false)]);
    let mut s = hand_built(vec![first, second]);
    let dir = Dir::new();
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!(rows[0], headings(&["Dept", "Dept 2", "Room"]));
    assert_eq!(pick(&rows[1], &[NAME, TITLE, 9, 10, 11]), ["Ana", "", "x", "y", ""]);
    assert_eq!(pick(&rows[2], &[NAME, TITLE, 9, 10, 11]), ["Bo", "", "", "", "7"]);
}

#[test]
fn fields_past_the_columns_are_left_out_and_named() {
    let names: Vec<String> = (0..300).map(|i| format!("F{i:03}")).collect();
    let mut fields = vec![("Name", "Name", "Ana", false)];
    fields.extend(names.iter().map(|n| (n.as_str(), n.as_str(), "v", false)));
    let mut s = hand_built(vec![position(1, 1.0, &fields)]);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!((rows[0].len(), rows[1].len()), (256, 256));
    assert_eq!(rows[0].last().unwrap(), "F246");
    let said = notes(&answer);
    assert!(said.iter().any(|n| n.contains("left out are F247")), "{said:?}");
    assert!(said.iter().any(|n| n.contains("not in `mapping`")), "{said:?}");
    assert_eq!(answer["mapping"]["properties"].as_array().unwrap().len(), 32);
}

/// The card's six fields go to their own columns by row or by label; a hidden one is left out and counted.
#[test]
fn a_cards_fields_stand_in_their_own_columns() {
    let first = [
        ("Name", "Name", "Ann Lee", false),
        ("Title", "Title", "Analyst", false),
        ("Email", "E-Mail", "ann@example.test", false),
        ("Telephone", "Telephone", "555-0101", false),
        ("Department", "Department", "Department", false),
        ("Nick", "Nickname", "Annie", false),
    ];
    let second = [("Name", "Name", "Bo", false), ("Row_1", "e-mail", "bo@example.test", false), ("Calendar", "Calendar", "Week", true)];
    let mut s = hand_built(vec![position(1, 1.0, &first), position(2, 3.0, &second)]);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    assert_eq!(rows[0], headings(&["Nickname"]));
    assert_eq!(rows[1], ["ID1", "", "Department", "ann@example.test", "Ann Lee", "555-0101", "Analyst", "", "2", "Annie"]);
    assert_eq!(rows[2], ["ID2", "", "", "bo@example.test", "Bo", "", "", "", "2", ""]);
    assert!(notes(&answer).iter().any(|n| n.starts_with("1 hidden Shape Data field was left out")), "{answer}");
}

/// A hidden field that has the column of the title by its label alone is not the title's row: it stays out unless hidden fields are asked for.
#[test]
fn a_hidden_field_with_the_label_title_is_not_written() {
    let fields = [("Name", "Name", "Ana", false), ("Row_1", "Title", "secret", true)];
    let mut s = hand_built(vec![position(1, 1.0, &fields)]);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "shown.csv", json!({}));
    assert!(!file_text(&path).contains("secret"), "{answer}");
    assert!(notes(&answer).iter().any(|n| n.starts_with("1 hidden Shape Data field was left out")), "{answer}");
    let (_, path) = export(&mut s, &dir, "all.csv", json!({"hidden":true}));
    assert_eq!(records(&path)[1][TITLE], "secret");
}

#[test]
fn a_made_identifier_takes_the_next_number_nobody_has() {
    let dir = Dir::new();
    let mut s = new_chart();
    let mapping = json!({"identifier":0,"reports_to":1,"name":2});
    import(&mut s, &dir, "n.csv", "Id,Boss,Name\nID2,,Ana\nID1,ID2,Ana\n", &mapping);
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    run(&mut s, "shape.drop", json!({"master":"orgchart.position","page":page,"x":8.0,"y":1.0}));
    let (_, path) = export(&mut s, &dir, "out.csv", json!({}));
    let rows = records(&path);
    let identifiers: Vec<_> = rows.iter().skip(1).map(|r| r[ID].clone()).collect();
    assert_eq!(identifiers, ["ID2", "ID1", "ID3"], "two people of one name keep two identifiers");
}

// ------------------------------------------------------------------------------------------------------------------------------- the way back

/// The fields of the position of row `row`, by label.
fn fields_of(s: &mut Session, made: &Value, row: u64) -> HashMap<String, String> {
    let listed = run(s, "shapedata.list", json!({"id":shape_of(made, row)}));
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    listed["fields"].as_array().unwrap().iter().map(|f| (text(&f["label"]), text(&f["value"]))).collect()
}

/// The kind of card of the shape of row `row`.
fn kind_of(s: &mut Session, made: &Value, row: u64) -> String {
    let info = run(s, "orgchart.info", json!({"page":1,"ids":[shape_of(made, row)]}));
    info["selected"][0]["kind"].as_str().unwrap().to_owned()
}

#[test]
fn the_nine_headings_are_read_without_a_mapping_and_written_back_byte_for_byte() {
    let dir = Dir::new();
    let mut s = new_chart();
    let path = dir.write("theirs.csv", format!("{BOM}{NINE_FILE}").as_bytes());
    let made = run(&mut s, "orgchart.import", json!({"path":path}));
    assert_eq!((&made["positions"], &made["links"]), (&json!(2), &json!(1)), "{made}");
    let fields = fields_of(&mut s, &made, 1);
    let want = [("Name", "Ann Lee"), ("Title", "Analyst"), ("Department", "Department"), ("E-Mail", "ann@example.test"), ("Telephone", "555-0101")];
    for (label, value) in want {
        assert_eq!(fields.get(label).map(String::as_str), Some(value), "{label}: {fields:?}");
    }
    assert!(!fields.contains_key("Master_Shape") && !fields.contains_key("Unique_ID") && !fields.contains_key("Reports_To"), "{fields:?}");
    assert_eq!(kind_of(&mut s, &made, 1), "Position");
    let (_, again) = export(&mut s, &dir, "again.csv", json!({}));
    assert_eq!(file_text(&again), NINE_FILE, "a UTF-8 file with its mark is read, and the export of it is UTF-16");
}

#[test]
fn the_headings_are_recognised_in_any_letter_case() {
    let dir = Dir::new();
    let mut s = new_chart();
    let (heads, records) = NINE_FILE.split_once("\r\n").unwrap();
    let path = dir.write("lower.csv", format!("{}\r\n{records}", heads.to_lowercase()).as_bytes());
    let made = run(&mut s, "orgchart.import", json!({"path":path}));
    assert_eq!((&made["positions"], &made["links"]), (&json!(2), &json!(1)), "{made}");
    assert_eq!(fields_of(&mut s, &made, 1).get("name").map(String::as_str), Some("Ann Lee"));
    assert_eq!(kind_of(&mut s, &made, 1), "Position");
}

fn import_file(s: &mut Session, path: &str) -> Value {
    run(s, "orgchart.import", json!({"path":path}))
}

/// The identifier, manager's identifier and kind number of every record of an export of `s`.
fn places(s: &mut Session, dir: &Dir, file: &str) -> Vec<Vec<String>> {
    let (_, path) = export(s, dir, file, json!({}));
    let mut rows: Vec<_> = records(&path).iter().skip(1).map(|r| pick(r, &[ID, MANAGER, KIND])).collect();
    rows.sort();
    rows
}

#[test]
fn a_chart_of_all_seven_kinds_comes_back_from_both_forms_of_file() {
    let dir = Dir::new();
    let mut s = new_chart();
    let made = import_file(&mut s, &dir.write("seven.csv", SEVEN.as_bytes()));
    let kinds: Vec<_> = (0..7).map(|row| kind_of(&mut s, &made, row)).collect();
    assert_eq!(kinds, KINDS);
    let first = places(&mut s, &dir, "first.csv");
    let managers = ["", "k0", "k1", "k1", "k0", "k1", "k0"];
    let expected: Vec<Vec<String>> = (0..7).map(|n| vec![format!("k{n}"), managers[n].to_owned(), n.to_string()]).collect();
    assert_eq!(first, expected);
    for file in ["out.csv", "out.xlsx"] {
        let (_, path) = export(&mut s, &dir, file, json!({}));
        let mut back = new_chart();
        import_file(&mut back, &path);
        assert_eq!(places(&mut back, &dir, "again.csv"), expected, "{file}");
    }
}

#[test]
fn every_family_and_a_changed_kind_write_the_number_of_the_card() {
    let dir = Dir::new();
    let mut s = new_chart();
    let made = import_file(&mut s, &dir.write("seven.csv", SEVEN.as_bytes()));
    for family in ["shaded", "round", "tab", "stack", "raised", "spacious", "side-bar", "underline", "split", "compact", "outline"] {
        run(&mut s, "orgchart.change_family", json!({"family":family,"layout":false}));
        let numbers: Vec<_> = places(&mut s, &dir, "family.csv").into_iter().map(|r| r[2].clone()).collect();
        assert_eq!(numbers, ["0", "1", "2", "3", "4", "5", "6"], "{family}");
    }
    run(&mut s, "shape.run_action", json!({"id":shape_of(&made, 2),"page":1,"row":"Consultant"}));
    assert_eq!(places(&mut s, &dir, "changed.csv")[2][2], "3");
}

#[test]
fn each_number_alone_makes_its_card_and_any_other_value_leaves_the_place_to_say() {
    let dir = Dir::new();
    for (number, kind) in KINDS.iter().enumerate() {
        let mut s = new_chart();
        let csv = format!("Unique_ID,Name,Reports_To,Master_Shape\nA,Ana,,{number}\nB,Bo,A,{number}\n");
        let made = import_file(&mut s, &dir.write("one.csv", csv.as_bytes()));
        assert_eq!([kind_of(&mut s, &made, 0), kind_of(&mut s, &made, 1)], [*kind, *kind], "{number}");
    }
    for none in ["", "7", "-1", "2.0", "02", "Vacancy"] {
        let mut s = new_chart();
        let csv = format!("Unique_ID,Name,Reports_To,Master_Shape\nA,Ana,,{none}\nB,Bo,A,{none}\nC,Cy,B,{none}\n");
        let made = import_file(&mut s, &dir.write("none.csv", csv.as_bytes()));
        let kinds: Vec<_> = (0..3).map(|row| kind_of(&mut s, &made, row)).collect();
        assert_eq!(kinds, ["Executive", "Manager", "Position"], "{none:?}");
    }
}

#[test]
fn a_file_with_other_headings_needs_a_mapping() {
    let dir = Dir::new();
    let mut s = new_chart();
    let path = dir.write("other.csv", b"Id,Boss,Name\nA,,Ana\n");
    let error = s.execute("orgchart.import", &json!({"path":path})).unwrap_err().to_string();
    assert!(error.contains("`mapping`") && error.contains("Unique_ID"), "{error}");
}

// ------------------------------------------------------------------------------------------------------------------------------- the workbook

/// The cells of the first sheet of the workbook, the heading first.
fn cells(path: &str) -> Vec<Vec<Read>> {
    let source = Source::open(Format::Xlsx, &bytes_of(path)).unwrap();
    assert_eq!(source.choices().len(), 1, "one sheet");
    source.table(0, false).unwrap().rows
}

#[test]
fn a_workbook_holds_texts_and_a_number_for_the_kind_and_our_reader_opens_it() {
    let fields = [("Name", "Name", "=1+2", false), ("Title", "Title", "+351", false)];
    let mut s = hand_built(vec![position(1, 1.0, &fields)]);
    let dir = Dir::new();
    let (answer, path) = export(&mut s, &dir, "out.XLSX", json!({}));
    assert_eq!((&answer["positions"], &answer["bytes"]), (&json!(1), &json!(bytes_of(&path).len())), "{answer}");
    assert!(!notes(&answer).iter().any(|n| n.contains("quote")), "a workbook's text is never run: {answer}");
    let rows = cells(&path);
    let heads: Vec<_> = rows[0].iter().map(|c| c.display().into_owned()).collect();
    assert_eq!(heads, headings(&[]));
    assert_eq!(rows[1][ID], Read::Text("ID1".into()));
    assert_eq!(rows[1][NAME], Read::Text("=1+2".into()));
    assert_eq!(rows[1][TITLE], Read::Text("+351".into()));
    assert_eq!(rows[1][KIND], Read::Number(2.0));
    assert_eq!(rows[1][MANAGER], Read::Blank);
}

/// The cards of two pages are records of the one sheet.
#[test]
fn v37_a_workbook_of_two_pages_has_one_sheet_with_both_records() {
    let dir = Dir::new();
    let mut s = new_chart();
    let first = s.document().unwrap().first_foreground_page().unwrap().id;
    run(&mut s, "page.add", json!({}));
    let second = s.document().unwrap().pages.iter().map(|p| p.id).find(|&id| id != first).unwrap();
    for page in [first, second] {
        let id = run(&mut s, "shape.drop", json!({"master":"orgchart.position","page":page,"x":4.0,"y":4.0}))["id"].clone();
        for (row, value) in [("Name", "=1+2"), ("Title", "+351")] {
            run(&mut s, "shapedata.set", json!({"page":page,"id":id,"row":row,"value":value}));
        }
    }
    let (answer, path) = export(&mut s, &dir, "out.xlsx", json!({}));
    assert_eq!((&answer["pages"], &answer["positions"]), (&json!(2), &json!(2)), "{answer}");
    let source = Source::open(Format::Xlsx, &bytes_of(&path)).unwrap();
    assert_eq!(source.choices().iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Organization Data"]);
    let rows = cells(&path);
    assert_eq!(rows.len(), 3, "the heading and a record for each page");
    for record in &rows[1..] {
        assert_eq!((&record[NAME], &record[TITLE], &record[KIND]), (&Read::Text("=1+2".into()), &Read::Text("+351".into()), &Read::Number(2.0)));
    }
}

#[test]
fn both_forms_read_back_to_the_same_bytes() {
    for name in ["out.csv", "out.xlsx"] {
        let dir = Dir::new();
        let (mut s, _) = v18_chart(&dir);
        let (_, first) = export(&mut s, &dir, name, json!({}));
        let mut back = new_chart();
        let made = run(&mut back, "orgchart.import", json!({"path":first}));
        assert_eq!((&made["positions"], &made["links"]), (&json!(3), &json!(2)), "{name}: {made}");
        let (_, second) = export(&mut back, &dir, &format!("second-{name}"), json!({}));
        assert_eq!(bytes_of(&second), bytes_of(&first), "{name}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- refusals

#[test]
fn a_call_that_cannot_be_is_refused_in_words_and_changes_nothing() {
    let dir = Dir::new();
    let (mut s, _) = v18_chart(&dir);
    let out = dir.path("out.csv");
    for (params, words) in [
        (json!({}), "missing `path`"),
        (json!({"path": 7}), "`path` must be text"),
        (json!({"path": dir.path("a.txt")}), ".xlsx or .csv"),
        (json!({"path": dir.path("a.csv.txt")}), ".csv"),
        (json!({"path": out, "scope": "all", "page": 1}), "`page` goes with `scope` page"),
        (json!({"path": out, "scope": "some"}), "`scope` must be page or all"),
        (json!({"path": out, "page": 99}), "there is no page 99"),
        (json!({"path": out, "hidden": 1}), "`hidden`"),
        (json!({"path": dir.path("no/such/a.csv")}), "could not be saved"),
    ] {
        fails(&mut s, params, words);
    }
    std::fs::create_dir(dir.path("folder.csv")).unwrap();
    fails(&mut s, json!({"path": dir.path("folder.csv")}), "could not be saved");
    let batched = s.execute("command.batch", &json!({"commands": [{"command": "orgchart.export", "params": {"path": out}}]}));
    assert!(batched.unwrap_err().to_string().contains("cannot run inside a batch"));
    assert!(!std::path::Path::new(&out).exists());
}

/// The drawing's own file is never written, and neither is a link to it.
#[cfg(unix)]
#[test]
fn the_drawings_own_file_and_a_link_to_it_are_refused() {
    let dir = Dir::new();
    let (mut s, _) = v18_chart(&dir);
    let own = dir.path("chart.diacraft");
    run(&mut s, "file.save_as", json!({"path": own}));
    let before = std::fs::read(&own).unwrap();
    fails(&mut s, json!({"path": own}), ".csv");
    let link = dir.path("link.csv");
    std::os::unix::fs::symlink(&own, &link).unwrap();
    fails(&mut s, json!({"path": link}), ".csv");
    assert_eq!(std::fs::read(&own).unwrap(), before, "the drawing is untouched");
}

#[test]
fn an_export_writes_only_inside_a_folder_granted_for_writing() {
    let dir = Dir::new();
    let (mut s, _) = v18_chart(&dir);
    let granted = Dir::new();
    let away = Dir::new();
    let roots = AutomationRoots::new(&[], &[std::path::Path::new(&granted.path(""))]).unwrap();
    let outside = away.path("a.csv");
    let err = file_access::confine_automation(roots.as_ref(), || s.execute("orgchart.export", &json!({"path": outside}))).unwrap_err().to_string();
    assert!(err.contains("automation path rejected"), "{err}");
    assert!(away.files().is_empty());
    let inside = granted.path("a.csv");
    let ok = file_access::confine_automation(roots.as_ref(), || s.execute("orgchart.export", &json!({"path": inside}))).unwrap();
    assert_eq!(ok["positions"], 3);
    assert!(std::path::Path::new(&inside).exists());
}

/// A write that fails leaves the file that was there.
#[cfg(unix)]
#[test]
fn a_failed_write_leaves_the_file_that_was_there() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = Dir::new();
    let (mut s, _) = v18_chart(&dir);
    let path = dir.write("mine.csv", b"mine");
    let folder = dir.path("");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
    let result = s.execute("orgchart.export", &json!({"path": path}));
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(result.unwrap_err().to_string().contains("could not be saved"));
    assert_eq!(std::fs::read(&path).unwrap(), b"mine");
}
