use std::sync::Arc;

use diacraft_container::xml::parse;
use diacraft_doc::Document;
use diacraft_sheetxml::passthrough::raw_element;

use super::*;
use crate::solutions::process::simulation::held::Held;

/// A prefix that only an `xsi:type` value names, declared on the wrapper of the simulation, is declared on the data that is written.
#[test]
fn a_type_of_a_vendor_element_declares_its_prefix() {
    let text = r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" xmlns:p="urn:example:p" dc:version="1"><dc:simulation><bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><bpsim:Scenario id="S" name="Base"><bpsim:VendorExtension name="acme"><acme:Kind xmlns:acme="urn:example:acme" xsi:type="p:Name"/></bpsim:VendorExtension></bpsim:Scenario></bpsim:BPSimData></dc:simulation></dc:Data>"#;
    let mut doc = Document::new_blank();
    doc.diacraft = Some(Arc::new(raw_element(&parse(text.as_bytes()).unwrap_or_else(|error| panic!("{error}")))));
    let Held::Data(simulation) = Held::of(&doc) else { panic!("the simulation is read") };
    let relationship = element(&doc, simulation, "rel", "defs").unwrap_or_else(|| panic!("the relationship is made"));
    let data =
        relationship.child("extensionElements").and_then(|extension| extension.elements().next()).unwrap_or_else(|| panic!("the data is there"));
    assert_eq!(data.attr("xmlns:p"), Some("urn:example:p"));
}
