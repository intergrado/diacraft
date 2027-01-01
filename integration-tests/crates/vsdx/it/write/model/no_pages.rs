//! A model without pages written as a VSDX package: the pages part is written, empty, with its relationship and its content type, as Save Stencil As writes it.

use diacraft_opc::xml;
use diacraft_testkit::package::{CT_PAGES, MasterSpec, PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::Variant;

use crate::read_ok;
use crate::write::model::model_writer::{DOC, model_write_as, package, parts};

const EXTENSIONS: [&str; 6] = ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"];

fn variant(extension: &str) -> Variant {
    Variant::from_extension(extension).unwrap_or_else(|| panic!("no variant {extension}"))
}

fn package_without_pages() -> Vec<u8> {
    VsdxBuilder::new().without_pages_part().master(MasterSpec::new(1, "Box").shapes(&shape(4, &cell("Width", "1")))).build()
}

#[test]
fn a_model_without_pages_is_written_in_any_type_with_an_empty_pages_part() {
    let (doc, _) = read_ok(&package_without_pages());
    assert!(doc.pages.is_empty(), "the model has no pages");
    for extension in EXTENSIONS {
        let written = model_write_as(&doc, false, variant(extension));
        let pkg = package(&written.bytes);
        let pages = pkg
            .part("/visio/pages/pages.xml")
            .unwrap_or_else(|| panic!("{extension}: no pages part in {:?}", parts(&written.bytes).keys().collect::<Vec<_>>()));
        let root = xml::parse(pages).unwrap();
        assert_eq!(root.name, "Pages", "{extension}");
        assert!(root.children.is_empty(), "{extension}: the pages part is empty");
        let rels = pkg.rels(DOC).unwrap();
        let rows: Vec<_> = rels.of_type(&format!("{}pages", diacraft_testkit::package::VIS)).collect();
        assert_eq!(rows.len(), 1, "{extension}: one relationship to the pages part");
        assert_eq!(rows[0].target.as_deref(), Some("/visio/pages/pages.xml"), "{extension}");
        assert_eq!(pkg.content_type("/visio/pages/pages.xml"), Some(CT_PAGES), "{extension}");
    }
}

#[test]
fn a_drawing_and_a_stencil_with_pages_write_their_page_rows_as_before() {
    let drawing = VsdxBuilder::new().page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1")))).build();
    let stencil =
        VsdxBuilder::new().document_type(variant("vssx").content_type()).page(PageSpec::new(1, "A").shapes(&shape(1, &cell("PinX", "1")))).build();
    for (name, bytes, extension) in [("drawing", drawing, "vsdx"), ("stencil", stencil, "vssx")] {
        let (doc, _) = read_ok(&bytes);
        assert_eq!(doc.pages.len(), 1, "{name}: the model has its page");
        let written = model_write_as(&doc, false, variant(extension));
        let pkg = package(&written.bytes);
        let pages = pkg.part("/visio/pages/pages.xml").unwrap_or_else(|| panic!("{name}: no pages part"));
        let root = xml::parse(pages).unwrap();
        let rows: Vec<_> = root.elements().collect();
        assert_eq!(rows.len(), 1, "{name}: the page row stays");
        assert_eq!(rows[0].name, "Page", "{name}");
        assert_eq!(rows[0].attr("Name"), Some("A"), "{name}");
        assert_eq!(pkg.content_type("/visio/pages/pages.xml"), Some(CT_PAGES), "{name}");
    }
}
