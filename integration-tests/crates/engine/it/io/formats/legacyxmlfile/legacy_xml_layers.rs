//! A layer that a legacy XML drawing states by its name alone is a shown, printed layer when the drawing is written as a VSDX file.

use diacraft_engine::Session;
use diacraft_opc::xml::{El, Node, parse};
use serde_json::json;

use super::legacy_xml_open::document;
use crate::run;
use crate::support::native_common::Dir;

/// The sections of `el` and of the elements inside it that are named `Layer`.
fn layer_sections<'a>(el: &'a El, found: &mut Vec<&'a El>) {
    if el.is("Section") && el.attr("N") == Some("Layer") {
        found.push(el);
    }
    for node in &el.children {
        if let Node::El(child) = node {
            layer_sections(child, found);
        }
    }
}

/// A shape on a layer that the file states by its name alone: the written VSDX file has `Visible` 1 and `Print` 1 in the layer's row.
#[test]
fn a_layer_stated_by_name_alone_is_shown_and_printed_in_a_written_vsdx() {
    let dir = Dir::new();
    let xml = document(
        "<Pages><Page ID='1' NameU='P' Name='P'><PageSheet>\
         <PageProps><PageWidth>10</PageWidth><PageHeight>7</PageHeight></PageProps>\
         <Layer IX='0'><Name>Walls</Name></Layer></PageSheet>\
         <Shapes><Shape ID='1' Type='Shape'><XForm><PinX>1</PinX><PinY>1</PinY><Width>2</Width><Height>1</Height><LocPinX>1</LocPinX><LocPinY>0.5</LocPinY></XForm>\
         <LayerMem><LayerMember>0</LayerMember></LayerMem></Shape></Shapes></Page></Pages>",
    );
    let path = dir.write("a.vdx", xml.as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "file.save_as", json!({"path": dir.path("a.vsdx")}));
    let bytes = dir.read("a.vsdx");
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).expect("a package");
    let name = package.parts().find(|part| part.ends_with("/pages/pages.xml")).expect("the pages index").to_owned();
    let page = parse(package.part(&name).expect("the part")).expect("the page's XML");
    let mut sections = Vec::new();
    layer_sections(&page, &mut sections);
    assert_eq!(sections.len(), 1, "one layer section");
    let row = sections[0].elements().find(|row| row.is("Row")).expect("the layer's row");
    let cell = |name: &str| row.elements().find(|cell| cell.is("Cell") && cell.attr("N") == Some(name));
    assert_eq!(cell("Name").and_then(|cell| cell.attr("V")), Some("Walls"));
    assert_eq!(cell("Visible").and_then(|cell| cell.attr("V")), Some("1"), "the layer is shown");
    assert_eq!(cell("Print").and_then(|cell| cell.attr("V")), Some("1"), "the layer is printed");
}
