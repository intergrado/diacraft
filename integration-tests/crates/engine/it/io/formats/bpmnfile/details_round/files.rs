//! A drawing with technical details that is saved in a format of its own and opened from it gives the BPMN file that it gave before.

use diacraft_engine::Session;
use serde_json::json;

use super::whole;
use crate::io::formats::bpmnfile::details::{V1, data, roots};
use crate::io::formats::bpmnfile::settings::NAMES;
use crate::io::formats::bpmnfile::settings_round::drawing_of;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The files, each with a detail that its saved file has.
fn vectors() -> [(&'static str, String, &'static str); 8] {
    let [page, link, markup, twice, informal] = roots::v11();
    [
        ("V1", V1.to_owned(), r#"<bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>"#),
        ("V8", data::v8(), "<bpmn:transformation>upper(.)</bpmn:transformation>"),
        ("V11, a page", page, r#"<bpmn:process id="p" name="Ship an order" isExecutable="false">"#),
        ("V11, a link", link, r#"<bpmn:linkEventDefinition id="L_definition" name="B"/>"#),
        ("V11, markup", markup, r#"textFormat="text/html""#),
        ("V11, two documentations", twice, r#"<bpmn:documentation id="D2">Two</bpmn:documentation>"#),
        ("V11, a condition of no type", informal, r#"xsi:type="bpmn:tExpression">ask the boss<"#),
        ("V13", roots::pools(), r#"isExecutable="true" isClosed="true""#),
    ]
}

/// Saves the drawing of `s` as `name` in `dir`. → the drawing of that file.
fn through(s: &mut Session, dir: &Dir, name: &str) -> Session {
    run(s, "file.save_as", json!({"path": dir.path(name), "force": true}));
    opened(&dir.path(name))
}

#[test]
fn bpmndet_v3_every_format_gives_the_bytes_of_the_direct_save() {
    for (vector, file, detail) in vectors() {
        let mut s = drawing_of(&file);
        let direct = whole(&mut s);
        assert!(direct.contains(detail), "{vector}: {direct}");
        let dir = Dir::new();
        for name in NAMES {
            let mut again = through(&mut s, &dir, name);
            assert_eq!(whole(&mut again), direct, "{vector} through {name}");
            assert_eq!(whole(&mut s), direct, "{vector}, the drawing that was saved as {name}");
        }
    }
}

/// One drawing that goes from each format into the next.
#[test]
fn bpmndet_v3_so_does_a_way_through_all_of_them() {
    for (vector, file, _) in vectors() {
        let mut s = drawing_of(&file);
        let direct = whole(&mut s);
        let dir = Dir::new();
        for name in NAMES {
            s = through(&mut s, &dir, name);
        }
        assert_eq!(whole(&mut s), direct, "{vector}");
    }
}
