//! Paste of a shape that keeps a relationship of its page in markup no field of the drawing holds: when the drawing holds what the relationship leads to, the shape goes to
//! another page as well, where its markup names a row of that page.

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::json;

use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// Two pages, each with a shape of `Type` `Shape` that keeps an object under the id `rId1` and a box. The two objects are two parts.
fn two_pages_with_kept_objects() -> Vec<u8> {
    let kept = r#"<Shape ID="7" Type="Shape"><Cell N="PinX" V="6"/><Cell N="PinY" V="3"/><ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let shapes = format!("{}{kept}", shape(6, r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>"#));
    let page = |id: u32| {
        PageSpec::new(id, &format!("P{id}")).shapes(&shapes).rel("rId1", &format!("{OD}oleObject"), &format!("../embeddings/oleObject{id}.bin"))
    };
    let object = |parts: Pkg, id: u32| {
        let ty = "application/vnd.openxmlformats-officedocument.oleObject";
        parts.part(&format!("{DIR}/embeddings/oleObject{id}.bin"), ty, format!("object {id}").into_bytes())
    };
    VsdxBuilder::new().page(page(1)).page(page(2)).with(object(object(Pkg::new(), 1), 2)).build()
}

/// The text of the object that the last shape of the page `part` of the package leads to by the markup it keeps.
fn object_of_the_last(bytes: &[u8], part: &str) -> String {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let page = String::from_utf8(package.part(part).unwrap().to_vec()).unwrap();
    let (_, id) = page.rsplit_once("<Rel r:id=\"").unwrap();
    let (id, _) = id.split_once('"').unwrap();
    let target = package.rels(part).unwrap().get(id).unwrap().target.clone().unwrap();
    String::from_utf8(package.part(&target).unwrap().to_vec()).unwrap()
}

#[test]
fn a_shape_that_keeps_an_object_as_markup_is_pasted_on_its_page_and_with_its_object_on_another() {
    let dir = Dir::new();
    let path = dir.path("kept.vsdx");
    std::fs::write(&path, two_pages_with_kept_objects()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    run(&mut s, "edit.copy", json!({ "ids": [6, 7], "page": 1 }));
    run(&mut s, "edit.paste", json!({ "page": 2 }));
    run(&mut s, "edit.paste", json!({ "page": 1 }));
    let shapes: Vec<usize> = s.document().unwrap().pages.iter().map(|p| p.shapes.len()).collect();
    assert_eq!(shapes, [4, 4]);
    check_session(&s).unwrap();
    // The `rId1` of page 2 leads to another object than the `rId1` of page 1, and the pasted shape to its own.
    run(&mut s, "file.save", json!({}));
    let saved = std::fs::read(&path).unwrap();
    for page in ["/visio/pages/page1.xml", "/visio/pages/page2.xml"] {
        assert_eq!(object_of_the_last(&saved, page), "object 1", "{page}");
    }
}
