//! The order of cells is content, and the content check of VSDX files sees another one: vectors through
//! `compare_content`. Each has the file as the rule wants it, which the model writer makes with no difference of order, and the file of a writer that sorts the cells by name or puts a new
//! one in the wrong place, which has one difference for each sheet and each row. Every file is made in code from the vectors.

use std::sync::Arc;

use diacraft_container::canon::{ContentDiff, Found};
use diacraft_doc::{CellAddr, CellEdit, Document, Owner, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{DIR, MasterSpec, PageSpec, VsdxBuilder, cell, shape, shape_with};

use crate::read_ok;
use crate::write::model::model_writer::{diff, model_write, page_cell};

/// The cells of the master shape, in the order the file holds them.
const MASTER_CELLS: [&str; 13] = [
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FillForegnd",
    "LineWeight",
    "TxtWidth",
    "TxtHeight",
    "LeftMargin",
    "LayerMember",
];

/// The cells of the page shape: an `Angle` after the others, as a file may hold it.
const PAGE_CELLS: [&str; 7] = ["PinX", "PinY", "Width", "Height", "LineColor", "FillForegnd", "Angle"];

const PAGE_SHAPE: &str = "/PageContents[0]/Shapes[0]/Shape[0]";
const MASTER_SHAPE: &str = "/MasterContents[0]/Shapes[0]/Shape[0]";

fn cells(names: &[&str]) -> String {
    names.iter().map(|name| cell(name, "1")).collect()
}

/// The names in the order a writer that sorts by name would write them.
fn sorted<'a>(names: &[&'a str]) -> Vec<&'a str> {
    let mut names = names.to_vec();
    names.sort_unstable();
    names
}

/// A section of one named row that holds these cells.
fn row_of(section: &str, row: &str, names: &[&str]) -> String {
    format!("<Section N=\"{section}\"><Row N=\"{row}\">{}</Row></Section>", cells(names))
}

/// The file: a master whose shape holds `master` and a `User` row of `row`, and a page with an instance of it that holds `page`.
fn instance_file(master: &[&str], row: &[&str], page: &[&str]) -> Vec<u8> {
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Box").shapes(&shape(5, &format!("{}{}", cells(master), row_of("User", "Size", row)))))
        .page(PageSpec::new(1, "P").shapes(&shape_with(1, " Master=\"1\"", &cells(page))))
        .build()
}

/// The file of one page with one shape that holds `inner`.
fn one_shape(inner: &str) -> Vec<u8> {
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, inner))).build()
}

/// What the model writer makes of `file` with its one shape replaced by `made`, a shape that no file held.
fn with_a_new_shape(file: &[u8], made: ShapeBuilder) -> Vec<u8> {
    let mut doc = read_ok(file).0;
    let new = DocBuilder::new().page(1, PageBuilder::new().shape(made)).build().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    let mut page = (**doc.pages.get(0).unwrap()).clone();
    page.shapes = std::iter::once(new).collect();
    doc.pages.set(0, Arc::new(page)).unwrap();
    model_write(&doc, true).bytes
}

/// The orders found: the part below the drawing's folder and the path of each, which are as many as the check counts apart.
fn orders(d: &ContentDiff) -> Vec<(String, String)> {
    let found: Vec<(String, String)> = d
        .shown
        .iter()
        .filter(|x| x.found == Found::Order)
        .map(|x| (x.part.strip_prefix(DIR).unwrap_or(&x.part).to_owned(), x.path.clone()))
        .collect();
    assert_eq!(found.len() as u64, d.keyed_orders, "every order here is one of cells: {:?}", d.shown);
    found
}

fn at(part: &str, path: &str) -> (String, String) {
    (part.to_owned(), path.to_owned())
}

/// The document that `doc` is after a trip through the parts of a `.diacraft` file.
pub(crate) fn through_diacraft(doc: &Document) -> Document {
    use diacraft_sheetxml::model::{Budget, MemBlobs, decode, encode};
    let mut blobs = MemBlobs::new();
    let parts = encode(doc, &mut blobs).unwrap();
    let (pages, masters): (Vec<_>, Vec<_>) = (parts.pages.iter().map(|(_, el)| el).collect(), parts.masters.iter().map(|(_, el)| el).collect());
    let mut budget = Budget::for_open(&diacraft_container::Limits::default());
    decode(&parts.document, &pages, &masters, &blobs, &mut budget, &mut Vec::new()).unwrap()
}

#[test]
fn a_masters_cells_and_rows_sorted_by_name_are_one_difference_each_and_a_trip_through_diacraft_has_none() {
    // V37.
    let file = instance_file(&MASTER_CELLS, &["Value", "Prompt"], &["PinX", "PinY"]);
    let naive = instance_file(&sorted(&MASTER_CELLS), &["Prompt", "Value"], &["PinX", "PinY"]);
    let d = diff(&file, &naive);
    let part = "/masters/master1.xml";
    assert_eq!(orders(&d), [at(part, &format!("{MASTER_SHAPE}/Section[0]/Row[0]")), at(part, MASTER_SHAPE)]);
    assert_eq!(d.count, 2, "and nothing else differs: {:?}", d.shown);
    let written = model_write(&through_diacraft(&read_ok(&file).0), true);
    let d = diff(&file, &written.bytes);
    assert!(d.same(), "{:?}", d.shown);
}

#[test]
fn a_cell_written_into_a_page_shape_moves_none_and_a_sorted_page_shape_is_one_difference() {
    // V38.
    let file = instance_file(&MASTER_CELLS, &["Value", "Prompt"], &PAGE_CELLS);
    let mut doc = read_ok(&file).0;
    page_cell(&mut doc, 1, 0, "LineColor", "#336699");
    let d = diff(&file, &model_write(&doc, true).bytes);
    assert_eq!((orders(&d), d.count), (Vec::new(), 1), "the value written is the one difference: {:?}", d.shown);
    let naive = instance_file(&MASTER_CELLS, &["Value", "Prompt"], &sorted(&PAGE_CELLS));
    assert_eq!(orders(&diff(&file, &naive)), [at("/pages/page1.xml", PAGE_SHAPE)]);
}

#[test]
fn a_new_shape_whose_transform_cells_are_not_first_is_one_difference() {
    // A shape that no file held, its cells given to the model in another order than the rule's.
    let mut made = ShapeBuilder::new(1);
    for name in ["LineWeight", "Angle", "Height", "PinY", "LocPinY", "Width", "PinX", "LocPinX"] {
        made = made.cell(name, "1");
    }
    let names = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "LineWeight"];
    let wanted = one_shape(&cells(&names));
    let written = with_a_new_shape(&wanted, made);
    let d = diff(&wanted, &written);
    assert!(d.same(), "{:?}", d.shown);
    assert_eq!(orders(&diff(&one_shape(&cells(&sorted(&names))), &written)), [at("/pages/page1.xml", PAGE_SHAPE)]);
}

#[test]
fn a_new_cell_is_one_cell_more_and_no_other_order_unless_it_moves_one() {
    // V40.
    let file = one_shape(&cells(&["PinX", "PinY", "Width", "Height", "LineWeight"]));
    let mut doc = read_ok(&file).0;
    for name in ["FillForegnd", "Angle"] {
        page_cell(&mut doc, 1, 0, name, "1");
    }
    let written = model_write(&doc, true).bytes;
    let d = diff(&file, &written);
    assert_eq!((orders(&d), d.count), (Vec::new(), 2), "two cells more: {:?}", d.shown);
    assert!(d.shown.iter().all(|x| x.found == Found::Element), "{:?}", d.shown);
    let wanted = one_shape(&cells(&["PinX", "PinY", "Width", "Height", "Angle", "LineWeight", "FillForegnd"]));
    assert!(diff(&wanted, &written).same());
    let naive = one_shape(&cells(&["PinX", "PinY", "Width", "Height", "LineWeight", "FillForegnd", "Angle"]));
    assert_eq!(orders(&diff(&naive, &written)), [at("/pages/page1.xml", PAGE_SHAPE)]);
}

#[test]
fn a_row_in_another_order_than_the_file_or_the_rule_has_is_one_difference() {
    // V41, a row DiaCraft makes: the cells most rows of the section hold first come first.
    let row = RowKey::Name(Arc::from("Cost"));
    let mut made = ShapeBuilder::new(1).cell("PinX", "1");
    for name in ["Type", "Value", "Label"] {
        made = made.row_cell("Property", None, row.clone(), name, "1");
    }
    let with = |names: &[&str]| one_shape(&format!("{}{}", cell("PinX", "1"), row_of("Property", "Cost", names)));
    let place = at("/pages/page1.xml", &format!("{PAGE_SHAPE}/Section[0]/Row[0]"));
    let wanted = with(&["Value", "Label", "Type"]);
    let written = with_a_new_shape(&wanted, made);
    assert_eq!(orders(&diff(&wanted, &written)), []);
    assert_eq!(orders(&diff(&with(&["Label", "Type", "Value"]), &written)), std::slice::from_ref(&place));
    // A row a file holds with its label first keeps it so when its value is written.
    let file = with(&["Label", "Value"]);
    let mut doc = read_ok(&file).0;
    let addr = CellAddr::in_row("Property", None, row, "Value");
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    doc.write_cell(&sheet, &addr, CellEdit::Value(Value::from_text("7")), WriteOrigin::Drawing).unwrap();
    let kept = model_write(&doc, true).bytes;
    assert_eq!(orders(&diff(&file, &kept)), []);
    assert_eq!(orders(&diff(&with(&["Value", "Label"]), &kept)), [place]);
}

/// The rule holds in each namespace a drawing part may be written in, and not for the rows of the content types and the relationships.
#[test]
fn the_order_counts_in_every_namespace_of_a_drawing_part() {
    let part = |ns: &str, names: &[&str]| {
        let xml = format!("<PageContents{ns}><Shapes>{}</Shapes></PageContents>", shape(1, &cells(names)));
        VsdxBuilder::new().page(PageSpec::new(1, "P").part(&xml)).build()
    };
    let main = |year: &str| format!(" xmlns=\"http://schemas.microsoft.com/office/{}/{year}\"", DIR.trim_start_matches('/'));
    for ns in [main("2012/main"), main("2011/1/core"), String::new()] {
        let d = diff(&part(&ns, &["PinX", "PinY"]), &part(&ns, &["PinY", "PinX"]));
        assert_eq!((orders(&d), d.count), (vec![at("/pages/page1.xml", PAGE_SHAPE)], 1), "{ns}");
    }
}
