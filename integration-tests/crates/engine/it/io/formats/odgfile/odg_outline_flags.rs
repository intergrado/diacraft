//! The flags of an outline that no attribute of an `.odg` says: a `NoSnap` or a `NoQuickDrag` that is typed, and a formula in any of the five. Each is in the file as it was typed, for every
//! element that a shape of another program is, in the `.odg` or the flat file that was opened and in a new file from a `.diacraft`.

use diacraft_engine::{Session, check};
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, id_of, rect};

/// The elements of another program's shape, each called `A`.
const ELEMENTS: [(&str, &str); 7] = [
    (
        "a rectangle",
        r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm"><text:p/></draw:rect>"#,
    ),
    (
        "an ellipse",
        r#"<draw:ellipse draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm"><text:p/></draw:ellipse>"#,
    ),
    (
        "a custom shape",
        r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#,
    ),
    (
        "a polygon",
        r#"<draw:polygon draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm" svg:viewBox="0 0 4000 2000" draw:points="0,0 4000,500 2000,2000"><text:p/></draw:polygon>"#,
    ),
    (
        "a path",
        r#"<draw:path draw:style-name="gr1" draw:layer="layout" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="4cm" svg:viewBox="0 0 4000 2000" svg:d="M0 2000c0-1100 900-2000 2000-2000s2000 900 2000 2000z"><text:p/></draw:path>"#,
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

/// What is typed in a flag of the first outline of a shape.
const TYPED: [(&str, &str); 7] = [
    ("NoSnap", "1"),
    ("NoQuickDrag", "1"),
    ("NoSnap", "NOT(0)"),
    ("NoQuickDrag", "Width>100"),
    ("NoFill", "NOT(1)"),
    ("NoLine", "Width>100"),
    ("NoShow", "IF(Width>0,0,1)"),
];

/// The flag `cell` of the shape `A`: its formula and its value.
fn flag(s: &mut Session, cell: &str) -> (Value, Value) {
    let id = id_of(s.document().unwrap(), 0, "A");
    let said = run(s, "sheet.cell", json!({ "id": id, "cell": format!("Geometry1.{cell}") }));
    (said["formula"].clone(), said["value"].clone())
}

/// The drawing of `element` beside another shape, opened from the file `kind`.
fn kept_as(dir: &Dir, kind: &str, element: &str) -> Session {
    let drawing = Drawing::new().page(&[element.to_owned(), rect("B", (12.0, 14.0, 3.0, 2.0), "other")].concat());
    if kind == "a.fodg" {
        dir.write(kind, &drawing.flat_bytes());
        return opened(&dir.path(kind));
    }
    dir.write("a.odg", &drawing.bytes());
    let mut s = opened(&dir.path("a.odg"));
    if kind != "a.odg" {
        run(&mut s, "file.save_as", json!({ "path": dir.path(kind) }));
        s = opened(&dir.path(kind));
    }
    s
}

/// Each flag typed on each element, in the file that was opened and in a new one.
fn a_flag_of_an_outline_that_is_typed_is_in_the_file(part: Part) {
    let mut found = Vec::new();
    let kinds = ["a.odg", "a.fodg", "a.diacraft"];
    let cases = kinds.into_iter().flat_map(|kind| ELEMENTS.into_iter().flat_map(move |element| TYPED.map(|typed| (kind, element, typed))));
    for (kind, (what, element), (cell, formula)) in part.of(cases) {
        let dir = Dir::new();
        let mut s = kept_as(&dir, kind, element);
        let id = id_of(s.document().unwrap(), 0, "A");
        if s.execute("sheet.set_cell", &json!({ "id": id, "cell": format!("Geometry1.{cell}"), "formula": formula })).is_err() {
            continue;
        }
        let typed = flag(&mut s, cell);
        let (command, params, path) = if kind == "a.diacraft" {
            ("file.save_as", json!({ "path": dir.path("c.odg") }), dir.path("c.odg"))
        } else {
            ("file.save", json!({}), dir.path(kind))
        };
        // It is there after the save, and after the shape is moved and saved again.
        for (when, command, params) in [("typed", command, params), ("moved", "file.save", json!({}))] {
            if when == "moved" {
                run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.25 }));
            }
            let said = match s.execute(command, &params) {
                Ok(said) => said,
                Err(refused) => {
                    found.push(format!("{what}, {kind}, {cell} = {formula}, {when}: refused: {refused}"));
                    break;
                }
            };
            let mut back = opened(&path);
            let (told, read) = (named(&said), flag(&mut back, cell));
            if read != typed || !told.is_empty() || said["checked"]["done"] != true {
                let places = check::explain_odg(s.document().unwrap(), back.document().unwrap());
                found.push(format!("{what}, {kind}, {cell} = {formula}, {when}: {typed:?} is {read:?} in the file; {told:?} {places:?}"));
            }
        }
    }
    assert!(found.is_empty(), "{} flags:\n{}", found.len(), found.join("\n"));
}
diacraft_testkit_base::in_parts!(a_flag_of_an_outline_that_is_typed_is_in_the_file: part_1, part_2, part_3);
