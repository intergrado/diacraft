//! What a copy puts on the system clipboard beside DiaCraft's own format holds no setting of another program: the pictures, the
//! text and the copy that a web page reads.

use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_clipboard::{CustomFormat, Format};
use diacraft_engine::doc::{Cell, CellAddr, RawAttrs, RawElement, RawNode, RowKey, Value};
use diacraft_engine::draw::ClipboardPicture;
use diacraft_engine::{Session, native_fragment};
use diacraft_ui_egui::system_clipboard::{Platform, copy_item, shapes_format};
use serde_json::json;

const KEY: &str = "0123456789abcdef";

/// What the setting says that nobody else may read.
const SECRET: &str = "s3cret";

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    let children = children.into_iter().map(RawNode::Element).collect();
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

/// The copy of a rectangle with the text `Alpha` that names an entry which holds [`SECRET`]: its fragment, its text and its picture.
fn copied() -> (Vec<u8>, String, ClipboardPicture) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha"})).unwrap();
    s.edit("test: settings", |doc| {
        let attributes = element("attributes", &[("xmlns:acme", "urn:example:acme"), ("acme:token", SECRET)], Vec::new());
        let part = element("part", &[("of", "element")], vec![attributes]);
        let entry = element("entry", &[("xmlns", "urn:app.diacraft:extension"), ("key", KEY)], vec![part]);
        assert!(doc.set_diacraft_child_as_given("bpmn_settings", Some(vec![RawNode::Element(entry)])));
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let row = CellAddr::in_row("User", None, RowKey::name("bpmn_settings"), "Value");
        Arc::make_mut(&mut shape.sheet).set_cell(&row, Cell::constant(Value::from_text(KEY)).with_unit("STR")).unwrap();
        Ok(())
    })
    .unwrap();
    s.execute("edit.copy", &json!({"ids": [1], "page": 1})).unwrap();
    let fragment = s.clipboard_fragment().unwrap().unwrap().fragment;
    let picture = s.clipboard_picture().unwrap();
    (fragment, "Alpha".to_owned(), picture)
}

/// The web custom format that holds the copy for a web page.
fn web_data() -> Format {
    Format::Custom(CustomFormat::new("Web Custom Format0", "org.w3.web-custom-format.type-0", "application/web;type=\"custom/format0\"").unwrap())
}

fn holds(bytes: &[u8], text: &str) -> bool {
    bytes.windows(text.len()).any(|window| window == text.as_bytes())
}

#[test]
fn the_forms_of_a_copy_that_other_programs_read_hold_no_setting() {
    diacraft_engine::measure::use_bundled_fonts();
    let (fragment, labels, picture) = copied();
    let own = shapes_format().unwrap();
    for platform in [Platform::Windows, Platform::Mac, Platform::Unix] {
        let (mut item, _) = copy_item(Some(&fragment), &labels, Some(&picture), platform);
        let (mut others, mut web) = (0, None);
        for format in item.formats() {
            if format == own {
                continue;
            }
            let Ok(Some(bytes)) = item.fetch(&format, Instant::now() + Duration::from_secs(60)) else { continue };
            for text in [SECRET, KEY] {
                assert!(!holds(&bytes, text), "{platform:?} {format:?} holds {text}");
            }
            others += 1;
            if format == web_data() {
                web = Some(bytes.to_vec());
            }
        }
        assert!(others >= 3, "{platform:?}: the pictures and the web copy are there, {others} forms");
        let web = native_fragment::decode(&web.unwrap(), &native_fragment::limits()).unwrap();
        assert!(web.document.diacraft_child_as_given("bpmn_settings").is_none(), "{platform:?}");
    }
    let own = native_fragment::decode(&fragment, &native_fragment::limits()).unwrap();
    assert!(own.document.diacraft_child_as_given("bpmn_settings").is_some(), "DiaCraft's own format keeps them");
}
