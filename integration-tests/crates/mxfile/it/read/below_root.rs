//! Pages whose shapes stand right below the root: a page of another program that writes `<mxCell id="1"/>` as its root, with no cell `0`, and
//! its shapes directly below it. Every file here is made in code. A read is held to the drawing that the same shapes make on a layer, in the usual form.

use diacraft_doc::Document;
use diacraft_mxfile::cells::{Graph, Role};
use diacraft_mxfile::{Limits, Read, Reading, file, read};
use diacraft_testkit::mxfile as enc;

use crate::limits;
use crate::model::text_vectors::text;
use crate::read::fuzz::law::read::tree_holds;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// A box labelled `Alpha` on the parent `p`, with the id `id`.
fn vertex(id: &str, p: &str, label: &str, x: u32) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{label}\" style=\"rounded=0;html=1;\" vertex=\"1\" parent=\"{p}\"><mxGeometry x=\"{x}\" y=\"40\" width=\"60\" height=\"30\" as=\"geometry\"/></mxCell>"
    )
}

/// A connector on the parent `p` from the point (200, 40) to the point (300, 90).
fn edge(id: &str, p: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" style=\"endArrow=classic;\" edge=\"1\" parent=\"{p}\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"200\" y=\"40\" as=\"sourcePoint\"/><mxPoint x=\"300\" y=\"90\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

/// The cells of the page of a program that names its root `root` and writes its shapes below it.
fn below(root: &str) -> String {
    format!("<mxCell id=\"{root}\"/>{}{}", vertex("2", root, "Alpha", 40), edge("3", root))
}

/// The same shapes on a layer, as draw.io writes a page.
fn usual() -> String {
    format!("<mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{}{}", vertex("2", "1", "Alpha", 40), edge("3", "1"))
}

/// The model of a page whose `root` holds `cells` and nothing else (the testkit's builders put the cells `0` and `1` before the test's).
fn model_of(cells: &str) -> String {
    enc::bare_model(cells).replacen(enc::ROOT_CELLS, "", 1)
}

/// A page named `name` of `cells`, as an element.
fn plain(name: &str, cells: &str) -> String {
    enc::plain_page(name, cells).replacen(enc::ROOT_CELLS, "", 1)
}

/// A page named `name` of `cells`, as compressed text.
fn packed(name: &str, cells: &str) -> String {
    format!("<diagram id=\"{name}\" name=\"{name}\">{}</diagram>", enc::encode(&model_of(cells)))
}

/// A file of one plain page named `P` whose `root` holds `cells`.
fn page_of(cells: &str) -> Vec<u8> {
    enc::mxfile(&[plain("P", cells)]).into_bytes()
}

fn read_of(bytes: &[u8]) -> Read {
    read(bytes, limits()).unwrap_or_else(|e| panic!("{} {}", e.class, e.words))
}

/// The count of a warning class and its cases.
fn noted(read: &Read, class: &str) -> (u64, Vec<String>) {
    read.report.warnings.get(class).map_or((0, Vec::new()), |n| (n.count, n.cases.clone()))
}

/// The graph of the first page of `cells`, held to the law of the trees.
fn graph_of(cells: &str) -> Graph {
    let mut reading = Reading::new(limits());
    let mut graph = None;
    file::read_sources(&page_of(cells), &mut reading, |_, _, page| {
        graph.get_or_insert(page.graph);
        Ok(())
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let graph = graph.expect("a page");
    tree_holds(&graph, limits()).unwrap_or_else(|why| panic!("the tree is broken: {why}"));
    graph
}

/// The text of each shape of the first page, in drawing order.
fn texts(doc: &Document) -> Vec<String> {
    let page = doc.pages.get(0).expect("a page");
    page.shapes.iter().map(|s| text(s)).collect()
}

/// The `LayerMember` of each shape of the first page, in drawing order, and the names of the page's layer rows.
fn layering(doc: &Document) -> (Vec<String>, Vec<String>) {
    let page = doc.pages.get(0).expect("a page");
    let value = |c: Option<&diacraft_doc::Cell>| c.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
    let members = page.shapes.iter().map(|s| value(s.sheet.cells.get("LayerMember"))).collect();
    let names = page.sheet.sections.iter().filter(|s| s.name.as_str() == "Layer").flat_map(|s| &s.rows).map(|r| value(r.cells.get("Name"))).collect();
    (members, names)
}

#[test]
fn a_page_whose_root_is_the_cell_1_opens_with_the_shapes_a_page_with_a_cell_0_has() {
    let odd = read_of(&page_of(&below("1")));
    let usual = read_of(&page_of(&usual()));
    assert_eq!(odd.doc.pages.get(0).unwrap().shapes.len(), 2, "the box and the connector");
    assert_eq!(odd.doc.pages, usual.doc.pages, "the same page");
    assert_eq!(odd.report.warnings, usual.report.warnings);
    assert!(odd.report.warnings.is_empty(), "nothing is left out and nothing is said: {:?}", odd.report.warnings);
}

#[test]
fn the_root_is_the_one_cell_with_no_parent_whatever_its_id_and_its_wrapper_is_the_pages_data() {
    for root in ["1", "zz", "root", "7"] {
        let odd = read_of(&page_of(&below(root)));
        assert_eq!(odd.doc.pages, read_of(&page_of(&usual())).doc.pages, "{root}");
    }
    let wrapped = format!("<UserObject label=\"\" Owner=\"Ann\" id=\"1\"><mxCell/></UserObject>{}", vertex("2", "1", "Alpha", 40));
    let read = read_of(&page_of(&wrapped));
    assert_eq!(read.doc.pages.get(0).unwrap().shapes.len(), 1);
    assert!(read.doc.pages.get(0).unwrap().sheet.sections.iter().any(|s| s.name.as_str() == "Property"), "the root's data");
}

#[test]
fn the_reader_makes_one_layer_for_the_shapes_below_the_root_and_gives_it_no_name() {
    let g = graph_of(&below("1"));
    let root = g.root.expect("a root");
    assert_eq!(g.cell(root).unwrap().id, "1");
    let layers = g.layers();
    assert_eq!(layers.len(), 1);
    let layer = g.cell(layers[0]).unwrap();
    assert_eq!((layer.role, layer.made, layer.label.as_deref(), layer.visible), (Role::Layer, true, None, true));
    let on: Vec<&str> = g.children(layers[0]).iter().map(|c| g.cell(*c).unwrap().id.as_str()).collect();
    assert_eq!(on, ["2", "3"], "in the order of the file");
    let roles: Vec<Role> = g.children(layers[0]).iter().map(|c| g.cell(*c).unwrap().role).collect();
    assert_eq!(roles, [Role::Shape, Role::Connector]);
}

#[test]
fn shapes_below_the_root_stand_in_the_order_of_the_file_among_the_layers() {
    let cells = [
        "<mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>".to_owned(),
        vertex("a", "1", "A", 10),
        vertex("b", "0", "B", 80),
        "<mxCell id=\"L2\" value=\"Notes\" parent=\"0\"/>".to_owned(),
        vertex("c", "L2", "C", 150),
        vertex("d", "0", "D", 220),
    ]
    .concat();
    graph_of(&cells);
    let read = read_of(&page_of(&cells));
    assert_eq!(texts(&read.doc), ["A", "B", "C", "D"], "draw.io draws the root's children in the order of the file");
    let (members, names) = layering(&read.doc);
    assert_eq!(names, ["Layer 1", "Layer 2", "Notes"], "one layer for the shapes below the root, at its first run");
    assert_eq!(members, ["0", "1", "2", "1"]);
    assert!(read.report.warnings.is_empty(), "{:?}", read.report.warnings);
}

#[test]
fn a_cell_below_the_root_with_no_geometry_stays_a_layer() {
    let cells = format!("<mxCell id=\"0\"/><mxCell id=\"1\" vertex=\"1\" parent=\"0\"/>{}", vertex("a", "1", "A", 10));
    let g = graph_of(&cells);
    assert_eq!(g.layers().len(), 1);
    let layer = g.cell(g.layers()[0]).unwrap();
    assert_eq!((layer.id.as_str(), layer.made), ("1", false));
}

#[test]
fn a_shape_group_and_its_members_below_the_root_come_as_a_group() {
    let cells = format!(
        "<mxCell id=\"1\"/><mxCell id=\"g\" style=\"group\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>{}",
        vertex("m", "g", "M", 10)
    );
    let read = read_of(&page_of(&cells));
    let page = read.doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    assert_eq!(page.shapes.iter().next().unwrap().children.len(), 1, "the member is in its group");
    assert!(read.report.warnings.is_empty(), "{:?}", read.report.warnings);
}

#[test]
fn a_parent_that_comes_later_in_the_file_is_the_parent() {
    let cells = format!(
        "<mxCell id=\"1\"/>{}<mxCell id=\"g\" style=\"group\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>",
        vertex("m", "g", "M", 10)
    );
    let read = read_of(&page_of(&cells));
    assert_eq!(read.doc.pages.get(0).unwrap().shapes.iter().next().unwrap().children.len(), 1);
    assert!(read.report.warnings.is_empty(), "{:?}", read.report.warnings);
}

#[test]
fn a_second_cell_without_a_parent_and_a_parent_that_is_not_there_go_to_the_layer_and_are_counted() {
    let cells = format!(
        "<mxCell id=\"1\"/><mxCell id=\"o\" value=\"O\" vertex=\"1\"><mxGeometry width=\"20\" height=\"20\" as=\"geometry\"/></mxCell>{}{}",
        vertex("2", "1", "Alpha", 40),
        vertex("p", "77", "P", 140)
    );
    let g = graph_of(&cells);
    let on: Vec<&str> = g.children(g.layers()[0]).iter().map(|c| g.cell(*c).unwrap().id.as_str()).collect();
    assert_eq!(on, ["2", "o", "p"], "after the layer's own, in the order of the file");
    let read = read_of(&page_of(&cells));
    assert_eq!(texts(&read.doc), ["Alpha", "O", "P"]);
    assert_eq!(noted(&read, "drawio_parent_missing"), (2, vec!["P: o".to_owned(), "P: p".to_owned()]));
}

#[test]
fn a_ring_of_parents_is_cut_and_both_shapes_are_shown() {
    let cells = format!("<mxCell id=\"1\"/>{}{}{}", vertex("2", "1", "Alpha", 40), vertex("x", "y", "X", 140), vertex("y", "x", "Y", 240));
    graph_of(&cells);
    let read = read_of(&page_of(&cells));
    assert_eq!(texts(&read.doc), ["Alpha", "X", "Y"]);
    assert_eq!(noted(&read, "drawio_parent_cycle").0, 2);
}

#[test]
fn a_root_that_is_itself_a_shape_is_not_drawn_and_is_counted_and_its_shapes_are_shown() {
    let cells =
        format!("<mxCell id=\"1\" vertex=\"1\"><mxGeometry width=\"20\" height=\"20\" as=\"geometry\"/></mxCell>{}", vertex("2", "1", "Alpha", 40));
    graph_of(&cells);
    let read = read_of(&page_of(&cells));
    assert_eq!(texts(&read.doc), ["Alpha"]);
    assert_eq!(noted(&read, "drawio_cell_dropped"), (1, vec!["P: 1".to_owned()]), "never dropped without a word");
}

#[test]
fn a_page_that_holds_nothing_opens_empty_with_no_note() {
    for cells in ["", "<mxCell id=\"1\"/>", "<mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>"] {
        let read = read_of(&page_of(cells));
        assert!(read.doc.pages.get(0).unwrap().shapes.is_empty(), "{cells}");
        assert!(read.report.warnings.is_empty(), "{cells}: {:?}", read.report.warnings);
    }
}

#[test]
fn a_compressed_page_and_several_pages_open_the_same() {
    let cells = below("1");
    let file = enc::mxfile(&[packed("A", &cells), plain("B", &cells), plain("C", &usual())]);
    let read = read_of(file.as_bytes());
    let counts: Vec<usize> = read.doc.pages.iter().map(|p| p.shapes.len()).collect();
    assert_eq!(counts, [2, 2, 2]);
    assert!(read.report.warnings.is_empty(), "{:?}", read.report.warnings);
}

/// One PNG chunk: the length, the type, the data and the CRC of the type and the data.
fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    let mut out = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
    out
}

/// A PNG with the file `mxfile` in a `tEXt` chunk before its `IDAT`.
fn png(mxfile: &str) -> Vec<u8> {
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    let mut text = b"mxfile\0".to_vec();
    text.extend_from_slice(enc::uri_encode(mxfile).as_bytes());
    let mut out = SIGNATURE.to_vec();
    out.extend(chunk(b"IHDR", &ihdr));
    out.extend(chunk(b"tEXt", &text));
    out.extend(chunk(b"IDAT", &enc::deflate_zlib(&[0, 0, 0, 0, 0], 9)));
    out.extend(chunk(b"IEND", b""));
    out
}

#[test]
fn a_drawing_in_an_svg_and_in_a_png_opens_the_same() {
    let mxfile = String::from_utf8(page_of(&below("1"))).unwrap();
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" content="{}"><rect/></svg>"#, enc::escape_attr(&mxfile));
    for (what, bytes) in [("svg", svg.into_bytes()), ("png", png(&mxfile))] {
        let read = read_of(&bytes);
        assert_eq!(read.doc.pages.get(0).unwrap().shapes.len(), 2, "{what}");
        assert!(read.report.warnings.is_empty(), "{what}: {:?}", read.report.warnings);
    }
}

#[test]
fn the_made_layer_is_no_cell_of_the_page_for_the_cap_of_cells() {
    // The made layer is no element of the file: a page at the cap of cells is read, with the layer beside it.
    let cap = Limits { max_shapes_per_page: 3, ..Limits::default() };
    let bytes = format!("<mxGraphModel><root>{}</root></mxGraphModel>", below("1")).into_bytes();
    assert_eq!(read(&bytes, &cap).unwrap_or_else(|e| panic!("{e}")).doc.pages.get(0).unwrap().shapes.len(), 2);
    let over = Limits { max_shapes_per_page: 2, ..Limits::default() };
    assert!(read(&bytes, &over).is_err(), "the cap counts the file's cells");
}
