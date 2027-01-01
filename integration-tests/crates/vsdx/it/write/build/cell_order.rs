//! A cell that a file held after a section stands there again when the file is written whole. The model holds the cells of a sheet and its sections as two lists, so the reader notes such a
//! cell in the sheet's slot, which travels through `.diacraft`. The order of the cells among themselves is content and comes first
//! where the two cannot both be kept. Every file is made in code.

use std::sync::Arc;

use diacraft_container::xml::{El, Node, parse};
use diacraft_doc::{Cell, CellAddr, Document, RawAttrs, Sheet};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};

use crate::canon::canon_cell_order::through_diacraft;
use crate::write::model::model_writer::{DOC, PAGE1, diff, model_write, text_of};
use crate::{first_shape, read_ok};

const PAGES: &str = "/visio/pages/pages.xml";
const SCRATCH: &str = r#"<Section N="Scratch"><Row IX="0"><Cell N="X" V="1"/></Row></Section>"#;
const GEOMETRY: &str = r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/></Row></Section>"#;

/// `PinX`, the section `Scratch`, `LineWeight` and the section `Geometry`: the cell in the middle stands after a section.
fn late() -> String {
    joined(&[&cell("PinX", "1"), SCRATCH, &cell("LineWeight", "0.01"), GEOMETRY])
}

fn joined(parts: &[&str]) -> String {
    parts.concat()
}

/// The file of one page with one shape that holds `inner`.
fn file(inner: &str) -> Vec<u8> {
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, inner))).build()
}

/// The children of the first element `parent` of the part `name`, in their order: the name each cell and section has, and the local name of any other.
fn children(bytes: &[u8], name: &str, parent: &str) -> Vec<String> {
    fn find<'a>(el: &'a El, local: &str) -> Option<&'a El> {
        if el.local() == local {
            return Some(el);
        }
        el.children.iter().find_map(|node| if let Node::El(child) = node { find(child, local) } else { None })
    }
    let root = parse(text_of(bytes, name).as_bytes()).unwrap();
    let held = &find(&root, parent).unwrap_or_else(|| panic!("no {parent} in {name}")).children;
    held.iter().filter_map(|node| if let Node::El(child) = node { Some(child.attr("N").unwrap_or(child.local()).to_owned()) } else { None }).collect()
}

/// The children of the shape of the file that the model writer makes of `doc`.
fn written(doc: &Document) -> Vec<String> {
    children(&model_write(doc, true).bytes, PAGE1, "Shape")
}

/// The document of `inner` with the sheet of its shape changed by `change`.
fn changed(inner: &str, change: impl FnOnce(&mut Sheet)) -> Document {
    let mut doc = read_ok(&file(inner)).0;
    let mut page = (**doc.pages.get(0).unwrap()).clone();
    let mut held = (**page.shapes.get(0).unwrap()).clone();
    change(Arc::make_mut(&mut held.sheet));
    page.shapes = std::iter::once(Arc::new(held)).collect();
    doc.pages.set(0, Arc::new(page)).unwrap();
    doc
}

fn new_cell(sheet: &mut Sheet, name: &str) {
    sheet.set_cell(&CellAddr::direct(name), Cell::number(1.0)).unwrap();
}

#[test]
fn a_cell_after_a_section_is_written_there_again_straight_and_through_diacraft() {
    let source = file(&late());
    let doc = read_ok(&source).0;
    let order = ["PinX", "Scratch", "LineWeight", "Geometry"];
    assert_eq!(children(&source, PAGE1, "Shape"), order, "the source");
    for (what, doc) in [("straight", doc.clone()), ("through .diacraft", through_diacraft(&doc))] {
        assert_eq!(written(&doc), order, "{what}");
        assert!(diff(&source, &model_write(&doc, true).bytes).same(), "{what}");
    }
    // The shape read back is the same one, the note included, so that a second trip gives the same file.
    assert!(first_shape(&read_ok(&model_write(&doc, true).bytes).0) == first_shape(&doc));
}

#[test]
fn every_cell_after_the_sections_keeps_its_own_place() {
    let inner = joined(&[SCRATCH, &cell("PinY", "1"), GEOMETRY, &cell("Width", "1"), &cell("Angle", "0")]);
    assert_eq!(written(&read_ok(&file(&inner)).0), ["Scratch", "PinY", "Geometry", "Width", "Angle"]);
}

#[test]
fn a_sheet_whose_cells_stand_first_notes_nothing() {
    let inner = joined(&[&cell("PinX", "1"), &cell("LineWeight", "0.01"), SCRATCH, GEOMETRY]);
    let doc = read_ok(&file(&inner)).0;
    assert!(doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.ext.is_empty());
    assert_eq!(written(&doc), ["PinX", "LineWeight", "Scratch", "Geometry"]);
}

#[test]
fn a_cell_whose_sections_are_gone_goes_with_the_other_cells() {
    // One section is left, so there is still one for the cell to stand after.
    let one = changed(&late(), |sheet| assert_eq!(sheet.remove_sections(|s| s.name == "Scratch").len(), 1));
    assert_eq!(written(&one), ["PinX", "Geometry", "LineWeight"]);
    let none = changed(&late(), |sheet| assert_eq!(sheet.remove_sections(|_| true).len(), 2));
    assert_eq!(written(&none), ["PinX", "LineWeight"]);
    // A cell that stood after two sections, with one of them gone: right after the cell before it.
    let inner = joined(&[&cell("PinX", "1"), SCRATCH, GEOMETRY, &cell("LineWeight", "0.01")]);
    let short = changed(&inner, |sheet| assert_eq!(sheet.remove_sections(|s| s.name == "Geometry").len(), 1));
    assert_eq!(written(&short), ["PinX", "LineWeight", "Scratch"]);
}

#[test]
fn a_cell_taken_out_leaves_the_others_where_they_stood() {
    let inner = joined(&[&cell("PinX", "1"), SCRATCH, &cell("LineWeight", "0.01"), &cell("Angle", "0"), GEOMETRY]);
    let doc = changed(&inner, |sheet| assert!(sheet.remove_cell(&CellAddr::direct("LineWeight")).is_some()));
    assert_eq!(written(&doc), ["PinX", "Scratch", "Angle", "Geometry"]);
}

#[test]
fn a_new_cell_stands_where_the_order_of_the_cells_puts_it() {
    // A new cell follows the cells the sheet holds, and the last of those stands after a section; one of the ten transform cells goes among the ten.
    let doc = changed(&late(), |sheet| ["FillForegnd", "Width"].into_iter().for_each(|name| new_cell(sheet, name)));
    assert_eq!(written(&doc), ["PinX", "Width", "Scratch", "LineWeight", "FillForegnd", "Geometry"]);
    assert_eq!(diff(&file(&late()), &model_write(&doc, true).bytes).keyed_orders, 0);
}

#[test]
fn the_sheets_of_a_page_a_style_and_the_document_keep_such_a_cell_too() {
    let user = r#"<Section N="User"><Row N="A"><Cell N="Value" V="1"/></Row></Section>"#;
    let sheet = |first: &str, last: &str| joined(&[&cell(first, "1"), user, &cell(last, "1")]);
    let style = format!(r#"<StyleSheet ID="0" NameU="Plain">{}</StyleSheet>"#, sheet("LineWeight", "FillPattern"));
    let bytes = VsdxBuilder::new()
        .styles(&style)
        .document_sheet(&sheet("PreviewScope", "AddMarkup"))
        .page(PageSpec::new(1, "P").sheet(&sheet("PageWidth", "PageHeight")))
        .build();
    let again = model_write(&read_ok(&bytes).0, true).bytes;
    for (part, element, order) in [
        (PAGES, "PageSheet", ["PageWidth", "User", "PageHeight"]),
        (DOC, "StyleSheet", ["LineWeight", "User", "FillPattern"]),
        (DOC, "DocumentSheet", ["PreviewScope", "User", "AddMarkup"]),
    ] {
        assert_eq!(children(&bytes, part, element), order, "the source's {element}");
        assert_eq!(children(&again, part, element), order, "{element}");
    }
}

#[test]
fn an_unknown_element_among_them_stays_where_it_stood() {
    let inner = joined(&[&cell("PinX", "1"), SCRATCH, r#"<x:note xmlns:x="urn:example"/>"#, &cell("LineWeight", "0.01"), GEOMETRY]);
    assert_eq!(written(&read_ok(&file(&inner)).0), ["PinX", "Scratch", "note", "LineWeight", "Geometry"]);
}

#[test]
fn two_shapes_that_differ_in_the_place_of_a_cell_alone_each_keep_their_own() {
    let plain = joined(&[&cell("PinX", "1"), &cell("LineWeight", "0.01"), SCRATCH, GEOMETRY]);
    let shapes = [shape(1, &late()), shape(2, &plain)].concat();
    let doc = read_ok(&VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()).0;
    let bytes = model_write(&doc, true).bytes;
    let part = text_of(&bytes, PAGE1);
    let (first, second) = part.split_once(r#"<Shape ID="2""#).unwrap();
    let after = |text: &str| text.find("LineWeight").unwrap() > text.find("Scratch").unwrap();
    assert_eq!((after(first), after(second)), (true, false));
}

/// The note may be anything in a `.diacraft` file: a number that is none or too large is no place, and numbers that fall do not change the order of the cells.
#[test]
fn a_note_that_no_file_gives_is_no_place_and_never_moves_a_cell_before_another() {
    let with = |notes: &[(&str, &str)]| {
        changed(&late(), |sheet| {
            new_cell(sheet, "FillForegnd");
            let slot = sheet.ext.make_mut();
            slot.vsdx.0[0].1.raw = RawAttrs::from_pairs(notes.iter().copied());
        })
    };
    let first = ["PinX", "LineWeight", "FillForegnd", "Scratch", "Geometry"];
    for word in ["", "x", "-1", "1.5", "3", "99999999999999999999999999"] {
        assert_eq!(written(&with(&[("LineWeight", word)])), first, "{word:?}");
    }
    assert_eq!(written(&with(&[])), first);
    let falling = with(&[("PinX", "2"), ("LineWeight", "1"), ("FillForegnd", "0"), ("NoSuchCell", "1")]);
    assert_eq!(written(&falling), ["Scratch", "Geometry", "PinX", "LineWeight", "FillForegnd"]);
}
