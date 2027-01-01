//! A field that shows the file's name or folder keeps it through an edit that works its shape out again. Both are the machine's and not the drawing's, so an
//! edit's own refresh, which does not know the file, leaves such a field alone. The formula in force is what counts: the shape's own, else the one it inherits, whether the
//! text is the shape's own or its master's.
//!
//! The drawing is built here: a master **Titled** with one field, and five instances that hold the text and the field's row each way a file can hold them.

use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{check_session, run};

/// The instances by `ID`: whether the shape holds a text of its own, and its own row.
const INSTANCES: [(u32, bool, Row); 5] =
    [(1, false, Row::None), (2, true, Row::None), (3, true, Row::Inherited), (4, true, Row::Own), (5, false, Row::Inherited)];

const IDS: [u32; 5] = [1, 2, 3, 4, 5];

/// The two functions that read the file, each with what the saved file shows.
const READS_THE_FILE: [(&str, &str); 2] = [("FILENAME()", "saved.vsdx"), ("DIRECTORY()", "/saved/folder/")];

/// The row of the `Field` section an instance holds of its own.
#[derive(Clone, Copy)]
enum Row {
    None,
    /// `F="Inh"` and the value it shows.
    Inherited,
    /// The master's formula, held here too.
    Own,
}

/// A VSDX file of the master, whose field reads `formula` and was saved showing `saved` (with the unit `unit`, if any), and of the instances.
fn titled(formula: &str, saved: &str, unit: &str) -> Vec<u8> {
    let section = |f: &str| {
        format!(
            r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="{saved}"{unit} F="{f}"/><Cell N="Format" V="@" U="STR"/><Cell N="Type" V="0"/></Row></Section>"#
        )
    };
    let master = format!(
        r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>{}<Text>File: <fld IX="0">{saved}</fld></Text>"#,
        section(formula)
    );
    let instances: String = INSTANCES
        .iter()
        .map(|&(id, own_text, row)| {
            let row = match row {
                Row::None => String::new(),
                Row::Inherited => section("Inh"),
                Row::Own => section(formula),
            };
            let text = if own_text { format!(r#"<Text>My <fld IX="0">{saved}</fld></Text>"#) } else { String::new() };
            shape_with(id, r#" Type="Shape" Master="2""#, &format!(r#"<Cell N="PinX" V="{id}"/><Cell N="PinY" V="5"/>{row}{text}"#))
        })
        .collect();
    VsdxBuilder::new()
        .master(MasterSpec::new(2, "Titled").shapes(&shape_with(5, r#" Type="Shape""#, &master)))
        .page(PageSpec::new(1, "P").shapes(&instances))
        .build()
}

/// The drawing, opened from `titled.vsdx`.
fn opened(dir: &Dir, formula: &str, saved: &str, unit: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("titled.vsdx", &titled(formula, saved, unit)) }));
    s
}

/// What the field of each instance shows.
fn fields(s: &Session) -> Vec<(u32, String)> {
    IDS.map(|id| (id, shown_text_view(doc(s), 1, id).expect("the shape").fields[0].text.clone())).to_vec()
}

fn all(text: &str) -> Vec<(u32, String)> {
    IDS.map(|id| (id, text.to_owned())).to_vec()
}

fn moved(s: &mut Session) {
    run(s, "shape.move", json!({ "ids": IDS, "dx": 0.1, "dy": 0.0 }));
    check_session(s).unwrap();
}

fn widened(s: &mut Session) {
    for id in IDS {
        run(s, "sheet.set_cell", json!({ "page": 1, "id": id, "cell": "Width", "formula": "3 in" }));
    }
    check_session(s).unwrap();
}

#[test]
fn a_field_that_reads_the_file_keeps_its_text_through_a_move_and_a_new_width() {
    for (formula, saved) in READS_THE_FILE {
        for (what, edit) in [("a move", moved as fn(&mut Session)), ("a new width", widened)] {
            let dir = Dir::new();
            let mut s = opened(&dir, formula, saved, r#" U="STR""#);
            edit(&mut s);
            assert_eq!(fields(&s), all(saved), "{formula} after {what}");
        }
    }
}

#[test]
fn a_replace_beside_the_field_keeps_its_text() {
    for (formula, saved) in READS_THE_FILE {
        let dir = Dir::new();
        let mut s = opened(&dir, formula, saved, r#" U="STR""#);
        let done = run(&mut s, "edit.replace", json!({ "what": "File", "with": "Name", "scope": "page", "page": 1 }));
        check_session(&s).unwrap();
        assert_eq!(done["replaced"], 2, "{formula}: the two shapes that show the master's words, {done}");
        assert!(shown_text_view(doc(&s), 1, 1).expect("the shape").chars.starts_with("Name: "), "{formula}");
        assert_eq!(fields(&s), all(saved), "{formula}");
    }
}

#[test]
fn update_fields_after_an_edit_gives_the_present_name_and_the_next_edit_keeps_it() {
    for (formula, saved) in READS_THE_FILE {
        let dir = Dir::new();
        let mut s = opened(&dir, formula, saved, r#" U="STR""#);
        moved(&mut s);
        run(&mut s, "text.update_fields", json!({}));
        let present = fields(&s)[0].1.clone();
        assert!(!present.is_empty() && present != saved, "{formula}: {present:?}");
        if formula == "FILENAME()" {
            assert_eq!(present, "titled.vsdx");
        }
        assert_eq!(fields(&s), all(&present), "{formula}: every instance");
        widened(&mut s);
        assert_eq!(fields(&s), all(&present), "{formula}: after the next edit");
    }
}

#[test]
fn a_field_that_reads_no_file_name_still_follows_the_shape() {
    let dir = Dir::new();
    let mut s = opened(&dir, "Width", "2", "");
    widened(&mut s);
    let shown = fields(&s);
    assert!(shown.iter().all(|(_, text)| text.starts_with('3')), "{shown:?}");
}
