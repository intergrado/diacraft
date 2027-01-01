//! A shape of an `.odg` is on the layer of its page that has the name of its `draw:layer`: the page's `Layer` rows, read from DiaCraft's data over the markup, may be
//! numbered another way than the one list of layers that the drawing declares for all its pages.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, open_bytes_in, package, rect, without_ours};

/// The layers the drawings declare after LibreOffice's five: `C` is hidden.
const THREE: &str = r#"<draw:layer draw:name="A"/><draw:layer draw:name="B"/><draw:layer draw:name="C" draw:display="none"/>"#;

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

/// A rectangle called `name` on the layer `layer`, `y` centimetres down the page.
fn on(layer: &str, name: &str, y: f64) -> String {
    rect(name, (1.0, y, 3.0, 2.0), "").replace("draw:layer=\"layout\"", &format!("draw:layer=\"{layer}\""))
}

/// A text frame called `name` on the layer `layer`.
fn frame_on(layer: &str, name: &str) -> String {
    format!(
        "<draw:frame draw:name=\"{name}\" draw:layer=\"{layer}\" draw:style-name=\"gr1\" svg:width=\"3cm\" svg:height=\"2cm\" svg:x=\"6cm\" svg:y=\"9cm\"><draw:text-box><text:p>t</text:p></draw:text-box></draw:frame>"
    )
}

/// A group called `name` of the two members.
fn group(name: &str, first: &str, second: &str) -> String {
    format!("<draw:g draw:name=\"{name}\">{first}{second}</draw:g>")
}

/// `a` on `A`, `b` on `B`, a group of `m` on `A` and `n` on `B`, and a text frame `f` on `A`.
fn shapes() -> String {
    [on("A", "a", 1.0), on("B", "b", 4.0), group("g", &on("A", "m", 12.0), &on("B", "n", 15.0)), frame_on("A", "f")].concat()
}

/// The drawing with `layers` declared and its master page holding `master` when it holds any shape.
fn declaring(drawing: &Drawing, layers: &str, master: &str) -> Vec<u8> {
    let styles = drawing.styles_xml().replacen("</draw:layer-set>", &format!("{layers}</draw:layer-set>"), 1);
    let styles = if master.is_empty() {
        styles
    } else {
        let empty = "<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/>";
        styles.replacen(empty, &format!("<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\">{master}</style:master-page>"), 1)
    };
    let parts = [("content.xml", drawing.content_xml()), ("styles.xml", styles), ("meta.xml", drawing.meta_xml())];
    let mut files: Vec<(String, Vec<u8>)> = parts.into_iter().map(|(name, part)| (name.to_owned(), part.into_bytes())).collect();
    files.extend(drawing.files.iter().cloned());
    package(DRAWING, files)
}

/// Two pages of [`shapes`] that share the one list of [`THREE`] layers.
fn two_pages() -> Vec<u8> {
    declaring(&Drawing::new().page(&shapes()).page(&shapes()), THREE, "")
}

fn open(dir: &Dir, bytes: &[u8]) -> Session {
    open_bytes_in(dir, "a.odg", bytes)
}

/// The id of the foreground page at `at`, or of the background page at `at`.
fn page_id(s: &Session, at: usize, background: bool) -> u32 {
    s.document().unwrap().pages.iter().filter(|p| p.background == background).nth(at).unwrap().id
}

/// The names of the layers the shape called `name` on the page is a member of, by the page's own rows.
fn layers_of(s: &Session, at: usize, background: bool, name: &str) -> Vec<String> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().filter(|p| p.background == background).nth(at).unwrap();
    let mut walk: Vec<&diacraft_doc::Shape> = page.shapes.iter().map(|shape| &**shape).collect();
    let shape = loop {
        let shape = walk.pop().unwrap_or_else(|| panic!("no shape {name} on page {at}"));
        if shape.name_u.as_deref() == Some(name) {
            break shape;
        }
        walk.extend(shape.children.iter().map(|child| &**child));
    };
    let rows = page.sheet.section(&diacraft_doc::SectionKey::new("Layer", None));
    let member = shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
    member
        .split(';')
        .filter(|ix| !ix.is_empty())
        .map(|ix| {
            let ix: u32 = ix.trim().parse().unwrap();
            let row = rows.and_then(|s| s.rows.iter().find(|row| row.ix == Some(ix)));
            row.and_then(|row| row.cells.get("Name")).and_then(|c| c.value.as_ref()).map_or_else(|| format!("no row {ix}"), |v| v.text().to_owned())
        })
        .collect()
}

/// What [`layers_of`] gives for each shape `names` of the foreground page at `at`.
fn members(s: &Session, at: usize, names: &[&str]) -> Vec<Vec<String>> {
    names.iter().map(|name| layers_of(s, at, false, name)).collect()
}

fn named(names: &[&[&str]]) -> Vec<Vec<String>> {
    names.iter().map(|layers| layers.iter().map(|&n| n.to_owned()).collect()).collect()
}

fn set_layer(s: &mut Session, at: usize, layer: &str, mut to: Value) {
    to["layer"] = json!(layer);
    to["page"] = json!(page_id(s, at, false));
    run(s, "layer.set", to);
}

/// The number of shapes that `layer.list` gives the layer `name` of the foreground page at `at`.
fn count(s: &mut Session, at: usize, name: &str) -> u64 {
    let page = page_id(s, at, false);
    let layers = run(s, "layer.list", json!({ "page": page }))["layers"].clone();
    let layer = layers.as_array().unwrap().iter().find(|l| l["name"] == name).unwrap_or_else(|| panic!("no layer {name}: {layers}"));
    layer["shapes"].as_u64().unwrap()
}

/// The layers of the foreground page at `at`, each with whether it is seen.
fn seen(s: &mut Session, at: usize) -> Vec<(String, bool)> {
    let page = page_id(s, at, false);
    let layers = run(s, "layer.list", json!({ "page": page }))["layers"].clone();
    layers.as_array().unwrap().iter().map(|l| (l["name"].as_str().unwrap().to_owned(), l["visible"].as_bool().unwrap())).collect()
}

/// What a save says: it warns of nothing, and the check of the saved file finds nothing that differs.
fn quiet(said: &Value) {
    assert!(said["warnings"].as_array().is_none_or(Vec::is_empty), "{said}");
    assert!(said["checked"]["classes"].as_array().is_none_or(Vec::is_empty), "{}", said["checked"]);
}

/// Saves the drawing by `writer` and gives the name of the `.odg` made.
fn save(s: &mut Session, dir: &Dir, writer: Writer) -> &'static str {
    match writer {
        Writer::Save => {
            quiet(&run(s, "file.save", json!({})));
            "a.odg"
        }
        Writer::SaveAs => {
            quiet(&run(s, "file.save_as", json!({ "path": dir.path("b.odg") })));
            "b.odg"
        }
        Writer::Model => {
            run(s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
            let mut kept = opened(&dir.path("c.diacraft"));
            quiet(&run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") })));
            "c.odg"
        }
    }
}

fn reopen(dir: &Dir, name: &str) -> Session {
    opened(&dir.path(name))
}

/// The text of the page `name` of the content part, from its opening tag to its end.
fn page_text(content: &str, name: &str) -> String {
    let at = content.find(&format!("<draw:page draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no page {name} in {content}"));
    let end = at + content[at..].find("</draw:page>").unwrap();
    content[at..end].to_owned()
}

#[test]
fn a_layer_renamed_on_one_page_keeps_its_shapes_when_the_file_is_opened_again() {
    for writer in ALL {
        let dir = Dir::new();
        let mut s = open(&dir, &two_pages());
        set_layer(&mut s, 1, "A", json!({ "name": "New" }));
        let file = save(&mut s, &dir, writer);
        let mut again = reopen(&dir, file);
        let all = ["a", "b", "m", "n", "f"];
        assert_eq!(members(&again, 1, &all), named(&[&["New"], &["B"], &["New"], &["B"], &["New"]]), "{writer:?}");
        assert_eq!(members(&again, 0, &all), named(&[&["A"], &["B"], &["A"], &["B"], &["A"]]), "{writer:?}");
        assert_eq!(count(&mut again, 1, "New"), 3, "{writer:?}");
        // Hiding it hides its shapes, and a layer added afterwards holds none of them.
        let page = page_id(&again, 1, false);
        run(&mut again, "layer.set", json!({ "page": page, "layer": "New", "visible": false }));
        assert_eq!(count(&mut again, 1, "New"), 3, "{writer:?}");
        run(&mut again, "layer.add", json!({ "page": page, "name": "Later" }));
        assert_eq!(count(&mut again, 1, "Later"), 0, "{writer:?}");
        assert_eq!(members(&again, 1, &["a"]), named(&[&["New"]]), "{writer:?}");
    }
}

#[test]
fn two_layers_that_swap_names_on_one_page_keep_their_own_shapes() {
    for writer in ALL {
        let dir = Dir::new();
        let mut s = open(&dir, &two_pages());
        set_layer(&mut s, 1, "A", json!({ "name": "T" }));
        set_layer(&mut s, 1, "B", json!({ "name": "A" }));
        set_layer(&mut s, 1, "T", json!({ "name": "B" }));
        let file = save(&mut s, &dir, writer);
        let again = reopen(&dir, file);
        let all = ["a", "b", "m", "n", "f"];
        // The row that had the number of `A` is now called `B`, and its shapes are on it still.
        assert_eq!(members(&again, 1, &all), named(&[&["B"], &["A"], &["B"], &["A"], &["B"]]), "{writer:?}");
        assert_eq!(members(&again, 0, &all), named(&[&["A"], &["B"], &["A"], &["B"], &["A"]]), "{writer:?}");
    }
}

#[test]
fn renames_new_hidden_and_removed_layers_and_shapes_of_several_layers_or_none_read_right() {
    for writer in ALL {
        let dir = Dir::new();
        let mut s = open(&dir, &two_pages());
        set_layer(&mut s, 0, "A", json!({ "name": "New" }));
        set_layer(&mut s, 1, "A", json!({ "name": "New" }));
        let page = page_id(&s, 1, false);
        run(&mut s, "layer.add", json!({ "page": page, "name": "Extra" }));
        set_layer(&mut s, 1, "Extra", json!({ "visible": false }));
        run(&mut s, "layer.delete", json!({ "page": page, "layer": "B", "shapes": "keep" }));
        let ids = |s: &Session, names: &[&str]| {
            let doc = s.document().unwrap();
            names.iter().map(|name| crate::support::odg_build::id_of(doc, 1, name)).collect::<Vec<u32>>()
        };
        let both = ids(&s, &["a"]);
        run(&mut s, "layer.assign", json!({ "page": page, "ids": both, "layers": ["New", "Extra"] }));
        let none = ids(&s, &["f"]);
        run(&mut s, "layer.assign", json!({ "page": page, "ids": none, "layers": [] }));
        let file = save(&mut s, &dir, writer);
        let mut again = reopen(&dir, file);
        let all = ["a", "b", "m", "n", "f"];
        assert_eq!(members(&again, 1, &all), named(&[&["New", "Extra"], &[], &["New"], &[], &[]]), "{writer:?}");
        assert_eq!(members(&again, 0, &all), named(&[&["New"], &["B"], &["New"], &["B"], &["New"]]), "{writer:?}");
        assert_eq!(seen(&mut again, 1), [("New".to_owned(), true), ("C".to_owned(), false), ("Extra".to_owned(), false)], "{writer:?}");
    }
}

#[test]
fn a_shape_on_a_layer_whose_name_another_row_has_stays_on_it_after_a_save() {
    for writer in ALL {
        let dir = Dir::new();
        let mut s = open(&dir, &two_pages());
        let page = page_id(&s, 1, false);
        // The second row takes the name of the first.
        run(&mut s, "sheet.set_cell", json!({ "page": page, "cell": "Layers.Name[2]", "formula": "\"A\"" }));
        let file = save(&mut s, &dir, writer);
        let again = reopen(&dir, file);
        let member = |name: &str| {
            let doc = again.document().unwrap();
            let page = doc.pages.iter().filter(|p| !p.background).nth(1).unwrap();
            let mut walk: Vec<&diacraft_doc::Shape> = page.shapes.iter().map(|shape| &**shape).collect();
            loop {
                let shape = walk.pop().unwrap();
                if shape.name_u.as_deref() == Some(name) {
                    break shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
                }
                walk.extend(shape.children.iter().map(|child| &**child));
            }
        };
        let number = |n: &str| Some(n.to_owned());
        assert_eq!((member("a"), member("b"), member("n")), (number("0"), number("1"), number("1")), "{writer:?}");
    }
}

#[test]
fn a_layer_renamed_on_the_background_page_keeps_its_shapes() {
    for writer in ALL {
        let dir = Dir::new();
        let drawing = Drawing::new().page(&shapes()).page(&shapes());
        let mut s = open(&dir, &declaring(&drawing, THREE, &on("A", "back", 20.0)));
        let page = page_id(&s, 0, true);
        run(&mut s, "layer.set", json!({ "page": page, "layer": "A", "name": "New" }));
        let file = save(&mut s, &dir, writer);
        let again = reopen(&dir, file);
        assert_eq!(layers_of(&again, 0, true, "back"), ["New"], "{writer:?}");
        assert_eq!(members(&again, 0, &["a"]), named(&[&["A"]]), "{writer:?}");
    }
}

#[test]
fn a_page_that_was_not_touched_keeps_its_bytes_and_a_save_with_no_edit_writes_the_files_own_bytes() {
    let dir = Dir::new();
    let mut s = open(&dir, &two_pages());
    set_layer(&mut s, 1, "A", json!({ "name": "New" }));
    let before = content_of(&dir.read("a.odg"));
    run(&mut s, "file.save", json!({}));
    let after = content_of(&dir.read("a.odg"));
    assert_eq!(page_text(&after, "page1"), page_text(&before, "page1"));

    let dir = Dir::new();
    let bytes = two_pages();
    let mut s = open(&dir, &bytes);
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), bytes);

    // A file that was renamed and saved, then opened and saved with no edit.
    let dir = Dir::new();
    let mut s = open(&dir, &two_pages());
    set_layer(&mut s, 1, "A", json!({ "name": "New" }));
    run(&mut s, "file.save", json!({}));
    let saved = dir.read("a.odg");
    let mut again = reopen(&dir, "a.odg");
    run(&mut again, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), saved);
}

/// The data an earlier release saved with a shape on a layer of a page that renamed it: the page's rows are `New`, `B` and `C` beside `draw:layer="New"`, while the
/// drawing's one list declares `A`, `B`, `C` and `New`.
fn saved_by_an_earlier_release() -> Vec<u8> {
    let row = |ix: u32, name: &str, shown: u32| {
        format!(
            "<diacraft:Row IX=\"{ix}\"><diacraft:Cell N=\"Name\" V=\"{name}\"/><diacraft:Cell N=\"Visible\" V=\"{shown}\"/><diacraft:Cell N=\"Print\" V=\"{shown}\"/><diacraft:Cell N=\"Lock\" V=\"0\"/><diacraft:Cell N=\"NameUniv\" V=\"{name}\"/></diacraft:Row>"
        )
    };
    let entry = |page: &str, first: &str| {
        format!(
            "<diacraft:page name=\"{page}\"><diacraft:sheet xmlns:diacraft=\"urn:app.diacraft:extension\"><diacraft:Section N=\"Layer\">{}{}{}</diacraft:Section></diacraft:sheet></diacraft:page>",
            row(0, first, 1),
            row(1, "B", 1),
            row(2, "C", 0)
        )
    };
    let data = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><diacraft:document xmlns:diacraft=\"urn:app.diacraft:extension\" version=\"2\">{}{}</diacraft:document>",
        entry("page1", "A"),
        entry("page2", "New")
    );
    let mut drawing = Drawing::new().page(&[on("A", "a", 1.0), on("B", "b", 4.0)].concat()).page(&[on("New", "a", 1.0), on("B", "b", 4.0)].concat());
    drawing.files.push(("DiaCraft/document.xml".to_owned(), data.into_bytes()));
    declaring(&drawing, &format!("{THREE}<draw:layer draw:name=\"New\"/>"), "")
}

#[test]
fn a_file_an_earlier_release_saved_with_the_fault_opens_right() {
    let dir = Dir::new();
    let bytes = saved_by_an_earlier_release();
    let mut s = open(&dir, &bytes);
    assert_eq!(members(&s, 1, &["a", "b"]), named(&[&["New"], &["B"]]));
    assert_eq!(members(&s, 0, &["a", "b"]), named(&[&["A"], &["B"]]));
    assert_eq!((count(&mut s, 1, "New"), count(&mut s, 1, "B")), (1, 1));
    // A save with no edit writes the file's own bytes.
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), bytes);
}

#[test]
fn the_steps_of_the_report_leave_the_shape_on_the_renamed_layer() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&[on("A", "a", 1.0), on("B", "b", 4.0)].concat()).page(&[on("A", "a", 1.0), on("B", "b", 4.0)].concat());
    let mut s = open(&dir, &declaring(&drawing, THREE, ""));
    set_layer(&mut s, 1, "A", json!({ "name": "New" }));
    assert_eq!(count(&mut s, 1, "New"), 1);
    quiet(&run(&mut s, "file.save_as", json!({ "path": dir.path("saved.odg") })));
    let mut again = reopen(&dir, "saved.odg");
    assert_eq!(count(&mut again, 1, "New"), 1);
    let id = crate::support::odg_build::id_of(again.document().unwrap(), 1, "a");
    let page = page_id(&again, 1, false);
    let cell = run(&mut again, "sheet.cell", json!({ "page": page, "id": id, "cell": "LayerMember" }));
    assert_eq!(cell["value"], "0", "{cell}");
    // Another program reads the shape on the layer by its name.
    let content = content_of(&without_ours(&dir.read("saved.odg")));
    assert!(page_text(&content, "page2").contains("draw:layer=\"New\""), "{content}");
}
