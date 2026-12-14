//! Original, hand-authored DatadiagramML fixtures opened through the shared command registry.

use diacraft_doc::TextPart;
use diacraft_engine::{EngineError, OpenProblem, Session};
use serde_json::json;

use crate::native_common::Dir;
use crate::{run, snapshot};

const NAMESPACE: &str = "http://schemas.microsoft.com/visio/2003/core";

const SHAPE: &str = r#"<Shape ID="17" Name="Legacy triangle" Type="Shape">
<XForm><PinX F="3+2" Unit="IN"> 5 </PinX><PinY>4</PinY><Width>3</Width><Height>2</Height><LocPinX>1.5</LocPinX><LocPinY>1</LocPinY></XForm>
<Geom IX="0"><MoveTo IX="1"><X>0</X><Y>0</Y></MoveTo><LineTo IX="2"><X>3</X><Y>0</Y></LineTo>
<LineTo IX="3"><X>1.5</X><Y>2</Y></LineTo><LineTo IX="4"><X>0</X><Y>0</Y></LineTo></Geom>
<Text>Legacy &amp; editable</Text></Shape>"#;

fn document(contents: &str) -> String {
    format!(r#"<?xml version="1.0"?><VisioDocument xmlns="{NAMESPACE}">{contents}</VisioDocument>"#)
}

fn drawing() -> String {
    document(&format!(
        r#"<Pages><Page ID="1" Name="Legacy page"><PageSheet><PageProps><PageWidth>10</PageWidth><PageHeight>7</PageHeight>
</PageProps></PageSheet><Shapes>{SHAPE}</Shapes></Page></Pages>"#
    ))
}

#[test]
fn legacy_xml_drawings_and_templates_open_as_editable_copies() {
    let dir = Dir::new();
    let xml = drawing();
    for extension in ["vdx", "vtx", "xml"] {
        let name = format!("triangle.{extension}");
        let path = dir.write(&name, xml.as_bytes());
        let mut session = Session::isolated();
        let reply = run(&mut session, "file.open", json!({"path": path, "edit_template": extension == "vtx"}));
        assert_eq!(reply["file"]["new_from_import"], true);
        assert_eq!(reply["file"]["warning_count"], 0);
        assert!(session.path().is_none());
        assert!(!session.is_dirty());
        let page = session.document().unwrap().page(1).unwrap();
        assert_eq!(&*page.name, "Legacy page");
        assert_eq!(page.sheet.cell("PageWidth").unwrap().value.as_ref().unwrap().number(), Some(10.0));
        let shape = page.shapes.get(0).unwrap();
        assert_eq!(shape.id, 17);
        let pin = shape.sheet.cell("PinX").unwrap();
        assert_eq!(pin.value.as_ref().unwrap().number(), Some(5.0));
        assert!(pin.owns_formula());
        assert_eq!(pin.unit.as_deref(), Some("IN"));
        let geometry = shape.sheet.sections.first().unwrap();
        assert_eq!(geometry.name.as_str(), "Geometry");
        assert_eq!(geometry.rows.len(), 4);
        assert_eq!(shape.text.as_ref().unwrap().parts, [TextPart::Chars("Legacy & editable".into())]);
        let error = session.execute("file.save", &json!({})).unwrap_err();
        assert!(error.to_string().contains("no file yet"), "{error}");
        run(&mut session, "shape.move", json!({"ids": [17], "dx": 2, "dy": 0}));
        let copy = dir.path(&format!("converted-{extension}.diacraft"));
        run(&mut session, "file.save_as", json!({"path": copy}));
        assert_eq!(dir.read(&name), xml.as_bytes(), "the original legacy file is never written");
        run(&mut session, "file.open", json!({"path": copy}));
        assert_eq!(crate::edit::num(session.document().unwrap(), 17, "PinX"), 7.0);
    }
}

#[test]
fn a_masters_only_stencil_opens_its_masters_as_editable_pages() {
    let dir = Dir::new();
    let xml = document(&format!(r#"<Masters><Master ID="4" Name="Prototype"><Shapes>{SHAPE}</Shapes></Master></Masters>"#));
    let path = dir.write("prototypes.vsx", xml.as_bytes());
    let mut session = Session::isolated();
    let reply = run(&mut session, "file.open", json!({"path": path}));
    assert_eq!(reply["file"]["new_from_import"], true);
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    assert_eq!(&*page.name, "Prototype");
    assert_eq!(page.shapes.get(0).unwrap().id, 17);
    assert_eq!(doc.masters.get(0).unwrap().id, 4);
    run(&mut session, "shape.move", json!({"page": 1, "ids": [17], "dx": 1, "dy": 1}));
    run(&mut session, "file.export", json!({"path": dir.path("prototype.svg")}));
    assert!(String::from_utf8(dir.read("prototype.svg")).unwrap().contains("<svg"));
}

#[test]
fn legacy_xml_refusals_leave_the_open_drawing_alone() {
    let dir = Dir::new();
    let mut session = crate::blank_session();
    let before = snapshot(&session);
    for (xml, expected, words) in [
        ("<!DOCTYPE VisioDocument [<!ENTITY x 'ignored'>]><VisioDocument/>".to_owned(), OpenProblem::Damaged, "refused"),
        (r#"<VisioDocument xmlns="urn:another-program"><Pages/></VisioDocument>"#.to_owned(), OpenProblem::NotAPackage, "namespace"),
        (document("<Pages><Page ID='1'"), OpenProblem::Damaged, "XML"),
    ] {
        let path = dir.write("invalid.vdx", xml.as_bytes());
        let error = session.execute("file.open", &json!({"path": path})).unwrap_err();
        assert!(matches!(error, EngineError::CannotOpen { problem, .. } if problem == expected), "{error}");
        assert!(error.to_string().contains(words), "{error}");
        assert_eq!(snapshot(&session).document, before.document);
        assert_eq!(session.path(), None);
    }
}
