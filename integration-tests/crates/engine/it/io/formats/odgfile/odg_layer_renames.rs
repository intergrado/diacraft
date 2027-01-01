//! A layer of an opened `.odg` that is renamed or removed is renamed or removed in the file: its element in the layer set and the `draw:layer` of its
//! shapes, whether the save writes into the file or a new file is made of the drawing. Every answer is read as another program reads it: from the markup, without DiaCraft's
//! own parts.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, RawAttrs};
use diacraft_engine::Session;
use diacraft_engine::check::seams::with_tamper;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, id_of, open_bytes_in, package, part_of, rect, without_ours};

/// The two layers the drawings declare after LibreOffice's five.
const TWO: &str = r#"<draw:layer draw:name="Ext"/><draw:layer draw:name="Del"/>"#;

const BOTH: [Writer; 2] = [Writer::Splice, Writer::Model];

/// The two ways a drawing opened from an `.odg` is saved as one.
#[derive(Clone, Copy, Debug)]
enum Writer {
    /// Saved in place: the save writes into the file.
    Splice,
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

/// The page of the drawings: `one` on `Ext`, `two` on `Del` and `three` on `layout`.
fn shapes() -> String {
    [on("Ext", "one", 1.0), on("Del", "two", 5.0), on("layout", "three", 9.0)].concat()
}

/// The drawing of [`shapes`] with `layers` declared, opened from `a.odg`.
fn open_with(dir: &Dir, layers: &str) -> Session {
    open_bytes_in(dir, "a.odg", &declaring(&Drawing::new().page(&shapes()), layers))
}

fn page_id(s: &Session, at: usize) -> u32 {
    s.document().unwrap().pages.iter().filter(|p| !p.background).nth(at).unwrap().id
}

fn set_layer(s: &mut Session, layer: &str, mut to: Value) {
    to["layer"] = json!(layer);
    to["page"] = json!(page_id(s, 0));
    run(s, "layer.set", to);
}

fn assign(s: &mut Session, shape: &str, layer: &str) {
    let id = id_of(s.document().unwrap(), 0, shape);
    let page = page_id(s, 0);
    run(s, "layer.assign", json!({ "page": page, "ids": [id], "layers": [layer] }));
}

fn delete_layer(s: &mut Session, layer: &str, shapes: &str) {
    let page = page_id(s, 0);
    run(s, "layer.delete", json!({ "page": page, "layer": layer, "shapes": shapes }));
}

/// Saves the drawing by `writer` and gives the name of the `.odg` made. No save here leaves anything out, so none has a warning.
fn save(s: &mut Session, dir: &Dir, writer: Writer) -> &'static str {
    let (said, name) = match writer {
        Writer::Splice => (run(s, "file.save", json!({})), "a.odg"),
        Writer::Model => {
            run(s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
            let mut kept = opened(&dir.path("b.diacraft"));
            (run(&mut kept, "file.save_as", json!({ "path": dir.path("c.odg") })), "c.odg")
        }
    };
    assert!(said["warnings"].as_array().is_none_or(Vec::is_empty), "{writer:?}: {}", said["warnings"]);
    name
}

/// The names of the layers of the first layer set of `xml`, LibreOffice's five left out.
fn set_names(xml: &str) -> Vec<String> {
    let start = xml.find("<draw:layer-set").expect("a layer set");
    let end = start + xml[start..].find("</draw:layer-set>").expect("the end of the layer set");
    xml[start..end]
        .split("<draw:layer ")
        .skip(1)
        .filter_map(|tag| tag.split("draw:name=\"").nth(1)?.split('"').next())
        .filter(|name| !["layout", "background", "backgroundobjects", "controls", "measurelines"].contains(name))
        .map(str::to_owned)
        .collect()
}

/// The layers the document's set declares in the file `name`.
fn declared(dir: &Dir, name: &str) -> Vec<String> {
    set_names(&part_of(&dir.read(name), "styles.xml"))
}

/// The `draw:layer` of the shape called `shape` in the file `name`.
fn layer_of(dir: &Dir, name: &str, shape: &str) -> String {
    let content = content_of(&dir.read(name));
    let at = content.find(&format!("draw:name=\"{shape}\"")).unwrap_or_else(|| panic!("no shape {shape} in {content}"));
    let start = content[..at].rfind('<').unwrap();
    let tag = &content[start..at + content[at..].find('>').unwrap()];
    tag.split("draw:layer=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default().to_owned()
}

/// The layers of the first page as a program that reads the markup of the file `name` alone lists them: each name, whether it is seen, whether it is locked and how many
/// shapes are on it.
fn listed(dir: &Dir, name: &str) -> Vec<(String, bool, bool, u64)> {
    let mut plain = open_bytes_in(dir, "plain.odg", &without_ours(&dir.read(name)));
    let page = page_id(&plain, 0);
    let layers = run(&mut plain, "layer.list", json!({ "page": page }))["layers"].clone();
    let layer = |l: &Value| {
        (l["name"].as_str().unwrap().to_owned(), l["visible"].as_bool().unwrap(), l["lock"].as_bool().unwrap(), l["shapes"].as_u64().unwrap())
    };
    layers.as_array().unwrap().iter().map(layer).collect()
}

/// `(name, seen, locked, shapes)`, as [`listed`] gives them.
fn row(name: &str, visible: bool, lock: bool, shapes: u64) -> (String, bool, bool, u64) {
    (name.to_owned(), visible, lock, shapes)
}

#[test]
fn a_renamed_layer_is_renamed_in_its_element_and_on_its_shapes() {
    for writer in BOTH {
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        set_layer(&mut s, "Ext", json!({ "name": "Int" }));
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Int", "Del"], "{writer:?}");
        assert_eq!(layer_of(&dir, file, "one"), "Int", "{writer:?}");
        assert_eq!((layer_of(&dir, file, "two"), layer_of(&dir, file, "three")), ("Del".to_owned(), "layout".to_owned()), "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Int", true, false, 1), row("Del", true, false, 1)], "{writer:?}");
    }
}

#[test]
fn a_layer_renamed_in_place_keeps_what_its_element_holds_and_a_second_save_changes_nothing() {
    let dir = Dir::new();
    let mut s = open_with(&dir, r#"<draw:layer draw:name="Ext" ext:note="kept"/><draw:layer draw:name="Del"/>"#);
    set_layer(&mut s, "Ext", json!({ "name": "Int" }));
    let file = save(&mut s, &dir, Writer::Splice);
    let styles = part_of(&dir.read(file), "styles.xml");
    assert!(styles.contains(r#"<draw:layer draw:name="Int" ext:note="kept"/>"#), "{styles}");
    let content = content_of(&dir.read(file));
    save(&mut s, &dir, Writer::Splice);
    assert_eq!((part_of(&dir.read(file), "styles.xml"), content_of(&dir.read(file))), (styles, content));
}

#[test]
fn a_renamed_layer_that_is_then_hidden_and_locked_is_the_one_hidden_and_locked() {
    for writer in BOTH {
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        set_layer(&mut s, "Ext", json!({ "name": "Int" }));
        set_layer(&mut s, "Int", json!({ "visible": false }));
        set_layer(&mut s, "Int", json!({ "lock": true }));
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Int", "Del"], "{writer:?}");
        assert_eq!(layer_of(&dir, file, "one"), "Int", "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Int", false, true, 1), row("Del", true, false, 1)], "{writer:?}");
    }
}

#[test]
fn a_removed_layer_leaves_the_set_and_its_shapes_are_on_the_layer_they_are_on_now() {
    for writer in BOTH {
        // Its shape kept, on no layer.
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        delete_layer(&mut s, "Del", "keep");
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Ext"], "{writer:?}");
        assert_eq!((layer_of(&dir, file, "one"), layer_of(&dir, file, "two")), ("Ext".to_owned(), "layout".to_owned()), "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Ext", true, false, 1)], "{writer:?}");

        // Its shape put on another layer first.
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        assign(&mut s, "two", "Ext");
        delete_layer(&mut s, "Del", "keep");
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Ext"], "{writer:?}");
        assert_eq!(layer_of(&dir, file, "two"), "Ext", "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Ext", true, false, 2)], "{writer:?}");

        // The layer before another one: the other one's number changes, and its shape keeps its layer.
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        delete_layer(&mut s, "Ext", "keep");
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Del"], "{writer:?}");
        assert_eq!((layer_of(&dir, file, "one"), layer_of(&dir, file, "two")), ("layout".to_owned(), "Del".to_owned()), "{writer:?}");
    }
}

#[test]
fn a_layer_removed_with_its_shapes_leaves_no_empty_layer() {
    for writer in BOTH {
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        delete_layer(&mut s, "Del", "delete");
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Ext"], "{writer:?}");
        assert!(!content_of(&dir.read(file)).contains("draw:name=\"two\""), "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Ext", true, false, 1)], "{writer:?}");
    }
}

#[test]
fn two_layers_that_swap_names_swap_the_names_on_their_shapes() {
    for writer in BOTH {
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        set_layer(&mut s, "Ext", json!({ "name": "T", "visible": false }));
        set_layer(&mut s, "Del", json!({ "name": "Ext" }));
        set_layer(&mut s, "T", json!({ "name": "Del" }));
        let file = save(&mut s, &dir, writer);
        // The elements stay where they were, and each has the flags of the row of its name: the hidden layer is the one now called Del.
        assert_eq!(declared(&dir, file), ["Ext", "Del"], "{writer:?}");
        assert_eq!((layer_of(&dir, file, "one"), layer_of(&dir, file, "two")), ("Del".to_owned(), "Ext".to_owned()), "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Ext", true, false, 1), row("Del", false, false, 1)], "{writer:?}");
    }
}

#[test]
fn a_layer_of_a_pages_own_set_is_renamed_on_that_page_alone() {
    for writer in BOTH {
        let dir = Dir::new();
        let own =
            format!(r#"<draw:layer-set><draw:layer draw:name="layout"/><draw:layer draw:name="Own"/></draw:layer-set>{}"#, on("Own", "four", 1.0));
        let mut s = open_bytes_in(&dir, "a.odg", &declaring(&Drawing::new().page(&shapes()).page(&own), TWO));
        let page = page_id(&s, 1);
        run(&mut s, "layer.set", json!({ "page": page, "layer": "Own", "name": "New" }));
        let file = save(&mut s, &dir, writer);
        assert_eq!(layer_of(&dir, file, "four"), "New", "{writer:?}");
        assert_eq!((layer_of(&dir, file, "one"), layer_of(&dir, file, "two")), ("Ext".to_owned(), "Del".to_owned()), "{writer:?}");
        match writer {
            Writer::Splice => {
                assert_eq!(set_names(&content_of(&dir.read(file))), ["New"], "the page's own set");
                assert_eq!(declared(&dir, file), ["Ext", "Del"], "the document's set");
            }
            // A file made of the drawing declares every page's layers in the document's set.
            Writer::Model => assert_eq!(declared(&dir, file), ["Ext", "Del", "New"]),
        }
    }
}

#[test]
fn a_shape_put_on_another_layer_of_the_file_keeps_the_layer_it_named() {
    for writer in BOTH {
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        assign(&mut s, "one", "Del");
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Ext", "Del"], "{writer:?}");
        assert_eq!(layer_of(&dir, file, "one"), "Ext", "{writer:?}");
    }
}

/// The classes of what differs that a save tells.
fn told(said: &Value) -> Vec<&str> {
    said["checked"]["classes"].as_array().unwrap().iter().map(|class| class["class"].as_str().unwrap()).collect()
}

/// **A shape that no cell put on a layer lies on `layout`, and is put on a layer that the person adds.** The file made of the drawing names that layer and not `layout`, and no save tells a difference.
#[test]
fn a_shape_of_no_layer_that_is_put_on_an_added_one_is_told_of_by_no_save() {
    for kept in ["b.diacraft", "b.vsdx"] {
        let dir = Dir::new();
        let mut s = pinned();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1, 8], [4, 9]] }));
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        let mut s = opened(&dir.path("a.odg"));
        run(&mut s, "layer.add", json!({ "page": 1, "name": "Extra" }));
        run(&mut s, "layer.assign", json!({ "page": 1, "ids": [1], "layers": ["Extra"] }));
        run(&mut s, "file.save_as", json!({ "path": dir.path(kept) }));
        let mut s = opened(&dir.path(kept));
        let said = run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") }));
        assert_eq!(told(&said), [""; 0], "{kept}: {said}");
        assert_eq!(listed(&dir, "c.odg"), [row("Extra", true, false, 1)], "{kept}");
    }
}

/// The layer that no cell says is asked for: a file whose shape names none is told of, where the shape is on no layer of its own. So is one that lost the layer that a cell says.
#[test]
fn a_shape_that_lost_its_layer_in_the_file_is_told_of() {
    fn without_layers(doc: &mut Document) {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        shape.counted_sheet().remove_cell(&CellAddr::direct("LayerMember"));
        let odf = &mut shape.ext.make_mut().odf;
        let without = |raw: &RawAttrs| RawAttrs::from_pairs(raw.iter().filter(|(name, _)| *name != "draw:layer"));
        odf.kept.raw = without(&odf.kept.raw);
        for held in &mut odf.held {
            held.attrs = without(&held.attrs);
        }
    }
    for (layer, class) in [("Ext", "layers"), ("layout", "geometry")] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &declaring(&Drawing::new().page(&on(layer, "box", 1.0)), TWO));
        run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
        let mut s = opened(&dir.path("b.diacraft"));
        let said = with_tamper(without_layers, || run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") })));
        assert!(told(&said).contains(&class), "{layer}: {said}");
    }
}

#[test]
fn a_rename_undone_before_the_save_changes_no_layer() {
    for writer in BOTH {
        let dir = Dir::new();
        let mut s = open_with(&dir, TWO);
        set_layer(&mut s, "Ext", json!({ "name": "Int" }));
        run(&mut s, "edit.undo", json!({}));
        let file = save(&mut s, &dir, writer);
        assert_eq!(declared(&dir, file), ["Ext", "Del"], "{writer:?}");
        assert_eq!(layer_of(&dir, file, "one"), "Ext", "{writer:?}");
        assert_eq!(listed(&dir, file), [row("Ext", true, false, 1), row("Del", true, false, 1)], "{writer:?}");
    }
}
