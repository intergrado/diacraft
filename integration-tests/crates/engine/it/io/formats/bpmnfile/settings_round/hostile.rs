//! Entries that were made to do harm, in a drawing that is saved as BPMN: they add nothing to the model, and nothing of them is told.

use diacraft_bpmn::model::{Of, Settings};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, cell_u, shape_with};
use serde_json::json;

use super::kept::{assert_same, part};
use super::{drawing_of, exported, hold, kept, settings_classes};
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::settings::files::{EVIL, UNDECLARED};
use crate::io::formats::bpmnfile::settings::opening::{FILE, shapes};
use crate::io::formats::bpmnfile::settings::{ROW, SECRET, data, keys};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The words of every part of an entry, a definition last with its place and its kind.
pub(in crate::io::formats::bpmnfile) const WORDS: [&str; 17] = [
    "element",
    "multiplicity",
    "diagram",
    "plane",
    "collaboration",
    "process",
    "lanes",
    "loop",
    "behind",
    "state",
    "condition",
    "output",
    "input",
    "shape",
    "label",
    "root",
    r#"definition" n="1" kind="Timer"#,
];

/// What a part holds that a reader of the model, of a diagram or of DiaCraft would take for its own: an attribute, elements that each declare what they need, and what may stand beside none.
fn of_the_model() -> String {
    let spaces = concat!(
        r#"xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" "#,
        r#"xmlns:diacraft="urn:app.diacraft:extension""#
    );
    let elements = [
        r#"<bpmn:task SPACES id="evil" name="s3cret"/>"#,
        r#"<bpmn:sequenceFlow SPACES id="evil2" sourceRef="S" targetRef="T"/>"#,
        r#"<bpmn:laneSet SPACES id="evil3"><bpmn:lane id="evil4" name="s3cret"/></bpmn:laneSet>"#,
        r#"<bpmndi:BPMNShape SPACES id="evil5" bpmnElement="T"/>"#,
        r#"<diacraft:shapeData SPACES><diacraft:row name="Evil" value="s3cret"/></diacraft:shapeData>"#,
    ];
    let elements = elements.concat().replace("SPACES", spaces);
    let attributes = format!(r#"<attributes {spaces} id="evil" name="evil" bpmn:id="evil" diacraft:pageX="9"/>"#);
    format!("{attributes}<content>{elements}s3cret<!-- s3cret --><?evil s3cret?></content>")
}

/// An entry of the key `key` with the text `s3cret`.
fn secret(key: &str) -> String {
    format!(
        r#"<entry xmlns="urn:app.diacraft:extension" key="{key}"><part of="element"><content><acme:x xmlns:acme="urn:example:acme">{SECRET}</acme:x></content></part></entry>"#
    )
}

/// A VSDX file of five tasks T to X. The rows of T and of U name an entry, that of V is a formula, W has the one of its master, and that of X is a text of 1 MiB.
pub(in crate::io::formats::bpmnfile) fn five_tasks(entries: &str) -> Vec<u8> {
    let user = |cell: &str| format!(r#"<Row N="{ROW}">{cell}</Row>"#);
    let long = "k".repeat(1 << 20);
    let rows = [
        ("T", user(&cell_u("Value", "a", "STR"))),
        ("U", user(&cell_u("Value", "c", "STR"))),
        ("V", user(&cell_f("Value", "ab", r#""a"&"b""#))),
        ("W", String::new()),
        ("X", user(&cell_u("Value", &long, "STR"))),
    ];
    let task = |(at, (name, own)): (u32, &(&str, String))| {
        let frame = [("PinX", 1.5 * f64::from(at)), ("PinY", 5.0), ("Width", 1.0), ("Height", 0.75), ("LocPinX", 0.5), ("LocPinY", 0.375)];
        let frame: String = frame.iter().map(|(name, value)| cell(name, &value.to_string())).collect();
        let said = |row: &str, value: &str| format!(r#"<Row N="{row}">{}</Row>"#, cell_u("Value", value, "STR"));
        let inner = format!(
            r#"{frame}<Section N="User">{}{own}</Section><Section N="Property">{}{}</Section>"#,
            said("msvShapeCategories", "Task"),
            said("BpmnElementType", "Sub-Process"),
            said("BpmnId", name)
        );
        shape_with(at, if *name == "W" { r#" Master="5" Type="Shape""# } else { "" }, &inner)
    };
    let shapes: String = (1..).zip(&rows).map(task).collect();
    let of_master = format!(r#"<Section N="User">{}</Section>"#, user(&cell_u("Value", "ab", "STR")));
    let master = MasterSpec::new(5, "Task").shapes(&shape_with(1, r#" Type="Shape""#, &of_master));
    let letter = cell("PageWidth", "8.5") + &cell("PageHeight", "11");
    let file = VsdxBuilder::new().master(master).page(PageSpec::new(1, "Process").sheet(&letter).shapes(&shapes));
    file.solution("DiaCraft", &format!(r#"<SolutionXML Name="DiaCraft">{}</SolutionXML>"#, data(entries))).build()
}

#[test]
fn bpmnkeep_v12_hostile_entries_give_a_bpmn_file_their_foreign_names_alone() {
    let dir = Dir::new();
    let entries = [EVIL, &secret("a"), UNDECLARED, &secret("ab")].concat();
    let mut s = opened(&dir.write("a.vsdx", &five_tasks(&entries)));
    assert_eq!(keys(doc(&s)), ["a", "a", "c", "ab"]);
    let (file, answer) = exported(&mut s);
    assert_eq!(file.matches("<bpmn:task ").count(), 5, "{file}");
    for name in ["evil", "Cost", r#"id="x""#, "nobody", SECRET, "kkkk"] {
        assert!(!file.contains(name), "{name}: {file}");
    }
    // T has a part that is no other program's, and nothing declares the prefix of U's. The other three name no entry, so that nothing is lost of them.
    assert_eq!(settings_classes(&answer), [("written".to_owned(), 1), ("left_out".to_owned(), 2)]);
    assert!(!answer.to_string().contains(SECRET), "{answer}");

    let again = drawing_of(&file);
    let good = part(Of::Element, r#"xmlns:acme="urn:example:acme" acme:ok="1""#, r#"<acme:ok xmlns:acme="urn:example:acme"/>"#);
    let wanted = [("T".to_owned(), Settings { parts: vec![good], ..Settings::default() })];
    assert_same(&kept::of(doc(&again)), &wanted.into(), "opened again");
}

/// Whatever part of an entry says something of the standard, of its diagrams or of DiaCraft, on whatever holder, the file is the one without the entries, byte for byte.
#[test]
fn no_part_of_an_entry_adds_anything_of_the_model_to_the_file() {
    let mut s = drawing_of(FILE);
    let keys = keys(doc(&s));
    assert_eq!(keys.len(), 4, "the drawing, its page, the task and the flow");
    hold(&mut s, "");
    let (without, _) = exported(&mut s);
    assert!(!without.contains("acme") && !without.contains("beta"), "{without}");

    let parts: String = WORDS.iter().map(|word| format!(r#"<part of="{word}">{}</part>"#, of_the_model())).collect();
    let entries: String = keys.iter().map(|key| format!(r#"<entry xmlns="urn:app.diacraft:extension" key="{key}">{parts}</entry>"#)).collect();
    hold(&mut s, &entries);
    let (file, answer) = exported(&mut s);
    assert_eq!(file, without);
    assert_eq!(settings_classes(&answer), [("left_out".to_owned(), 4)]);
    assert!(!answer.to_string().contains(SECRET) && !answer.to_string().contains("evil"), "{answer}");
}

/// The words of a summary and of a refusal name whose settings there are and how many, and nothing that they say.
#[test]
fn no_answer_of_a_command_that_meets_an_entry_holds_a_word_of_it() {
    let dir = Dir::new();
    let mut s = drawing_of(FILE);
    let [task, ..] = shapes(doc(&s), ["T"; 3]);
    for (command, params) in [
        ("document.inspect", json!({})),
        ("file.export", json!({"path": dir.path("out.bpmn")})),
        ("file.save_as", json!({"path": dir.path("out.vsdx")})),
        ("file.save_as", json!({"path": dir.path("out.odg")})),
        ("file.save_as", json!({"path": dir.path("out.diacraft")})),
        ("shape.duplicate", json!({"page": 1, "ids": [task]})),
        ("bpmn.graph", json!({"page": 1})),
        ("file.export", json!({"path": dir.path("again.bpmn")})),
    ] {
        let answer = run(&mut s, command, params).to_string();
        for word in [SECRET, "acme:", "Engine 8", "orders", "#abc"] {
            assert!(!answer.contains(word), "{command} names {word}: {answer}");
        }
    }
}
