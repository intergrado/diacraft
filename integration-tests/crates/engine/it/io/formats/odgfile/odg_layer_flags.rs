//! A layer of an opened `.odg` that is hidden, shown or locked is saved with the flag its rows give, and the check after a save tells no difference: the flags of the layer's element are
//! written from the rows, which are compared as cells. A layer that lost its name or another attribute, and a flag that differs from the rows, are told.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName};
use diacraft_engine::Session;
use diacraft_engine::check;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, open_bytes_in, package, part_of, rect};

/// The two layers the drawings declare after LibreOffice's five.
const TWO: &str = r#"<draw:layer draw:name="Ext"/><draw:layer draw:name="Del"/>"#;

/// A layer that prints but is hidden from the screen, beside one declared plainly.
const HIDDEN: &str = r#"<draw:layer draw:name="Ext" draw:display="printer"/><draw:layer draw:name="Del"/>"#;

/// A layer with an attribute no cell reads, beside one declared plainly.
const NOTED: &str = r#"<draw:layer draw:name="Ext" ext:note="kept"/><draw:layer draw:name="Del"/>"#;

const ALL: [Writer; 3] = [Writer::Save, Writer::SaveAs, Writer::Model];

/// The ways a drawing opened from an `.odg` is saved as one.
#[derive(Clone, Copy, Debug)]
enum Writer {
    /// Saved in place: the save writes into the file.
    Save,
    /// Saved as another `.odg`.
    SaveAs,
    /// Kept as a `.diacraft` file and saved as a new `.odg` from that: the file is made of the drawing.
    Model,
}

/// The package of `drawing` with `layers` declared after LibreOffice's five.
fn declaring(drawing: &Drawing, layers: &str) -> Vec<u8> {
    let styles = drawing.styles_xml().replacen("</draw:layer-set>", &format!("{layers}</draw:layer-set>"), 1);
    let parts = [("content.xml", drawing.content_xml()), ("styles.xml", styles), ("meta.xml", drawing.meta_xml())];
    package(DRAWING, parts.into_iter().map(|(name, part)| (name.to_owned(), part.into_bytes())).collect())
}

/// A rectangle called `name` on the layer `layer`, `y` centimetres down the page.
fn on(layer: &str, name: &str, y: f64) -> String {
    rect(name, (1.0, y, 3.0, 2.0), "").replace("draw:layer=\"layout\"", &format!("draw:layer=\"{layer}\""))
}

/// The page of the drawings: `one` on `Ext` and `two` on `Del`.
fn shapes() -> String {
    [on("Ext", "one", 1.0), on("Del", "two", 5.0)].concat()
}

/// The drawing of [`shapes`] with `layers` declared, opened from `a.odg`.
fn open_with(dir: &Dir, layers: &str) -> Session {
    open_bytes_in(dir, "a.odg", &declaring(&Drawing::new().page(&shapes()), layers))
}

fn page_id(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn set_layer(s: &mut Session, layer: &str, mut to: Value) {
    to["layer"] = json!(layer);
    to["page"] = json!(page_id(s));
    run(s, "layer.set", to);
}

/// What a save says: it warns of nothing, and the check of the saved file finds nothing that differs.
fn quiet(said: &Value) {
    assert!(said["warnings"].as_array().is_none_or(Vec::is_empty), "{said}");
    assert!(said["checked"]["classes"].as_array().is_none_or(Vec::is_empty), "{}", said["checked"]);
}

/// Saves the drawing by `writer` and gives the name of the `.odg` made.
fn save(s: &mut Session, dir: &Dir, writer: Writer) -> &'static str {
    let (said, name) = match writer {
        Writer::Save => (run(s, "file.save", json!({})), "a.odg"),
        Writer::SaveAs => (run(s, "file.save_as", json!({ "path": dir.path("b.odg") })), "b.odg"),
        Writer::Model => {
            run(s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
            let mut kept = opened(&dir.path("c.diacraft"));
            (run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") })), "c.odg")
        }
    };
    quiet(&said);
    name
}

/// The attributes of the `draw:layer` named `layer` in the layer set of `file`.
fn layer_attrs(dir: &Dir, file: &str, layer: &str) -> Vec<(String, String)> {
    let styles = part_of(&dir.read(file), "styles.xml");
    let root = diacraft_container::xml::parse(styles.as_bytes()).unwrap();
    let mut left = vec![&root];
    while let Some(el) = left.pop() {
        if el.name == "draw:layer" && el.attr("draw:name") == Some(layer) {
            return el.attrs.clone();
        }
        left.extend(el.elements());
    }
    panic!("no layer {layer} in {styles}");
}

fn layer_attr(dir: &Dir, file: &str, layer: &str, name: &str) -> Option<String> {
    layer_attrs(dir, file, layer).into_iter().find(|(attr, _)| attr == name).map(|(_, value)| value)
}

/// `layer` without the attribute `name`.
fn without_attr(layer: &mut Arc<diacraft_doc::RawElement>, name: &str) {
    let attrs = diacraft_doc::RawAttrs::from_pairs(
        layer.attrs.iter().filter(|(attr, _)| *attr != name).map(|(attr, value)| (attr.to_owned(), value.to_owned())),
    );
    Arc::make_mut(layer).attrs = attrs;
}

#[test]
fn a_layer_hidden_shown_or_locked_is_saved_with_its_flag_and_the_check_is_quiet() {
    let cases: [(&str, &str, Value, &str, &str); 3] = [
        ("hidden", TWO, json!({ "visible": false }), "draw:display", "printer"),
        ("shown", HIDDEN, json!({ "visible": true }), "draw:display", "always"),
        ("locked", TWO, json!({ "lock": true }), "draw:protected", "true"),
    ];
    for (what, layers, change, flag, value) in cases {
        for writer in ALL {
            let dir = Dir::new();
            let mut s = open_with(&dir, layers);
            set_layer(&mut s, "Ext", change.clone());
            let file = save(&mut s, &dir, writer);
            assert_eq!(layer_attr(&dir, file, "Ext", flag).as_deref(), Some(value), "{what} {writer:?}");
        }
    }
}

#[test]
fn a_layer_whose_name_is_gone_from_the_file_is_told() {
    let dir = Dir::new();
    let mut s = open_with(&dir, TWO);
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
    let mut kept = opened(&dir.path("c.diacraft"));
    let saved = check::seams::with_tamper(
        |doc| {
            for layer in &mut doc.ext.make_mut().odf.layers {
                if layer.attrs.get("draw:name") == Some("Ext") {
                    without_attr(layer, "draw:name");
                }
            }
        },
        || run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") })),
    );
    assert_eq!(named(&saved), vec!["layers".to_owned()], "{}", saved["checked"]);
}

#[test]
fn a_layer_with_another_attribute_lost_from_the_file_is_told() {
    let dir = Dir::new();
    let mut s = open_with(&dir, NOTED);
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
    let mut kept = opened(&dir.path("c.diacraft"));
    let saved = check::seams::with_tamper(
        |doc| {
            for layer in &mut doc.ext.make_mut().odf.layers {
                if layer.attrs.get("draw:name") == Some("Ext") {
                    without_attr(layer, "ext:note");
                }
            }
        },
        || run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") })),
    );
    assert_eq!(named(&saved), vec!["layers".to_owned()], "{}", saved["checked"]);
}

#[test]
fn a_flag_that_differs_from_the_rows_of_the_file_is_told() {
    let dir = Dir::new();
    let mut s = open_with(&dir, TWO);
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
    let mut kept = opened(&dir.path("c.diacraft"));
    let saved = check::seams::with_tamper(
        |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let sheet = Arc::make_mut(&mut page.sheet);
            let at = sheet.sections.iter().position(|section| section.name.as_str() == "Layer").expect("a Layer section");
            let section = Arc::make_mut(&mut sheet.sections[at]);
            let row = section
                .rows
                .iter()
                .position(|row| row.cells.get("Name").and_then(|cell| cell.value.as_ref()).is_some_and(|value| value.text() == "Ext"))
                .expect("the layer Ext");
            let row = Arc::make_mut(&mut section.rows[row]);
            row.cells.insert(CellName::new("Visible"), Cell::number(0.0));
        },
        || run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") })),
    );
    assert_eq!(named(&saved), vec!["layers".to_owned()], "{}", saved["checked"]);
}
